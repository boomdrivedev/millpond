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
//!
//! A note whose version's origin names no elaboration, such as a design
//! moved into Boom from a file, has no place to reopen, so millpond takes
//! it: one capture of the source `note`, keyed `note/<claim>/<note>`, its
//! own excerpt the note's words whole, of the kind `ask`, asserted by the
//! note's person and arguing with the version it is on, its raw material
//! the note as Boom gave it with its send
//! (a-note-on-a-narrative-reopens-the-elaboration-that-made-it). Every
//! elaboration is a flume kind's place, so a note whose version names one
//! is left to flume
//! (an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom).

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::{json, Value};

/// The variable naming the program run in place of `boom`.
pub const BOOM: &str = "MILLPOND_BOOM";

/// The format and major of Boom's answer of the sends.
pub const FORMAT: &str = "boom-sends/1";

/// The source of a taken note's capture.
pub const SOURCE: &str = "note";

/// The raw file of a taken note's capture, in its own raw place.
pub const RAW: &str = "note.json";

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

/// A taken note formed for weir's take: its capture's key, its
/// capture-contract line, and its own raw place, which holds [`RAW`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub key: String,
    pub line: String,
    pub raw: PathBuf,
}

/// A send's notes formed: a line for each note no elaboration made, and
/// the name of each note left to flume, each in the send's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Formed {
    pub lines: Vec<Line>,
    pub left: Vec<String>,
}

/// The key of the capture a note becomes: `note/<claim>/<note>`. A claim's
/// name is lowercase words and hyphens, and a note's name twelve
/// hexadecimal characters, so the key keeps weir's rule.
pub fn key(note: &Note) -> String {
    format!("note/{}/{}", note.claim, note.note)
}

