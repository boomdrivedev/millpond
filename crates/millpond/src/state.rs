//! The per-host state: each adapter's cursor and last run's status, one
//! file per adapter under the inbox's state folder, written whole by
//! replacing it, and a lock beside it so an adapter never runs twice at
//! once. Beside them lie the time when this host began to start the drive's
//! work, each repository that it has no clone of, each start that its
//! flume refused, and what its sluice last said landed in each repository. Losing it loses no
//! record of the inbox: the next run starts with no cursor.

use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::clock;
use crate::landings::Kept;
use crate::refusals::Refusal;

/// One adapter's state on this host.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdapterState {
    /// The cursor its last complete run kept.
    pub cursor: Option<String>,
    pub status: Option<Status>,
}

/// What an adapter's last run on this host did.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Status {
    pub ran_at: String,
    pub complete: bool,
    /// Why it was not run, where it was not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_run: Option<String>,
    /// The run's `weir-report/2`: what it took, held and refused, and each
    /// item the adapter named as failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<serde_json::Value>,
    /// The last of what the adapter reported when it failed, each secret's
    /// value taken out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_report: Option<String>,
}

fn file(dir: &Path, adapter: &str) -> PathBuf {
    dir.join(format!("{adapter}.json"))
}

/// The adapter's state, empty where none is kept or it cannot be read.
pub fn read(dir: &Path, adapter: &str) -> AdapterState {
    fs::read_to_string(file(dir, adapter))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes the adapter's state whole, by replacing its file.
pub fn write(dir: &Path, adapter: &str, state: &AdapterState) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = file(dir, adapter);
    let partial = path.with_extension("json.partial");
    let text = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
    fs::write(&partial, text).map_err(|error| format!("{}: {error}", partial.display()))?;
    fs::rename(&partial, &path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The file of a drive's folder that says when this host began to start the
/// drive's work.
const BEGAN: &str = ".began";

/// The file of a drive's folder that names each repository that this host
/// has no clone of.
const NO_CLONE: &str = ".no-clone";

/// The file of a drive's folder that names each start that this host's flume
/// refused.
const REFUSED: &str = ".refused";

/// The file of a drive's folder that holds what this host's sluice last said
/// landed in each repository.
const LANDINGS: &str = ".landings";

/// When this host began to start work of the drive whose folder is `dir`:
/// `now`, written once, where no time is kept yet. An earlier millpond kept
/// none, so what it left in the inbox is older than this
/// ([`crate::starts::News`]).
pub fn begin(dir: &Path, now: Timestamp) -> Result<Timestamp, String> {
    if let Some(began) = began(dir) {
        return Ok(began);
    }
    let path = dir.join(BEGAN);
    let partial = dir.join(format!("{BEGAN}.{}", std::process::id()));
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    fs::create_dir_all(dir).map_err(failed)?;
    fs::write(&partial, clock::stamp_of(now)).map_err(failed)?;
    // A link never replaces a file, so of two processes the first one's time
    // stands.
    let linked = fs::hard_link(&partial, &path);
    let _ = fs::remove_file(&partial);
    match linked {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => Err(failed(error)),
        _ => began(dir).ok_or_else(|| format!("{}: it holds no time", path.display())),
    }
}

/// The time that [`begin`] kept in `dir`, none where it kept none.
pub fn began(dir: &Path) -> Option<Timestamp> {
    fs::read_to_string(dir.join(BEGAN)).ok()?.parse().ok()
}

/// Each repository that this host had no clone of when a tick of the drive
/// whose folder is `dir` last asked, with that time. Each was said once.
pub fn without_clone(dir: &Path) -> BTreeMap<String, Timestamp> {
    fs::read_to_string(dir.join(NO_CLONE))
        .ok()
        .and_then(|text| serde_json::from_str::<BTreeMap<String, String>>(&text).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(repository, at)| Some((repository, at.parse().ok()?)))
        .collect()
}

/// Keeps `without` in `dir`, whole, as [`without_clone`] reads it.
pub fn keep_without_clone(dir: &Path, without: &BTreeMap<String, Timestamp>) -> Result<(), String> {
    let kept: BTreeMap<&str, String> = without
        .iter()
        .map(|(repository, at)| (repository.as_str(), clock::stamp_of(*at)))
        .collect();
    write_whole(dir, NO_CLONE, &kept)
}

/// One start as the file [`REFUSED`] holds it.
#[derive(Serialize, Deserialize)]
struct KeptRefusal {
    item: String,
    repository: String,
    times: u32,
    at: String,
}

/// Each start that this host's flume refused, by its item and its repository,
/// as [`keep_refusals`] kept them in `dir`.
pub fn refusals(dir: &Path) -> BTreeMap<(String, String), Refusal> {
    fs::read_to_string(dir.join(REFUSED))
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<KeptRefusal>>(&text).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|kept| {
            let (times, at) = (kept.times, kept.at.parse().ok()?);
            Some(((kept.item, kept.repository), Refusal { times, at }))
        })
        .collect()
}

/// Keeps `refusals` in `dir`, whole.
pub fn keep_refusals(
    dir: &Path,
    refusals: &BTreeMap<(String, String), Refusal>,
) -> Result<(), String> {
    let kept: Vec<KeptRefusal> = refusals
        .iter()
        .map(|((item, repository), refusal)| KeptRefusal {
            item: item.clone(),
            repository: repository.clone(),
            times: refusal.times,
            at: clock::stamp_of(refusal.at),
        })
        .collect();
    write_whole(dir, REFUSED, &kept)
}

/// What this host's sluice last said landed, as [`keep_landings`] kept it in
/// `dir`: nothing where none is kept or it does not read, so the next tick
/// reads sluice's records whole once.
pub fn landings(dir: &Path) -> Kept {
    fs::read_to_string(dir.join(LANDINGS))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Keeps `landings` in `dir`, whole.
pub fn keep_landings(dir: &Path, landings: &Kept) -> Result<(), String> {
    write_whole(dir, LANDINGS, landings)
}

/// Writes `kept` as the file `name` of `dir`, by replacing it.
fn write_whole(dir: &Path, name: &str, kept: &impl Serialize) -> Result<(), String> {
    let path = dir.join(name);
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    let text = serde_json::to_string_pretty(kept).map_err(|error| error.to_string())?;
    let partial = path.with_extension("partial");
    fs::create_dir_all(dir).map_err(failed)?;
    fs::write(&partial, text).map_err(failed)?;
    fs::rename(&partial, &path).map_err(failed)
}

/// A lock held while it lives: its file names its holder, then its
/// process, which holds the operating system's lock on the file for as long
/// as it runs. A holder that was killed leaves the file and not that lock.
pub struct Lock {
    path: PathBuf,
    _file: File,
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Whether the lock file at `path` was left by a process of `holder`'s that
/// has ended. A file that names no process tells nothing of it: it is
/// another host's, or its holder has not written it yet.
fn is_left(path: &Path, holder: &str) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    if !matches!(file.try_lock(), Ok(())) {
        return false;
    }
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut lines = text.lines();
    lines.next() == Some(holder) && lines.next().is_some_and(|line| line.starts_with("pid "))
}

/// Removes each lock in `dir` that a process of `holder`'s left as it was
/// ended, and gives their names.
pub fn clear_left(dir: &Path, holder: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_str()?.strip_suffix(".lock")?;
            let left = is_left(&path, holder) && fs::remove_file(&path).is_ok();
            left.then(|| name.to_string())
        })
        .collect();
    names.sort();
    names
}

