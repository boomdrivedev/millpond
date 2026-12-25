//! The inbox read from the drive's store: each event's records laid in the
//! store's order, passing over an event, or part of one, whose act the
//! inbox laid before it already settles, and the whole read by weir's read
//! (millponds-inbox-is-weirs-records-laid-in-its-stores-order). A send of
//! Boom's read lays no record: it moves millpond's position in Boom's
//! sends, the greatest entry of a `SendRead` the read did not pass over,
//! which no file or state of a host holds
//! (a-reader-keeps-its-own-position). A take is a `v5.CaptureTaken`; a
//! `v1.CaptureTaken` is passed over as an event millpond does not read,
//! and a `weir-capture/1` record another event lays is refused by weir's
//! read, naming its place
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//! An offer of a member's words, a `v5.CaptureOffered`, lays no record and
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
use serde::Serialize;
use serde_json::{json, Value};
use weir_capture::rec;
use weir_resident::store::OpenStore;
use weir_signals::{InboxAt, Place, SendRecord};

use super::open::{acts, offers};
use crate::events::{v1, v2, v3, v4, v5};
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
    /// Lays an item's close, unless the item is closed.
    Close,
    /// Lays an item's send, unless the item holds one to its repository.
    Send,
    /// Lays a send's landing, unless the send holds one or the item holds no
    /// such send.
    Landing,
    /// Moves millpond's position in Boom's sends.
    SendRead,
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
    (v1::CaptureTaken::NAME, Class::Unread),
    (v1::CapturesImported::NAME, Class::Import),
    (v1::ItemClosed::NAME, Class::Close),
    (v1::ItemSent::NAME, Class::Send),
    (v1::SendLanded::NAME, Class::Landing),
    (v1::SettingsSet::NAME, Class::Settings),
    (v2::SendRead::NAME, Class::SendRead),
    (v3::CaptureRead::NAME, Class::Unread),
    (v3::CursorMoved::NAME, Class::Unread),
    (v4::ItemHanded::NAME, Class::Unread),
    (v5::CaptureOffered::NAME, Class::Offer),
    (v5::CaptureTaken::NAME, Class::Take),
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

/// An offer of a member's words, a `v5.CaptureOffered`, as the store's
/// `offers` table holds it: its sequence in the store, its key,
/// `<surface>/<delivery>`, each field of the event, and the write that
/// holds the capture of its key, a take or an import, by that key, its
/// host and its time, each none while the inbox holds no capture of the
/// key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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

/// The number of each send, by its item and then its target.
pub type Numbers = BTreeMap<String, BTreeMap<String, i64>>;

/// The inbox at the head of the host's copy of the store, the settings
/// recorded there, millpond's position in Boom's sends, each offer of a
/// member's words as the store's `offers` table holds it, in the order of
/// its sequence, and each event the read passed over.
#[derive(Clone, Debug)]
pub struct Read {
    pub inbox: InboxAt,
    /// The number of each send, by its item and then its target, as its event
    /// records it: weir's record of a send holds none.
    pub numbers: Numbers,
    pub settings: Option<Recorded>,
    pub notes: Position,
    pub offers: Vec<Offered>,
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
    let mut notes = Position::default();
    for (seq, name, args) in acts {
        let records = &args["records"];
        let passed = |names: String, why: String| laid_passed(*seq, name, args, names, why);
        match class(name) {
            Class::Settings => {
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
                let item = text(args, "item");
                if laid.closed.contains(&item) {
                    let over = passed(item, "the item is closed".into());
                    laid.passed_over.push(over);
                    continue;
                }
                laid.lay(records, &[]);
                laid.closed.insert(item);
            }
            Class::Send => {
                let item = text(args, "item");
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
                let item = text(args, "item");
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
        inbox,
        numbers: laid.numbers,
        settings,
        notes,
        offers: Vec::new(),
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
        capture_line, mcp_offer, palette_offer, Host, FAMILY, ITEM, KEY, MCP, PALETTE,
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
                    "v5.CaptureTaken".into(),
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
                    "v5.CaptureTaken".into(),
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
                    "v5.CaptureTaken".into(),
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
                    "v1.ItemSent".into(),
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
            let why = |why: &str| ("v1.ItemSent".into(), "vega".into(), why.into());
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
                "v5.CaptureTaken".to_string(),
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

    /// A store that holds a take of version 1 and then one of version 5
    /// lays the capture of version 5 alone, and lists the take of version 1
    /// as passed over, an event millpond does not read (drive-store, "A
    /// store that holds a take of version 1";
    /// until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
    #[test]
    fn a_take_of_version_1_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let old = "release/github/boomdrivedev/sluice/0.96.0";
            let v1 = (
                "v1.CaptureTaken".to_string(),
                json!({
                    "key": old, "host": "deneb", "at": "2026-11-18T10:03:00Z",
                    "adapter": null, "join": null,
                    "records": [{
                        "place": format!("inbox/captures/{old}/capture.rec"),
                        "text": weir_capture_1("0.96.0"),
                    }],
                }),
            );
            let v5 = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let store = opened(&kit, &local(), None).await;
            commit_all(&store, &[&v1, &v5]).await;
            let read = read(&store).unwrap();
            let held: Vec<String> = read.inbox.keys().map(|key| key.to_string()).collect();
            assert_eq!(held, [KEY]);
            assert_eq!(
                passed(&read),
                [(
                    "v1.CaptureTaken".into(),
                    "deneb".into(),
                    "millpond reads no such event".into()
                )]
            );
            assert_eq!(read.passed_over[0].seq, 1);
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
                        "v5.CaptureTaken".into(),
                        "vega".into(),
                        "its key is held".into()
                    ),
                    (
                        "v2.SendRead".into(),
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
                    "v5.CaptureTaken".into(),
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
            let close_at = acts.iter().position(|(_, name, _)| name == v1::ItemClosed::NAME).unwrap();
            let first_take = |key: &str| acts.iter().position(|(_, name, args)| name == v5::CaptureTaken::NAME && args["key"] == key).unwrap();
            for signal in read.inbox.item_signals(ITEM) {
                prop_assert!(first_take(signal.key.as_str()) < close_at, "{} joined after the close", signal);
            }
            prop_assert!(read.inbox.item(ITEM).unwrap().item.closed_at.is_some());
        }
    }
}
