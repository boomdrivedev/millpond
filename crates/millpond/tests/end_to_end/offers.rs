//! The offers of a member's words, end to end through the binary: each
//! `v5.CaptureOffered` of the drive `local`'s store, which the cloud writes
//! and the world commits here, waits until a tick takes it as a capture
//! keyed `<surface>/<delivery>`
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! the-service-manager-ticks-millpond). The offers are the two examples of
//! the pinned `v5/CaptureOffered.schema.json`, and two more of the
//! palette's for the new intents that `millpond items` gives
//! (intent-marks-a-capture-as-a-new-intent).

use std::fs;

use livestore_schema::Event as _;
use serde_json::{json, Value};

use crate::common::{release_line, write_notes, World, HOST};

const NOW: &str = "2026-12-15T09:10:00Z";

/// The key of the palette's offer.
const PALETTE: &str = "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85";

/// The key of `mcp`'s offer.
const MCP: &str = "mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13";

/// The palette's offer: `member-7f3a`'s words, not marked as a new intent.
fn palette() -> Value {
    json!({
        "delivery": "dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85",
        "member": "member-7f3a",
        "surface": "palette",
        "client": null,
        "words": "Globex asked whether exports can run nightly",
        "new_intent": false,
        "at": "2026-12-15T09:00:00Z",
    })
}

/// `mcp`'s offer: `member-7f3a`'s words through Claude Code, marked as a
/// new intent.
fn mcp() -> Value {
    json!({
        "delivery": "dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13",
        "member": "member-7f3a",
        "surface": "mcp",
        "client": "Claude Code",
        "words": "Globex wants orders exported as CSV",
        "new_intent": true,
        "at": "2026-12-15T09:05:00Z",
    })
}

/// Status gives the palette's offer as waiting, with its key, its member,
/// its surface, its mark and its time, lists no event as passed over, and
/// commits nothing (command-line, "An offer that waits"; drive-store, "An
/// offer that no take answers").
#[test]
fn status_gives_an_offer_that_waits() {
    let world = World::new("");
    world.offer(palette());
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(
        status["offers"],
        json!([{
            "key": PALETTE,
            "member": "member-7f3a",
            "surface": "palette",
            "new_intent": false,
            "at": "2026-12-15T09:00:00Z",
        }])
    );
    assert_eq!(status["passed_over"], json!([]), "{status}");
    assert_eq!(world.events(), ["v5.CaptureOffered"]);
}

/// The bank's folder of the capture under `key`, on this world's host.
fn banked(world: &World, key: &str) -> std::path::PathBuf {
    world.path("home/data/millpond/local").join(key)
}

/// A tick takes the palette's offer once: its answer's `offers` names the
/// key, the store holds the offer and then one `v5.CaptureTaken` of the
/// host, the capture is of the source `palette`, come in through the
/// intake and not marked, with no title or link, its one signal the
/// member's ask, unmoved, the offer is banked as `offer.json`, and status
/// gives no offer as waiting. A second tick takes nothing (offer-intake,
/// "An offer from the palette taken", "The capture's record", "The
/// palette's words", "The offer banked", "A later tick"; command-line, "A
/// tick's offers taken", "No offer waits").
#[test]
fn a_tick_takes_a_palette_offer_once() {
    let world = World::new("");
    world.offer(palette());
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([PALETTE]), "{tick}");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    let acts = world.acts();
    let [(offered, _), (taken, args)] = acts.as_slice() else {
        panic!("two events: {acts:?}");
    };
    assert_eq!(offered, "v5.CaptureOffered");
    assert_eq!(taken, "v5.CaptureTaken");
    assert_eq!(args["key"], PALETTE);
    assert_eq!(args["host"], HOST);
    assert_eq!(args["adapter"], Value::Null);
    let record = world
        .file_in_store(&format!("inbox/captures/{PALETTE}/capture.rec"))
        .unwrap();
    for line in [
        "source: palette\n",
        "event_at: 2026-12-15T09:00:00Z\n",
        "came_in: intake\n",
        "fact: new_intent false\n",
    ] {
        assert!(record.contains(line), "{line:?} in {record}");
    }
    assert!(!record.contains("\ntitle:"), "{record}");
    assert!(!record.contains("\nurl:"), "{record}");
    let signals = world
        .file_in_store(&format!("inbox/captures/{PALETTE}/signals.rec"))
        .unwrap();
    let one = signals.lines().filter(|line| line.starts_with("signal: "));
    assert_eq!(one.count(), 1, "{signals}");
    for line in [
        &format!("signal: {PALETTE}#1\n"),
        "kind: ask\n",
        "asserted_by: member-7f3a\n",
        "assertion: member-7f3a asks this in the palette.\n",
    ] {
        assert!(signals.contains(line), "{line:?} in {signals}");
    }
    let material = fs::read_to_string(banked(&world, PALETTE).join("offer.json")).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&material).unwrap(), palette());
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"], json!([]), "{status}");
    assert_eq!(
        status["unmoved"],
        json!({"palette": {"count": 1, "oldest": "2026-12-15T09:00:00Z"}}),
        "{status}"
    );
    let again = world.json(&["tick", "--drive", "local"], "2026-12-15T09:20:00Z", "");
    assert_eq!(again["offers"], json!([]), "{again}");
    assert_eq!(world.events(), ["v5.CaptureOffered", "v5.CaptureTaken"]);
}

