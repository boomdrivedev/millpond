//! What an inbox's records say of its items and signals, read at one head
//! of the drive's store, as JSON a program reads. Nothing here writes, runs an adapter or
//! reaches a source.
//!
//! [`new_intents`] gives each capture that a member marked as a new intent
//! as one intent for curation to propose, with its unmoved signals
//! (intent-marks-a-capture-as-a-new-intent). The mark is the capture's
//! stated fact [`FACT`], never read from its words or its source, so a
//! capture of any source that states it is read alike
//! (every-source-reaches-the-inbox-as-a-capture). The listing moves
//! nothing and starts no work: a capture whose signals all stand moved, a
//! rule's move among them, is in none (35, 129).

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde_json::{json, Value};
use weir_capture::SignalId;
use weir_resident::store::DriveId;
use weir_signals::{InboxAt, MadeBy, Outcome};

use crate::offers::FACT;
use crate::settings::Settings;
use crate::starts;
use crate::state;
use crate::store::kept::Kept;
use crate::store::open::Stores;
use crate::store::read::Read;

/// `millpond items`: the items of the drive `kept` as [`answer`] gives
/// them, its store read once and never waited on, and none where this host
/// keeps no store of it yet.
pub fn items(stores: &Stores, kept: &Kept) -> Result<Value, String> {
    let read = stores.read_kept(kept)?;
    let began = state::began(&stores.adapters(&kept.drive));
    Ok(answer(&kept.drive, &read, began))
}

/// The drive `drive`, the [`listing`] of the inbox that `read` holds and
/// its [`new_intents`], on a host that began to start its work at `began`.
pub fn answer(drive: &DriveId, read: &Read, began: Option<Timestamp>) -> Value {
    json!({
        "drive": drive.as_str(),
        "items": listing(read, began),
        "new_intents": new_intents(&read.inbox),
    })
}

/// Each capture marked as a new intent, as one intent for curation to
/// propose: each capture whose stated fact [`FACT`] holds `true` and that
/// holds a signal with no standing move. Each entry gives the capture's
/// key, its source, its event time and each of its unmoved signals, with
/// who asserted it and its excerpt. The entries are ordered by event time,
/// compared as instants, the oldest first, then by key (42).
pub fn new_intents(inbox: &InboxAt) -> Value {
    let marked = weir_policy::Value::Bool(true);
    let mut entries: BTreeMap<String, (Option<Timestamp>, Value)> = BTreeMap::new();
    for unmoved in inbox.unmoved() {
        let signal = unmoved.signal;
        let Some(capture) = inbox.capture(&signal.signal.key) else {
            continue;
        };
        if !capture
            .facts
            .get(FACT)
            .is_some_and(|values| values.contains(&marked))
        {
            continue;
        }
        let (_, entry) = entries.entry(capture.key.to_string()).or_insert_with(|| {
            (
                capture.event_at.parse().ok(),
                json!({
                    "capture": capture.key.to_string(),
                    "source": capture.source,
                    "event_at": capture.event_at,
                    "signals": [],
                }),
            )
        });
        if let Some(signals) = entry["signals"].as_array_mut() {
            signals.push(json!({
                "signal": signal.signal.to_string(),
                "asserted_by": signal.asserted_by,
                "excerpt": signal.excerpt,
            }));
        }
    }
    let mut entries: Vec<(Option<Timestamp>, String, Value)> = entries
        .into_iter()
        .map(|(key, (at, entry))| (at, key, entry))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Value::Array(entries.into_iter().map(|(_, _, entry)| entry).collect())
}

/// Every item's name, as the layout places its record.
pub fn names(inbox: &InboxAt) -> Vec<String> {
    inbox
        .files()
        .keys()
        .filter_map(|path| {
            path.strip_prefix("inbox/items/")?
                .strip_suffix("/item.rec")
                .map(str::to_string)
        })
        .collect()
}

/// The item's signals in the order of their captures' event times, compared
/// as instants, then of their names, which is the order that weir's close
/// writes their excerpts in.
pub fn by_time(inbox: &InboxAt, item: &str) -> Vec<SignalId> {
    let mut signals: Vec<(Option<Timestamp>, &SignalId)> = inbox
        .item_signals(item)
        .into_iter()
        .filter_map(|id| Some((inbox.capture(&id.key)?.event_at.parse().ok(), id)))
        .collect();
    signals.sort();
    signals.into_iter().map(|(_, id)| id.clone()).collect()
}

