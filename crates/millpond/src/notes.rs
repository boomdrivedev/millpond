//! The notes a person sends through Boom. A person writes notes on the
//! versions of claims they read in Boom's book and sends them in one act;
//! each tool reads the sends from Boom's log after its own position
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act). Each
//! tick, on every host that ticks the drive, reads them here, after the
//! landings and before the policy's closes, so a note a rule gathers can
//! close in the same tick: it reads the position from the drive's store,
//! lets the store go while boom answers, and then writes each send.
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
//!
//! Each send, the oldest first, is one commit of the drive's store, all or
//! none: a `v5.CaptureTaken` for each note taken, formed at the head with the
//! captures before it in the send laid on it, then one `SendRead` naming
//! the send's entry, millpond's new position, so no note is read twice or
//! lost when a tick stops partway or two hosts read at once
//! (a-reader-keeps-its-own-position).
use std::collections::BTreeSet;

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;
use serde_json::{json, Value};
use weir_capture::{take, Bank, CameIn, Inbox as TakeInbox, Key, Refusal, Taken, Wrote};
use weir_signals::InboxAt;

use crate::bank::FolderBank;
use crate::clock;
use crate::events::Event;
use crate::settings::Settings;
use crate::store::hold::Held;
use crate::store::write::{self, SendRead};
use crate::take::Taker;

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

/// A capture formed for weir's take, of a taken note or of an offer of a
/// member's words: its key, its capture-contract line, and its own raw
/// place, which holds its raw file.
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

/// The inbox weir's take writes a send's notes through: each capture's
/// write formed at the head with the writes before it in the send laid on
/// it, checked there, and kept as its event rather than committed, so the
/// send is committed whole or not at all.
struct SendInbox<'a> {
    laid: InboxAt,
    machine: &'a str,
    events: Vec<Event>,
    kept: Vec<Key>,
    /// The rules with no window, as [`crate::take::windowless`] gives them.
    windowless: BTreeSet<String>,
}

impl TakeInbox for SendInbox<'_> {
    fn holds(&self, key: &Key) -> bool {
        self.laid.holds(key)
    }

    fn write(&mut self, taken: &Taken) -> Result<Wrote, Refusal> {
        if self.laid.holds(&taken.capture.key) {
            return Ok(Wrote::Held);
        }
        let (taken, write) =
            crate::take::own_write(&self.laid, taken, &self.windowless).map_err(Refusal)?;
        let next = self
            .laid
            .check(&write)
            .map_err(|refused| Refusal(refused.to_string()))?;
        let records = write::records(&self.laid, &write).map_err(Refusal)?;
        let act = crate::take::act(&taken, None);
        let event = write::event(act, self.machine, &taken.capture.taken_at, records);
        self.events.push(event);
        self.kept.push(taken.capture.key.clone());
        self.laid = next;
        Ok(Wrote::Taken)
    }
}

/// What a send's read committed: its entry, the key of each capture taken
/// and the name of each note left, each in the send's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendTaken {
    pub entry: i64,
    pub keys: Vec<String>,
    pub left: Vec<String>,
}

