//! Boom's sends, end to end through the binary: each tick asks the fake
//! boom for the sends after millpond's position for the drive `local`
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act,
//! a-reader-keeps-its-own-position). A send read is one commit that ends in
//! a `v2.SendRead`, and every build of millpond speaks version 1 of its
//! store alone until boomdrive-cloud's pin on main marks version 2 spoken
//! (a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it),
//! so a tick through the binary reads no send here: each step that needs a
//! send read is proved over a store that speaks version 2 by the crate's
//! unit tests, and comes back through the binary with the change that lists
//! version 2 as spoken.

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

/// A send answered while millpond speaks version 1 of its store alone, as
/// every build does until boomdrive-cloud's pin on main marks version 2
/// spoken: weir refuses its `v2.SendRead`, so the tick's errors name the
/// send, the store and version 2, nothing is committed or banked, and the
/// next tick asks from the same position
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn a_send_while_version_2_is_unspoken_is_not_read() {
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
    assert_eq!(tick["notes"], json!({"read": [], "position": 0}), "{tick}");
    let errors = tick["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{tick}");
    let error = errors[0].as_str().unwrap();
    for words in [
        "Boom's sends: the send of the entry 42 is not read",
        "millpond_local",
        "v2.SendRead",
        "version 2",
    ] {
        assert!(error.contains(words), "{error}");
    }
    assert!(world.events().is_empty(), "{:?}", world.events());
    let banked = world.path(&format!("home/data/millpond/local/{KEY}"));
    assert!(!banked.exists(), "{}", banked.display());

    let again = world.json(&["tick"], "2026-12-09T12:05:00Z", "");
    assert_eq!(
        again["notes"],
        json!({"read": [], "position": 0}),
        "{again}"
    );
    assert_eq!(
        asked(&world),
        [
            "--drive local sends --after 0 --json",
            "--drive local sends --after 0 --json"
        ]
    );
    assert!(world.events().is_empty(), "{:?}", world.events());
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
fn a_failing_boom_is_a_ticks_error() {
    let world = World::new("");
    world.script(
        "fake/boom",
        "#!/bin/sh\necho \"boom: the drive local has no log on this host\" >&2\nexit 1\n",
    );
    let tick = world.json(&["tick"], NOW, "");
    let errors = tick["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{tick}");
    let error = errors[0].as_str().unwrap();
    assert!(
        error.contains("the drive local has no log on this host"),
        "{error}"
    );
    assert!(tick["notes"]["not_read"].is_string(), "{tick}");
    assert!(world.events().is_empty(), "{:?}", world.events());
}

#[test]
fn status_gives_the_position_and_runs_no_boom() {
    let world = World::new("");
    // A boom that fails if it runs.
    world.script(
        "fake/boom",
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$FAKE_OUT/boom.args\"\nexit 1\n",
    );
    let status = world.json(&["status", "--json"], NOW, "");
    assert_eq!(status["notes"], json!({"position": 0, "last": null}));
    assert!(asked(&world).is_empty(), "status ran boom");
}
