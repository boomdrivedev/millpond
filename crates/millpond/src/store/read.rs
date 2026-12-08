//! The inbox read from the drive's store: each event's records laid in the
//! store's order, passing over an event, or part of one, whose act the
//! inbox laid before it already settles, and the whole read by weir's read
//! (millponds-inbox-is-weirs-records-laid-in-its-stores-order).

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::Value;
use weir_resident::store::OpenStore;
use weir_signals::{InboxAt, Place};

use super::open::acts;

/// The newest settings the store records: their text whole, the host that
/// recorded them and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub text: String,
    pub host: String,
    pub at: String,
}

/// An event, or part of one, that the read passed over: its sequence in
/// the store, its name, the host that made it, what it names and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PassedOver {
    pub seq: u64,
    pub event: String,
    pub host: String,
    pub names: String,
    pub why: String,
}

/// The inbox at the head of the host's copy of the store, the settings
/// recorded there, and each event the read passed over.
#[derive(Clone, Debug)]
pub struct Read {
    pub inbox: InboxAt,
    pub settings: Option<Recorded>,
    pub passed_over: Vec<PassedOver>,
}

/// Whether weir appends to the file at `place`: `moves.rec`, a batch's file
/// and `sends.rec`, whose records never change once written.
pub fn appends(place: &Place) -> bool {
    matches!(place, Place::Moves | Place::Batch(_) | Place::Sends(_))
}

/// What the read has laid so far, and what it knows of it.
#[derive(Default)]
struct Laid {
    files: BTreeMap<String, String>,
    closed: BTreeSet<String>,
    sent: BTreeSet<String>,
    landed: BTreeSet<(String, i64)>,
    passed_over: Vec<PassedOver>,
}

impl Laid {
    /// Lays each of `records` by its place but those of `leave`: after the
    /// place's text where weir appends there, and in place of it
    /// elsewhere.
    fn lay(&mut self, records: &Value, leave: &[String]) {
        for record in records.as_array().into_iter().flatten() {
            let place = text(record, "place");
            if leave.contains(&place) {
                continue;
            }
            let records = text(record, "text");
            let append = matches!(Place::of(&place), Some(Ok(at)) if appends(&at));
            if append {
                append_records(self.files.entry(place).or_default(), &records);
            } else {
                self.files.insert(place, records);
            }
        }
    }

    /// Whether the capture under `key` is laid.
    fn holds(&self, key: &str) -> bool {
        self.files
            .contains_key(&format!("inbox/captures/{key}/capture.rec"))
    }

    /// Whether the record of the item `item` is laid.
    fn has_item(&self, item: &str) -> bool {
        self.files.contains_key(&item_path(item))
    }
}

/// Appends `added` after the records of `whole` as weir appends: a blank
/// line between the two, and none before the first record of a file. Two
/// hosts' records of one place, each the first of its own copy, are laid
/// one after the other so.
fn append_records(whole: &mut String, added: &str) {
    let added = added.trim_start_matches('\n');
    if added.is_empty() {
        return;
    }
    if !whole.is_empty() {
        if !whole.ends_with('\n') {
            whole.push('\n');
        }
        whole.push('\n');
    }
    whole.push_str(added);
}

/// The place of the record of the item `item`.
fn item_path(item: &str) -> String {
    Place::Item(item.to_string()).path()
}

/// Whether `records` lays the place `place`.
fn lays(records: &Value, place: &str) -> bool {
    records
        .as_array()
        .into_iter()
        .flatten()
        .any(|record| record["place"] == place)
}

