//! The inbox read from the drive's store: each event's records laid in the
//! store's order, passing over an event, or part of one, whose act the
//! inbox laid before it already settles, and the whole read by weir's read
//! (millponds-inbox-is-weirs-records-laid-in-its-stores-order). A send of
//! Boom's read lays no record: it moves millpond's position in Boom's
//! sends, the greatest entry of a `SendRead` the read did not pass over,
//! which no file or state of a host holds
//! (a-reader-keeps-its-own-position). A `weir-capture/1` record that an
//! event lays is refused by weir's read, naming its place
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//! An offer of a member's words, a `v1.CaptureOffered`, lays no record and
//! is passed over by none: the read takes each offer from the store's
//! `offers` table, one row for each key, `<surface>/<delivery>`, in the
//! order of its sequence, and an offer waits while its row names no
//! capture of its key: only the write that holds that capture, a take or
//! an import that this read lays, answers the row
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! tables-are-livestores-wherever-they-are-read). The read classes each
//! event of the store's definition, as weir's generator writes it in
//! Rust, once, by the name its generated type carries: one it lays, the
//! offer it takes from the `offers` table, or one that carries nothing
//! for it, which it passes over; it spells no event's name
//! (a-reader-names-each-event-by-its-stores-generated-definition).

use std::collections::{BTreeMap, BTreeSet};

use livestore_schema::Event as _;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use weir_capture::rec;
use weir_resident::store::OpenStore;
use weir_signals::{InboxAt, Place, SendRecord};

use super::open::{acts, offers};
use crate::events::v1;
use crate::send;

/// How the read takes an event of the store's definition.
#[derive(Clone, Copy, Debug)]
enum Class {
    /// Records the newest settings.
    Settings,
    /// Lays a take's records, unless its key is held.
    Take,
    /// Lays an import's records, unless any of its keys is held.
    Import,
    /// Lays the close of a window's item, unless the item is closed.
    Close,
    /// Lays the send of a window's item, unless the item holds one to its
    /// repository.
    Send,
    /// Lays a send's landing, unless the send holds one or the item holds no
    /// such send.
    Landing,
    /// Moves millpond's position in Boom's sends.
    SendRead,
    /// Lays a passed batch's records, unless its name is held or one of its
    /// signals is moved or not held.
    Batch,
    /// Lays nothing: the read takes each offer from the `offers` table.
    Offer,
    /// Carries nothing for the read, which passes it over.
    Unread,
}

/// Each event of the store's definition, by the name its generated type
/// carries, with how the read takes it, in the order of
/// [`crate::events::NAMES`]
/// (a-reader-names-each-event-by-its-stores-generated-definition).
const CLASSES: &[(&str, Class)] = &[
    (v1::BatchAnswered::NAME, Class::Unread),
    (v1::BatchApplied::NAME, Class::Unread),
    (v1::BatchPassed::NAME, Class::Batch),
    (v1::BatchProposed::NAME, Class::Unread),
    (v1::BatchWritten::NAME, Class::Unread),
    (v1::CaptureOffered::NAME, Class::Offer),
    (v1::CaptureRead::NAME, Class::Unread),
    (v1::CaptureTaken::NAME, Class::Take),
    (v1::CapturesImported::NAME, Class::Import),
    (v1::CursorMoved::NAME, Class::Unread),
    (v1::SendLanded::NAME, Class::Landing),
    (v1::SendRead::NAME, Class::SendRead),
    (v1::SettingsSet::NAME, Class::Settings),
    (v1::TriggerReceived::NAME, Class::Unread),
    (v1::WindowClosed::NAME, Class::Close),
    (v1::WindowHanded::NAME, Class::Unread),
    (v1::WindowSent::NAME, Class::Send),
];

/// How the read takes the event `name`: its class in [`CLASSES`], and
/// [`Class::Unread`] where [`CLASSES`] names none.
fn class(name: &str) -> Class {
    CLASSES
        .iter()
        .find(|(classed, _)| *classed == name)
        .map_or(Class::Unread, |(_, class)| *class)
}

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

/// A send of Boom's read, as the read laid it: its entry in Boom's log,
/// the host that read it and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastSend {
    pub entry: i64,
    pub host: String,
    pub at: String,
}

/// millpond's position in Boom's sends: the greatest entry of a send read,
/// 0 where none was, and the send read at that entry.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Position {
    pub position: i64,
    pub last: Option<LastSend>,
}

/// An offer of a member's words, a `v1.CaptureOffered`, as the store's
/// `offers` table holds it: its sequence in the store, its key,
/// `<surface>/<delivery>`, each field of the event, and the write that
/// holds the capture of its key, a take or an import, by that key, its
/// host and its time, each none while the inbox holds no capture of the
/// key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offered {
    pub seq: u64,
    pub key: String,
    pub delivery: String,
    pub member: String,
    pub surface: String,
    pub client: Option<String>,
    pub words: String,
    pub new_intent: bool,
    pub at: String,
    pub taken_as: Option<String>,
    pub taken_by: Option<String>,
    pub taken_at: Option<String>,
}

impl Offered {
    /// The offer's fields, as the store holds them.
    pub fn fields(&self) -> Value {
        json!({
            "delivery": self.delivery,
            "member": self.member,
            "surface": self.surface,
            "client": self.client,
            "words": self.words,
            "new_intent": self.new_intent,
            "at": self.at,
        })
    }
}