/// Waits for the turn of a tick in `dir`, the folder of one drive, and
/// takes it while the answer lives: two ticks of a drive never run beside
/// each other on a host, whoever starts them. A tick that is killed gives
/// its turn up with its process.
pub fn turn(dir: &Path) -> Result<File, String> {
    let (file, path) = turn_file(dir)?;
    file.lock()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(file)
}

/// Takes the turn that [`turn`] waits for where it is free now, and gives
/// none while a tick has it.
pub fn try_turn(dir: &Path) -> Result<Option<File>, String> {
    let (file, path) = turn_file(dir)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(format!("{}: {error}", path.display())),
    }
}

/// The file whose lock is the turn of a tick in `dir`, and its path.
fn turn_file(dir: &Path) -> Result<(File, PathBuf), String> {
    let path = dir.join(".tick");
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    fs::create_dir_all(dir).map_err(failed)?;
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(failed)?;
    Ok((file, path))
}

/// Takes the lock `name` in `dir`, naming its holder, breaking one that a
/// process of the holder's left as it was ended and one older than
/// `stale_after`; refused while another holds it.
pub fn lock(dir: &Path, name: &str, holder: &str, stale_after: Duration) -> Result<Lock, String> {
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = dir.join(format!("{name}.lock"));
    for _ in 0..2 {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                // The process is named only once the system's lock is held,
                // so a file that names one and is not locked was left.
                let process = match file.try_lock() {
                    Ok(()) => format!("pid {}\n", std::process::id()),
                    Err(TryLockError::WouldBlock | TryLockError::Error(_)) => String::new(),
                };
                let _ = write!(file, "{holder}\n{process}");
                return Ok(Lock { path, _file: file });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let age = fs::metadata(&path)
                    .and_then(|meta| meta.modified())
                    .ok()
                    .and_then(|at| SystemTime::now().duration_since(at).ok())
                    .unwrap_or_default();
                if age <= stale_after && !is_left(&path, holder) {
                    let text = fs::read_to_string(&path).unwrap_or_default();
                    return Err(format!(
                        "{name} is running: {} holds its lock",
                        text.lines().next().unwrap_or_default().trim()
                    ));
                }
                let _ = fs::remove_file(&path);
            }
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    Err(format!("{name}'s lock could not be taken"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The time when a host began is written once, whatever asks later.
    #[test]
    fn a_host_begins_once() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("d1");
        let (first, later): (Timestamp, Timestamp) = (
            "2026-12-24T10:00:00Z".parse().unwrap(),
            "2026-12-24T11:00:00Z".parse().unwrap(),
        );
        assert_eq!(began(&folder), None);
        assert_eq!(begin(&folder, first), Ok(first));
        assert_eq!(begin(&folder, later), Ok(first));
        assert_eq!(began(&folder), Some(first));
        let left = fs::read_dir(&folder).unwrap().count();
        assert_eq!(left, 1, "a partial file is left");
    }

    const HOUR: Duration = Duration::from_secs(60 * 60);

    /// A lock whose process was ended is broken at once, and one that is
    /// held, or that names no process, is not.
    #[test]
    fn only_a_lock_that_its_process_left_is_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let held = lock(dir.path(), "held", "altair", HOUR).unwrap();
        let file = |name: &str| dir.path().join(format!("{name}.lock"));
        fs::write(file("left"), "altair\npid 4711\n").unwrap();
        fs::write(file("unnamed"), "altair\n").unwrap();
        fs::write(file("another"), "vega\npid 4711\n").unwrap();

        for name in ["held", "unnamed", "another"] {
            assert!(lock(dir.path(), name, "altair", HOUR).is_err(), "{name}");
        }
        drop(lock(dir.path(), "left", "altair", HOUR).unwrap());
        assert!(!file("left").exists());

        fs::write(file("left"), "altair\npid 4711\n").unwrap();
        assert_eq!(clear_left(dir.path(), "altair"), ["left"]);
        assert!(file("held").exists());
        drop(held);
    }

    #[test]
    fn two_ticks_take_turns() {
        let dir = tempfile::tempdir().unwrap();
        let first = turn(dir.path()).unwrap();
        assert!(try_turn(dir.path()).unwrap().is_none());
        drop(first);
        assert!(try_turn(dir.path()).unwrap().is_some());
    }
}
