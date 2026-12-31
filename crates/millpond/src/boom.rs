//! The one way millpond runs boom: the program `MILLPOND_BOOM` names, else
//! `boom` found on `PATH`, asked with `--drive <drive>`, its standard input
//! closed and `BOOM_DRIVE` and `BOOM_REPOSITORY` taken from its
//! environment, so `--drive` alone decides its store. The sends of
//! [`crate::notes`] and the intents of [`crate::intents`] go through it.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The variable naming the program run in place of `boom`.
pub const BOOM: &str = "MILLPOND_BOOM";

/// The variables taken from boom's environment, so its `--drive` alone
/// names its store.
const UNSET: [&str; 2] = ["BOOM_DRIVE", "BOOM_REPOSITORY"];

/// What a call of boom answered: no boom on this host, with why; boom's
/// words where it failed; or its standard output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Called {
    NoBoom(String),
    Failed(String),
    Answered(Vec<u8>),
}

/// The boom this host runs: the program `MILLPOND_BOOM` names, else `boom`
/// found on `PATH`, none where neither names one.
pub fn program() -> Option<PathBuf> {
    located(std::env::var_os(BOOM), std::env::var_os("PATH"))
}

/// The program `named` names, where it names one, else `boom` found in a
/// folder of `path`.
fn located(named: Option<OsString>, path: Option<OsString>) -> Option<PathBuf> {
    if let Some(named) = named.filter(|named| !named.is_empty()) {
        return Some(PathBuf::from(named));
    }
    std::env::split_paths(&path?)
        .map(|dir| dir.join("boom"))
        .find(|candidate| runnable(candidate))
}

/// Whether `path` is a file this host may run.
pub(crate) fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// The command that runs `program` on `drive` with `args`.
fn command<S: AsRef<OsStr>>(program: &Path, drive: &str, args: &[S]) -> Command {
    let mut command = Command::new(program);
    command
        .args(["--drive", drive])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for name in UNSET {
        command.env_remove(name);
    }
    command
}

/// Runs `program` on `drive` with `args`, and waits for its end. It is an
/// error where a boom that is found could not be run.
pub fn call<S: AsRef<OsStr>>(
    program: Option<&Path>,
    drive: &str,
    args: &[S],
) -> Result<Called, String> {
    let Some(program) = program else {
        return Ok(Called::NoBoom(format!(
            "this host has no boom: {BOOM} names none and PATH holds none"
        )));
    };
    let output = match command(program, drive, args).output() {
        Ok(output) => output,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Called::NoBoom(format!(
                "this host has no boom: {} is not found",
                program.display()
            )))
        }
        Err(error) => return Err(format!("{} could not be run: {error}", program.display())),
    };
    if output.status.success() {
        Ok(Called::Answered(output.stdout))
    } else {
        Ok(Called::Failed(words(&output.stderr, &output.stdout)))
    }
}

/// What boom said, its standard error where it wrote any, else its
/// standard output.
fn words(stderr: &[u8], stdout: &[u8]) -> String {
    let stderr = String::from_utf8_lossy(stderr).trim().to_string();
    if stderr.is_empty() {
        String::from_utf8_lossy(stdout).trim().to_string()
    } else {
        stderr
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// A script at `name` in `dir` running `body` under `sh`.
    pub(crate) fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn boom_none_found() {
        let dir = tempfile::tempdir().unwrap();
        // A folder on PATH that holds a file named boom it may not run,
        // and none it may.
        fs::write(dir.path().join("boom"), "not a program").unwrap();
        let path = std::env::join_paths([dir.path()]).unwrap();
        assert_eq!(located(None, Some(path.clone())), None);
        assert_eq!(located(Some(OsString::new()), Some(path)), None);
        assert_eq!(located(None, None), None);
        let missing = dir.path().join("nowhere/boom");
        for (program, said) in [(None, "no boom"), (Some(missing.as_path()), "nowhere/boom")] {
            match call(program, "local", &["sends"]).unwrap() {
                Called::NoBoom(why) => assert!(why.contains(said), "{why}"),
                called => panic!("{called:?}"),
            }
        }
    }

    #[test]
    fn boom_found_on_path_or_named() {
        let dir = tempfile::tempdir().unwrap();
        let boom = script(dir.path(), "boom", "exit 0");
        let path = std::env::join_paths([dir.path()]).unwrap();
        assert_eq!(located(None, Some(path.clone())), Some(boom));
        let named = OsString::from("/elsewhere/boom");
        assert_eq!(
            located(Some(named), Some(path)),
            Some(PathBuf::from("/elsewhere/boom"))
        );
    }

    #[test]
    fn boom_is_asked_with_its_drive_alone_naming_its_store() {
        let asked = command(Path::new("boom"), "local", &["sends"]);
        let args: Vec<&OsStr> = asked.get_args().collect();
        assert_eq!(args, ["--drive", "local", "sends"]);
        let removed: Vec<&OsStr> = asked
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name)
            .collect();
        assert_eq!(removed.len(), 2, "{removed:?}");
        for name in UNSET {
            assert!(removed.contains(&OsStr::new(name)), "{removed:?}");
        }
    }
}