/// The stated facts of each of `signals`' captures, one entry per signal in
/// the order given: the parameters that a rule's send hands its place, for
/// the kind's stages to read.
pub fn params(inbox: &InboxAt, signals: &[SignalId]) -> Value {
    Value::Array(
        signals
            .iter()
            .filter_map(|id| Some(inbox.capture(&id.key)?.facts.to_json()))
            .collect(),
    )
}

/// The excerpts of `signals` in the order given, each after a blank line from
/// the one before, as weir's close joins those of an item: the brief that a
/// rule's send hands its place.
pub fn excerpts(inbox: &InboxAt, signals: &[SignalId]) -> String {
    signals
        .iter()
        .filter_map(|id| Some(inbox.signal(id)?.excerpt.as_str()))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The item `name` as a listing gives it: its rule and priority, whether
/// closed, its signals, weight, brief and sends with what became of each,
/// and, for a closed item of a rule that names a kind, what is still to come
/// under `settings`, as [`starts::to_come`] gives it.
fn item_json(inbox: &InboxAt, settings: Option<&Settings>, name: &str) -> Option<Value> {
    let at = inbox.item(name)?;
    let signals: Vec<String> = inbox
        .item_signals(name)
        .iter()
        .map(|id| id.to_string())
        .collect();
    let weight = inbox.weight(name).map(|weight| {
        json!({
            "signals": weight.signals,
            "sources": weight.sources,
            "earliest": weight.earliest,
            "latest": weight.latest,
        })
    });
    let mut settled: BTreeMap<(String, String), String> = BTreeMap::new();
    for record in at.sends.iter().filter(|record| !record.is_send()) {
        settled.insert(
            (record.target.clone(), record.sent_at.clone()),
            record.outcome.to_string(),
        );
    }
    let sends: Vec<Value> = at
        .sends
        .iter()
        .filter(|record| record.is_send())
        .map(|record| {
            let outcome = settled
                .get(&(record.target.clone(), record.sent_at.clone()))
                .cloned()
                .unwrap_or_else(|| Outcome::Open.to_string());
            json!({
                "target": record.target,
                "sent_at": record.sent_at,
                "outcome": outcome,
            })
        })
        .collect();
    let mut listed = json!({
        "item": name,
        "rule": at.item.rule,
        "priority": at.item.priority.map(|p| p.as_str()),
        "named_by": at.item.named_by,
        "named_at": at.item.named_at,
        "closed_at": at.item.closed_at,
        "state": if at.is_sent() { "sent" } else { "proposed" },
        "signals": signals,
        "weight": weight,
        "brief": at.brief,
        "sends": sends,
    });
    if let Some(to_come) = settings.and_then(|settings| starts::to_come(inbox, settings, name)) {
        listed["offered_to"] = json!(to_come.offered_to);
        listed["owed"] = json!(to_come.owed);
    }
    Some(listed)
}

/// Every item with signals, or made from a conclusion, as a listing gives
/// it; an item left with no signals is left out, and no other item may
/// take its name. Settings that are refused start nothing, so they leave out
/// what is still to come.
fn listing(read: &Read, began: Option<Timestamp>) -> Value {
    let inbox = &read.inbox;
    let settings = starts::settings_here(read, began).ok();
    Value::Array(
        names(inbox)
            .iter()
            .filter(|name| {
                !inbox.item_signals(name).is_empty()
                    || inbox
                        .item(name)
                        .is_some_and(|at| matches!(at.item.made_by, MadeBy::Conclusion(_)))
            })
            .filter_map(|name| item_json(inbox, settings.as_ref(), name))
            .collect(),
    )
}

/// The count and the oldest event time of unmoved signals by source.
pub fn unmoved(inbox: &InboxAt) -> Value {
    let mut by_source: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for unmoved in inbox.unmoved() {
        let source = inbox
            .capture(&unmoved.signal.signal.key)
            .map(|capture| capture.source.clone())
            .unwrap_or_default();
        let entry = by_source
            .entry(source)
            .or_insert((0, unmoved.event_at.to_string()));
        entry.0 += 1;
        let older = match (
            unmoved.event_at.parse::<Timestamp>(),
            entry.1.parse::<Timestamp>(),
        ) {
            (Ok(this), Ok(oldest)) => this < oldest,
            _ => false,
        };
        if older {
            entry.1 = unmoved.event_at.to_string();
        }
    }
    Value::Object(
        by_source
            .into_iter()
            .map(|(source, (count, oldest))| (source, json!({"count": count, "oldest": oldest})))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::Event;
    use crate::store::drive::local;
    use crate::store::fixture::{Host, FAMILY, ITEM, KEY, MCP};
    use crate::store::Scratch;

    /// The key of the palette's offer of `dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24`.
    const MARKED: &str = "palette/dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24";

    /// The key of the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`.
    const UNMARKED: &str = "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85";

    /// The key of the palette's offer of `dlv-9d4f2b6a8c1e3f5a7b9d0c2e4f6a8b31`.
    const NAMED: &str = "palette/dlv-9d4f2b6a8c1e3f5a7b9d0c2e4f6a8b31";

    /// The rule `marked`, which matches the stated fact `new_intent` that
    /// is `true`.
    const MARKED_RULE: &str = r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "marked"
match = { new_intent = true }
kind = "design"
repository = "~/Code/millpond"
priority = "normal"
window = "*/10 * * * *"
"#;

    /// The capture of `member-7f3a`'s words `words` under `key`, of the
    /// source that is its surface, at `at`, stating `new_intent` as `mark`,
    /// as a tick forms an offer's line.
    fn offer_line(key: &str, words: &str, mark: bool, at: &str) -> String {
        let surface = key.split('/').next().unwrap();
        json!({"capture": {
            "key": key,
            "source": surface,
            "event_at": at,
            "excerpt": {
                "text": words,
                "kind": "ask",
                "asserted_by": "member-7f3a",
                "assertion": "member-7f3a asks this.",
                "subjects": [surface],
                "argues_with": [],
                "position": "words",
            },
            "facts": {FACT: mark},
        }})
        .to_string()
    }

    /// `mcp`'s offer, marked, at 09:05.
    fn mcp_line() -> String {
        offer_line(
            MCP,
            "Globex wants orders exported as CSV",
            true,
            "2026-12-15T09:05:00Z",
        )
    }

    /// The drive `local`, whose store this host keeps.
    fn stored() -> Kept {
        Kept {
            drive: local(),
            stored: true,
        }
    }

    /// Takes each of `lines` on deneb, with the policy `policy` where one
    /// is given, into the drive `local`'s store of `scratch`, one commit
    /// each, and gives `millpond items`' answer.
    fn taken(scratch: &Scratch, lines: &[String], policy: Option<&str>) -> Value {
        let mut deneb = Host::new("deneb");
        let held = scratch.stores.hold(&local()).unwrap();
        for line in lines {
            let (name, args) = deneb.take_line(line, policy, "2026-12-15T09:20:00Z");
            held.commit(Event::read(&name, args).unwrap()).unwrap();
        }
        held.shut();
        items(&scratch.stores, &stored()).unwrap()
    }

    /// The captures that `answer`'s `new_intents` names, in its order.
    fn named(answer: &Value) -> Vec<&str> {
        answer["new_intents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["capture"].as_str().unwrap())
            .collect()
    }

    /// `mcp`'s offer, marked, is one new intent: its capture, its source,
    /// its event time and its one unmoved signal, asserted by the member,
    /// its excerpt the words; and the answer commits nothing (new-intents,
    /// "A marked offer taken", "Items asked").
    #[test]
    fn a_marked_capture_is_one_new_intent() {
        let scratch = Scratch::new();
        let answer = taken(&scratch, &[mcp_line()], None);
        assert_eq!(answer["items"], json!([]), "{answer}");
        assert_eq!(
            answer["new_intents"],
            json!([{
                "capture": MCP,
                "source": "mcp",
                "event_at": "2026-12-15T09:05:00Z",
                "signals": [{
                    "signal": format!("{MCP}#1"),
                    "asserted_by": "member-7f3a",
                    "excerpt": "Globex wants orders exported as CSV",
                }],
            }])
        );
        assert_eq!(scratch.events(), ["v1.CaptureTaken"]);
    }

    /// Two marked captures are listed by their event times, the oldest
    /// first, whatever the order they were taken in (new-intents, "Two
    /// marked offers"; 42).
    #[test]
    fn new_intents_are_listed_oldest_first() {
        let scratch = Scratch::new();
        let earlier = offer_line(
            MARKED,
            "Exports run nightly for every customer",
            true,
            "2026-12-15T08:30:00Z",
        );
        let answer = taken(&scratch, &[mcp_line(), earlier], None);
        assert_eq!(named(&answer), [MARKED, MCP]);
    }

    /// A capture that states `new_intent` false is no new intent, whatever
    /// its words say, and its signal stays unmoved (new-intents, "An offer
    /// not marked", "Words that name an intent").
    #[test]
    fn an_unmarked_capture_is_no_new_intent() {
        let scratch = Scratch::new();
        let lines = [
            offer_line(
                UNMARKED,
                "Globex asked whether exports can run nightly",
                false,
                "2026-12-15T09:00:00Z",
            ),
            offer_line(
                NAMED,
                "/intent Exports run nightly",
                false,
                "2026-12-15T09:10:00Z",
            ),
        ];
        let answer = taken(&scratch, &lines, None);
        assert_eq!(answer["new_intents"], json!([]), "{answer}");
        let read = scratch.stores.read(&local()).unwrap();
        assert_eq!(
            unmoved(&read.inbox)["palette"]["count"],
            2,
            "{}",
            unmoved(&read.inbox)
        );
    }

    /// A release, whose capture states no `new_intent`, is no new intent
    /// (new-intents, "A release", "An inbox with no marked capture").
    #[test]
    fn a_capture_with_no_mark_is_no_new_intent() {
        let scratch = Scratch::new();
        let release = crate::store::fixture::line("sluice", "0.97.0");
        let answer = taken(&scratch, &[release], None);
        assert_eq!(answer["new_intents"], json!([]), "{answer}");
        let read = scratch.stores.read(&local()).unwrap();
        let capture = read
            .inbox
            .capture(&weir_capture::Key::parse(KEY).unwrap())
            .unwrap();
        assert_eq!(capture.facts.get(FACT), None);
    }

    /// A rule that matches the mark joins the marked capture's signal into
    /// its item at the take: `items` lists that item with that signal, and
    /// the capture is no new intent (new-intents, "A keeper's rule that
    /// matches the mark"; 35, 129).
    #[test]
    fn a_moved_signal_is_no_new_intent() {
        let scratch = Scratch::new();
        let answer = taken(&scratch, &[mcp_line()], Some(MARKED_RULE));
        let items = answer["items"].as_array().unwrap();
        let [item] = items.as_slice() else {
            panic!("one item: {answer}");
        };
        assert_eq!(item["rule"], "marked", "{answer}");
        assert_eq!(item["signals"], json!([format!("{MCP}#1")]), "{answer}");
        assert_eq!(answer["new_intents"], json!([]), "{answer}");
    }

    /// A drive that this host keeps no store of yet lists nothing, and the
    /// listing makes nothing (drive-store, "A listed drive with no store
    /// yet").
    #[test]
    fn a_drive_with_no_store_lists_nothing() {
        let scratch = Scratch::new();
        let kept = Kept {
            drive: DriveId::new("d1").unwrap(),
            stored: false,
        };
        assert_eq!(
            items(&scratch.stores, &kept).unwrap(),
            json!({"drive": "d1", "items": [], "new_intents": []})
        );
        assert!(!scratch.stores.state.exists(), "items made a folder");
    }

    #[test]
    fn the_answer_names_the_drive_and_lists_its_items() {
        let scratch = Scratch::new();
        let (name, args) =
            Host::new("deneb").take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
        let held = scratch.stores.hold(&local()).unwrap();
        held.commit(Event::read(&name, args).unwrap()).unwrap();
        held.shut();
        let answer = items(&scratch.stores, &stored()).unwrap();
        assert_eq!(answer["drive"], "local");
        let listed: Vec<&str> = answer["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["item"].as_str().unwrap())
            .collect();
        assert_eq!(listed, [ITEM]);
        assert_eq!(
            scratch.events(),
            ["v1.CaptureTaken"],
            "items committed an event"
        );
    }
}