/// The inbox and the settings that `acts`, each event's sequence, name and
/// arguments in the store's order, lay: each event's records laid by their
/// place, passing over an event, or part of one, whose act the inbox laid
/// before it already settles, each kept with why; the newest settings
/// recorded; and the whole read by weir's read, which refuses naming the
/// place and why.
pub fn lay(acts: &[(u64, String, Value)]) -> Result<Read, String> {
    let mut laid = Laid::default();
    let mut settings = None;
    for (seq, name, args) in acts {
        let records = &args["records"];
        let passed = |names: String, why: String| laid_passed(*seq, name, args, names, why);
        match name.as_str() {
            "v1.SettingsSet" => {
                settings = Some(Recorded {
                    text: text(args, "text"),
                    host: text(args, "host"),
                    at: text(args, "at"),
                });
            }
            "v1.CaptureTaken" => {
                let key = text(args, "key");
                if laid.holds(&key) {
                    let over = passed(key, "its key is held".into());
                    laid.passed_over.push(over);
                    continue;
                }
                let mut leave = Vec::new();
                if let Value::Object(join) = &args["join"] {
                    let item = join["item"].as_str().unwrap_or_default().to_string();
                    let signal = join["signal"].as_str().unwrap_or_default();
                    if laid.closed.contains(&item) {
                        leave.push(Place::Moves.path());
                        leave.push(item_path(&item));
                        let over = passed(
                            format!("the join of {signal} into {item}"),
                            format!("its item {item} is closed"),
                        );
                        laid.passed_over.push(over);
                    } else if laid.has_item(&item) && lays(records, &item_path(&item)) {
                        leave.push(item_path(&item));
                        let over = passed(
                            format!("the record of the item {item}"),
                            "the item's record is laid already".into(),
                        );
                        laid.passed_over.push(over);
                    }
                }
                laid.lay(records, &leave);
            }
            "v1.CapturesImported" => {
                let keys: Vec<String> = args["keys"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect();
                if let Some(held) = keys.iter().find(|key| laid.holds(key)) {
                    let over = passed(keys.join(", "), format!("its key {held} is held"));
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
            }
            "v1.ItemClosed" => {
                let item = text(args, "item");
                if laid.closed.contains(&item) {
                    let over = passed(item, "the item is closed".into());
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
                laid.closed.insert(item);
            }
            "v1.ItemSent" => {
                let item = text(args, "item");
                let send = args["send"].as_i64().unwrap_or_default();
                if laid.sent.contains(&item) {
                    let over = passed(
                        format!("{item}'s send {send}"),
                        "the item holds a send".into(),
                    );
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
                laid.sent.insert(item);
            }
            "v1.SendLanded" => {
                let item = text(args, "item");
                let send = args["send"].as_i64().unwrap_or_default();
                if laid.landed.contains(&(item.clone(), send)) {
                    let over = passed(
                        format!("{item}'s send {send}"),
                        "the send holds a landing".into(),
                    );
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
                laid.landed.insert((item, send));
            }
            _ => {
                let over = passed(String::new(), "millpond reads no such event".into());
                laid.passed_over.push(over);
            }
        }
    }
    let inbox = InboxAt::read(&laid.files)
        .map_err(|error| format!("the inbox read from the store is refused: {error}"))?;
    Ok(Read {
        inbox,
        settings,
        passed_over: laid.passed_over,
    })
}

/// The event `name` at `seq`, made by the host its arguments name, passed
/// over: what it names and why.
fn laid_passed(seq: u64, name: &str, args: &Value, names: String, why: String) -> PassedOver {
    PassedOver {
        seq,
        event: name.to_string(),
        host: text(args, "host"),
        names,
        why,
    }
}

/// The field `field` of `value` as text, empty where it holds none: the
/// store's check holds each event to its schema before it is committed.
fn text(value: &Value, field: &str) -> String {
    value[field].as_str().unwrap_or_default().to_string()
}

/// The inbox and the settings at the head of the host's copy of `store`.
pub fn read(store: &OpenStore) -> Result<Read, String> {
    lay(&acts(store)?)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;
    use serde_json::json;
    use weir_capture::Key;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::events::Event;
    use crate::store::drive::local;
    use crate::store::fixture::{Host, FAMILY, ITEM, KEY};
    use crate::store::open::{self, tests::opened};

    /// Commits each event to `store` in the order given, one commit each.
    async fn commit_all(store: &OpenStore, events: &[&(String, Value)]) {
        for (name, args) in events {
            let input = Event::read(name, args.clone()).unwrap().input().unwrap();
            store.commit(vec![input]).await.unwrap();
        }
    }

    /// What the read passed over, as (event, host, why).
    fn passed(read: &Read) -> Vec<(String, String, String)> {
        read.passed_over
            .iter()
            .map(|over| (over.event.clone(), over.host.clone(), over.why.clone()))
            .collect()
    }

    #[test]
    fn a_capture_of_a_held_key_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let first = deneb.take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let second = vega.take("sluice", "0.97.0", None, "2026-11-19T10:04:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&first, &second]).await;
            let read = read(&store).unwrap();
            let capture = read.inbox.capture(&Key::parse(KEY).unwrap()).unwrap();
            assert_eq!(capture.machine, "deneb");
            assert_eq!(
                passed(&read),
                [(
                    "v1.CaptureTaken".into(),
                    "vega".into(),
                    "its key is held".into()
                )]
            );
            assert_eq!(read.passed_over[0].names, KEY);
            assert_eq!(read.passed_over[0].seq, 2);
        });
    }

    #[test]
    fn a_join_brought_after_its_items_close_lays_the_capture_alone() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            let late = vega.take("flume", "0.30.0", Some(FAMILY), "2026-11-19T10:06:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &close, &late]).await;
            let read = read(&store).unwrap();
            let flume = "release/github/boomdrivedev/flume/0.30.0";
            assert!(read.inbox.holds(&Key::parse(flume).unwrap()));
            let unmoved: Vec<String> = read
                .inbox
                .unmoved()
                .iter()
                .map(|unmoved| unmoved.signal.signal.to_string())
                .collect();
            assert_eq!(unmoved, [format!("{flume}#1")]);
            assert_eq!(
                read.inbox.item_signals(ITEM).len(),
                1,
                "{:?}",
                read.inbox.item_signals(ITEM)
            );
            assert_eq!(
                passed(&read),
                [(
                    "v1.CaptureTaken".into(),
                    "vega".into(),
                    format!("its item {ITEM} is closed")
                )]
            );
        });
    }

    #[test]
    fn one_item_made_on_two_hosts_keeps_the_first_record() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let first = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let second = vega.take("flume", "0.30.0", Some(FAMILY), "2026-11-19T10:05:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&first, &second]).await;
            let read = read(&store).unwrap();
            let item = read.inbox.item(ITEM).unwrap();
            assert_eq!(item.item.named_at, "2026-11-19T10:03:00Z");
            assert_eq!(read.inbox.item_signals(ITEM).len(), 2);
            assert_eq!(
                passed(&read),
                [(
                    "v1.CaptureTaken".into(),
                    "vega".into(),
                    "the item's record is laid already".into()
                )]
            );
        });
    }

    #[test]
    fn an_import_of_a_held_key_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let take = deneb.take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let import = vega.import(KEY, "2026-11-19T10:04:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &import]).await;
            let read = read(&store).unwrap();
            assert_eq!(
                read.inbox
                    .capture(&Key::parse(KEY).unwrap())
                    .unwrap()
                    .machine,
                "deneb"
            );
            assert_eq!(
                passed(&read),
                [(
                    "v1.CapturesImported".into(),
                    "vega".into(),
                    format!("its key {KEY} is held")
                )]
            );
        });
    }

    #[test]
    fn a_close_of_a_closed_item_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            vega.sees(&take);
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            let again = vega.close(ITEM, "family", "2026-11-19T10:10:45Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &close, &again]).await;
            let read = read(&store).unwrap();
            let item = read.inbox.item(ITEM).unwrap();
            assert_eq!(item.item.closed_at.as_deref(), Some("2026-11-19T10:10:30Z"));
            assert_eq!(
                passed(&read),
                [(
                    "v1.ItemClosed".into(),
                    "vega".into(),
                    "the item is closed".into()
                )]
            );
        });
    }

    #[test]
    fn a_second_send_of_an_item_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            vega.sees(&take);
            vega.sees(&close);
            let send = deneb.send(ITEM, 1, "place:update:first:~/a", "2026-11-19T10:11:00Z");
            let again = vega.send(ITEM, 1, "place:update:other:~/a", "2026-11-19T10:11:05Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &close, &send, &again]).await;
            let read = read(&store).unwrap();
            let sends = &read.inbox.item(ITEM).unwrap().sends;
            assert_eq!(sends.len(), 1, "{sends:?}");
            assert_eq!(sends[0].target, "place:update:first:~/a");
            assert_eq!(
                passed(&read),
                [(
                    "v1.ItemSent".into(),
                    "vega".into(),
                    "the item holds a send".into()
                )]
            );
        });
    }

    #[test]
    fn a_second_landing_of_a_send_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let target = "place:update:first:~/a";
            let sent_at = "2026-11-19T10:11:00Z";
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            let send = deneb.send(ITEM, 1, target, sent_at);
            for event in [&take, &close, &send] {
                vega.sees(event);
            }
            let land = deneb.land(ITEM, 1, target, sent_at, "main", "abc1234");
            let again = vega.land(ITEM, 1, target, sent_at, "main", "def5678");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &close, &send, &land, &again]).await;
            let read = read(&store).unwrap();
            let sends = &read.inbox.item(ITEM).unwrap().sends;
            assert_eq!(sends.len(), 2, "{sends:?}");
            assert_eq!(sends[1].outcome.to_string(), "landing main abc1234");
            assert_eq!(
                passed(&read),
                [(
                    "v1.SendLanded".into(),
                    "vega".into(),
                    "the send holds a landing".into()
                )]
            );
        });
    }

    #[test]
    fn records_weirs_read_refuses_refuse_the_read_naming_their_place() {
        kit::run(Setup::default(), |kit| async move {
            let place = format!("inbox/captures/{KEY}/capture.rec");
            let event = (
                "v1.CaptureTaken".to_string(),
                json!({
                    "key": KEY, "host": "deneb", "at": "2026-11-19T10:03:00Z",
                    "adapter": null, "join": null,
                    "records": [{"place": place, "text": "key: no format\n"}],
                }),
            );
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&event]).await;
            let refused = read(&store).expect_err("the read took the records");
            assert!(refused.contains(&place), "{refused}");
            let again = open::acts(&store).unwrap();
            assert_eq!(again.len(), 1);
        });
    }

    /// One of two hosts' events in an interleaving: the first host's, the
    /// policy's host, which takes and then closes the rule's item, or the
    /// second's, which takes.
    fn interleave(
        first: &[(String, Value)],
        second: &[(String, Value)],
        order: &[bool],
    ) -> Vec<(u64, String, Value)> {
        let (mut a, mut b) = (first.iter(), second.iter());
        let mut merged = Vec::new();
        for pick in order {
            let next = if *pick {
                a.next().or_else(|| b.next())
            } else {
                b.next().or_else(|| a.next())
            };
            merged.extend(next.cloned());
        }
        merged.extend(a.cloned());
        merged.extend(b.cloned());
        (1..)
            .zip(merged)
            .map(|(seq, (name, args))| (seq, name, args))
            .collect()
    }

    proptest! {
        /// Any interleaving of two hosts' events, each formed by weir at its
        /// own host's head from captures of shared keys under one rule's
        /// window and that item's close, reads with each key's capture once
        /// and no move into the item laid after its close
        /// (a-rule-over-every-input-is-one-property-test).
        #[test]
        fn any_interleaving_of_two_hosts_reads(
            first in proptest::sample::subsequence(vec![0u8, 1, 2, 3, 4], 1..=5),
            second in proptest::sample::subsequence(vec![0u8, 1, 2, 3, 4], 0..=5),
            order in proptest::collection::vec(any::<bool>(), 0..12),
        ) {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let mut a: Vec<(String, Value)> = first
                .iter()
                .map(|n| deneb.take("tool", &format!("1.{n}.0"), Some(FAMILY), &format!("2026-11-19T10:0{}:00Z", n + 1)))
                .collect();
            a.push(deneb.close(ITEM, "family", "2026-11-19T10:10:30Z"));
            let b: Vec<(String, Value)> = second
                .iter()
                .map(|n| vega.take("tool", &format!("1.{n}.0"), Some(FAMILY), &format!("2026-11-19T10:0{}:30Z", n + 1)))
                .collect();
            let acts = interleave(&a, &b, &order);
            let read = lay(&acts).map_err(|why| TestCaseError::fail(why))?;
            let keys: BTreeSet<String> = first.iter().chain(&second).map(|n| format!("release/github/boomdrivedev/tool/1.{n}.0")).collect();
            let held: BTreeSet<String> = read.inbox.keys().map(|key| key.to_string()).collect();
            prop_assert_eq!(held, keys);
            let close_at = acts.iter().position(|(_, name, _)| name == "v1.ItemClosed").unwrap();
            let first_take = |key: &str| acts.iter().position(|(_, name, args)| name == "v1.CaptureTaken" && args["key"] == key).unwrap();
            for signal in read.inbox.item_signals(ITEM) {
                prop_assert!(first_take(signal.key.as_str()) < close_at, "{} joined after the close", signal);
            }
            prop_assert!(read.inbox.item(ITEM).unwrap().item.closed_at.is_some());
        }
    }
}
