//! A send to a place, which flume makes and starts, and the merge queue's
//! record of the place's branch, which sluice keeps.
//!
//! The launch is `flume launch` with the rule's kind in the folder of one
//! repository, the place named `<item>--<n>`, the brief of the versions that
//! it starts on by `--brief-file`, their parameters by `--params-file`, the
//! priority the settings give the rule's level, and a mark naming the inbox,
//! the item, the send's number, the rule that asked and the repository. A repository written
//! `<owner>/<name>` is the host's clone of it, which flume names
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository). A launch
//! whose send no one recorded is found again among flume's places by its
//! item and the repository that its mark names. The program is `flume` on PATH, or the one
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
use weir_resident::store::DriveId;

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

/// A place that a launch of this drive made for an item, as flume holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The folder that names it to flume.
    pub place: String,
    pub kind: String,
    /// `<item>--<n>`.
    pub name: String,
    /// The number that its name ends with.
    pub n: i64,
    /// The repository that its mark names, as its launch wrote it.
    pub repository: String,
}

impl Place {
    /// The target of the send that made it.
    pub fn target(&self) -> String {
        target(&self.kind, &self.name, &self.repository)
    }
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

    /// Each place that `drive` launched for `item`, by number, or why they
    /// are not known: a place named for the item whose mark flume does not
    /// give may be one. Two drives can each have an item of one name, and
    /// the mark tells them apart, and names the repository
    /// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
    pub fn of(&self, drive: &DriveId, item: &str) -> Result<Vec<Place>, String> {
        let not_known =
            |place: &str, why: String| format!("flume could not say who asked for {place}: {why}");
        let mut found = Vec::new();
        for (listed, place) in &self.places {
            let Some((kind, n)) = named_for(listed, item) else {
                continue;
            };
            let answer =
                flume_json(&["status", place, "--json"]).map_err(|why| not_known(place, why))?;
            let at = answer["status"]["places"]
                .get(0)
                .ok_or_else(|| not_known(place, "its status names no place".into()))?;
            if let Some(repository) = at["mark"].as_str().and_then(|m| marked(m, drive, item)) {
                found.push(Place {
                    place: place.clone(),
                    kind: kind.to_string(),
                    name: name(item, n),
                    n,
                    repository: repository.to_string(),
                });
            }
        }
        found.sort_by_key(|place| place.n);
        Ok(found)
    }
}

/// The name of the place of `item`'s send `n`, `<item>--<n>`.
pub fn name(item: &str, n: i64) -> String {
    format!("{item}--{n}")
}

/// The kind and the number of a place that flume lists as `listed`,
/// `<kind>--<item>--<n>`, or none where it is named for no send of `item`.
fn named_for<'a>(listed: &'a str, item: &str) -> Option<(&'a str, i64)> {
    let (rest, n) = listed.rsplit_once("--")?;
    let kind = rest.strip_suffix(item)?.strip_suffix("--")?;
    Some((kind, n.parse().ok()?))
}

/// The mark of the place of `item`'s send `n`, which `rule` asked for in
/// `repository`. It names the drive, since two drives can each have an item
/// of one name, and the repository last and as written, so a repository with
/// a space in it still reads.
pub fn mark(drive: &DriveId, item: &str, n: i64, rule: &str, repository: &str) -> String {
    format!(
        "millpond {} {item} send {n} asked by rule:{rule} in {repository}",
        drive.as_str()
    )
}

/// The repository that `mark` names, where it is a mark of `item` in
/// `drive`. A rule's name holds no space, so the first ` in ` after it is the
/// mark's own.
fn marked<'a>(mark: &'a str, drive: &DriveId, item: &str) -> Option<&'a str> {
    let rest = mark.strip_prefix(&format!("millpond {} {item} send ", drive.as_str()))?;
    let (_, asked) = rest.split_once(" asked by rule:")?;
    Some(asked.split_once(" in ")?.1)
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

