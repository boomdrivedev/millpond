//! The offers of a member's words. A member's words from the drive's
//! palette, or from their agent through the cloud's MCP server, reach the
//! drive's store as a `v1.CaptureOffered`, which the cloud writes for the
//! member and millpond never does
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! every-source-reaches-the-inbox-as-a-capture). Each offer becomes one
//! capture: keyed `<surface>/<delivery>`, of the source that is its
//! surface, with the offer's time and no title or link (12), its own
//! signal the words whole, of the kind `ask`, asserted by the member, and
//! its raw material the offer as the store holds it, [`RAW`] (14 to 16).
//! The capture states the fact [`FACT`], `true` or `false`, as the offer
//! marks it, never read from the words
//! (intent-marks-a-capture-as-a-new-intent).
//!
//! An offer waits while the inbox holds no capture under its key: only the
//! write that holds that capture, the take's own `v1.CaptureTaken` or an
//! import of the key, answers it (9, 10). A tick takes it, on any host that
//! ticks the drive, after the adapters' runs and before the landings, Boom's
//! sends and the policy's closes (the-service-manager-ticks-millpond), or a
//! curation run's own reading does, before it cuts its batch
//! ([`crate::cut`]). Each offer is one write of its
//! own, formed at the head with the keeper's policy there read in it, as
//! the intake takes any capture (27, 104, 127), so one that weir refuses
//! stops no other, is named with why in the tick's errors, and waits for
//! the next tick (8).

use std::path::Path;
use std::time::Instant;

use serde_json::json;
use weir_capture::{CameIn, Key};

use crate::notes::Line;
use crate::secret;
use crate::store::read::Offered;
use crate::take::Taker;

/// The raw file of an offer's capture, in its own raw place.
pub const RAW: &str = "offer.json";

/// The stated fact that says whether the member marked the words as a new
/// intent.
pub const FACT: &str = "new_intent";

/// The surface of the drive's palette.
const PALETTE: &str = "palette";

/// Who asks, and where: the member, in the palette, or through the client
/// the offer names, or the MCP server where it names none.
fn assertion(offer: &Offered) -> String {
    let member = &offer.member;
    match (offer.surface.as_str(), &offer.client) {
        (PALETTE, _) => format!("{member} asks this in the palette."),
        (_, Some(client)) => format!("{member} asks this through {client}."),
        (_, None) => format!("{member} asks this through the MCP server."),
    }
}

/// Forms `offer`'s capture: its raw file [`RAW`], the offer's fields
/// pretty-printed with a closing newline, written into a raw place of its
/// own under `raw`, the folder of its key; and its capture-contract line,
/// keyed `<surface>/<delivery>`, its source the surface, its event time
/// the offer's, with no title or link, the own excerpt of the words, and
/// the fact [`FACT`]. An offer that holds a secret is refused with its place
/// in the offer, and nothing of it is written.
pub fn form(offer: &Offered, raw: &Path) -> Result<Line, String> {
    if let Some(found) = secret::first_in(&offer.fields()) {
        return Err(found.why("the offer"));
    }
    let place = raw.join(&offer.key);
    let text = serde_json::to_string_pretty(&offer.fields()).map_err(|e| e.to_string())? + "\n";
    std::fs::create_dir_all(&place)
        .and_then(|()| std::fs::write(place.join(RAW), text))
        .map_err(|error| format!("{}: {error}", place.display()))?;
    let line = json!({"capture": {
        "key": offer.key,
        "source": offer.surface,
        "event_at": offer.at,
        "raw": [RAW],
        "excerpt": {
            "text": offer.words,
            "kind": "ask",
            "asserted_by": offer.member,
            "assertion": assertion(offer),
            "subjects": [offer.surface],
            "argues_with": [],
            "position": "words",
        },
        "facts": {FACT: offer.new_intent},
    }});
    Ok(Line {
        key: offer.key.clone(),
        line: line.to_string(),
        raw: place,
    })
}

/// What a take of the offers that wait did.
#[derive(Debug, Default)]
pub struct Took {
    /// The key of each offer taken.
    pub taken: Vec<String>,
    /// The key of each offer refused, with why.
    pub refused: Vec<(String, String)>,
}