/// A curation run's batch that stands: a `v1.BatchPassed` that the read
/// laid, with its sequence in the store.
#[derive(Clone, Debug)]
pub struct Batch {
    pub seq: u64,
    pub passed: v1::BatchPassed,
}

/// The signal of each move of `batch`, in the order of its four lists.
fn signals_of(batch: &v1::BatchPassed) -> impl Iterator<Item = &str> {
    let joins = batch.joins.iter().map(|join| join.signal.as_str());
    joins
        .chain(batch.attaches.iter().map(|attach| attach.signal.as_str()))
        .chain(batch.chores.iter().map(|chore| chore.signal.as_str()))
        .chain(batch.others.iter().map(|other| other.signal.as_str()))
}

/// The number of each send, by its item and then its target.
pub type Numbers = BTreeMap<String, BTreeMap<String, i64>>;

/// The inbox at the head of the host's copy of the store, the settings
/// recorded there, millpond's position in Boom's sends, each offer of a
/// member's words as the store's `offers` table holds it, in the order of
/// its sequence, each batch that stands, in the store's order, and each
/// event the read passed over.
#[derive(Clone, Debug)]
pub struct Read {
    /// The number of the last event read, 0 where the store holds none.
    pub last: u64,
    pub inbox: InboxAt,
    /// The number of each send, by its item and then its target, as its event
    /// records it: weir's record of a send holds none.
    pub numbers: Numbers,
    pub settings: Option<Recorded>,
    /// The text of each settings recorded, in the store's order.
    pub recorded: Vec<String>,
    /// The rule that joined each signal, and which of `recorded` stood then.
    pub joined: BTreeMap<String, (String, usize)>,
    pub notes: Position,
    pub offers: Vec<Offered>,
    pub batches: Vec<Batch>,
    pub passed_over: Vec<PassedOver>,
}