/// Takes `send` into the drive's store `held`, by `machine` at `at`, its
/// raw material banked in `bank`: none where the head's position is at or
/// after the send's entry, which writes nothing; otherwise weir's steps
/// over each note's line, the keeper's policy at the head read in each
/// capture's write, and once they end with nothing refused, one commit of
/// each capture's `v5.CaptureTaken` and then the send's `SendRead`. A note
/// refused commits nothing of the send, lets go what was banked for it,
/// and is named with why.
pub fn take_send(
    held: &Held,
    bank: &mut impl Bank,
    machine: &str,
    at: &str,
    send: &Send,
) -> Result<Option<SendTaken>, String> {
    let head = held.read()?;
    if send.entry <= head.notes.position {
        return Ok(None);
    }
    let not_read = |why: String| format!("the send of the entry {} is not read: {why}", send.entry);
    let settings = Settings::read(head.settings.as_ref().map(|r| r.text.as_str()))?;
    let how = crate::take::take_with(&settings, machine, settings.limit, CameIn::Intake)?;
    let raw = tempfile::tempdir().map_err(|error| not_read(error.to_string()))?;
    let formed = form(send, raw.path()).map_err(not_read)?;
    let mut inbox = SendInbox {
        laid: head.inbox,
        machine,
        events: Vec::new(),
        kept: Vec::new(),
        windowless: crate::take::windowless_of(&settings),
    };
    let mut keys = Vec::new();
    let mut refused = None;
    for line in &formed.lines {
        let report = take([&line.line], Some(&line.raw), &how, &mut inbox, bank);
        if let Some(refusal) = report.refused.first() {
            refused = Some(format!(
                "the capture of the note {} is refused: {}",
                line.key, refusal.reason
            ));
            break;
        }
        keys.extend(report.taken.iter().map(Key::to_string));
    }
    if let Some(why) = refused {
        for key in &inbox.kept {
            bank.discard(key);
        }
        return Err(not_read(why));
    }
    let read = SendRead {
        entry: send.entry,
        person: send.person.clone(),
        keys: keys.clone(),
        left: formed.left.clone(),
    };
    let mut events = inbox.events;
    events.push(read.event(machine, at));
    if let Err(why) = held.commit_all(events) {
        for key in &inbox.kept {
            bank.discard(key);
        }
        return Err(not_read(why));
    }
    Ok(Some(SendTaken {
        entry: send.entry,
        keys,
        left: formed.left,
    }))
}