/// Takes each offer of the drive's store that waits, the oldest first,
/// the store held once for them all and no other tool run while it is
/// held: each formed in a raw place of its own under a temporary folder
/// and taken alone through the store, by the intake, as one write of its
/// own. It names each that weir refuses, going on to the next; a refused
/// offer commits nothing and still waits. Where `until` is given, it
/// begins no take after it, and leaves the rest waiting. The caller has the
/// turn of a tick ([`crate::state::turn`]): of two takes of one offer at
/// once, the later would discard what the first banked.
pub fn take_waiting(taker: &Taker, until: Option<Instant>) -> Result<Took, String> {
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let head = held.read()?;
    let waiting: Vec<&Offered> = head.waiting();
    let mut took = Took::default();
    if waiting.is_empty() {
        held.shut();
        return Ok(took);
    }
    let raw = match tempfile::tempdir() {
        Ok(raw) => raw,
        Err(error) => {
            let refused = waiting.into_iter();
            took.refused
                .extend(refused.map(|offer| (offer.key.clone(), error.to_string())));
            held.shut();
            return Ok(took);
        }
    };
    for offer in waiting {
        if until.is_some_and(|until| Instant::now() >= until) {
            break;
        }
        let report = form(offer, raw.path()).and_then(|line| {
            taker.take_lines_in(&held, &[&line.line], Some(&line.raw), CameIn::Intake)
        });
        match report {
            Ok(report) => match report.refused.first() {
                Some(refusal) => took
                    .refused
                    .push((offer.key.clone(), refusal.reason.clone())),
                None => took.taken.extend(report.taken.iter().map(Key::to_string)),
            },
            Err(why) => took.refused.push((offer.key.clone(), why)),
        }
    }
    held.shut();
    Ok(took)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::Value;
    use weir_capture::{read_line, Nature, Offer};

    use super::*;
    use crate::events::Event;
    use crate::host::Inbox;
    use crate::store::drive::local;
    use crate::store::fixture::{mcp_offer, palette_offer, Host, KEY, MCP, PALETTE as PALETTE_KEY};
    use crate::store::Scratch;

    /// The offer the event `event` makes, formed from its fields as the
    /// store's `offers` table holds them: the first of the store, which no
    /// take answers.
    fn offered(event: (String, Value)) -> Offered {
        let (_, args) = event;
        let text = |field: &str| args[field].as_str().unwrap_or_default().to_string();
        Offered {
            seq: 1,
            key: format!("{}/{}", text("surface"), text("delivery")),
            delivery: text("delivery"),
            member: text("member"),
            surface: text("surface"),
            client: args["client"].as_str().map(str::to_string),
            words: text("words"),
            new_intent: args["new_intent"].as_bool().unwrap(),
            at: text("at"),
            taken_as: None,
            taken_by: None,
            taken_at: None,
        }
    }

    /// The capture of `line`, as weir reads it.
    fn read(line: &Line) -> Offer {
        match read_line(&line.line).unwrap() {
            weir_capture::Line::Offer(offer) => offer,
            other => panic!("{other:?}"),
        }
    }

    /// The values `offer` states of the fact [`FACT`].
    fn marked(offer: &Offer) -> Vec<weir_policy::Value> {
        offer.facts.get(FACT).unwrap_or_default().to_vec()
    }

    /// The palette's offer forms a line keyed by its surface and its
    /// delivery, of the source `palette`, at the offer's time, with no title
    /// or link, its own signal the member's ask in the palette, the fact
    /// `new_intent` false, and the offer whole as `offer.json` (offer-intake,
    /// "The capture's record", "The palette's words", "An offer not
    /// marked").
    #[test]
    fn a_palette_offer_forms_its_line() {
        let raw = tempfile::tempdir().unwrap();
        let line = form(&offered(palette_offer()), raw.path()).unwrap();
        assert_eq!(line.key, PALETTE_KEY);
        assert_eq!(line.raw, raw.path().join(PALETTE_KEY));
        let offer = read(&line);
        assert_eq!(offer.key.as_str(), PALETTE_KEY);
        assert_eq!(offer.source, "palette");
        assert_eq!(offer.event_at, "2026-12-15T09:00:00Z");
        assert_eq!(offer.title, None);
        assert_eq!(offer.url, None);
        assert_eq!(offer.raw, ["offer.json"]);
        let excerpt = offer.excerpt.clone().unwrap();
        assert_eq!(excerpt.text, "Globex asked whether exports can run nightly");
        assert_eq!(excerpt.kind, Nature::Ask);
        assert_eq!(excerpt.asserted_by, "member-7f3a");
        assert_eq!(excerpt.assertion, "member-7f3a asks this in the palette.");
        assert_eq!(excerpt.subjects, ["palette"]);
        assert!(excerpt.argues_with.is_empty(), "{:?}", excerpt.argues_with);
        assert_eq!(excerpt.position, "words");
        assert_eq!(marked(&offer), [weir_policy::Value::Bool(false)]);
        let text = fs::read_to_string(line.raw.join(RAW)).unwrap();
        assert!(text.ends_with("}\n"), "{text}");
        let material: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(material, palette_offer().1);
    }

    /// `mcp`'s offer names its client in its assertion, its subject is
    /// `mcp`, and it states `new_intent` true (offer-intake, "Words through
    /// the MCP server", "An offer marked as a new intent").
    #[test]
    fn an_mcp_offer_names_its_client_and_its_mark() {
        let raw = tempfile::tempdir().unwrap();
        let line = form(&offered(mcp_offer()), raw.path()).unwrap();
        assert_eq!(line.key, MCP);
        let offer = read(&line);
        assert_eq!(offer.source, "mcp");
        assert_eq!(offer.event_at, "2026-12-15T09:05:00Z");
        let excerpt = offer.excerpt.clone().unwrap();
        assert_eq!(excerpt.text, "Globex wants orders exported as CSV");
        assert_eq!(
            excerpt.assertion,
            "member-7f3a asks this through Claude Code."
        );
        assert_eq!(excerpt.subjects, ["mcp"]);
        assert_eq!(marked(&offer), [weir_policy::Value::Bool(true)]);
        let text = fs::read_to_string(line.raw.join(RAW)).unwrap();
        let material: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(material, mcp_offer().1);
    }

    /// `mcp`'s offer that names no client asserts the ask through the MCP
    /// server.
    #[test]
    fn an_mcp_offer_with_no_client_names_the_mcp_server() {
        let raw = tempfile::tempdir().unwrap();
        let (name, mut args) = mcp_offer();
        args["client"] = Value::Null;
        let line = form(&offered((name, args)), raw.path()).unwrap();
        let excerpt = read(&line).excerpt.unwrap();
        assert_eq!(
            excerpt.assertion,
            "member-7f3a asks this through the MCP server."
        );
        assert_eq!(excerpt.subjects, ["mcp"]);
    }

    /// The drive `local`'s inbox in `scratch`, its bank the scratch
    /// folder's `bank`.
    fn inbox(scratch: &Scratch) -> Inbox {
        Inbox {
            drive: local(),
            bank: scratch.dir.path().join("bank"),
            state: scratch.dir.path().join("adapters"),
        }
    }

    /// Commits each of `events` to the drive `local`'s store in `scratch`,
    /// one commit each.
    fn commit(scratch: &Scratch, events: &[(String, Value)]) {
        let held = scratch.stores.hold(&local()).unwrap();
        for (name, args) in events {
            held.commit(Event::read(name, args.clone()).unwrap())
                .unwrap();
        }
        held.shut();
    }

    /// The offers that wait taken on deneb, and each refused, with why.
    fn take(scratch: &Scratch) -> (Vec<String>, Vec<(String, String)>) {
        let inbox = inbox(scratch);
        let taker = Taker {
            inbox: &inbox,
            stores: &scratch.stores,
            machine: "deneb",
            limit: None,
        };
        let took = take_waiting(&taker, None).unwrap();
        (took.taken, took.refused)
    }

    /// Each event of the drive `local`'s store, by its name, with its
    /// arguments.
    fn acts(scratch: &Scratch) -> Vec<(String, Value)> {
        let held = scratch.stores.hold(&local()).unwrap();
        let acts = held.acts().unwrap();
        held.shut();
        acts.into_iter()
            .map(|(_, name, args)| (name, args))
            .collect()
    }

    /// The text the store lays at `place`.
    fn laid(scratch: &Scratch, place: &str) -> String {
        let read = scratch.stores.read(&local()).unwrap();
        read.inbox.files().get(place).cloned().unwrap_or_default()
    }

    /// The record of the capture under `key`.
    fn capture_rec(scratch: &Scratch, key: &str) -> String {
        laid(scratch, &format!("inbox/captures/{key}/capture.rec"))
    }

    /// The keys of the offers that wait.
    fn waiting(scratch: &Scratch) -> Vec<String> {
        let read = scratch.stores.read(&local()).unwrap();
        read.waiting()
            .into_iter()
            .map(|offer| offer.key.clone())
            .collect()
    }

    /// Two offers of one delivery, then `mcp`'s, are taken as one capture
    /// of each key, in the store's order, and a second take finds none
    /// waiting and commits nothing (offer-intake, "Two offers taken in the
    /// store's order", "Two offers of one delivery", "A later tick").
    #[test]
    fn each_offer_that_waits_is_taken_once() {
        let scratch = Scratch::new();
        commit(&scratch, &[palette_offer(), palette_offer(), mcp_offer()]);
        let (taken, errors) = take(&scratch);
        assert_eq!(taken, [PALETTE_KEY, MCP]);
        assert!(errors.is_empty(), "{errors:?}");
        let names = [
            "v1.CaptureOffered",
            "v1.CaptureOffered",
            "v1.CaptureOffered",
            "v1.CaptureTaken",
            "v1.CaptureTaken",
        ];
        assert_eq!(scratch.events(), names);
        assert!(waiting(&scratch).is_empty(), "{:?}", waiting(&scratch));
        let (again, errors) = take(&scratch);
        assert!(again.is_empty(), "{again:?}");
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(scratch.events(), names);
    }

    /// The palette's offer is taken as one `v1.CaptureTaken` of its key by
    /// deneb, with no adapter, join, wait or answer, its capture of the
    /// source `palette` at the offer's time, come in through the intake on
    /// deneb, with no title or link, and its one signal unmoved (offer-intake,
    /// "The take's event", "The capture's record", "The palette's words").
    #[test]
    fn the_take_is_one_event_of_the_host_with_no_adapter() {
        let scratch = Scratch::new();
        commit(&scratch, &[palette_offer()]);
        take(&scratch);
        let acts = acts(&scratch);
        let [(offered, _), (name, args)] = acts.as_slice() else {
            panic!("two events: {acts:?}");
        };
        assert_eq!(offered, "v1.CaptureOffered");
        assert_eq!(name, "v1.CaptureTaken");
        assert_eq!(args["key"], PALETTE_KEY);
        assert_eq!(args["host"], "deneb");
        for field in ["adapter", "join", "wait", "answers"] {
            assert_eq!(args[field], Value::Null, "{field}: {args}");
        }
        let record = capture_rec(&scratch, PALETTE_KEY);
        for line in [
            "source: palette\n",
            "event_at: 2026-12-15T09:00:00Z\n",
            "came_in: intake\n",
            "machine: deneb\n",
        ] {
            assert!(record.contains(line), "{line:?} in {record}");
        }
        assert!(!record.contains("\ntitle:"), "{record}");
        assert!(!record.contains("\nurl:"), "{record}");
        let read = scratch.stores.read(&local()).unwrap();
        let unmoved: Vec<String> = read
            .inbox
            .unmoved()
            .iter()
            .map(|unmoved| unmoved.signal.signal.to_string())
            .collect();
        assert_eq!(unmoved, [format!("{PALETTE_KEY}#1")]);
        let signals = laid(
            &scratch,
            &format!("inbox/captures/{PALETTE_KEY}/signals.rec"),
        );
        for line in [
            "kind: ask\n",
            "asserted_by: member-7f3a\n",
            "assertion: member-7f3a asks this in the palette.\n",
            "position: words\n",
        ] {
            assert!(signals.contains(line), "{line:?} in {signals}");
        }
    }

    /// `mcp`'s offer, marked, states `new_intent` true, and the palette's,
    /// not marked, states it false (offer-intake, "An offer marked as a new
    /// intent", "An offer not marked").
    #[test]
    fn an_offer_marked_as_a_new_intent_states_the_fact() {
        let scratch = Scratch::new();
        commit(&scratch, &[palette_offer(), mcp_offer()]);
        take(&scratch);
        let mcp = capture_rec(&scratch, MCP);
        assert!(mcp.contains("fact: new_intent true\n"), "{mcp}");
        let palette = capture_rec(&scratch, PALETTE_KEY);
        assert!(palette.contains("fact: new_intent false\n"), "{palette}");
    }

    /// The palette's offer is banked on the host that took it, whole, as
    /// `offer.json` under its key, and the capture's pointer names the host
    /// (offer-intake, "The offer banked").
    #[test]
    fn the_offer_is_banked_as_offer_json() {
        let scratch = Scratch::new();
        commit(&scratch, &[palette_offer()]);
        take(&scratch);
        let banked = scratch.dir.path().join("bank").join(PALETTE_KEY).join(RAW);
        let text = fs::read_to_string(&banked).unwrap();
        let material: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(material, palette_offer().1);
        let record = capture_rec(&scratch, PALETTE_KEY);
        let pointer = format!("pointer: deneb:{}\n", banked.parent().unwrap().display());
        assert!(record.contains(&pointer), "{pointer:?} in {record}");
        let (_, args) = &acts(&scratch)[1];
        assert!(!args.to_string().contains("\"delivery\""), "{args}");
    }

    /// A rule that matches the source `palette` gathers the palette's
    /// capture: its take names the join of its own signal into the rule's
    /// item, and the inbox's moves record the move by the rule
    /// (offer-intake, "A rule gathers an offer's capture").
    #[test]
    fn a_rule_gathers_an_offers_capture() {
        let scratch = Scratch::new();
        let settings = r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "palette-asks"
match = { source = "palette" }
kind = "design"
repository = "~/Code/millpond"
priority = "normal"
window = "*/10 * * * *"
"#;
        let held = scratch.stores.hold(&local()).unwrap();
        crate::settings::record(&held, "local", settings, "deneb", "2026-12-15T08:00:00Z").unwrap();
        held.shut();
        commit(&scratch, &[palette_offer()]);
        let (taken, errors) = take(&scratch);
        assert_eq!(taken, [PALETTE_KEY]);
        assert!(errors.is_empty(), "{errors:?}");
        let acts = acts(&scratch);
        let (name, args) = acts.last().unwrap();
        assert_eq!(name, "v1.CaptureTaken");
        let join = &args["join"];
        assert_eq!(join["signal"], format!("{PALETTE_KEY}#1"));
        assert_eq!(join["rule"], "palette-asks");
        let item = join["window"].as_str().unwrap();
        assert!(item.starts_with("palette-asks-"), "{item}");
        let moves = laid(&scratch, "inbox/moves/moves.rec");
        assert!(
            moves.contains(&format!("signal: {PALETTE_KEY}#1\n")),
            "{moves}"
        );
        assert!(moves.contains("rule:palette-asks"), "{moves}");
        let read = scratch.stores.read(&local()).unwrap();
        assert_eq!(read.inbox.item_signals(item).len(), 1);
    }

    /// The palette's offer, then deneb's import of its key: no offer waits,
    /// and a take takes none and commits nothing (offer-intake, "A delivery
    /// makes one capture"; drive-store, "An offer whose key an import
    /// holds"; 9, 10).
    #[test]
    fn an_offer_an_import_holds_is_not_taken() {
        let scratch = Scratch::new();
        let import = Host::new("deneb").import(PALETTE_KEY, "2026-12-15T09:10:00Z");
        commit(&scratch, &[palette_offer(), import]);
        let (taken, errors) = take(&scratch);
        assert!(taken.is_empty(), "{taken:?}");
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(
            scratch.events(),
            ["v1.CaptureOffered", "v1.CapturesImported"]
        );
        assert!(waiting(&scratch).is_empty(), "{:?}", waiting(&scratch));
    }

    /// deneb's take of sluice 0.97.0, the palette's offer, then vega's
    /// import of sluice 0.97.0 and the palette's key, which the read passes
    /// over: the offer still waits, and a take takes it as the inbox's one
    /// capture of its key (drive-store, "An import that the read passes
    /// over").
    #[test]
    fn an_offer_a_passed_over_import_names_is_taken() {
        let scratch = Scratch::new();
        let release = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
        let import = Host::new("vega").import_keys(&[KEY, PALETTE_KEY], "2026-12-15T09:10:00Z");
        commit(&scratch, &[release, palette_offer(), import]);
        assert_eq!(waiting(&scratch), [PALETTE_KEY]);
        let (taken, errors) = take(&scratch);
        assert_eq!(taken, [PALETTE_KEY]);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(waiting(&scratch).is_empty(), "{:?}", waiting(&scratch));
        assert!(capture_rec(&scratch, PALETTE_KEY).contains("source: palette\n"));
    }

    /// An offer whose raw material the bank cannot hold is named in the
    /// errors with why, commits nothing and still waits, and the next offer
    /// is taken (offer-intake, "A bank the host cannot write").
    #[test]
    fn a_refused_offer_waits_and_the_next_is_taken() {
        let scratch = Scratch::new();
        let bank = scratch.dir.path().join("bank");
        fs::create_dir_all(&bank).unwrap();
        fs::write(bank.join("palette"), "not a folder").unwrap();
        commit(&scratch, &[palette_offer(), mcp_offer()]);
        let (taken, errors) = take(&scratch);
        assert_eq!(taken, [MCP]);
        let [(key, error)] = errors.as_slice() else {
            panic!("one error: {errors:?}");
        };
        assert_eq!(key, PALETTE_KEY);
        assert!(error.contains("bank"), "{error}");
        assert_eq!(
            scratch.events(),
            ["v1.CaptureOffered", "v1.CaptureOffered", "v1.CaptureTaken"]
        );
        assert_eq!(waiting(&scratch), [PALETTE_KEY]);
        assert_eq!(acts(&scratch)[2].1["key"], MCP);
    }
}