impl Read {
    /// Each offer that waits: each whose row names no capture of its key,
    /// in the order of its sequence, one for each key (9, 10).
    pub fn waiting(&self) -> Vec<&Offered> {
        self.offers
            .iter()
            .filter(|offer| offer.taken_as.is_none())
            .collect()
    }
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
    /// Each item with each repository that it holds a send to.
    sent: BTreeSet<(String, String)>,
    numbers: Numbers,
    /// Each signal laid, by a capture's signals.
    signals: BTreeSet<String>,
    /// Each signal with a standing move laid, a rule's join among them.
    moved: BTreeSet<String>,
    /// Each batch's name laid.
    batches: BTreeSet<String>,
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
            let at = Place::of(&place).and_then(Result::ok);
            match &at {
                Some(Place::Signals(_)) => self.signals.extend(signals(&records)),
                Some(Place::Moves) => self.moved.extend(signals(&records)),
                Some(Place::Batch(batch)) => {
                    self.batches.insert(batch.clone());
                }
                _ => {}
            }
            if at.is_some_and(|at| appends(&at)) {
                append_records(self.files.entry(place).or_default(), &records);
            } else {
                self.files.insert(place, records);
            }
        }
    }

    /// `records` with no move of a signal that has a standing move laid, and
    /// each such signal. A capture of millpond's own can answer another
    /// capture's signal, which a batch of another host can have moved by then,
    /// and weir's read refuses the whole inbox for a second move
    /// (no-event-in-a-stores-log-stops-the-stores-tables).
    fn without_moved(&self, records: &Value) -> (Value, Vec<String>) {
        let mut kept = records.clone();
        let mut left = Vec::new();
        for record in kept.as_array_mut().into_iter().flatten() {
            if record["place"] != Place::Moves.path() {
                continue;
            }
            let Ok(mut moves) = rec::read(&text(record, "text")) else {
                continue;
            };
            let before = left.len();
            moves.retain(|made| match made.get("signal") {
                Some(signal) if self.moved.contains(signal) => {
                    left.push(signal.to_string());
                    false
                }
                _ => true,
            });
            if left.len() > before {
                record["text"] = Value::String(rec::write(&moves));
            }
        }
        (kept, left)
    }

    /// Whether a landing of `item` that carries `records` can be laid, or why
    /// not. The send that it is of is the one of the target and the time that
    /// the records name, as weir names a send, since two hosts that did not
    /// see each other can each record a send of one number. weir's read
    /// refuses the whole inbox for a landing of a send that it does not hold.
    fn lands(&self, item: &str, records: &Value) -> Result<(), String> {
        let place = Place::Sends(item.to_string()).path();
        let own = records.as_array().into_iter().flatten();
        let own = own.filter(|record| record["place"] == place.as_str());
        let landing = own
            .flat_map(|record| send_records(&text(record, "text")))
            .find(|record| !record.is_send())
            .ok_or("its records settle no send")?;
        let laid = self.files.get(&place).map(|laid| send_records(laid));
        let same: Vec<SendRecord> = laid
            .unwrap_or_default()
            .into_iter()
            .filter(|laid| laid.target == landing.target && laid.sent_at == landing.sent_at)
            .collect();
        if !same.iter().any(SendRecord::is_send) {
            return Err(format!(
                "the item holds no send to {} at {}",
                landing.target, landing.sent_at
            ));
        }
        if same.len() > 1 {
            return Err("the send holds a landing".into());
        }
        Ok(())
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

/// The signal that each record of `records`, a capture's signals or moves,
/// names. Text that is no record names none, and weir's read refuses it.
fn signals(records: &str) -> Vec<String> {
    rec::read(records)
        .unwrap_or_default()
        .iter()
        .filter_map(|record| record.get("signal"))
        .map(str::to_string)
        .collect()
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

/// The records of `text`, of a `sends.rec`, that weir reads. weir's read of
/// the inbox refuses a record that is left out here, once it is laid.
fn send_records(text: &str) -> Vec<SendRecord> {
    rec::read(text)
        .unwrap_or_default()
        .iter()
        .filter_map(|record| SendRecord::from_record(record).ok())
        .collect()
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
/// recorded; millpond's position in Boom's sends, passing over a send read
/// at or before the greatest entry read before it; and the whole read by
/// weir's read, which refuses naming the place and why. The read takes
/// each event by its class in [`CLASSES`], which classes each event of
/// the generated definition by its generated name, and passes over an
/// event it does not read, why `millpond reads no such event`
/// (a-reader-names-each-event-by-its-stores-generated-definition). An
/// offer lays nothing and is passed over by none, and the read this gives
/// holds no offer: [`read`] takes them from the store's `offers` table.
pub fn lay(acts: &[(u64, String, Value)]) -> Result<Read, String> {
    let mut laid = Laid::default();
    let mut settings = None;
    let (mut recorded, mut joined) = (Vec::new(), BTreeMap::new());
    let mut notes = Position::default();
    let mut batches = Vec::new();
    for (seq, name, args) in acts {
        let records = &args["records"];
        let passed = |names: String, why: String| laid_passed(*seq, name, args, names, why);
        match class(name) {
            Class::Settings => {
                recorded.push(text(args, "text"));
                settings = Some(Recorded {
                    text: text(args, "text"),
                    host: text(args, "host"),
                    at: text(args, "at"),
                });
            }
            Class::Take => {
                let key = text(args, "key");
                if laid.holds(&key) {
                    let over = passed(key, "its key is held".into());
                    laid.passed_over.push(over);
                    continue;
                }
                let mut leave = Vec::new();
                if let Value::Object(join) = &args["join"] {
                    let item = join["window"].as_str().unwrap_or_default().to_string();
                    let signal = join["signal"].as_str().unwrap_or_default();
                    if let Some(stood) = recorded.len().checked_sub(1) {
                        joined.insert(signal.to_string(), (text(&args["join"], "rule"), stood));
                    }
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
                let (records, moved) = laid.without_moved(records);
                for signal in moved {
                    let over = passed(
                        format!("the move of {signal}"),
                        "the signal has a standing move".into(),
                    );
                    laid.passed_over.push(over);
                }
                laid.lay(&records, &leave);
            }
            Class::Import => {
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
            Class::Close => {
                let item = text(args, "window");
                if laid.closed.contains(&item) {
                    let over = passed(item, "the item is closed".into());
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
                laid.closed.insert(item);
            }
            Class::Send => {
                let item = text(args, "window");
                let send = args["send"].as_i64().unwrap_or_default();
                let target = text(args, "target");
                let to = send::repository_of(&target).to_string();
                if laid.sent.contains(&(item.clone(), to.clone())) {
                    let over = passed(
                        format!("{item}'s send {send}"),
                        format!("the item holds a send to {to}"),
                    );
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
                laid.sent.insert((item.clone(), to));
                laid.numbers.entry(item).or_default().insert(target, send);
            }
            Class::Landing => {
                let item = text(args, "window");
                let send = args["send"].as_i64().unwrap_or_default();
                if let Err(why) = laid.lands(&item, records) {
                    let over = passed(format!("{item}'s send {send}"), why);
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
            }
            Class::SendRead => {
                let entry = args["entry"].as_i64().unwrap_or_default();
                if notes.last.is_some() && entry <= notes.position {
                    let over = passed(
                        format!("the send of the entry {entry}"),
                        "its send is read".into(),
                    );
                    laid.passed_over.push(over);
                    continue;
                }
                notes = Position {
                    position: entry,
                    last: Some(LastSend {
                        entry,
                        host: text(args, "host"),
                        at: text(args, "at"),
                    }),
                };
            }
            Class::Batch => {
                let batch: v1::BatchPassed = serde_json::from_value(args.clone())
                    .map_err(|error| format!("the {name} at {seq} does not read: {error}"))?;
                let why = if laid.batches.contains(&*batch.batch) {
                    Some("its name is held".to_string())
                } else {
                    signals_of(&batch).find_map(|signal| {
                        if laid.moved.contains(signal) {
                            Some(format!("its signal {signal} has a standing move"))
                        } else if !laid.signals.contains(signal) {
                            Some(format!("its signal {signal} is not held"))
                        } else {
                            None
                        }
                    })
                };
                if let Some(why) = why {
                    let over = passed(format!("the batch {}", *batch.batch), why);
                    laid.passed_over.push(over);
                    continue;
                }
                let mut leave = Vec::new();
                for record in batch.records.iter() {
                    let Some(Ok(Place::Item(item))) = Place::of(&record.place) else {
                        continue;
                    };
                    if laid.has_item(&item) {
                        let over = passed(
                            format!("the record of the item {item}"),
                            "the item's record is laid already".into(),
                        );
                        laid.passed_over.push(over);
                        leave.push(record.place.clone());
                    }
                }
                laid.lay(records, &leave);
                batches.push(Batch {
                    seq: *seq,
                    passed: batch,
                });
            }
            Class::Offer => {}
            Class::Unread => {
                let over = passed(String::new(), "millpond reads no such event".into());
                laid.passed_over.push(over);
            }
        }
    }
    let inbox = InboxAt::read(&laid.files)
        .map_err(|error| format!("the inbox read from the store is refused: {error}"))?;
    Ok(Read {
        last: acts.last().map_or(0, |(seq, _, _)| *seq),
        inbox,
        numbers: laid.numbers,
        settings,
        recorded,
        joined,
        notes,
        offers: Vec::new(),
        batches,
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

/// The inbox and the settings at the head of the host's copy of `store`,
/// with each offer of its `offers` table: both tables come from one
/// leader, so they agree at one head.
pub fn read(store: &OpenStore) -> Result<Read, String> {
    let mut read = lay(&acts(store)?)?;
    read.offers = offers(store)?;
    Ok(read)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;
    use serde_json::json;
    use weir_capture::Key;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::events::{self, Event};
    use crate::store::drive::local;
    use crate::store::fixture::{
        capture_line, mcp_offer, palette_offer, pass, signal, Host, FAMILY, ITEM, KEY, MCP, PALETTE,
    };
    use crate::store::open::{self, tests::opened};
    use crate::store::write;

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
    fn each_event_of_the_definition_is_classed_once() {
        let classed: Vec<&str> = CLASSES.iter().map(|(name, _)| *name).collect();
        assert_eq!(classed, events::NAMES);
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
                    "v1.WindowClosed".into(),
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
                    "v1.WindowSent".into(),
                    "vega".into(),
                    "the item holds a send to ~/a".into()
                )]
            );
        });
    }

    /// An item holds one send to each repository: of three, to `acme/web`,
    /// to `acme/api` and to `acme/web` again, the third alone is passed over
    /// (drive-store, "One item sent to two repositories, and to one of them
    /// again").
    #[test]
    fn a_second_send_of_an_item_to_another_repository_is_kept() {
        kit::run(Setup::default(), |kit| async move {
            let mut deneb = Host::new("deneb");
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            let mut send = |n: i64, repository: &str| {
                let target = send::target("update", &format!("{ITEM}--{n}"), repository);
                deneb.send(ITEM, n, &target, &format!("2026-11-19T10:11:0{n}Z"))
            };
            let sends = [
                send(1, "acme/web"),
                send(2, "acme/api"),
                send(3, "acme/web"),
            ];
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &close, &sends[0], &sends[1], &sends[2]]).await;
            let read = read(&store).unwrap();
            let held: Vec<&str> = read
                .inbox
                .item(ITEM)
                .unwrap()
                .sends
                .iter()
                .map(|send| send::repository_of(&send.target))
                .collect();
            assert_eq!(held, ["acme/web", "acme/api"]);
            assert_eq!(
                passed(&read),
                [(
                    "v1.WindowSent".into(),
                    "deneb".into(),
                    "the item holds a send to acme/web".into()
                )]
            );
            assert_eq!(read.passed_over[0].names, format!("{ITEM}'s send 3"));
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

    /// What became of each of the item's sends, as `<repository> <outcome>`.
    fn became(read: &Read) -> Vec<String> {
        let sends = &read.inbox.item(ITEM).unwrap().sends;
        let settled = sends.iter().filter(|record| !record.is_send());
        settled
            .map(|record| {
                let repository = send::repository_of(&record.target);
                format!("{repository} {}", record.outcome)
            })
            .collect()
    }

    /// Two hosts that did not see each other each sent the item as 1, to two
    /// repositories: each landing is laid on its own send (drive-store, "Two
    /// sends of one number, each landed").
    #[test]
    fn a_landing_is_laid_on_the_send_of_its_target() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            vega.sees(&take);
            vega.sees(&close);
            let target = |to: &str| send::target("update", &format!("{ITEM}--1"), to);
            let (api, web) = (target("acme/api"), target("acme/web"));
            let (at, later) = ("2026-11-19T10:11:00Z", "2026-11-19T10:11:05Z");
            let events = [
                take,
                close,
                deneb.send(ITEM, 1, &api, at),
                vega.send(ITEM, 1, &web, later),
                deneb.land(ITEM, 1, &api, at, "main", "abc1234"),
                vega.land(ITEM, 1, &web, later, "main", "def5678"),
            ];
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &events.iter().collect::<Vec<_>>()).await;
            let read = read(&store).unwrap();
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
            assert_eq!(
                became(&read),
                [
                    "acme/api landing main abc1234",
                    "acme/web landing main def5678"
                ]
            );
        });
    }

    /// The landing of a send that was itself passed over is laid on no other,
    /// and the inbox reads (drive-store, "A landing of a send that was passed
    /// over").
    #[test]
    fn a_landing_of_a_send_not_held_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let take = deneb.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
            let close = deneb.close(ITEM, "family", "2026-11-19T10:10:30Z");
            vega.sees(&take);
            vega.sees(&close);
            let web = send::target("update", &format!("{ITEM}--1"), "acme/web");
            let later = "2026-11-19T10:11:05Z";
            let events = [
                take,
                close,
                deneb.send(ITEM, 1, &web, "2026-11-19T10:11:00Z"),
                vega.send(ITEM, 1, &web, later),
                vega.land(ITEM, 1, &web, later, "main", "abc1234"),
            ];
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &events.iter().collect::<Vec<_>>()).await;
            let read = read(&store).unwrap();
            assert!(became(&read).is_empty(), "{:?}", became(&read));
            let why = |why: &str| ("v1.WindowSent".into(), "vega".into(), why.into());
            let (_, _, not_held) = &passed(&read)[1];
            assert_eq!(passed(&read)[0], why("the item holds a send to acme/web"));
            assert_eq!(
                not_held,
                &format!("the item holds no send to {web} at {later}")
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
                    "adapter": null, "join": null, "wait": null, "answers": null,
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

    /// sluice `version`'s capture record as `weir-capture/1` wrote it.
    fn weir_capture_1(version: &str) -> String {
        format!(
            "format: weir-capture/1\nkey: release/github/boomdrivedev/sluice/{version}\nsource: release\nevent_at: 2026-11-18T09:58:00Z\ntitle: sluice {version}\ncame_in: intake\nmachine: deneb\ntaken_at: 2026-11-18T10:03:00Z\nunread: yes\n"
        )
    }

    /// A trigger that the cloud wrote before a take is listed as passed over,
    /// an event millpond does not read, and the capture is laid (drive-store,
    /// "A trigger before a take").
    #[test]
    fn an_event_that_carries_nothing_for_the_read_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            store
                .commit(vec![open::tests::example(v1::TriggerReceived::NAME)])
                .await
                .unwrap();
            let take = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            commit_all(&store, &[&take]).await;
            let read = read(&store).unwrap();
            assert!(read.inbox.holds(&Key::parse(KEY).unwrap()));
            let [over] = read.passed_over.as_slice() else {
                panic!("one event passed over: {:?}", read.passed_over);
            };
            assert_eq!(over.event, "v1.TriggerReceived");
            assert_eq!(over.why, "millpond reads no such event");
            assert_eq!(over.seq, 1);
        });
    }

    /// An import whose `capture.rec` names `weir-capture/1` is refused by
    /// weir's read, and the read refuses naming the record's place and its
    /// format (drive-store, "An import of a record of weir-capture/1").
    #[test]
    fn an_import_of_a_weir_capture_1_record_is_refused() {
        kit::run(Setup::default(), |kit| async move {
            let place = format!("inbox/captures/{KEY}/capture.rec");
            let import = (
                "v1.CapturesImported".to_string(),
                json!({
                    "keys": [KEY], "host": "deneb", "at": "2026-11-19T10:03:00Z",
                    "records": [{"place": place, "text": weir_capture_1("0.97.0")}],
                }),
            );
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&import]).await;
            let refused = read(&store).expect_err("the read took a weir-capture/1 record");
            assert!(refused.contains(&place), "{refused}");
            assert!(refused.contains("weir-capture/1"), "{refused}");
        });
    }

    /// The send of `entry` by chuck, read by `host` at noon, taking `keys`
    /// and leaving none.
    fn send_read(host: &str, entry: i64, keys: &[&str]) -> Event {
        crate::store::write::SendRead {
            entry,
            person: "chuck".into(),
            keys: keys.iter().map(|key| key.to_string()).collect(),
            left: Vec::new(),
        }
        .event(host, "2026-12-09T12:00:00Z")
    }

    #[test]
    fn send_read_none_is_position_zero() {
        let read = lay(&[]).unwrap();
        assert_eq!(read.notes, Position::default());
        assert_eq!(read.notes.position, 0);
        assert_eq!(read.notes.last, None);
    }

    #[test]
    fn send_read_the_position_is_the_greatest_entry() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            for entry in [42, 57] {
                write::commit(&store, send_read("deneb", entry, &[]))
                    .await
                    .unwrap();
            }
            let read = read(&store).unwrap();
            assert_eq!(read.notes.position, 57);
            assert_eq!(
                read.notes.last,
                Some(LastSend {
                    entry: 57,
                    host: "deneb".into(),
                    at: "2026-12-09T12:00:00Z".into(),
                })
            );
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
            assert!(read.inbox.files().is_empty(), "a send read laid a record");
        });
    }

    #[test]
    fn send_read_on_two_hosts_passes_over_the_second() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let store = opened(&kit, &local(), None).await;
            for host in [&mut deneb, &mut vega] {
                let (name, args) = host.take("sluice", "0.97.0", None, "2026-12-09T12:00:00Z");
                let taken = Event::read(&name, args).unwrap();
                let events = vec![taken, send_read(host.name, 42, &[KEY])];
                write::commit_all(&store, events).await.unwrap();
            }
            let read = read(&store).unwrap();
            let capture = read.inbox.capture(&Key::parse(KEY).unwrap()).unwrap();
            assert_eq!(capture.machine, "deneb");
            assert_eq!(read.notes.position, 42);
            assert_eq!(read.notes.last.as_ref().unwrap().host, "deneb");
            assert_eq!(
                passed(&read),
                [
                    (
                        "v1.CaptureTaken".into(),
                        "vega".into(),
                        "its key is held".into()
                    ),
                    (
                        "v1.SendRead".into(),
                        "vega".into(),
                        "its send is read".into()
                    ),
                ]
            );
            assert_eq!(read.passed_over[1].names, "the send of the entry 42");
        });
    }

    /// The keys of the offers that wait in `read`.
    fn waiting(read: &Read) -> Vec<&str> {
        read.waiting()
            .into_iter()
            .map(|offer| offer.key.as_str())
            .collect()
    }

    /// The palette's offer, with no take of its key, waits, kept with each
    /// of its fields, and the read passes no offer over (drive-store, "An
    /// offer that no take answers").
    #[test]
    fn an_offer_no_take_answers_waits() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&palette_offer()]).await;
            let read = read(&store).unwrap();
            assert_eq!(
                read.offers,
                [Offered {
                    seq: 1,
                    key: PALETTE.into(),
                    delivery: "dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85".into(),
                    member: "member-7f3a".into(),
                    surface: "palette".into(),
                    client: None,
                    words: "Globex asked whether exports can run nightly".into(),
                    new_intent: false,
                    at: "2026-12-15T09:00:00Z".into(),
                    taken_as: None,
                    taken_by: None,
                    taken_at: None,
                }]
            );
            assert_eq!(read.offers[0].fields(), palette_offer().1);
            assert_eq!(waiting(&read), [PALETTE]);
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
            assert!(read.inbox.files().is_empty(), "an offer laid a record");
            let laid = lay(&open::acts(&store).unwrap()).unwrap();
            assert!(laid.offers.is_empty(), "lay kept {:?}", laid.offers);
        });
    }

    /// The palette's offer, then a take of its key, does not wait, and the
    /// read passes no offer over (drive-store, "An offer that a take
    /// answers").
    #[test]
    fn an_offer_a_take_answers_does_not_wait() {
        kit::run(Setup::default(), |kit| async move {
            let mut deneb = Host::new("deneb");
            let offer = palette_offer();
            deneb.sees(&offer);
            let take = deneb.take_line(
                &capture_line(PALETTE, "palette"),
                None,
                "2026-12-15T09:01:00Z",
            );
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&offer, &take]).await;
            let read = read(&store).unwrap();
            assert_eq!(read.offers.len(), 1);
            assert_eq!(read.offers[0].taken_as.as_deref(), Some(PALETTE));
            assert_eq!(read.offers[0].taken_by.as_deref(), Some("deneb"));
            assert!(waiting(&read).is_empty(), "{:?}", waiting(&read));
            assert!(read.inbox.holds(&Key::parse(PALETTE).unwrap()));
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
        });
    }

    /// Two offers of one delivery, then `mcp`'s, are kept as two offers,
    /// the first of the palette's key and `mcp`'s, and wait as two in that
    /// order, and the read passes no offer over (drive-store, "Two offers
    /// of one delivery wait as one").
    #[test]
    fn two_offers_of_one_delivery_wait_as_one() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let palette = palette_offer();
            commit_all(&store, &[&palette, &palette, &mcp_offer()]).await;
            let read = read(&store).unwrap();
            let kept: Vec<(u64, &str)> = read
                .offers
                .iter()
                .map(|offer| (offer.seq, offer.key.as_str()))
                .collect();
            assert_eq!(kept, [(1, PALETTE), (3, MCP)]);
            assert_eq!(waiting(&read), [PALETTE, MCP]);
            assert_eq!(read.waiting()[0].seq, 1);
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
        });
    }

    /// The palette's offer, then a take of its key from deneb and one from
    /// vega: the inbox holds deneb's capture, no offer waits, and the read
    /// passes vega's take over, its key held, and no offer (drive-store, "A
    /// take on each of two hosts").
    #[test]
    fn a_take_on_each_of_two_hosts_answers_the_offer() {
        kit::run(Setup::default(), |kit| async move {
            let (mut deneb, mut vega) = (Host::new("deneb"), Host::new("vega"));
            let offer = palette_offer();
            deneb.sees(&offer);
            vega.sees(&offer);
            let line = capture_line(PALETTE, "palette");
            let first = deneb.take_line(&line, None, "2026-12-15T09:01:00Z");
            let second = vega.take_line(&line, None, "2026-12-15T09:02:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&offer, &first, &second]).await;
            let read = read(&store).unwrap();
            let capture = read.inbox.capture(&Key::parse(PALETTE).unwrap()).unwrap();
            assert_eq!(capture.machine, "deneb");
            assert_eq!(read.offers.len(), 1);
            assert_eq!(read.offers[0].taken_by.as_deref(), Some("deneb"));
            assert!(waiting(&read).is_empty(), "{:?}", waiting(&read));
            assert_eq!(
                passed(&read),
                [(
                    "v1.CaptureTaken".into(),
                    "vega".into(),
                    "its key is held".into()
                )]
            );
            assert_eq!(read.passed_over[0].names, PALETTE);
            assert_eq!(read.passed_over[0].seq, 3);
        });
    }

    /// The palette's offer, then deneb's import of its key: the inbox holds
    /// the imported capture, the offer's row names deneb's import, and no
    /// offer waits (drive-store, "An offer whose key an import holds"; 10).
    #[test]
    fn an_offer_an_import_holds_does_not_wait() {
        kit::run(Setup::default(), |kit| async move {
            let offer = palette_offer();
            let import = Host::new("deneb").import(PALETTE, "2026-12-15T09:10:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&offer, &import]).await;
            let read = read(&store).unwrap();
            assert!(read.inbox.holds(&Key::parse(PALETTE).unwrap()));
            assert_eq!(read.offers.len(), 1);
            assert_eq!(read.offers[0].taken_by.as_deref(), Some("deneb"));
            assert!(waiting(&read).is_empty(), "{:?}", waiting(&read));
            assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
        });
    }

    /// deneb's take of sluice 0.97.0, the palette's offer, then vega's
    /// import of sluice 0.97.0 and the palette's key: the read passes the
    /// import over, its key 0.97.0 held, the inbox holds no capture of the
    /// palette's key, and its offer waits (drive-store, "An import that the
    /// read passes over").
    #[test]
    fn an_offer_a_passed_over_import_names_waits() {
        kit::run(Setup::default(), |kit| async move {
            let take = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let import = Host::new("vega").import_keys(&[KEY, PALETTE], "2026-12-15T09:10:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&take, &palette_offer(), &import]).await;
            let read = read(&store).unwrap();
            assert!(!read.inbox.holds(&Key::parse(PALETTE).unwrap()));
            assert_eq!(waiting(&read), [PALETTE]);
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

    /// The intent that the tests' batches join.
    const INTENT: &str = "the-shop-has-one-page";

    /// altair and vega, each with the takes of the palette's words and of
    /// `mcp`'s, and those takes.
    fn two_hosts() -> (Host, Host, Vec<(String, Value)>) {
        let (mut altair, mut vega) = (Host::new("altair"), Host::new("vega"));
        let takes = [(PALETTE, "palette"), (MCP, "mcp")]
            .map(|(key, source)| {
                let line = capture_line(key, source);
                let take = altair.take_line(&line, None, "2027-01-04T08:59:00Z");
                vega.sees(&take);
                take
            })
            .to_vec();
        (altair, vega, takes)
    }

    /// The read of `takes` and then `batches`, in the store's order.
    fn read_of(takes: &[(String, Value)], batches: &[&(String, Value)]) -> Read {
        let acts: Vec<(u64, String, Value)> = (1..)
            .zip(takes.iter().chain(batches.iter().copied()))
            .map(|(seq, (name, args))| (seq, name.clone(), args.clone()))
            .collect();
        lay(&acts).unwrap()
    }

    /// The signals of `read` with no standing move.
    fn unmoved(read: &Read) -> Vec<String> {
        read.inbox
            .unmoved()
            .iter()
            .map(|unmoved| unmoved.signal.signal.to_string())
            .collect()
    }

    /// The names of the batches of `read` that stand, in the store's order.
    fn standing(read: &Read) -> Vec<&str> {
        read.batches
            .iter()
            .map(|batch| batch.passed.batch.as_str())
            .collect()
    }

    #[test]
    fn a_passed_batch_is_laid_and_stands() {
        let (mut altair, _, takes) = two_hosts();
        let (first, second) = (signal(PALETTE), signal(MCP));
        let batch = altair.pass(
            pass("2027-01-04-a", &[(&first, INTENT)], &[&second], &[INTENT]),
            "2027-01-04T09:00:00Z",
        );
        let read = read_of(&takes, &[&batch]);
        assert!(unmoved(&read).is_empty(), "{:?}", unmoved(&read));
        assert_eq!(standing(&read), ["2027-01-04-a"]);
        assert_eq!(read.batches[0].seq, 3);
        assert_eq!(read.batches[0].passed.intents[0].name.as_str(), INTENT);
        assert!(read.inbox.item(INTENT).is_some());
        assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
    }

    /// A batch whose question holds a word or a field that this build does
    /// not know is read, and stands (curation, "A word from a later build").
    #[test]
    fn a_passed_batch_with_a_word_that_is_not_known_stands() {
        let (mut altair, _, takes) = two_hosts();
        let first = signal(PALETTE);
        let (name, mut args) = altair.pass(
            pass("2027-01-04-a", &[], &[&first], &[]),
            "2027-01-04T09:00:00Z",
        );
        args["chores"][0]["questions"] = json!([
            {"text": "In which order?", "answer": "in_order", "takes": "phone_number", "later": 1},
        ]);
        let read = read_of(&takes, &[&(name, args)]);
        assert_eq!(standing(&read), ["2027-01-04-a"]);
        let question = &read.batches[0].passed.chores[0].questions[0];
        assert_eq!(question.answer.as_ref().unwrap().0, "in_order");
        assert!(read.passed_over.is_empty(), "{:?}", read.passed_over);
    }

    /// An intent that stands with a subject longer than a file may write
    /// stays readable, whole (curation, "A longer subject that stands").
    #[test]
    fn a_new_intent_that_stands_with_a_longer_subject_is_read_whole() {
        let (mut altair, _, takes) = two_hosts();
        let intent = "the-shop-has-one-page";
        let first = signal(PALETTE);
        let mut long = pass("2027-01-04-a", &[(&first, intent)], &[], &[intent]);
        long.intents[0].subject = "s".repeat(120);
        let batch = altair.pass(long, "2027-01-04T09:00:00Z");
        let read = read_of(&takes, &[&batch]);
        assert_eq!(standing(&read), ["2027-01-04-a"]);
        assert_eq!(read.batches[0].passed.intents[0].subject.len(), 120);
    }

    /// drive-store, "Two batches that move one signal".
    #[test]
    fn a_passed_batch_of_a_moved_signal_is_passed_over_whole() {
        let (mut altair, mut vega, takes) = two_hosts();
        let (first, second) = (signal(PALETTE), signal(MCP));
        let at = "2027-01-04T09:00:00Z";
        let ours = altair.pass(pass("2027-01-04-a", &[], &[&first], &[]), at);
        let theirs = vega.pass(pass("2027-01-04-b", &[], &[&second, &first], &[]), at);
        let read = read_of(&takes, &[&ours, &theirs]);
        assert_eq!(standing(&read), ["2027-01-04-a"]);
        assert_eq!(unmoved(&read), [second]);
        assert_eq!(
            passed(&read),
            [(
                "v1.BatchPassed".into(),
                "vega".into(),
                format!("its signal {first} has a standing move")
            )]
        );
        assert_eq!(read.passed_over[0].names, "the batch 2027-01-04-b");
    }

    /// A signal that a rule joined on the other host, as its capture
    /// landed, has a standing move.
    #[test]
    fn a_passed_batch_of_a_signal_that_a_rule_joined_is_passed_over() {
        let (mut altair, mut vega) = (Host::new("altair"), Host::new("vega"));
        let joined = altair.take("sluice", "0.97.0", Some(FAMILY), "2026-11-19T10:03:00Z");
        vega.take("sluice", "0.97.0", None, "2026-11-19T10:04:00Z");
        let batch = vega.pass(
            pass("2026-11-19-a", &[], &[&signal(KEY)], &[]),
            "2026-11-19T10:05:00Z",
        );
        let read = read_of(&[joined], &[&batch]);
        assert!(standing(&read).is_empty());
        assert_eq!(read.inbox.item_signals(ITEM).len(), 1);
        let why = format!("its signal {} has a standing move", signal(KEY));
        assert_eq!(
            passed(&read),
            [("v1.BatchPassed".into(), "vega".into(), why)]
        );
    }

    #[test]
    fn a_passed_batch_of_a_signal_not_held_is_passed_over() {
        let (mut altair, _, takes) = two_hosts();
        let first = signal(PALETTE);
        let batch = altair.pass(
            pass("2027-01-04-a", &[], &[&first], &[]),
            "2027-01-04T09:00:00Z",
        );
        let read = read_of(&takes[1..], &[&batch]);
        assert!(standing(&read).is_empty());
        let why = format!("its signal {first} is not held");
        assert_eq!(
            passed(&read),
            [("v1.BatchPassed".into(), "altair".into(), why)]
        );
    }

    #[test]
    fn a_passed_batch_of_a_held_name_is_passed_over() {
        let (mut altair, mut vega, takes) = two_hosts();
        let (first, second) = (signal(PALETTE), signal(MCP));
        let at = "2027-01-04T09:00:00Z";
        let ours = altair.pass(pass("2027-01-04-a", &[], &[&first], &[]), at);
        let theirs = vega.pass(pass("2027-01-04-a", &[], &[&second], &[]), at);
        let read = read_of(&takes, &[&ours, &theirs]);
        assert_eq!(standing(&read), ["2027-01-04-a"]);
        assert_eq!(unmoved(&read), [second]);
        assert_eq!(
            passed(&read),
            [(
                "v1.BatchPassed".into(),
                "vega".into(),
                "its name is held".into()
            )]
        );
    }

    /// Each host made the intent's item in its own copy: both batches
    /// stand, with the first's record of the item.
    #[test]
    fn a_passed_batch_that_joins_an_intent_joined_before_stands() {
        let (mut altair, mut vega, takes) = two_hosts();
        let (first, second) = (signal(PALETTE), signal(MCP));
        let ours = altair.pass(
            pass("2027-01-04-a", &[(&first, INTENT)], &[], &[]),
            "2027-01-04T09:00:00Z",
        );
        let theirs = vega.pass(
            pass("2027-01-04-b", &[(&second, INTENT)], &[], &[]),
            "2027-01-04T09:01:00Z",
        );
        let read = read_of(&takes, &[&ours, &theirs]);
        assert_eq!(standing(&read), ["2027-01-04-a", "2027-01-04-b"]);
        assert_eq!(read.inbox.item_signals(INTENT).len(), 2);
        let item = read.inbox.item(INTENT).unwrap();
        assert_eq!(item.item.named_at, "2027-01-04T09:00:00Z");
        assert_eq!(read.passed_over.len(), 1, "{:?}", read.passed_over);
        assert_eq!(
            read.passed_over[0].names,
            format!("the record of the item {INTENT}")
        );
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
            let read = lay(&acts).map_err(TestCaseError::fail)?;
            let keys: BTreeSet<String> = first.iter().chain(&second).map(|n| format!("release/github/boomdrivedev/tool/1.{n}.0")).collect();
            let held: BTreeSet<String> = read.inbox.keys().map(|key| key.to_string()).collect();
            prop_assert_eq!(held, keys);
            let close_at = acts.iter().position(|(_, name, _)| name == v1::WindowClosed::NAME).unwrap();
            let first_take = |key: &str| acts.iter().position(|(_, name, args)| name == v1::CaptureTaken::NAME && args["key"] == key).unwrap();
            for signal in read.inbox.item_signals(ITEM) {
                prop_assert!(first_take(signal.key.as_str()) < close_at, "{} joined after the close", signal);
            }
            prop_assert!(read.inbox.item(ITEM).unwrap().item.closed_at.is_some());
        }
    }
}