/// One tick's read of Boom's sends, as JSON: the position read from the
/// drive's store, the store let go while boom answers, and then each send
/// after it, the oldest first, taken as [`take_send`] takes it into this
/// host's bank, until one is not read, which stops the read so the
/// position stays before it. It answers each send read, with the keys
/// taken and the notes left, and the position after them; or why it read
/// none, a failure of boom's going to `errors` in boom's words.
pub fn read_sends(taker: &Taker, errors: &mut Vec<String>) -> Result<Value, String> {
    let drive = &taker.inbox.drive;
    let position = taker.stores.read(drive)?.notes.position;
    let sends = match ask(program().as_deref(), drive.as_str(), position) {
        Ok(Asked::Sends(sends)) => sends,
        Ok(Asked::NoBoom(why)) => return Ok(json!({"not_read": why})),
        Err(why) => {
            errors.push(format!("Boom's sends: {why}"));
            return Ok(json!({"not_read": why}));
        }
    };
    if sends.sends.is_empty() {
        return Ok(json!({"read": [], "position": position}));
    }
    let held = taker.stores.hold(drive)?;
    let mut bank = FolderBank {
        root: taker.inbox.bank.clone(),
    };
    let mut read = Vec::new();
    for send in &sends.sends {
        match take_send(&held, &mut bank, taker.machine, &clock::stamp(), send) {
            Ok(Some(taken)) => read.push(json!({
                "entry": taken.entry,
                "keys": taken.keys,
                "left": taken.left,
            })),
            Ok(None) => {}
            Err(why) => {
                errors.push(format!("Boom's sends: {why}"));
                break;
            }
        }
    }
    let position = held.read().map(|head| head.notes.position);
    held.shut();
    Ok(json!({"read": read, "position": position?}))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use std::ffi::OsStr;

    use livestore_schema::Event as _;
    use serde_json::json;

    use super::*;
    use crate::bank::FolderBank;
    use crate::events::v5;
    use crate::store::drive::local;
    use crate::store::{Scratch, SPEAKS_EVERY_VERSION};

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

    /// A rule that gathers every note into one item over a ten-minute
    /// window.
    const NOTES: &str = r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "notes"
when = { fact = "source", is = "note" }
kind = "design"
repository = "~/Code/millpond"
priority = "normal"
window = "*/10 * * * *"
"#;

    /// A note of the design's send, `name` on `claim`, made by the
    /// elaboration `made` where one is given.
    fn note(name: &str, claim: &str, made: Option<&str>) -> Note {
        let mut note = send().notes.remove(0);
        note.note = name.into();
        note.claim = claim.into();
        note.whole["note"] = json!(name);
        note.whole["claim"] = json!(claim);
        note.elaboration = made.map(|place| Elaboration {
            repository: "millpond".into(),
            name: place.into(),
            reference: format!("elaboration:millpond/{place}"),
        });
        note
    }

    /// The send of `entry` by chuck, holding `notes`.
    fn send_of(entry: i64, notes: Vec<Note>) -> Send {
        Send {
            entry,
            person: "chuck".into(),
            at: 1765281600,
            notes,
        }
    }

    /// Takes `send` into the scratch store's drive `local` as deneb's, its
    /// raw material banked in the scratch folder's `bank`.
    fn take_into(scratch: &Scratch, send: &Send) -> Result<Option<SendTaken>, String> {
        let mut bank = FolderBank {
            root: scratch.dir.path().join("bank"),
        };
        let held = scratch.stores.hold(&local()).unwrap();
        let taken = take_send(&held, &mut bank, "deneb", "2026-12-09T12:00:00Z", send);
        held.shut();
        taken
    }

    /// Records `text` as the scratch store's settings.
    fn set_settings(scratch: &Scratch, text: &str) {
        let held = scratch.stores.hold(&local()).unwrap();
        held.commit(Event::SettingsSet(crate::events::v1::SettingsSet {
            at: crate::events::v1::At("2026-12-09T11:00:00Z".into()),
            host: crate::events::v1::Host("deneb".into()),
            text: text.into(),
        }))
        .unwrap();
        held.shut();
    }

    #[test]
    fn a_send_of_two_notes_is_one_commit() {
        let scratch = Scratch::speaking(SPEAKS_EVERY_VERSION);
        set_settings(&scratch, NOTES);
        let send = send_of(
            42,
            vec![
                note("3f0c2a9b71de", "capture-design", None),
                note("0b1c2d3e4f5a", "capture-plan", None),
            ],
        );
        let taken = take_into(&scratch, &send).unwrap().unwrap();
        let keys = [
            "note/capture-design/3f0c2a9b71de",
            "note/capture-plan/0b1c2d3e4f5a",
        ];
        assert_eq!(taken.keys, keys);
        assert!(taken.left.is_empty());
        assert_eq!(
            scratch.events(),
            [
                "v1.SettingsSet",
                "v5.CaptureTaken",
                "v5.CaptureTaken",
                "v2.SendRead"
            ]
        );
        let held = scratch.stores.hold(&local()).unwrap();
        let acts = held.acts().unwrap();
        let read = held.read().unwrap();
        held.shut();
        // Each capture's rule joined it to one item, the second's write
        // formed with the first laid on it.
        let item = acts[1].2["join"]["item"].as_str().unwrap().to_string();
        assert_eq!(acts[2].2["join"]["item"], item.as_str());
        assert_eq!(read.inbox.item_signals(&item).len(), 2);
        assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
        assert_eq!(acts[3].2["keys"], json!(keys));
        assert_eq!(acts[3].2["entry"], 42);
        assert_eq!(acts[3].2["person"], "chuck");
        assert_eq!(read.notes.position, 42);
        for key in keys {
            assert!(read.inbox.holds(&Key::parse(key).unwrap()), "{key}");
            let banked = scratch.dir.path().join("bank").join(key).join("note.json");
            assert!(banked.exists(), "{}", banked.display());
        }
    }

    /// Two notes of one send, which are taken in one second, are two items of
    /// a rule with no window (keeper-policy, "A rule with no window makes an
    /// item for each capture").
    #[test]
    fn own_items_for_two_notes_of_one_send() {
        let scratch = Scratch::speaking(SPEAKS_EVERY_VERSION);
        set_settings(&scratch, &NOTES.replace("window = \"*/10 * * * *\"\n", ""));
        let send = send_of(
            42,
            vec![
                note("3f0c2a9b71de", "capture-design", None),
                note("0b1c2d3e4f5a", "capture-plan", None),
            ],
        );
        take_into(&scratch, &send).unwrap().unwrap();
        let held = scratch.stores.hold(&local()).unwrap();
        let acts = held.acts().unwrap();
        let inbox = held.read().unwrap().inbox;
        held.shut();
        let item = |act: usize| acts[act].2["join"]["item"].as_str().unwrap().to_string();
        assert_eq!(item(2), format!("{}-2", item(1)));
        assert_eq!(crate::items::names(&inbox).len(), 2);
        for name in [item(1), item(2)] {
            assert_eq!(inbox.item_signals(&name).len(), 1, "{name}");
        }
    }

    #[test]
    fn a_send_of_notes_all_left_moves_the_position() {
        let scratch = Scratch::speaking(SPEAKS_EVERY_VERSION);
        let send = send_of(
            57,
            vec![
                note("9a7e5c3b1d20", "capture-design", Some("design--intake")),
                note("1d20aa7e5c3b", "capture-plan", Some("design--intake")),
            ],
        );
        let taken = take_into(&scratch, &send).unwrap().unwrap();
        assert!(taken.keys.is_empty());
        assert_eq!(taken.left, ["9a7e5c3b1d20", "1d20aa7e5c3b"]);
        assert_eq!(scratch.events(), ["v2.SendRead"]);
        let read = scratch.stores.read(&local()).unwrap();
        assert_eq!(read.notes.position, 57);
        assert_eq!(read.inbox.keys().count(), 0);
    }

    #[test]
    fn a_send_at_the_position_writes_nothing() {
        let scratch = Scratch::speaking(SPEAKS_EVERY_VERSION);
        let send = send_of(42, vec![note("3f0c2a9b71de", "capture-design", None)]);
        take_into(&scratch, &send).unwrap().unwrap();
        assert_eq!(scratch.events(), ["v5.CaptureTaken", "v2.SendRead"]);
        assert_eq!(take_into(&scratch, &send).unwrap(), None);
        let before = send_of(41, vec![note("0b1c2d3e4f5a", "capture-plan", None)]);
        assert_eq!(take_into(&scratch, &before).unwrap(), None);
        assert_eq!(scratch.events(), ["v5.CaptureTaken", "v2.SendRead"]);
    }

    #[test]
    fn a_send_with_a_refused_note_commits_nothing() {
        let scratch = Scratch::speaking(SPEAKS_EVERY_VERSION);
        let mut refused = note("0b1c2d3e4f5a", "capture-plan", None);
        refused.words = String::new();
        let send = send_of(
            42,
            vec![note("3f0c2a9b71de", "capture-design", None), refused],
        );
        let why = take_into(&scratch, &send).expect_err("a refused note was read");
        assert!(why.contains("the entry 42"), "{why}");
        assert!(why.contains("note/capture-plan/0b1c2d3e4f5a"), "{why}");
        assert!(why.contains("excerpt.text"), "{why}");
        assert!(scratch.events().is_empty(), "{:?}", scratch.events());
        let read = scratch.stores.read(&local()).unwrap();
        assert_eq!(read.notes.position, 0);
        let banked = scratch
            .dir
            .path()
            .join("bank/note/capture-design/3f0c2a9b71de");
        assert!(!banked.exists(), "{}", banked.display());
    }

    /// A send read by a store that speaks versions 1 and 5, as every build
    /// of millpond speaks it, commits nothing: weir refuses its
    /// `v2.SendRead`, naming the store and version 2, the store holds no
    /// event, no `v5.CaptureTaken` of the note among them, the position
    /// stays, and what was banked for its note goes (note-intake, "A send
    /// while millpond does not speak version 2";
    /// each-tool-offers-only-schema-versions-the-cloud-speaks).
    #[test]
    fn a_send_while_version_2_is_unspoken_commits_nothing() {
        let scratch = Scratch::new();
        assert_eq!(scratch.stores.spoken().versions, [1, 5]);
        let send = send_of(42, vec![note("3f0c2a9b71de", "capture-design", None)]);
        let why = take_into(&scratch, &send).expect_err("a send was read");
        assert!(why.contains("the entry 42"), "{why}");
        assert!(why.contains("millpond_local"), "{why}");
        assert!(why.contains("v2.SendRead"), "{why}");
        assert!(why.contains("version 2"), "{why}");
        let events = scratch.events();
        assert!(
            !events.iter().any(|name| name == v5::CaptureTaken::NAME),
            "{events:?}"
        );
        assert!(events.is_empty(), "{events:?}");
        let read = scratch.stores.read(&local()).unwrap();
        assert_eq!(read.notes.position, 0);
        let banked = scratch
            .dir
            .path()
            .join("bank/note/capture-design/3f0c2a9b71de");
        assert!(!banked.exists(), "{}", banked.display());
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