/// A tick takes the palette's offer and then `mcp`'s, in the store's
/// order; `mcp`'s capture states `new_intent` true, and its signal is the
/// member's ask through Claude Code, its subject `mcp` (offer-intake, "Two
/// offers taken in the store's order", "Words through the MCP server", "An
/// offer marked as a new intent").
#[test]
fn a_tick_takes_two_offers_in_the_stores_order() {
    let world = World::new("");
    world.offer(palette());
    world.offer(mcp());
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([PALETTE, MCP]), "{tick}");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    let record = world
        .file_in_store(&format!("inbox/captures/{MCP}/capture.rec"))
        .unwrap();
    assert!(record.contains("source: mcp\n"), "{record}");
    assert!(record.contains("fact: new_intent true\n"), "{record}");
    let signals = world
        .file_in_store(&format!("inbox/captures/{MCP}/signals.rec"))
        .unwrap();
    for line in [
        &format!("signal: {MCP}#1\n"),
        "assertion: member-7f3a asks this through Claude Code.\n",
        "subjects: mcp\n",
    ] {
        assert!(signals.contains(line), "{line:?} in {signals}");
    }
}

/// Two offers of one delivery make one capture: a tick takes one, the
/// store holds one `v5.CaptureTaken` of its key, and no offer waits
/// (offer-intake, "Two offers of one delivery").
#[test]
fn two_offers_of_one_delivery_make_one_capture() {
    let world = World::new("");
    world.offer(palette());
    world.offer(palette());
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([PALETTE]), "{tick}");
    let takes: Vec<Value> = world
        .acts()
        .into_iter()
        .filter(|(name, _)| name == millpond::events::v5::CaptureTaken::NAME)
        .map(|(_, args)| args["key"].clone())
        .collect();
    assert_eq!(takes, [PALETTE]);
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"], json!([]), "{status}");
}

/// An offer whose raw material the host's bank cannot hold is named in
/// the tick's errors with why, commits nothing, and status still gives it
/// as waiting; once the bank can be written, the next tick takes it with
/// no error (offer-intake, "A bank the host cannot write", "The next tick
/// takes it").
#[test]
fn a_refused_offer_waits_for_the_next_tick() {
    let world = World::new("");
    world.offer(palette());
    let blocked = world.path("home/data/millpond/local/palette");
    fs::create_dir_all(blocked.parent().unwrap()).unwrap();
    fs::write(&blocked, "not a folder").unwrap();
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([]), "{tick}");
    let errors = tick["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{tick}");
    let error = errors[0].as_str().unwrap();
    assert!(
        error.starts_with(&format!("{PALETTE}'s offer: ")),
        "{error}"
    );
    assert!(error.contains("bank"), "{error}");
    assert_eq!(world.events(), ["v5.CaptureOffered"]);
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"][0]["key"], PALETTE, "{status}");
    fs::remove_file(&blocked).unwrap();
    let next = world.json(&["tick", "--drive", "local"], "2026-12-15T09:20:00Z", "");
    assert_eq!(next["offers"], json!([PALETTE]), "{next}");
    assert_eq!(next["errors"], json!([]), "{next}");
    assert_eq!(world.events(), ["v5.CaptureOffered", "v5.CaptureTaken"]);
}

/// A land while the palette's offer waits takes the release alone: the
/// store holds the release's capture and none of the offer, and status
/// still gives the offer as waiting (offer-intake, "A land while an offer
/// waits").
#[test]
fn a_land_takes_no_offer() {
    let world = World::new("");
    world.offer(palette());
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    let line = release_line("sluice", "0.97.0", "0.95.1", "2026-11-19T09:58:00Z");
    let report = world.json(
        &[
            "land",
            "--drive",
            "local",
            "--raw-dir",
            raw.to_str().unwrap(),
        ],
        NOW,
        &line,
    );
    let release = "release/github/boomdrivedev/sluice/0.97.0";
    assert_eq!(report["taken"], json!([release]), "{report}");
    let keys: Vec<Value> = world
        .acts()
        .into_iter()
        .filter(|(name, _)| name == millpond::events::v5::CaptureTaken::NAME)
        .map(|(_, args)| args["key"].clone())
        .collect();
    assert_eq!(keys, [release]);
    assert_eq!(
        world.file_in_store(&format!("inbox/captures/{PALETTE}/capture.rec")),
        None
    );
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"][0]["key"], PALETTE, "{status}");
}

