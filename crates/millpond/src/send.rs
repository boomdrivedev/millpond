//! A send to a place, which flume makes and starts, and the merge queue's
//! record of the place's branch, which sluice keeps.
//!
//! The launch is `flume launch` with the rule's kind in the folder of one
//! repository, the place named `<item>--<n>`, the brief of the versions that
//! it starts on by `--brief-file`, their parameters by `--params-file`, the
//! priority the settings give the rule's level, and a mark naming the inbox,
//! the item, the send's number and the rule that asked. A repository written
//! `<owner>/<name>` is the host's clone of it, which flume names
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository). A launch
//! whose send no one recorded is found again among flume's places by its
//! name and its mark. The program is `flume` on PATH, or the one
//! `MILLPOND_FLUME` names. The record is
//! sluice's of every branch in the repository: the branches `sluice
//! overview --json` names, and each one's submissions by `sluice status
//! <branch> --all --json`, so a place that landed on a bolt's branch is
//! found as one that landed on main is. sluice is the program on PATH, or
//! the one `MILLPOND_SLUICE` names.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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
    /// The repository as the rule, or the version's facts, write it.
    pub repository: String,
    /// The repository's folder on this host, as [`folder`] gives it.
    pub folder: PathBuf,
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
            self.folder.to_string_lossy().into_owned(),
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
        flume(&self.args(&brief, &params))
            .map_err(|why| format!("flume refused the launch of {}: {why}", self.name))
    }
}

/// What flume printed for `args`, or what it said when it refused.
fn flume(args: &[impl AsRef<std::ffi::OsStr>]) -> Result<String, String> {
    let program = std::env::var(FLUME).unwrap_or_else(|_| "flume".into());
    let output = Command::new(&program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{program} could not be run: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(refusal(&output))
    }
}

/// Why flume refused: its standard error, else the reason that the JSON on
/// its standard output gives, else that output whole.
fn refusal(output: &Output) -> String {
    let said = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !said.is_empty() {
        return said;
    }
    let printed = String::from_utf8_lossy(&output.stdout).trim().to_string();
    serde_json::from_str::<Value>(&printed)
        .ok()
        .and_then(|answer| {
            let reason = answer["refused"]["refusal"]["reason"].as_str()?;
            Some(reason.to_string())
        })
        .unwrap_or(printed)
}

/// What flume answered for `args`, one JSON document.
fn flume_json(args: &[&str]) -> Result<Value, String> {
    serde_json::from_str(&flume(args)?)
        .map_err(|error| format!("flume's answer is not JSON: {error}"))
}

/// The places that flume holds on this host, the tidied ones among them,
/// read once for a tick.
pub struct Places {
    /// Each place, by its `<kind>--<name>`, with the folder that names it to
    /// flume.
    places: Vec<(String, String)>,
}

impl Places {
    /// Asks flume for its places, or why they are not known.
    pub fn read() -> Result<Places, String> {
        let not_known = |why: String| format!("flume could not list its places: {why}");
        let answer = flume_json(&["list", "--all", "--json"]).map_err(not_known)?;
        let places = answer["list"]["places"]
            .as_array()
            .and_then(|places| {
                let text = |place: &Value, field: &str| Some(place[field].as_str()?.to_string());
                places
                    .iter()
                    .map(|place| Some((text(place, "name")?, text(place, "place")?)))
                    .collect()
            })
            .ok_or_else(|| not_known("its answer names no places".into()))?;
        Ok(Places { places })
    }

    /// The place named `name` that was launched with the mark `mark`, none
    /// where flume holds none, or why that is not known: a place of that
    /// name whose mark flume does not give may be the one. Two drives can
    /// each have an item of one name, and the mark tells them apart
    /// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
    pub fn find(&self, name: &str, mark: &str) -> Result<Option<String>, String> {
        let suffix = format!("--{name}");
        let mut unread = None;
        for (_, place) in self.places.iter().filter(|(n, _)| n.ends_with(&suffix)) {
            match flume_json(&["status", place, "--json"]) {
                Ok(answer) => match answer["status"]["places"].get(0) {
                    Some(at) if at["mark"] == mark => return Ok(Some(place.clone())),
                    Some(_) => {}
                    None => unread = Some(format!("{place}: its status names no place")),
                },
                Err(why) => unread = Some(format!("{place}: {why}")),
            }
        }
        match unread {
            None => Ok(None),
            Some(why) => Err(format!("flume could not say who asked for {why}")),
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

/// Whether `repository` is written as an address, `<owner>/<name>`, rather
/// than as a path.
fn is_address(repository: &str) -> bool {
    match repository.split_once('/') {
        Some((owner, name)) => {
            !["", "~", ".", ".."].contains(&owner)
                && !owner.starts_with('-')
                && !name.is_empty()
                && !name.contains('/')
        }
        None => false,
    }
}

/// The folder of `repository` on this host, or why there is none: for an
/// address the host's one clone, which flume names, and for a path the path,
/// `~/` read as the home folder
/// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
pub fn folder(repository: &str) -> Result<PathBuf, String> {
    if !is_address(repository) {
        return Ok(expand(repository));
    }
    let answer = flume_json(&["clone", repository, "--json"])
        .map_err(|why| format!("flume could not name the clone of {repository}: {why}"))?;
    clone_in(&answer, repository)
}

/// The folder that `answer`, flume's of the clone of `repository`, names.
fn clone_in(answer: &Value, repository: &str) -> Result<PathBuf, String> {
    answer["clone"]["folder"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| format!("this host has no clone of {repository}"))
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
        let dir = folder(repository)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_of_an_address_is_flumes_clone() {
        for address in ["acme/docs", "acme/web.js", "a-b/c"] {
            assert!(is_address(address), "{address}");
        }
        let stands = serde_json::json!({"clone": {
            "repository": "acme/docs", "folder": "/srv/clones/acme/docs",
            "fetched": null, "copies": null,
        }});
        assert_eq!(
            clone_in(&stands, "acme/docs"),
            Ok(PathBuf::from("/srv/clones/acme/docs"))
        );
        let none = serde_json::json!({"clone": {
            "repository": "acme/docs", "folder": null, "fetched": null, "copies": null,
        }});
        assert_eq!(
            clone_in(&none, "acme/docs"),
            Err("this host has no clone of acme/docs".into())
        );
    }

    #[test]
    fn folder_under_the_home() {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        assert_eq!(folder("~/web"), Ok(home.join("web")));
        assert_eq!(folder("~/Code/web"), Ok(home.join("Code/web")));
    }

    #[test]
    fn folder_of_a_path_is_the_path() {
        for path in ["/srv/web", "./web/app", "../web", "web", "/srv", "./web"] {
            assert_eq!(folder(path), Ok(PathBuf::from(path)), "{path}");
        }
    }
}
