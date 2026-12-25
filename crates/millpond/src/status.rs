//! `millpond status`: where a command reads a drive's inbox, and how it
//! stands on this host. It reads the drive's store once and asks nothing
//! of an adapter, flume, sluice or boom, commits nothing and never waits on
//! the cloud. millpond's position in Boom's sends is read from the store
//! alone (a-reader-keeps-its-own-position). It gives each offer of a
//! member's words that waits, and takes none: only a tick takes an offer
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! the-service-manager-ticks-millpond).

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use weir_resident::health::SyncHealth;
use weir_resident::sync::Backend;

use crate::host::Inbox;
use crate::items;
use crate::settings::Settings;
use crate::state;
use crate::store::open::{store_id, Stores};
use crate::store::read::{self, Read};

/// The status of `inbox` on the host `machine`, its store read once.
pub fn status(stores: &Stores, inbox: &Inbox, machine: &str) -> Result<Value, String> {
    let held = stores.hold(&inbox.drive)?;
    let read = held.read();
    let (backend, health) = (held.backend().clone(), held.health());
    held.shut();
    Ok(answer(inbox, machine, &backend, &health, &read?))
}

/// The status of `inbox` on the host `machine`, which keeps no store of the
/// drive yet: that of a store with no event, whose sync says so. It opens
/// nothing.
pub fn unstored(inbox: &Inbox, machine: &str) -> Result<Value, String> {
    let read = read::lay(&[])?;
    let mut answer = answer(
        inbox,
        machine,
        &Backend::None,
        &SyncHealth::NoBackend,
        &read,
    );
    answer["sync"] = json!({
        "backend": null,
        "said": "this host keeps no store of the drive yet",
    });
    Ok(answer)
}

/// The status of `inbox` on the host `machine`, given its store's backend
/// and its sync now, and the inbox and the settings `read` there: the
/// drive and its store, the sync, each adapter of the settings that names
/// this host with its cursor and last status, the policy or why it is
/// refused, the unmoved signals by source, millpond's position in Boom's
/// sends with the last send read, each offer that waits, the oldest first,
/// with its key, its member, its surface, whether it marks a new intent
/// and its time, and each event the read passed over.
pub fn answer(
    inbox: &Inbox,
    machine: &str,
    backend: &Backend,
    health: &SyncHealth,
    read: &Read,
) -> Value {
    let text = read
        .settings
        .as_ref()
        .map(|recorded| recorded.text.as_str());
    let (adapters, policy) = match Settings::read(text) {
        Ok(settings) => {
            let adapters: serde_json::Map<String, Value> = settings
                .adapters
                .iter()
                .filter(|(_, setting)| setting.host == machine)
                .map(|(name, _)| {
                    let kept = state::read(&inbox.state, name);
                    (
                        name.clone(),
                        json!({"cursor": kept.cursor, "status": kept.status}),
                    )
                })
                .collect();
            let policy = match &settings.keeper {
                Ok(keeper) => json!({"rules": keeper.policy.rules().len(), "host": keeper.host}),
                Err(why) => json!({"refused": why}),
            };
            (adapters, policy)
        }
        Err(why) => (serde_json::Map::new(), json!({"refused": why})),
    };
    json!({
        "drive": inbox.drive.as_str(),
        "store": store_id(&inbox.drive),
        "host": machine,
        "sync": sync(backend, health),
        "adapters": adapters,
        "policy": policy,
        "unmoved": items::unmoved(&read.inbox),
        "notes": read.notes,
        "offers": offers(read),
        "passed_over": read.passed_over,
    })
}

/// Each offer that waits in `read`, the oldest first: its key, its member,
/// its surface, its mark and its time.
fn offers(read: &Read) -> Vec<Value> {
    read.waiting()
        .into_iter()
        .map(|offer| {
            json!({
                "key": offer.key,
                "member": offer.member,
                "surface": offer.surface,
                "new_intent": offer.new_intent,
                "at": offer.at,
            })
        })
        .collect()
}

