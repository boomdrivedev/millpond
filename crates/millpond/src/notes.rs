//! The notes a person sends through Boom. A person writes notes on the
//! versions of claims they read in Boom's book and sends them in one act;
//! each tool reads the sends from Boom's log after its own position
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act).
//!
//! millpond asks `boom --drive <drive> sends --after <position> --json`,
//! the program `MILLPOND_BOOM` names, else `boom` found on `PATH`, its
//! standard input closed and `BOOM_DRIVE` and `BOOM_REPOSITORY` taken from
//! its environment, so `--drive` alone decides its store. A host with no
//! boom reads no send, and that is no error: millpond on its own runs with
//! no Boom.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::Value;

/// The variable naming the program run in place of `boom`.
pub const BOOM: &str = "MILLPOND_BOOM";

/// The format and major of Boom's answer of the sends.
pub const FORMAT: &str = "boom-sends/1";

/// The variables taken from boom's environment, so its `--drive` alone
/// names its store.
const UNSET: [&str; 2] = ["BOOM_DRIVE", "BOOM_REPOSITORY"];

/// What a version's origin names of the elaboration that made it: the
/// repository, the place's name, and `elaboration:<repository>/<name>`,
/// the origin flume names for each of its places.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Elaboration {
    pub repository: String,
    pub name: String,
    pub reference: String,
}

/// The words a note selected in its paragraph, where it selected some.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Selected {
    pub words: String,
}

/// One note of a send, as Boom gave it: its name, the claim and the
/// version it is on, the paragraph, the words it selected, the person's
/// words, the person, and the elaboration that made the version, none
/// where its origin names none. `whole` is the note as Boom gave it,
/// every field it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub note: String,
    pub claim: String,
    pub version: String,
    pub paragraph: u64,
    pub selected: Option<String>,
    pub words: String,
    pub person: String,
    pub elaboration: Option<Elaboration>,
    pub whole: Value,
}

/// The fields of a note millpond reads.
#[derive(Deserialize)]
struct NoteFields {
    note: String,
    claim: String,
    version: String,
    paragraph: u64,
    #[serde(default)]
    selected: Option<Selected>,
    words: String,
    person: String,
    #[serde(default)]
    elaboration: Option<Elaboration>,
}

/// One send: its entry in Boom's log, the person who sent it, when, in
/// Unix seconds, and its notes, each whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Send {
    pub entry: i64,
    pub person: String,
    pub at: i64,
    pub notes: Vec<Note>,
}

/// The fields of a send millpond reads, its notes as Boom gave them.
#[derive(Deserialize)]
struct SendFields {
    entry: i64,
    person: String,
    at: i64,
    notes: Vec<Value>,
}

/// Boom's answer: the position asked after, the log's last entry Boom
/// read, and each send after the position, the oldest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sends {
    pub after: i64,
    pub head: i64,
    pub sends: Vec<Send>,
}

/// The fields of Boom's answer millpond reads.
#[derive(Deserialize)]
struct SendsFields {
    after: i64,
    head: i64,
    sends: Vec<SendFields>,
}

