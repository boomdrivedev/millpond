//! Where a place's work landed, by the merge queue's records, which sluice
//! keeps.
//!
//! The records are of every branch in the repository: the branches `sluice
//! overview --json` names, gone ones among them, and each one's submissions
//! by `sluice status <branch> --all --json`, so a place that landed on a
//! bolt's branch is found as one that landed on main is. A landing is read
//! from them, never inferred from where a branch stands.
//!
//! A submission is a place's by the branch that it came from. sluice gives
//! that branch as `from.head` for a pull request, whose `from.worktree` is
//! `pull/<n>`, and for a branch submitted by its name, and as
//! `from.worktree` alone for a worktree's own submission. So it is
//! `from.head`, else `from.worktree`, as flume reads it.
//!
//! sluice's overview gives each branch a version, which moves at every write
//! of the branch's records. A tick keeps each branch's landings with the
//! version that it read them at, and the next one asks for a branch's
//! records only where the version is another. What is kept is what sluice
//! answered, and no position: each open send is looked for in all of it, so
//! a landing older than its send's record is found, and one whose write
//! failed is found again. Where it is lost, the next tick reads each branch
//! once.
//!
//! sluice is the program on PATH, or the one `MILLPOND_SLUICE` names.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The variable naming the program run in place of `sluice`.
pub const SLUICE: &str = "MILLPOND_SLUICE";

/// One submission that landed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Landed {
    /// The branch that it came from.
    from: String,
    /// The branch that it landed onto.
    onto: String,
    revision: String,
}

impl Landed {
    /// The landing that `submission`, a record of sluice's, holds: none
    /// where it did not land.
    fn of(submission: &Value) -> Option<Landed> {
        if submission["state"] != "landed" {
            return None;
        }
        let from = &submission["from"];
        let from = from["head"].as_str().or_else(|| from["worktree"].as_str());
        Some(Landed {
            from: from?.to_string(),
            onto: submission["branch"].as_str()?.to_string(),
            revision: submission["landed_as"].as_str()?.to_string(),
        })
    }
}

/// Which write of a branch's records a read of them saw: the version that
/// the overview gives them, and the branch's revision as they hold it, which
/// tells two records apart where sluice began a branch's anew.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Mark {
    version: u64,
    at: Option<String>,
}

impl Mark {
    /// The mark that `branch`, an overview's, gives: none where sluice could
    /// not read its records, which it then names at version 0.
    fn of(branch: &Value) -> Option<Mark> {
        let version = branch["version"].as_u64().filter(|version| *version > 0)?;
        Some(Mark {
            version,
            at: branch["at"].as_str().map(str::to_string),
        })
    }
}

/// One branch's landings, and the mark of the records that they were read
/// from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Branch {
    mark: Mark,
    landed: Vec<Landed>,
}

/// What this host's sluice last said landed: by the repository's folder, each
/// branch's landings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept(BTreeMap<String, BTreeMap<String, Branch>>);

/// The landings of one repository, read once for a tick.
pub struct Landings {
    /// Each branch's, in the overview's order.
    landed: Vec<Landed>,
    /// Each branch sluice could not read, with what it said.
    unread: Vec<(String, String)>,
    /// The repository's folder, for what a refusal says.
    dir: PathBuf,
}

impl Landings {
    /// Reads the landings of the repository at `dir`, each branch's from
    /// `kept` where sluice changed nothing of it since, and keeps there what
    /// it read; or why sluice could not name the branches.
    pub fn read(dir: PathBuf, kept: &mut Kept) -> Result<Landings, String> {
        let ask = |args: &[&str]| sluice(&dir, args);
        Landings::read_by(&ask, dir.clone(), kept)
    }