/// The address of the repository that a rule names by the folder
/// `repository`, by the `origin` that git gives there, or none where git
/// gives none that names an owner and a repository.
pub fn address_of(repository: &str) -> Option<String> {
    if is_address(repository) {
        return None;
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(expand(repository))
        .args(["config", "--get", "remote.origin.url"])
        .env_remove("GIT_DIR")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    address_in(String::from_utf8_lossy(&output.stdout).trim())
}

/// The `<owner>/<name>` that the address `url` of a git remote ends with,
/// `https://github.com/acme/web.git` or `git@github.com:acme/web`. A path on
/// this host names no owner.
fn address_in(url: &str) -> Option<String> {
    let path = match url.split_once("://") {
        Some(("file", _)) => return None,
        Some((_, rest)) => rest.split_once('/')?.1,
        None => {
            let (host, path) = url.split_once(':')?;
            (!host.contains('/')).then_some(path)?
        }
    };
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    is_address(path).then(|| path.to_string())
}

/// Why a repository has no folder on this host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoFolder {
    /// The host has no copy of it, which is no fault: another host may.
    NoClone(String),
    /// flume did not say.
    Unknown(String),
}

/// The folder of `repository` on this host, or why there is none: for an
/// address the host's one clone, which flume names, and for a path the path,
/// `~/` read as the home folder
/// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
pub fn folder(repository: &str) -> Result<PathBuf, NoFolder> {
    if !is_address(repository) {
        return Ok(expand(repository));
    }
    let answer = flume_json(&["clone", repository, "--json"]).map_err(|why| {
        NoFolder::Unknown(format!(
            "flume could not name the clone of {repository}: {why}"
        ))
    })?;
    clone_in(&answer, repository)
}

/// The folder that `answer`, flume's of the clone of `repository`, names, or
/// how the text was read: a path such as `Code/web` has an address's form.
fn clone_in(answer: &Value, repository: &str) -> Result<PathBuf, NoFolder> {
    answer["clone"]["folder"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| {
            NoFolder::NoClone(format!(
                "this host has no clone of {repository}, read as <owner>/<name>; \
                 write a folder as ~/Code/web or /srv/web"
            ))
        })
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
    /// Reads every branch's record in the repository at `dir`, or why sluice
    /// could not name the branches.
    pub fn read(dir: PathBuf) -> Result<Landings, String> {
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
            Err(NoFolder::NoClone(
                "this host has no clone of acme/docs, read as <owner>/<name>; \
                 write a folder as ~/Code/web or /srv/web"
                    .into()
            ))
        );
        assert_eq!(
            clone_in(&none, "Code/web"),
            Err(NoFolder::NoClone(
                "this host has no clone of Code/web, read as <owner>/<name>; \
                 write a folder as ~/Code/web or /srv/web"
                    .into()
            ))
        );
    }

    /// The repository is the mark's last word, whatever it holds.
    #[test]
    fn mark_gives_back_its_repository() {
        let drive = DriveId::new("d1").unwrap();
        for repository in ["acme/web", "~/Code/my web", "/srv/in in web"] {
            let mark = mark(&drive, "acme-patches-T", 2, "acme-patches", repository);
            assert_eq!(marked(&mark, &drive, "acme-patches-T"), Some(repository));
            let other = DriveId::new("d2").unwrap();
            assert_eq!(marked(&mark, &other, "acme-patches-T"), None);
            assert_eq!(marked(&mark, &drive, "acme-patches"), None);
        }
    }

    #[test]
    fn mark_is_read_on_a_place_named_for_the_item() {
        let item = "acme-patches-T";
        assert_eq!(
            named_for("update--acme-patches-T--12", item),
            Some(("update", 12))
        );
        for other in [
            "update--acme-patches-T-2--1",
            "update--acme-patches-T--x",
            "update--acme-patches-T",
            "acme-patches-T--1",
        ] {
            assert_eq!(named_for(other, item), None, "{other}");
        }
    }

    #[test]
    fn a_remotes_address_names_the_owner_and_the_repository() {
        for url in [
            "https://github.com/acme/web.git",
            "https://github.com/acme/web/",
            "ssh://git@github.com:22/acme/web.git",
            "git@github.com:acme/web.git",
        ] {
            assert_eq!(address_in(url).as_deref(), Some("acme/web"), "{url}");
        }
        for url in [
            "",
            "/srv/acme/web.git",
            "file:///acme/web",
            "../acme/web",
            "git@host:web",
        ] {
            assert_eq!(address_in(url), None, "{url}");
        }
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
