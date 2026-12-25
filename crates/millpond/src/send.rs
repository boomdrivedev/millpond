//! A send to a place, which flume makes and starts, and the merge queue's
//! record of the place's branch, which sluice keeps.
//!
//! The launch is `flume launch` with the rule's kind in the rule's
//! repository, the place named `<item>--<n>`, the item's brief by
//! `--brief-file`, its parameters by `--params-file`, the priority the
//! settings give the rule's level, and a mark naming the inbox, the item,
//! the send's number and the rule that asked. The program is
//! `flume` on PATH, or the one `MILLPOND_FLUME` names. The record is
//! sluice's of every branch in the repository: the branches `sluice
//! overview --json` names, and each one's submissions by `sluice status
//! <branch> --all --json`, so a place that landed on a bolt's branch is
//! found as one that landed on main is. sluice is the program on PATH, or
//! the one `MILLPOND_SLUICE` names.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

/// The variable naming the program run in place of `flume`.
pub const FLUME: &str = "MILLPOND_FLUME";

/// The variable naming the program run in place of `sluice`.
pub const SLUICE: &str = "MILLPOND_SLUICE";

/// One launch of a place for an item's send.
#[derive(Clone, Debug, PartialEq)]
pub struct Launch {
    pub kind: String,
    /// `<item>--<n>`.
    pub name: String,
    /// The repository as the rule names it.
    pub repository: String,
    pub brief: String,
    pub params: Value,
    pub priority: i64,
    pub mark: String,
}

impl Launch {
    /// The send's target as the item's record keeps it: the place, by
    /// kind and name, in the repository.
    pub fn target(&self) -> String {
        target(&self.kind, &self.name, &self.repository)
    }

    /// The arguments of `flume launch`, the brief and the parameters in
    /// the two files named.
    pub fn args(&self, brief: &Path, params: &Path) -> Vec<String> {
        vec![
            "launch".into(),
            "--json".into(),
            "--kind".into(),
            self.kind.clone(),
            "--name".into(),
            self.name.clone(),
            "--repository".into(),
            expand(&self.repository).to_string_lossy().into_owned(),
            "--brief-file".into(),
            brief.to_string_lossy().into_owned(),
            "--params-file".into(),
            params.to_string_lossy().into_owned(),
            "--priority".into(),
            self.priority.to_string(),
            "--mark".into(),
            self.mark.clone(),
        ]
    }

    /// Runs the launch: what flume printed, or why it refused.
    pub fn run(&self) -> Result<String, String> {
        let dir = tempfile::tempdir().map_err(|error| error.to_string())?;
        let brief = dir.path().join("brief.md");
        let params = dir.path().join("params.json");
        fs::write(&brief, &self.brief).map_err(|error| error.to_string())?;
        let text = serde_json::to_string_pretty(&self.params).map_err(|e| e.to_string())?;
        fs::write(&params, text + "\n").map_err(|error| error.to_string())?;
        let program = std::env::var(FLUME).unwrap_or_else(|_| "flume".into());
        let output = Command::new(&program)
            .args(self.args(&brief, &params))
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("{program} could not be run: {error}"))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(format!(
                "flume refused the launch of {}: {}",
                self.name,
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    }
}

/// A place's target: `place:<kind>:<name>:<repository>`.
pub fn target(kind: &str, name: &str, repository: &str) -> String {
    format!("place:{kind}:{name}:{repository}")
}

/// The kind, the place's name and the repository a place's target names.
pub fn place_of(target: &str) -> Option<(&str, &str, &str)> {
    let rest = target.strip_prefix("place:")?;
    let mut parts = rest.splitn(3, ':');
    Some((parts.next()?, parts.next()?, parts.next()?))
}

/// The repository that `target` names, or the target whole where it names no
/// place, so two targets that name one repository are one there.
pub fn repository_of(target: &str) -> &str {
    place_of(target).map_or(target, |(_, _, repository)| repository)
}

/// The number that a place's name ends with, `<item>--<n>`, or none.
pub fn number_of(name: &str) -> Option<i64> {
    name.rsplit_once("--")?.1.parse().ok()
}

/// A repository as a rule names it, `~/` read as the home folder.
pub fn expand(repository: &str) -> PathBuf {
    match repository.strip_prefix("~/") {
        Some(rest) => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(rest),
        None => PathBuf::from(repository),
    }
}

/// sluice's records in one repository, read once for a tick: each branch
/// sluice holds state for, as `sluice overview --json` names it, gone ones
/// among them, and each one's submissions, as `sluice status <branch>
/// --all --json` gives them. A place's landing is read from them, never
/// inferred from where a branch stands.
pub struct Landings {
    /// Each branch read, in the overview's order, with its submissions.
    read: Vec<(String, Vec<Value>)>,
    /// Each branch sluice could not read, with what it said.
    unread: Vec<(String, String)>,
    /// The repository's folder, for what a refusal says.
    dir: PathBuf,
}

impl Landings {
    /// Reads every branch's record in `repository`, or why sluice could
    /// not name the branches.
    pub fn read(repository: &str) -> Result<Landings, String> {
        let dir = expand(repository);
        let overview = sluice(&dir, &["overview", "--json"]).map_err(|why| {
            format!(
                "sluice could not name the branches in {}: {why}",
                dir.display()
            )
        })?;
        let Some(branches) = overview["branches"].as_array() else {
            return Err(format!(
                "sluice's overview in {} names no branches",
                dir.display()
            ));
        };
        let mut landings = Landings {
            read: Vec::new(),
            unread: Vec::new(),
            dir,
        };
        for branch in branches.iter().filter_map(|b| b["branch"].as_str()) {
            match sluice(&landings.dir, &["status", branch, "--all", "--json"]) {
                Ok(record) => {
                    let submissions = record["submissions"].as_array().cloned();
                    landings
                        .read
                        .push((branch.to_string(), submissions.unwrap_or_default()));
                }
                Err(why) => landings.unread.push((branch.to_string(), why)),
            }
        }
        Ok(landings)
    }

    /// The branch the place `name` landed onto and the landing's revision,
    /// on whichever branch sluice landed it, or none while no branch shows
    /// it. The place's branch is `<prefix>/<name>`, its kind's prefix; its
    /// submission is the one from that branch. Where no branch read shows
    /// the landing and a branch could not be read, the place may have
    /// landed there, so the answer is what sluice said of each.
    pub fn of(&self, name: &str) -> Result<Option<(String, String)>, String> {
        let suffix = format!("/{name}");
        let found = self
            .read
            .iter()
            .flat_map(|(_, s)| s)
            .find_map(|submission| {
                let head = submission["from"]["head"].as_str()?;
                if submission["state"] != "landed" || !head.ends_with(&suffix) {
                    return None;
                }
                Some((
                    submission["branch"].as_str()?.to_string(),
                    submission["landed_as"].as_str()?.to_string(),
                ))
            });
        if found.is_some() || self.unread.is_empty() {
            return Ok(found);
        }
        let said: Vec<String> = self
            .unread
            .iter()
            .map(|(branch, why)| format!("{branch}'s record: {why}"))
            .collect();
        Err(format!(
            "sluice could not read every branch in {}: {}",
            self.dir.display(),
            said.join("; ")
        ))
    }
}

/// What sluice printed for `args` in `dir`, one JSON document, or what it
/// said when it refused.
fn sluice(dir: &Path, args: &[&str]) -> Result<Value, String> {
    let program = std::env::var(SLUICE).unwrap_or_else(|_| "sluice".into());
    let output = Command::new(&program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{program} could not be run: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("sluice's answer is not JSON: {error}"))
}