/// Forms `send`'s notes: each note whose version names no elaboration
/// into one capture-contract line, its raw file [`RAW`] written into a raw
/// place of its own under `raw`, the folder of its key; each other note
/// left by its name.
pub fn form(send: &Send, raw: &Path) -> Result<Formed, String> {
    let event_at = jiff::Timestamp::from_second(send.at)
        .map_err(|error| format!("the send of the entry {}: {error}", send.entry))?
        .strftime("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    let mut formed = Formed::default();
    for note in &send.notes {
        if note.elaboration.is_some() {
            formed.left.push(note.note.clone());
            continue;
        }
        let key = key(note);
        let place = raw.join(&key);
        let material = json!({
            "send": {"entry": send.entry, "person": send.person, "at": send.at},
            "note": note.whole,
        });
        let text = serde_json::to_string_pretty(&material).map_err(|e| e.to_string())? + "\n";
        std::fs::create_dir_all(&place)
            .and_then(|()| std::fs::write(place.join(RAW), text))
            .map_err(|error| format!("{}: {error}", place.display()))?;
        let version = format!("{}@{}", note.claim, note.version);
        let position = match &note.selected {
            Some(words) => format!("paragraph {}, \"{words}\"", note.paragraph),
            None => format!("paragraph {}", note.paragraph),
        };
        let line = json!({"capture": {
            "key": key,
            "source": SOURCE,
            "event_at": event_at,
            "title": format!("A note on {}, paragraph {}", note.claim, note.paragraph),
            "raw": [RAW],
            "excerpt": {
                "text": note.words,
                "kind": "ask",
                "asserted_by": note.person,
                "assertion": format!(
                    "A note on paragraph {} of {version} waits for a version that answers it.",
                    note.paragraph
                ),
                "subjects": [SOURCE, note.claim],
                "argues_with": [version],
                "position": position,
            },
        }});
        formed.lines.push(Line {
            key,
            line: line.to_string(),
            raw: place,
        });
    }
    Ok(formed)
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

    /// The design's send, read as boom's answer.
    fn send() -> Send {
        read(answer().to_string().as_bytes())
            .unwrap()
            .sends
            .remove(0)
    }

    /// The capture of `line`, as weir reads it.
    fn offer(line: &Line) -> weir_capture::Offer {
        match weir_capture::read_line(&line.line).unwrap() {
            weir_capture::Line::Offer(offer) => offer,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_notes_line_keys_and_excerpt() {
        let raw = tempfile::tempdir().unwrap();
        let formed = form(&send(), raw.path()).unwrap();
        assert!(formed.left.is_empty(), "{:?}", formed.left);
        assert_eq!(formed.lines.len(), 1);
        let line = &formed.lines[0];
        assert_eq!(line.key, "note/capture-design/3f0c2a9b71de");
        let offer = offer(line);
        assert_eq!(offer.key.as_str(), "note/capture-design/3f0c2a9b71de");
        assert_eq!(offer.source, "note");
        assert_eq!(offer.event_at, "2025-12-09T12:00:00Z");
        assert_eq!(
            offer.title.as_deref(),
            Some("A note on capture-design, paragraph 2")
        );
        assert_eq!(offer.raw, ["note.json"]);
        let excerpt = offer.excerpt.unwrap();
        assert_eq!(
            excerpt.text,
            "This names one worktree, but a send can reach two."
        );
        assert_eq!(excerpt.kind, weir_capture::Nature::Ask);
        assert_eq!(excerpt.asserted_by, "chuck");
        assert_eq!(
            excerpt.assertion,
            "A note on paragraph 2 of capture-design@5d1e09a2b3c4 waits for a version that answers it."
        );
        assert_eq!(excerpt.subjects, ["note", "capture-design"]);
        assert_eq!(excerpt.argues_with, ["capture-design@5d1e09a2b3c4"]);
    }

    #[test]
    fn a_notes_line_names_its_selected_words() {
        let raw = tempfile::tempdir().unwrap();
        let mut send = send();
        send.notes[0].paragraph = 3;
        let formed = form(&send, raw.path()).unwrap();
        let excerpt = offer(&formed.lines[0]).excerpt.unwrap();
        assert_eq!(excerpt.position, "paragraph 3, \"one worktree\"");

        // A note that selected no words names its paragraph alone.
        send.notes[0].selected = None;
        let formed = form(&send, raw.path()).unwrap();
        let excerpt = offer(&formed.lines[0]).excerpt.unwrap();
        assert_eq!(excerpt.position, "paragraph 3");
    }

    #[test]
    fn a_notes_line_raw_holds_the_send_and_the_note() {
        let raw = tempfile::tempdir().unwrap();
        let formed = form(&send(), raw.path()).unwrap();
        let line = &formed.lines[0];
        assert_eq!(
            line.raw,
            raw.path().join("note/capture-design/3f0c2a9b71de")
        );
        let text = fs::read_to_string(line.raw.join("note.json")).unwrap();
        let material: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            material,
            json!({
                "send": {"entry": 42, "person": "chuck", "at": 1765281600},
                "note": answer()["sends"][0]["notes"][0],
            })
        );
    }

    #[test]
    fn a_notes_line_left_where_an_elaboration_made_it() {
        let raw = tempfile::tempdir().unwrap();
        let mut send = send();
        let mut made = send.notes[0].clone();
        made.note = "9a7e5c3b1d20".into();
        made.elaboration = Some(Elaboration {
            repository: "millpond".into(),
            name: "design--intake".into(),
            reference: "elaboration:millpond/design--intake".into(),
        });
        send.notes.insert(0, made);
        let formed = form(&send, raw.path()).unwrap();
        assert_eq!(formed.left, ["9a7e5c3b1d20"]);
        let keys: Vec<&str> = formed.lines.iter().map(|line| line.key.as_str()).collect();
        assert_eq!(keys, ["note/capture-design/3f0c2a9b71de"]);
        assert!(!raw.path().join("note/capture-design/9a7e5c3b1d20").exists());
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