/// The store's sync as its health answers it: no backend; or the cloud's
/// origin and the host or the principal it syncs as, whether it is
/// connected, the count of
/// events waiting on the host's copy, the last error with its time, the
/// cloud's refusal of its token, and the cloud's refusal of a push.
pub fn sync(backend: &Backend, health: &SyncHealth) -> Value {
    let SyncHealth::Cloud(cloud) = health else {
        return json!({"backend": null});
    };
    let (origin, host) = match backend {
        Backend::Cloud { origin, host } => (Some(origin.to_string()), Some(host.clone())),
        Backend::Given { origin, principal } => (Some(origin.to_string()), Some(principal.clone())),
        Backend::None => (None, None),
    };
    let time = |at: &time::OffsetDateTime| at.format(&Rfc3339).unwrap_or_default();
    json!({
        "backend": origin,
        "as": host,
        "connected": cloud.connected,
        "waiting": cloud.waiting,
        "last_error": cloud.last_error.as_ref().map(|failure| json!({
            "words": failure.words,
            "at": time(&failure.at),
        })),
        "token_refusal": cloud.token_refusal,
        "push_refusal": cloud.push_refusal.as_ref().map(|refusal| json!({
            "event": refusal.event,
            "reason": refusal.reason,
            "since": time(&refusal.since),
        })),
    })
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;
    use weir_resident::health::{CloudSync, Heads, SyncFailure};

    use super::*;
    use crate::events::Event;
    use crate::store::drive::local;
    use crate::store::fixture::{mcp_offer, palette_offer, Host, KEY, MCP, PALETTE};
    use crate::store::Scratch;

    fn inbox(scratch: &Scratch) -> Inbox {
        Inbox {
            drive: local(),
            bank: scratch.dir.path().join("bank"),
            state: scratch.dir.path().join("adapters"),
        }
    }

    #[test]
    fn the_drive_local_has_no_backend() {
        let scratch = Scratch::new();
        let answer = status(&scratch.stores, &inbox(&scratch), "deneb").unwrap();
        assert_eq!(answer["drive"], "local");
        assert_eq!(answer["store"], "millpond_local");
        assert_eq!(answer["sync"], json!({"backend": null}));
        assert_eq!(answer["passed_over"], json!([]));
        assert!(scratch.events().is_empty(), "status committed an event");
    }

    /// A drive that this host keeps no store of yet has no backend, says
    /// so, and answers as an empty inbox, with nothing made
    /// (command-line, "The sync of a drive with no store yet").
    #[test]
    fn a_drive_with_no_store_says_so() {
        let scratch = Scratch::new();
        let answer = unstored(&inbox(&scratch), "deneb").unwrap();
        assert_eq!(answer["drive"], "local");
        assert_eq!(answer["store"], "millpond_local");
        assert_eq!(
            answer["sync"],
            json!({"backend": null, "said": "this host keeps no store of the drive yet"})
        );
        assert_eq!(answer["unmoved"], json!({}));
        assert_eq!(answer["offers"], json!([]));
        assert_eq!(answer["passed_over"], json!([]));
        assert!(!scratch.stores.state.exists(), "status made a folder");
    }

    #[test]
    fn a_backend_that_does_not_answer_counts_its_events_waiting() {
        let scratch = Scratch::new();
        let read = scratch.stores.read(&local()).unwrap();
        let backend = Backend::Cloud {
            origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            host: "hst-21fe31dfa154a261626bf854046fd227".into(),
        };
        let at = OffsetDateTime::from_unix_timestamp(1_763_546_580).unwrap();
        let health = SyncHealth::Cloud(CloudSync {
            connected: false,
            waiting: 1,
            caught_up: false,
            heads: Heads::default(),
            last_error: Some(SyncFailure {
                words: "the connection was refused".into(),
                at,
            }),
            token_refusal: None,
            push_refusal: None,
            last_answer: None,
            head_refusal: None,
            proof: None,
        });
        let answer = answer(&inbox(&scratch), "deneb", &backend, &health, &read);
        let sync = &answer["sync"];
        assert_eq!(sync["backend"], "http://127.0.0.1:9");
        assert_eq!(sync["connected"], false);
        assert_eq!(sync["waiting"], 1);
        assert_eq!(sync["last_error"]["words"], "the connection was refused");
        assert_eq!(sync["last_error"]["at"], "2025-11-19T10:03:00Z");
    }

    #[test]
    fn status_gives_the_position_in_booms_sends() {
        let scratch = Scratch::speaking(crate::store::SPEAKS_EVERY_EVENT);
        let answer = status(&scratch.stores, &inbox(&scratch), "deneb").unwrap();
        assert_eq!(answer["notes"], json!({"position": 0, "last": null}));
        let read = crate::store::write::SendRead {
            entry: 42,
            person: "chuck".into(),
            keys: Vec::new(),
            left: vec!["9a7e5c3b1d20".into()],
        };
        let held = scratch.stores.hold(&local()).unwrap();
        held.commit(read.event("deneb", "2026-12-09T12:00:00Z"))
            .unwrap();
        held.shut();
        let answer = status(&scratch.stores, &inbox(&scratch), "vega").unwrap();
        assert_eq!(
            answer["notes"],
            json!({
                "position": 42,
                "last": {"entry": 42, "host": "deneb", "at": "2026-12-09T12:00:00Z"},
            })
        );
        assert_eq!(scratch.events(), ["v2.SendRead"]);
    }

    #[test]
    fn a_capture_passed_over_is_listed() {
        let scratch = Scratch::new();
        let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
        let first = deneb.take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
        let second = vega.take("sluice", "0.97.0", None, "2026-11-19T10:04:00Z");
        let held = scratch.stores.hold(&local()).unwrap();
        for (name, args) in [first, second] {
            held.commit(Event::read(&name, args).unwrap()).unwrap();
        }
        held.shut();
        let answer = status(&scratch.stores, &inbox(&scratch), "deneb").unwrap();
        assert_eq!(
            answer["passed_over"],
            json!([{
                "seq": 2,
                "event": "v5.CaptureTaken",
                "host": "vega",
                "names": KEY,
                "why": "its key is held",
            }])
        );
    }

    /// Status gives each offer that waits, the oldest first, with its key,
    /// its member, its surface, its mark and its time, and takes none
    /// (command-line, "An offer that waits").
    #[test]
    fn status_gives_each_offer_that_waits() {
        let scratch = Scratch::new();
        let answer = status(&scratch.stores, &inbox(&scratch), "deneb").unwrap();
        assert_eq!(answer["offers"], json!([]));
        let held = scratch.stores.hold(&local()).unwrap();
        for (name, args) in [palette_offer(), mcp_offer()] {
            held.commit(Event::read(&name, args).unwrap()).unwrap();
        }
        held.shut();
        let answer = status(&scratch.stores, &inbox(&scratch), "deneb").unwrap();
        assert_eq!(
            answer["offers"],
            json!([
                {
                    "key": PALETTE,
                    "member": "member-7f3a",
                    "surface": "palette",
                    "new_intent": false,
                    "at": "2026-12-15T09:00:00Z",
                },
                {
                    "key": MCP,
                    "member": "member-7f3a",
                    "surface": "mcp",
                    "new_intent": true,
                    "at": "2026-12-15T09:05:00Z",
                },
            ])
        );
        assert_eq!(answer["passed_over"], json!([]));
        assert_eq!(scratch.events(), ["v5.CaptureOffered", "v5.CaptureOffered"]);
    }
}
