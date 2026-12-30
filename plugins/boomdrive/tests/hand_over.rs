//! The program of the kind `millpond/curate` hands the agent's file to
//! millpond, sends a refused file back once, and ends the sort at the second
//! refusal or with no millpond. Each test runs it over a folder laid out as
//! flume lays a place's own folder out, with `stand-in.sh` as the only
//! millpond on its PATH. What a file must hold is millpond's to check.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use millpond_boomdrive::kinds;
use serde_json::json;
use tempfile::TempDir;

const DRIVE: &str = "0123456789abcdef";
const PLACE: &str = "0123456789ab/curate--2026-01-05-a";

/// A place's own folder, and beside it the folder that is the program's whole
/// PATH.
struct Place {
    scratch: TempDir,
}

/// How one run of the program ended, and what it said.
struct Ran {
    exit: Option<i32>,
    said: String,
}

impl Place {
    /// A place whose agent wrote its file, on a computer with no millpond.
    fn new() -> Place {
        let place = Place {
            scratch: tempfile::tempdir().unwrap(),
        };
        fs::create_dir(place.own()).unwrap();
        fs::create_dir(place.path()).unwrap();
        // The programs that the script runs, and no other, so that a millpond
        // of this computer is never found.
        for program in ["cat", "dirname", "mv"] {
            symlink(found(program), place.path().join(program)).unwrap();
        }
        fs::write(place.own().join("params"), DRIVE).unwrap();
        place.sort();
        place
    }

    /// The same place, on a computer with the stand-in for millpond.
    fn with_millpond() -> Place {
        let place = Place::new();
        let stand_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stand-in.sh");
        symlink(stand_in, place.path().join("millpond")).unwrap();
        place
    }

    fn own(&self) -> PathBuf {
        self.scratch.path().join("own")
    }

    fn path(&self) -> PathBuf {
        self.scratch.path().join("path")
    }

    fn sorted(&self) -> PathBuf {
        self.own().join("sorted.json")
    }

    fn refused(&self) -> PathBuf {
        self.own().join("refused.json")
    }

    /// Writes the agent's file.
    fn sort(&self) {
        let file = json!({
            "joins": [], "attaches": [], "chores": [],
            "others": [], "intents": [], "elaborations": [],
        });
        fs::write(self.sorted(), file.to_string()).unwrap();
    }

    /// Runs the program, where a millpond that is there exits `millpond`.
    fn hand_over(&self, millpond: u8) -> Ran {
        let ran = Command::new(kinds().join("curate@2/bin/hand-over.sh"))
            .arg(self.own().join("params"))
            .env_clear()
            .env("PATH", self.path())
            .env("FLUME_PLACE_ID", PLACE)
            .env("STAND_IN_ASKED", self.asked_file())
            .env("STAND_IN_EXIT", millpond.to_string())
            .output()
            .unwrap();
        Ran {
            exit: ran.status.code(),
            said: String::from_utf8(ran.stderr).unwrap(),
        }
    }

    fn asked_file(&self) -> PathBuf {
        self.scratch.path().join("asked")
    }

    /// Each word that millpond was given, over every run.
    fn asked(&self) -> Vec<String> {
        let asked = fs::read_to_string(self.asked_file()).unwrap();
        asked.lines().map(str::to_string).collect()
    }
}

/// Where this computer has `program`.
fn found(program: &str) -> PathBuf {
    let path = std::env::var_os("PATH").unwrap();
    std::env::split_paths(&path)
        .map(|folder| folder.join(program))
        .find(|file| file.is_file())
        .unwrap_or_else(|| panic!("this computer has no {program} on its PATH"))
}

#[test]
fn a_taken_file_ends_the_sort() {
    let place = Place::with_millpond();
    assert_eq!(place.hand_over(0).exit, Some(4));
    let sorted = place.sorted();
    assert_eq!(
        place.asked(),
        [
            "curate",
            sorted.to_str().unwrap(),
            "--drive",
            DRIVE,
            "--run",
            PLACE
        ]
    );
    assert!(sorted.is_file());
    assert!(!place.refused().exists());
}

#[test]
fn a_file_refused_twice_ends_the_sort() {
    let place = Place::with_millpond();
    let first = place.hand_over(1);
    assert_eq!(first.exit, Some(3));
    assert!(
        first.said.contains("the stand-in exits 1"),
        "millpond's words go back to the agent: {}",
        first.said
    );
    assert!(place.refused().is_file());
    assert!(!place.sorted().exists());

    place.sort();
    assert_eq!(place.hand_over(1).exit, Some(5));
}

#[test]
fn a_host_with_no_millpond_is_said() {
    let place = Place::new();
    let ran = place.hand_over(0);
    assert_eq!(ran.exit, Some(5));
    assert!(ran.said.contains("no millpond"), "{}", ran.said);
}
