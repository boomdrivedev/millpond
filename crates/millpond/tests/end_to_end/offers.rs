//! The offers of a member's words, end to end through the binary: each
//! `v5.CaptureOffered` of the drive `local`'s store, which the cloud writes
//! and the world commits here, waits until a tick takes it as a capture
//! keyed `<surface>/<delivery>`
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! the-service-manager-ticks-millpond). The offers are the two examples of
//! the pinned `v5/CaptureOffered.schema.json`.

use std::fs;

use serde_json::{json, Value};

use crate::common::{World, HOST};

const NOW: &str = "2026-12-15T09:10:00Z";

/// The key of the palette's offer.
const PALETTE: &str = "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85";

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