/// What asking boom answered: no boom on this host, with why, or the
/// sends after the position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    NoBoom(String),
    Sends(Sends),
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
fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// The command that asks `program` for the sends of `drive` after
/// `after`.
fn command(program: &Path, drive: &str, after: i64) -> Command {
    let mut command = Command::new(program);
    command
        .args([
            "--drive",
            drive,
            "sends",
            "--after",
            &after.to_string(),
            "--json",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for name in UNSET {
        command.env_remove(name);
    }
    command
}

/// Asks `program` for the sends of `drive` after `after`: no boom where
/// there is no program or it is not found; boom's words where it fails or
/// answers what is not [`FORMAT`]; otherwise the sends, each note whole.
pub fn ask(program: Option<&Path>, drive: &str, after: i64) -> Result<Asked, String> {
    let Some(program) = program else {
        return Ok(Asked::NoBoom(format!(
            "this host has no boom: {BOOM} names none and PATH holds none"
        )));
    };
    let output = match command(program, drive, after).output() {
        Ok(output) => output,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Asked::NoBoom(format!(
                "this host has no boom: {} is not found",
                program.display()
            )))
        }
        Err(error) => return Err(format!("{} could not be run: {error}", program.display())),
    };
    if !output.status.success() {
        return Err(format!(
            "boom refused the sends after {after}: {}",
            words(&output.stderr, &output.stdout)
        ));
    }
    read(&output.stdout).map(Asked::Sends)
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

/// Boom's answer read: refused where it is not JSON, names another
/// format than [`FORMAT`], or holds a send or a note out of its shape.
fn read(stdout: &[u8]) -> Result<Sends, String> {
    let not_sends = |why: String| format!("boom answered what is not {FORMAT}: {why}");
    let value: Value =
        serde_json::from_slice(stdout).map_err(|error| not_sends(error.to_string()))?;
    match value.get("format").and_then(Value::as_str) {
        Some(FORMAT) => {}
        Some(other) => return Err(not_sends(format!("its format is `{other}`"))),
        None => return Err(not_sends("it names no format".into())),
    }
    let fields: SendsFields =
        serde_json::from_value(value).map_err(|error| not_sends(error.to_string()))?;
    let sends = fields
        .sends
        .into_iter()
        .map(|send| {
            let notes = send
                .notes
                .into_iter()
                .map(|whole| {
                    let fields: NoteFields =
                        serde_json::from_value(whole.clone()).map_err(|e| {
                            not_sends(format!(
                                "a note of the send of the entry {}: {e}",
                                send.entry
                            ))
                        })?;
                    Ok(Note {
                        note: fields.note,
                        claim: fields.claim,
                        version: fields.version,
                        paragraph: fields.paragraph,
                        selected: fields.selected.map(|selected| selected.words),
                        words: fields.words,
                        person: fields.person,
                        elaboration: fields.elaboration,
                        whole,
                    })
                })
                .collect::<Result<Vec<Note>, String>>()?;
            Ok(Send {
                entry: send.entry,
                person: send.person,
                at: send.at,
                notes,
            })
        })
        .collect::<Result<Vec<Send>, String>>()?;
    Ok(Sends {
        after: fields.after,
        head: fields.head,
        sends,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use std::ffi::OsStr;

    use serde_json::json;

    use super::*;

    /// The design's answer: one send of the entry 42 by chuck, its one note
    /// on paragraph 2 of `capture-design@5d1e09a2b3c4`, which no
    /// elaboration made.
    pub(crate) fn answer() -> Value {
        json!({"format": "boom-sends/1", "after": 41, "head": 63,
          "sends": [{"entry": 42, "person": "chuck", "at": 1765281600,
            "notes": [{"note": "3f0c2a9b71de", "claim": "capture-design",
              "version": "5d1e09a2b3c4", "paragraph": 2,
              "selected": {"words": "one worktree", "before": "…", "after": "…"},
              "words": "This names one worktree, but a send can reach two.",
              "person": "chuck",
              "elaboration": null}]}]})
    }

    /// A script at `name` in `dir` running `body` under `sh`.
    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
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
        match ask(None, "local", 0).unwrap() {
            Asked::NoBoom(why) => assert!(why.contains("no boom"), "{why}"),
            asked => panic!("{asked:?}"),
        }
        let missing = dir.path().join("nowhere/boom");
        match ask(Some(&missing), "local", 0).unwrap() {
            Asked::NoBoom(why) => assert!(why.contains("nowhere/boom"), "{why}"),
            asked => panic!("{asked:?}"),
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
    fn boom_failing_gives_its_words() {
        let dir = tempfile::tempdir().unwrap();
        let boom = script(
            dir.path(),
            "boom",
            "echo 'boom: --after 90 is after the log'\"'\"'s last entry, 63' >&2\nexit 2",
        );
        let why = ask(Some(&boom), "local", 90).expect_err("a failing boom was read");
        assert!(why.contains("after 90"), "{why}");
        assert!(
            why.contains("--after 90 is after the log's last entry, 63"),
            "{why}"
        );
    }

    #[test]
    fn boom_of_another_format_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        for (body, said) in [
            (r#"echo '{"format": "boom-claims/1"}'"#, "boom-claims/1"),
            ("echo 'not json'", "boom-sends/1"),
            (
                r#"echo '{"format": "boom-sends/1", "after": 0, "head": 1, "sends": [{"entry": 1}]}'"#,
                "person",
            ),
        ] {
            let boom = script(dir.path(), "boom", body);
            let why = ask(Some(&boom), "local", 0).expect_err("another format was read");
            assert!(why.contains("not boom-sends/1"), "{why}");
            assert!(why.contains(said), "{why}");
        }
    }

    #[test]
    fn boom_sends_read_whole() {
        let dir = tempfile::tempdir().unwrap();
        let printed = dir.path().join("answer.json");
        fs::write(&printed, answer().to_string()).unwrap();
        let args = dir.path().join("args");
        let boom = script(
            dir.path(),
            "boom",
            &format!(
                "printf '%s\\n' \"$*\" > '{}'\ncat '{}'",
                args.display(),
                printed.display()
            ),
        );
        let Asked::Sends(sends) = ask(Some(&boom), "local", 41).unwrap() else {
            panic!("boom was not read");
        };
        assert_eq!(
            fs::read_to_string(&args).unwrap(),
            "--drive local sends --after 41 --json\n"
        );
        assert_eq!((sends.after, sends.head), (41, 63));
        assert_eq!(sends.sends.len(), 1);
        let send = &sends.sends[0];
        assert_eq!(
            (send.entry, send.person.as_str(), send.at),
            (42, "chuck", 1765281600)
        );
        let note = &send.notes[0];
        assert_eq!(note.note, "3f0c2a9b71de");
        assert_eq!(note.claim, "capture-design");
        assert_eq!(note.version, "5d1e09a2b3c4");
        assert_eq!(note.paragraph, 2);
        assert_eq!(note.selected.as_deref(), Some("one worktree"));
        assert_eq!(
            note.words,
            "This names one worktree, but a send can reach two."
        );
        assert_eq!(note.person, "chuck");
        assert_eq!(note.elaboration, None);
        assert_eq!(note.whole, answer()["sends"][0]["notes"][0]);

        // A note an elaboration made names it.
        let mut made = answer();
        made["sends"][0]["notes"][0]["elaboration"] = json!({
            "repository": "millpond", "name": "design--intake",
            "reference": "elaboration:millpond/design--intake",
        });
        fs::write(&printed, made.to_string()).unwrap();
        let Asked::Sends(sends) = ask(Some(&boom), "local", 41).unwrap() else {
            panic!("boom was not read");
        };
        let elaboration = sends.sends[0].notes[0].elaboration.clone().unwrap();
        assert_eq!(elaboration.reference, "elaboration:millpond/design--intake");

        // BOOM_DRIVE and BOOM_REPOSITORY are taken from its environment.
        let asked = command(&boom, "local", 41);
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