/// A capture of `key` from `source`, its own signal the member's ask, with
/// no raw material, as a caller lands one.
fn capture_line(key: &str, source: &str) -> String {
    json!({"capture": {
        "key": key,
        "source": source,
        "event_at": "2026-12-15T09:00:00Z",
        "excerpt": {
            "text": "Globex asked whether exports can run nightly",
            "kind": "ask",
            "asserted_by": "member-7f3a",
            "assertion": "member-7f3a asks this.",
            "subjects": [source],
            "argues_with": [],
            "position": "words",
        },
    }})
    .to_string()
}

/// A line keyed by the palette's offer, landed before the offer reaches
/// the store, answers the offer: status gives no offer as waiting and
/// lists no event as passed over, and a tick takes no offer and commits
/// nothing (drive-store, "A take before its offer").
#[test]
fn a_take_before_its_offer_answers_it() {
    let world = World::new("");
    let report = world.json(
        &["land", "--drive", "local"],
        NOW,
        &capture_line(PALETTE, "palette"),
    );
    assert_eq!(report["taken"], json!([PALETTE]), "{report}");
    world.offer(palette());
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"], json!([]), "{status}");
    assert_eq!(status["passed_over"], json!([]), "{status}");
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([]), "{tick}");
    assert_eq!(world.events(), ["v5.CaptureTaken", "v5.CaptureOffered"]);
}

/// An import line of a capture of `key`, of the source `palette`, with no
/// signal and no move, as weir's import reads one.
fn import_line(key: &str) -> String {
    json!({"import": {
        "capture": {"key": key, "source": "palette", "event_at": "2026-12-15T09:00:00Z"},
        "came_in": "import:partition-x",
        "signals": [],
        "moves": [],
    }})
    .to_string()
}

/// The palette's offer waits until an import of its key, through the
/// binary, holds its capture: status then gives no offer as waiting and
/// lists no event as passed over, and a tick takes no offer and commits
/// nothing (drive-store, "An offer whose key an import holds"; 9, 10).
#[test]
fn an_import_of_its_key_answers_an_offer() {
    let world = World::new("");
    world.offer(palette());
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"][0]["key"], PALETTE, "{status}");
    world.json(
        &["land", "--drive", "local", "--import"],
        NOW,
        &import_line(PALETTE),
    );
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"], json!([]), "{status}");
    assert_eq!(status["passed_over"], json!([]), "{status}");
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([]), "{tick}");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    assert_eq!(world.events(), ["v5.CaptureOffered", "v1.CapturesImported"]);
}

/// The palette's offer of `dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24`, marked as
/// a new intent, at 08:30.
fn marked() -> Value {
    json!({
        "delivery": "dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24",
        "member": "member-7f3a",
        "surface": "palette",
        "client": null,
        "words": "Exports run nightly for every customer",
        "new_intent": true,
        "at": "2026-12-15T08:30:00Z",
    })
}

/// The palette's offer of `dlv-9d4f2b6a8c1e3f5a7b9d0c2e4f6a8b31`, not
/// marked, whose words name an intent, at 09:10.
fn named() -> Value {
    json!({
        "delivery": "dlv-9d4f2b6a8c1e3f5a7b9d0c2e4f6a8b31",
        "member": "member-7f3a",
        "surface": "palette",
        "client": null,
        "words": "/intent Exports run nightly",
        "new_intent": false,
        "at": "2026-12-15T09:10:00Z",
    })
}

/// The key of the palette's marked offer.
const MARKED: &str = "palette/dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24";

