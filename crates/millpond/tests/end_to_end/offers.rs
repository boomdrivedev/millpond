//! The offers of a member's words, end to end through the binary: each
//! `v5.CaptureOffered` of the drive `local`'s store, which the cloud writes
//! and the world commits here, waits until a tick takes it as a capture
//! keyed `<surface>/<delivery>`
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! the-service-manager-ticks-millpond). The offers are the two examples of
//! the pinned `v5/CaptureOffered.schema.json`.

use serde_json::{json, Value};

use crate::common::World;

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
