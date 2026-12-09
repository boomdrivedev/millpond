//! Boom's sends, end to end through the binary: each tick asks the fake
//! boom for the sends after millpond's position for the drive `local`,
//! takes each note whose version no elaboration made as a capture of the
//! source `note`, leaves each other note to flume, and moves its position
//! in the same commit
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act,
//! a-note-on-a-narrative-reopens-the-elaboration-that-made-it,
//! a-reader-keeps-its-own-position).

use std::fs;

use serde_json::{json, Value};

use crate::common::World;

const NOW: &str = "2026-12-09T12:00:00Z";

/// The capture of the design's note.
const KEY: &str = "note/capture-design/3f0c2a9b71de";

/// The words of the design's note.
const WORDS: &str = "This names one worktree, but a send can reach two.";

/// A note by chuck on paragraph 2 of `capture-design@5d1e09a2b3c4`, named
/// `name`, made by the elaboration `made` of millpond where one is given.
fn note(name: &str, made: Option<&str>) -> Value {
    json!({
        "note": name, "claim": "capture-design", "version": "5d1e09a2b3c4",
        "paragraph": 2,
        "selected": {"words": "one worktree", "before": "…", "after": "…"},
        "words": WORDS, "person": "chuck",
        "elaboration": made.map(|place| json!({
            "repository": "millpond", "name": place,
            "reference": format!("elaboration:millpond/{place}"),
        })),
    })
}

/// The fake boom answers, from now on, the send of `entry` by chuck
/// holding `notes`, whatever position it is asked after.
fn answers(world: &World, entry: i64, notes: Vec<Value>) {
    let answer = json!({"format": "boom-sends/1", "after": entry - 1, "head": entry,
        "sends": [{"entry": entry, "person": "chuck", "at": 1765281600, "notes": notes}]});
    fs::write(world.path("fake/boom.json"), answer.to_string()).unwrap();
}