/// The captures that `items`' `new_intents` names, in its order.
fn new_intents(items: &Value) -> Vec<&str> {
    items["new_intents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["capture"].as_str().unwrap())
        .collect()
}

/// A tick with no policy takes `mcp`'s offer, marked, as one
/// `v5.CaptureTaken` of its key, closes and sends no item, and runs no
/// flume. `millpond items` then gives the capture as one new intent, with
/// its source, its event time and its one signal, and commits nothing
/// (new-intents, "A marked offer taken", "A tick takes a marked offer with
/// no policy", "Items asked").
#[test]
fn a_marked_offer_is_one_new_intent() {
    let world = World::new("");
    world.offer(mcp());
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([MCP]), "{tick}");
    assert_eq!(tick["closed"], json!([]), "{tick}");
    assert_eq!(tick["sent"], json!([]), "{tick}");
    assert!(!world.path("out/flume").exists(), "the tick ran flume");
    let acts = world.acts();
    let [(offered, _), (taken, args)] = acts.as_slice() else {
        panic!("two events: {acts:?}");
    };
    assert_eq!(offered, "v5.CaptureOffered");
    assert_eq!(taken, "v5.CaptureTaken");
    assert_eq!(args["key"], MCP);
    let items = world.json(&["items", "--drive", "local", "--json"], NOW, "");
    assert_eq!(
        items["new_intents"],
        json!([{
            "capture": MCP,
            "source": "mcp",
            "event_at": "2026-12-15T09:05:00Z",
            "signals": [{
                "signal": format!("{MCP}#1"),
                "asserted_by": "member-7f3a",
                "excerpt": "Globex wants orders exported as CSV",
            }],
        }]),
        "{items}"
    );
    assert_eq!(world.acts(), acts, "items committed an event");
}

/// A tick takes `mcp`'s offer and three of the palette's, of which one is
/// marked. `millpond items` gives the two marked captures by their event
/// times, the palette's at 08:30 before `mcp`'s at 09:05, and neither of
/// the palette's offers not marked, one of whose words name an intent.
/// Status's `unmoved` counts those two under `palette`, beside the marked
/// one (new-intents, "Two marked offers", "An offer not marked", "Words
/// that name an intent"; 42).
#[test]
fn items_gives_each_marked_offer_oldest_first() {
    let world = World::new("");
    for offer in [mcp(), palette(), named(), marked()] {
        world.offer(offer);
    }
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    assert_eq!(tick["offers"].as_array().unwrap().len(), 4, "{tick}");
    let items = world.json(&["items", "--drive", "local", "--json"], NOW, "");
    assert_eq!(new_intents(&items), [MARKED, MCP], "{items}");
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(
        status["unmoved"],
        json!({
            "mcp": {"count": 1, "oldest": "2026-12-15T09:05:00Z"},
            "palette": {"count": 3, "oldest": "2026-12-15T08:30:00Z"},
        }),
        "{status}"
    );
}

/// The settings of the rule `marked`, which matches the stated fact
/// `new_intent` that is `true` and launches `kind` in `repository` at
/// normal priority over a ten-minute window, as `family_settings` writes
/// the family's rule.
fn marked_settings(kind: &str, repository: &std::path::Path) -> String {
    format!(
        r#"[policy]
host = "{HOST}"

[priorities]
low = 10
normal = 20
elevated = 30
high = 40
urgent = 50

[[rules]]
name = "marked"
when = {{ fact = "new_intent", is = true }}
kind = "{kind}"
repository = "{}"
priority = "normal"
window = "*/10 * * * *"
"#,
        repository.display()
    )
}

/// A keeper's rule that matches the mark joins `mcp`'s marked capture's
/// signal into the rule's item at the take: `items` lists that item with
/// that signal, and gives no new intent (new-intents, "A keeper's rule
/// that matches the mark"; 35, 129).
#[test]
fn a_rule_that_matches_the_mark_leaves_no_new_intent() {
    let world = World::new("");
    world.set_settings(&marked_settings(
        "boomdrive-update",
        &world.path("target-repo"),
    ));
    world.offer(mcp());
    let tick = world.json(&["tick", "--drive", "local"], NOW, "");
    assert_eq!(tick["offers"], json!([MCP]), "{tick}");
    assert_eq!(tick["errors"], json!([]), "{tick}");
    let acts = world.acts();
    let (name, args) = acts.last().unwrap();
    assert_eq!(name, "v5.CaptureTaken");
    let join = &args["join"];
    assert_eq!(join["signal"], format!("{MCP}#1"), "{args}");
    assert_eq!(join["rule"], "marked", "{args}");
    let item = join["item"].as_str().unwrap();
    assert!(item.starts_with("marked-"), "{item}");
    let items = world.json(&["items", "--drive", "local", "--json"], NOW, "");
    let listed = items["items"].as_array().unwrap();
    let [listed] = listed.as_slice() else {
        panic!("one item: {items}");
    };
    assert_eq!(listed["item"], item, "{items}");
    assert_eq!(listed["signals"], json!([format!("{MCP}#1")]), "{items}");
    assert_eq!(items["new_intents"], json!([]), "{items}");
}