    /// The read of [`Landings::read`], which asks sluice by `ask`.
    fn read_by(
        ask: &dyn Fn(&[&str]) -> Result<Value, String>,
        dir: PathBuf,
        kept: &mut Kept,
    ) -> Result<Landings, String> {
        let overview = ask(&["overview", "--json"]).map_err(|why| {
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
        let folder = dir.to_string_lossy().into_owned();
        let mut before = kept.0.remove(&folder).unwrap_or_default();
        let mut now = BTreeMap::new();
        let mut landings = Landings {
            landed: Vec::new(),
            unread: Vec::new(),
            dir,
        };
        for view in branches {
            let Some(name) = view["branch"].as_str() else {
                continue;
            };
            let mark = Mark::of(view);
            let held = before.remove(name);
            if let Some(held) = held
                .as_ref()
                .filter(|held| Some(&held.mark) == mark.as_ref())
            {
                landings.landed.extend(held.landed.iter().cloned());
                now.insert(name.to_string(), held.clone());
                continue;
            }
            match ask(&["status", name, "--all", "--json"]) {
                Ok(record) => {
                    let submissions = record["submissions"].as_array().into_iter().flatten();
                    let landed: Vec<Landed> = submissions.filter_map(Landed::of).collect();
                    landings.landed.extend(landed.iter().cloned());
                    if let Some(mark) = mark {
                        now.insert(name.to_string(), Branch { mark, landed });
                    }
                }
                Err(why) => {
                    // What landed before stays landed, and the older mark has
                    // the next tick ask again.
                    if let Some(held) = held {
                        landings.landed.extend(held.landed.iter().cloned());
                        now.insert(name.to_string(), held);
                    }
                    landings.unread.push((name.to_string(), why));
                }
            }
        }
        kept.0.insert(folder, now);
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
            .landed
            .iter()
            .find(|landed| landed.from.ends_with(&suffix))
            .map(|landed| (landed.onto.clone(), landed.revision.clone()));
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
    use std::cell::RefCell;

    use serde_json::json;

    use super::*;

    /// sluice's own records, one of each sort of submission, as `sluice
    /// status <branch> --all --json` printed them, with the names of people,
    /// computers, folders and repositories' work replaced. The one by name is
    /// the pull request's with the two fields that differ, as sluice's
    /// `Submitter::by_name` tells it, since no branch submitted by name stood
    /// in a record to take.
    const RECORDS: &str = include_str!("landings/records.json");

    /// sluice's record named `sort` in [`RECORDS`].
    fn record(sort: &str) -> Value {
        let records: Value = serde_json::from_str(RECORDS).unwrap();
        assert!(records[sort].is_object(), "{sort}");
        records[sort].clone()
    }

    /// A stand-in sluice: each branch with its version and its submissions,
    /// or the words that it refuses the branch's status with.
    #[derive(Default)]
    struct Sluice {
        branches: BTreeMap<String, (u64, Result<Vec<Value>, String>)>,
        asked: RefCell<Vec<String>>,
    }

    impl Sluice {
        fn with(mut self, branch: &str, version: u64, submissions: Vec<Value>) -> Sluice {
            self.set(branch, version, Ok(submissions));
            self
        }

        fn set(&mut self, branch: &str, version: u64, status: Result<Vec<Value>, String>) {
            self.branches.insert(branch.into(), (version, status));
        }

        fn answer(&self, args: &[&str]) -> Result<Value, String> {
            self.asked.borrow_mut().push(args.join(" "));
            if args[0] == "overview" {
                let view = |(name, (version, _)): (&String, &(u64, _))| json!({"branch": name, "version": version, "at": "5c268c1"});
                let branches: Vec<Value> = self.branches.iter().map(view).collect();
                return Ok(json!({"schema": "sluice/overview@1", "branches": branches}));
            }
            let submissions = self.branches[args[1]].1.clone()?;
            Ok(json!({"branch": args[1], "submissions": submissions}))
        }

        /// The landings that one tick reads, and what it asked sluice.
        fn read(&self, kept: &mut Kept) -> (Landings, Vec<String>) {
            let ask = |args: &[&str]| self.answer(args);
            let read = Landings::read_by(&ask, "/srv/web".into(), kept).unwrap();
            (read, self.asked.take())
        }
    }

    /// Each sort of submission is found by the branch it came from, and one
    /// that was sent back or withdrawn is no landing (rule-sends, "The
    /// place's work lands").
    #[test]
    fn a_landing_of_each_sort_of_submission_is_found() {
        let main = |revision: &str| Some(("main".to_string(), revision.to_string()));
        for (sort, place, landing) in [
            (
                "worktree",
                "web-20261230T101000Z--1",
                Some((
                    "bolt/web-next".to_string(),
                    "5e3fd817885954d47c89cc46c962a74a1f70fc21".to_string(),
                )),
            ),
            (
                "pull_request",
                "web-20261230T101000Z--2",
                main("d616c4cbb516be014aa13b20bc19b096f0ee47fb"),
            ),
            (
                "by_name",
                "web-20261230T101000Z--3",
                main("d616c4cbb516be014aa13b20bc19b096f0ee47fb"),
            ),
            ("sent_back", "web-20261230T101000Z--4", None),
            ("withdrawn", "web-20261230T101000Z--5", None),
        ] {
            let submission = record(sort);
            let branch = submission["branch"].as_str().unwrap().to_string();
            let sluice = Sluice::default().with(&branch, 3, vec![submission]);
            let (landings, _) = sluice.read(&mut Kept::default());
            assert_eq!(landings.of(place), Ok(landing), "{sort}");
        }
    }

    /// A tick asks for the records of the branches that sluice wrote since
    /// the last one, and finds what landed before in what is kept
    /// (rule-sends, "Records that did not change are not read again").
    #[test]
    fn a_branch_is_read_again_only_once_its_records_moved() {
        let mut sluice = Sluice::default()
            .with("bolt/web-next", 31, vec![record("worktree")])
            .with("main", 7, vec![]);
        let mut kept = Kept::default();
        let (_, asked) = sluice.read(&mut kept);
        let each = |branch: &str| format!("status {branch} --all --json");
        let overview = "overview --json";
        assert_eq!(asked, [overview, &each("bolt/web-next"), &each("main")]);

        // The kept file gives back what was kept.
        let text = serde_json::to_string(&kept).unwrap();
        let mut kept: Kept = serde_json::from_str(&text).unwrap();
        let (landings, asked) = sluice.read(&mut kept);
        assert_eq!(asked, [overview]);
        assert!(landings.of("web-20261230T101000Z--1").unwrap().is_some());

        sluice.set("main", 8, Ok(vec![record("pull_request")]));
        let (landings, asked) = sluice.read(&mut kept);
        assert_eq!(asked, [overview, &each("main")]);
        assert!(landings.of("web-20261230T101000Z--1").unwrap().is_some());
        assert!(landings.of("web-20261230T101000Z--2").unwrap().is_some());
    }

    /// A branch that sluice cannot read is asked again at the next tick, and
    /// hides no landing that it showed before (rule-sends, "A branch sluice
    /// cannot read hides no landing").
    #[test]
    fn a_branch_that_cannot_be_read_is_asked_again() {
        let mut sluice = Sluice::default().with("main", 7, vec![record("pull_request")]);
        let mut kept = Kept::default();
        sluice.read(&mut kept);
        sluice.set("main", 0, Err("its records do not read".into()));
        for _ in 0..2 {
            let (landings, asked) = sluice.read(&mut kept);
            assert_eq!(asked.len(), 2, "{asked:?}");
            assert!(landings.of("web-20261230T101000Z--2").unwrap().is_some());
            let why = landings.of("web-20261230T101000Z--1").unwrap_err();
            assert!(
                why.contains("main's record: its records do not read"),
                "{why}"
            );
        }
    }
}