/// Each call the fake boom was asked, its arguments.
fn asked(world: &World) -> Vec<String> {
    world
        .out("boom.args")
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn a_first_tick_asks_from_the_start() {
    let world = World::new("");
    let tick = world.json(&["tick"], NOW, "");
    assert_eq!(asked(&world), ["--drive local sends --after 0 --json"]);
    assert_eq!(tick["notes"], json!({"read": [], "position": 0}));
    assert_eq!(tick["errors"], json!([]), "{tick}");
    assert!(world.events().is_empty(), "{:?}", world.events());
}

#[test]
fn a_note_no_elaboration_made_is_taken_once() {
    let world = World::new("");
    answers(&world, 42, vec![note("3f0c2a9b71de", None)]);
    let tick = world.json(&["tick"], NOW, "");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    assert_eq!(
        tick["notes"],
        json!({"read": [{"entry": 42, "keys": [KEY], "left": []}], "position": 42})
    );
    assert_eq!(world.events(), ["v1.CaptureTaken", "v1.SendRead"]);

    // Its raw material is banked on this host under its key, the note
    // whole with its send.
    let banked = world.path(&format!("home/data/millpond/local/{KEY}/note.json"));
    let material: Value = serde_json::from_str(&fs::read_to_string(&banked).unwrap()).unwrap();
    assert_eq!(material["send"]["entry"], 42);
    assert_eq!(material["note"]["words"], WORDS);

    // Its signal holds the note's words and arrives unmoved.
    let signals = world
        .file_in_store(&format!("inbox/captures/{KEY}/signals.rec"))
        .unwrap();
    assert!(signals.contains(WORDS), "{signals}");
    assert!(signals.contains("asserted_by: chuck"), "{signals}");
    assert!(
        signals.contains("argues_with: capture-design@5d1e09a2b3c4"),
        "{signals}"
    );
    let status = world.json(&["status", "--json"], NOW, "");
    assert_eq!(status["unmoved"]["note"]["count"], 1, "{status}");

    // The next tick asks after the send, and the same send answered again
    // writes nothing.
    let again = world.json(&["tick"], "2026-12-09T12:05:00Z", "");
    assert_eq!(again["errors"], json!([]), "{again}");
    assert_eq!(again["notes"], json!({"read": [], "position": 42}));
    assert_eq!(
        asked(&world),
        [
            "--drive local sends --after 0 --json",
            "--drive local sends --after 42 --json"
        ]
    );
    assert_eq!(world.events(), ["v1.CaptureTaken", "v1.SendRead"]);
}

#[test]
fn a_note_an_elaboration_made_is_left() {
    let world = World::new("");
    answers(
        &world,
        42,
        vec![
            note("9a7e5c3b1d20", Some("design--intake")),
            note("3f0c2a9b71de", None),
        ],
    );
    let tick = world.json(&["tick"], NOW, "");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    assert_eq!(
        tick["notes"]["read"],
        json!([{"entry": 42, "keys": [KEY], "left": ["9a7e5c3b1d20"]}])
    );
    assert_eq!(world.events(), ["v1.CaptureTaken", "v1.SendRead"]);
    let left = world.file_in_store("inbox/captures/note/capture-design/9a7e5c3b1d20/capture.rec");
    assert_eq!(left, None);
}

#[test]
fn a_later_tick_asks_after_the_position() {
    let world = World::new("");
    answers(
        &world,
        41,
        vec![note("9a7e5c3b1d20", Some("design--intake"))],
    );
    let tick = world.json(&["tick"], NOW, "");
    assert_eq!(tick["notes"]["position"], 41, "{tick}");
    assert_eq!(world.events(), ["v1.SendRead"]);
    fs::remove_file(world.path("fake/boom.json")).unwrap();
    let again = world.json(&["tick"], "2026-12-09T12:05:00Z", "");
    assert_eq!(again["notes"], json!({"read": [], "position": 41}));
    assert_eq!(asked(&world)[1], "--drive local sends --after 41 --json");
}

#[test]
fn no_boom_on_the_host_reads_nothing() {
    let world = World::new("");
    fs::create_dir_all(world.path("empty-bin")).unwrap();
    let path = world.path("empty-bin");
    let tick = world.json_with(
        &["tick"],
        NOW,
        "",
        &[("MILLPOND_BOOM", None), ("PATH", path.to_str())],
    );
    let why = tick["notes"]["not_read"].as_str().unwrap_or_default();
    assert!(why.contains("this host has no boom"), "{tick}");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    assert!(world.events().is_empty(), "{:?}", world.events());
    assert!(asked(&world).is_empty());
}

#[test]
fn a_refused_position_is_a_ticks_error() {
    let world = World::new("");
    answers(
        &world,
        90,
        vec![note("9a7e5c3b1d20", Some("design--intake"))],
    );
    world.json(&["tick"], NOW, "");
    assert_eq!(world.events(), ["v1.SendRead"]);
    world.script(
        "fake/boom",
        "#!/bin/sh\necho \"boom: --after 90 is after the log's last entry, 63\" >&2\nexit 1\n",
    );
    let tick = world.json(&["tick"], "2026-12-09T12:05:00Z", "");
    let errors = tick["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{tick}");
    let error = errors[0].as_str().unwrap();
    assert!(
        error.contains("--after 90 is after the log's last entry, 63"),
        "{error}"
    );
    assert!(tick["notes"]["not_read"].is_string(), "{tick}");
    assert_eq!(world.events(), ["v1.SendRead"]);
}

#[test]
fn status_gives_the_position_and_runs_no_boom() {
    let world = World::new("");
    answers(&world, 42, vec![note("3f0c2a9b71de", None)]);
    world.json(&["tick"], NOW, "");
    let calls = asked(&world).len();
    // A boom that fails if it runs.
    world.script(
        "fake/boom",
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$FAKE_OUT/boom.args\"\nexit 1\n",
    );
    let status = world.json(&["status", "--json"], "2026-12-09T12:05:00Z", "");
    assert_eq!(
        status["notes"],
        json!({
            "position": 42,
            "last": {"entry": 42, "host": crate::common::HOST, "at": NOW},
        })
    );
    assert_eq!(asked(&world).len(), calls, "status ran boom");
    assert_eq!(world.events(), ["v1.CaptureTaken", "v1.SendRead"]);
}
