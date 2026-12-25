//! A write to the drive's store: weir's operation forms it from the inbox
//! read at the head of the host's copy and checks it there, and millpond
//! commits it as one event that carries the records weir formed, in weir's
//! text, by their place
//! (millponds-inbox-is-weirs-records-laid-in-its-stores-order). A send of
//! Boom's read is one commit of several events, its notes' captures and
//! its `SendRead`, all or none (a-reader-keeps-its-own-position). Where the
//! store has a backend, a command that wrote waits for its events to reach
//! the cloud before it shuts the store
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::time::Duration;

use tokio::time::Instant;
use weir_resident::health::SyncHealth;
use weir_resident::store::OpenStore;
use weir_signals::{InboxAt, Place, Write};

use super::open::acts;
use super::read::{self, appends, Read};
use crate::events::{v1, v2, v5, Event};

/// How long a command waits for the host's copy to have no event waiting
/// on the cloud before it shuts the store.
pub const PUSH_WAIT: Duration = Duration::from_secs(30);

/// How long the wait for the push sleeps between its looks at the sync.
const LOOK: Duration = Duration::from_millis(250);

/// The move by which a capture's rule joined a signal to the rule's item:
/// the capture's own, `<key>#1`, or, for a capture that answers a wait, the
/// signal that waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Join {
    pub signal: String,
    pub item: String,
    pub rule: String,
}

/// The rule's wait that a take handed in place of its move: the signal
/// that waits, the rule, and the instant its match holds at, in RFC 3339
/// in UTC (a-rules-soak-waits-as-a-row-in-millpond).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wait {
    pub signal: String,
    pub rule: String,
    pub until: String,
}

/// One place's records, in weir's text, as an event carries them: each
/// event puts them in its own version's records type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub place: String,
    pub text: String,
}

/// The act an event records, with what it names: each but its host, its
/// time and its records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// A capture taken by a run of `adapter`, or by the intake, with its
    /// rule's join and the rule's wait the take handed, each where it has
    /// one.
    Take {
        key: String,
        adapter: Option<String>,
        join: Option<Join>,
        wait: Option<Wait>,
    },
    /// Captures imported by weir's import.
    Import { keys: Vec<String> },
    /// A rule's item closed at its window.
    Close { item: String, rule: String },
    /// An item's send, by its number, to its target.
    Send {
        item: String,
        send: i64,
        target: String,
    },
    /// A send's landing, onto `branch` as `revision`.
    Land {
        item: String,
        send: i64,
        branch: String,
        revision: String,
    },
}

/// What a write formed at the head: its act and weir's write.
#[derive(Clone, Debug)]
pub struct Formed {
    pub act: Act,
    pub write: Write,
}

/// The records of `write`, formed at `head`, each by its place: the
/// records added after the head's text where weir appends there, which
/// weir's check holds to begin with it, without the blank line before
/// them, and the place's whole text elsewhere.
pub fn records(head: &InboxAt, write: &Write) -> Result<Vec<Record>, String> {
    write
        .files
        .iter()
        .map(|(path, text)| {
            let append = matches!(Place::of(path), Some(Ok(place)) if appends(&place));
            let text = if append {
                let before = head.files().get(path).map(String::as_str).unwrap_or("");
                text.strip_prefix(before)
                    .ok_or_else(|| format!("`{path}` does not begin with the head's text"))?
                    .trim_start_matches('\n')
            } else {
                text.as_str()
            };
            Ok(Record {
                place: path.clone(),
                text: text.to_string(),
            })
        })
        .collect()
}

/// The event that records `act`, made by `host` at `at`, carrying
/// `records`, each in its version's records type: a take is a
/// `v5.CaptureTaken`, whose capture's record is `weir-capture/2` and whose
/// `answers` is null, since millpond takes no capture that answers a wait,
/// and millpond writes no `v1.CaptureTaken`
/// (a-rules-soak-waits-as-a-row-in-millpond).
pub fn event(act: Act, host: &str, at: &str, records: Vec<Record>) -> Event {
    let v1 = |records: Vec<Record>| {
        (
            v1::Host(host.to_string()),
            v1::At(at.to_string()),
            v1::Records(
                records
                    .into_iter()
                    .map(|Record { place, text }| v1::RecordsItem { place, text })
                    .collect(),
            ),
        )
    };
    match act {
        Act::Take {
            key,
            adapter,
            join,
            wait,
        } => Event::V5CaptureTaken(v5::CaptureTaken {
            adapter,
            answers: None,
            at: v5::At(at.to_string()),
            host: v5::Host(host.to_string()),
            join: join.map(|join| v5::CaptureTakenJoin {
                item: v5::Item(join.item),
                rule: v5::Rule(join.rule),
                signal: join.signal,
            }),
            key: v5::Key(key),
            records: v5::Records(
                records
                    .into_iter()
                    .map(|Record { place, text }| v5::RecordsItem { place, text })
                    .collect(),
            ),
            wait: wait.map(|wait| v5::CaptureTakenWait {
                rule: v5::Rule(wait.rule),
                signal: wait.signal,
                until: wait.until,
            }),
        }),
        Act::Import { keys } => {
            let (host, at, records) = v1(records);
            Event::CapturesImported(v1::CapturesImported {
                at,
                host,
                keys: keys.into_iter().map(v1::Key).collect(),
                records,
            })
        }
        Act::Close { item, rule } => {
            let (host, at, records) = v1(records);
            Event::ItemClosed(v1::ItemClosed {
                at,
                host,
                item: v1::Item(item),
                records,
                rule: v1::Rule(rule),
            })
        }
        Act::Send { item, send, target } => {
            let (host, at, records) = v1(records);
            Event::ItemSent(v1::ItemSent {
                at,
                host,
                item: v1::Item(item),
                records,
                send: v1::Send(send),
                target,
            })
        }
        Act::Land {
            item,
            send,
            branch,
            revision,
        } => {
            let (host, at, records) = v1(records);
            Event::SendLanded(v1::SendLanded {
                at,
                branch,
                host,
                item: v1::Item(item),
                records,
                revision,
                send: v1::Send(send),
            })
        }
    }
}

/// A send of Boom's read: its entry in Boom's log, the person who sent
/// it, the key of each capture taken for its notes and the name of each
/// note left to flume, each in the send's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendRead {
    pub entry: i64,
    pub person: String,
    pub keys: Vec<String>,
    pub left: Vec<String>,
}

impl SendRead {
    /// The event that records the read, made by `host` at `at`. It
    /// carries no records: a send read lays nothing of the inbox.
    pub fn event(self, host: &str, at: &str) -> Event {
        Event::SendRead(v2::SendRead {
            at: v2::At(at.to_string()),
            entry: self.entry,
            host: v2::Host(host.to_string()),
            keys: self.keys.into_iter().map(v2::Key).collect(),
            left: self.left,
            person: self.person,
        })
    }
}

/// Commits `event` to `store` alone, all or none, once it passes its
/// check.
pub async fn commit(store: &OpenStore, event: Event) -> Result<(), String> {
    commit_all(store, vec![event]).await
}

/// Commits `events` to `store` in one commit, in the order given, all or
/// none: each must pass its check before any is committed, and the
/// store's commit takes every one of them or none.
pub async fn commit_all(store: &OpenStore, events: Vec<Event>) -> Result<(), String> {
    let inputs = events
        .iter()
        .map(|event| {
            event
                .input()
                .map_err(|refused| format!("the event {} is refused: {refused}", event.name()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    store
        .commit(inputs)
        .await
        .map_err(|error| error.to_string())
}

/// Writes `store`: `form` gives the write and its act from the inbox read
/// at the head of the host's copy, or none for nothing to write, with its
/// answer; the write is checked at the head, committed as one event of its
/// act made by `host` at `at`, and waited on as [`settle`] waits. A landing
/// that the read would pass over is refused with why and committed nowhere,
/// since its send would stay open and each tick would write it again.
pub async fn write<T>(
    store: &OpenStore,
    host: &str,
    at: &str,
    form: impl FnOnce(&Read) -> Result<(Option<Formed>, T), String>,
) -> Result<T, String> {
    let head = read::read(store)?;
    let (formed, answer) = form(&head)?;
    if let Some(Formed { act, write }) = formed {
        head.inbox
            .check(&write)
            .map_err(|refused| refused.to_string())?;
        let records = records(&head.inbox, &write)?;
        let landing = matches!(act, Act::Land { .. });
        let event = event(act, host, at, records);
        if landing {
            is_laid(store, &event)
                .map_err(|why| format!("the landing would be passed over: {why}"))?;
        }
        commit(store, event).await?;
        settle(store).await;
    }
    Ok(answer)
}

/// Whether the read lays `event` after the events that `store` holds, or why
/// it would pass it over.
fn is_laid(store: &OpenStore, event: &Event) -> Result<(), String> {
    let mut acts = acts(store)?;
    let seq = acts.last().map_or(0, |(seq, _, _)| *seq) + 1;
    acts.push((seq, event.name().to_string(), event.args()));
    let mut over = read::lay(&acts)?.passed_over;
    match over.pop() {
        Some(last) if last.seq == seq => Err(last.why),
        _ => Ok(()),
    }
}

/// Waits, where `store` has a backend, until no event of the host's copy
/// waits on the cloud, for up to [`PUSH_WAIT`]; an event still waiting
/// then stays on the host's copy for a later sync.
pub async fn settle(store: &OpenStore) {
    let until = Instant::now() + PUSH_WAIT;
    while let SyncHealth::Cloud(sync) = store.health() {
        if sync.waiting == 0 || Instant::now() >= until {
            return;
        }
        tokio::time::sleep(LOOK).await;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::store::drive::local;
    use crate::store::fixture::{self, ITEM, KEY};
    use crate::store::open::{self, acts, tests::attach, Accounts};
    use crate::store::write;

    /// A credential store that holds no key, so a sync token is never
    /// asked of the cloud and the store never connects.
    struct NoKey;

    impl KeyStore for NoKey {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Ok(())
        }

        fn read(&self, _: &KeyName) -> Result<Option<HostKey>, KeyError> {
            Ok(None)
        }
    }

    /// The drive `local`'s store of the kit's state folder, speaking each
    /// version of the schema, so a test commits a send's read.
    async fn opened(kit: &Kit) -> OpenStore {
        open::open(
            kit.state(),
            &local(),
            None,
            crate::store::SPEAKS_EVERY_VERSION,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap()
    }

    /// The records of the store's last event, by place.
    fn last_records(store: &OpenStore) -> (String, Vec<(String, String)>) {
        let acts = acts(store).unwrap();
        let (_, name, args) = acts.last().unwrap().clone();
        let records = args["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|record| {
                (
                    record["place"].as_str().unwrap().to_string(),
                    record["text"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        (name, records)
    }

    #[test]
    fn a_takes_event_carries_its_capture_and_its_signals() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let taken = fixture::taken("sluice", "0.97.0", None);
            fixture::take(&store, "deneb", &taken).await;
            let (name, records) = last_records(&store);
            assert_eq!(name, "v5.CaptureTaken");
            let places: Vec<&str> = records.iter().map(|(place, _)| place.as_str()).collect();
            assert_eq!(
                places,
                [
                    format!("inbox/captures/{KEY}/capture.rec"),
                    format!("inbox/captures/{KEY}/signals.rec"),
                ]
            );
            let (_, _, args) = acts(&store).unwrap().remove(0);
            assert_eq!(args["key"], KEY);
            assert_eq!(args["host"], "deneb");
            assert_eq!(args["join"], serde_json::Value::Null);
            assert_eq!(args["adapter"], serde_json::Value::Null);
        });
    }

    #[test]
    fn a_sends_event_carries_only_the_record_it_adds() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            fixture::closed_item(&store).await;
            for (n, target, at) in [
                (1, "place:update:first:~/a", "2026-11-19T10:11:00Z"),
                (2, "place:update:second:~/a", "2026-11-19T10:12:00Z"),
            ] {
                write::write(&store, "deneb", at, |head| {
                    let write = head
                        .inbox
                        .send(&[ITEM], target, at)
                        .map_err(|refused| refused.to_string())?;
                    let act = Act::Send {
                        item: ITEM.into(),
                        send: n,
                        target: target.into(),
                    };
                    Ok((Some(Formed { act, write }), ()))
                })
                .await
                .unwrap();
            }
            let (name, records) = last_records(&store);
            assert_eq!(name, "v1.ItemSent");
            assert_eq!(records.len(), 1, "{records:?}");
            let (place, text) = &records[0];
            assert_eq!(place, &format!("inbox/items/{ITEM}/sends.rec"));
            assert!(text.contains("place:update:second"), "{text}");
            assert!(!text.contains("place:update:first"), "{text}");
            // The item holds the first send to `~/a`, so the read passes over
            // the second, which the write committed all the same.
            let head = read::read(&store).unwrap();
            let sends = &head.inbox.item(ITEM).unwrap().sends;
            assert_eq!(sends.len(), 1, "{sends:?}");
            assert_eq!(sends[0].target, "place:update:first:~/a");
            let over: Vec<(&str, &str)> = head
                .passed_over
                .iter()
                .map(|over| (over.event.as_str(), over.why.as_str()))
                .collect();
            assert_eq!(over, [("v1.ItemSent", "the item holds a send to ~/a")]);
        });
    }

    /// A landing that the read would pass over, whatever the reason, is
    /// refused with why, and the store holds no event of it: here one whose
    /// records settle no send.
    #[test]
    fn a_landing_that_the_read_would_pass_over_is_not_written() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            fixture::closed_item(&store).await;
            let at = "2026-11-19T10:11:00Z";
            let held = acts(&store).unwrap().len();
            let refused = write::write(&store, "deneb", at, |head| {
                let write = head
                    .inbox
                    .send(&[ITEM], "place:update:first:~/a", at)
                    .map_err(|refused| refused.to_string())?;
                let act = Act::Land {
                    item: ITEM.into(),
                    send: 1,
                    branch: "main".into(),
                    revision: "abc1234".into(),
                };
                Ok((Some(Formed { act, write }), ()))
            })
            .await;
            assert_eq!(
                refused,
                Err("the landing would be passed over: its records settle no send".into())
            );
            assert_eq!(acts(&store).unwrap().len(), held);
        });
    }

    #[test]
    fn several_events_commit_all_or_none() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let mut deneb = fixture::Host::new("deneb");
            let (name, args) = deneb.take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let taken = Event::read(&name, args).unwrap();
            let read = SendRead {
                entry: 42,
                person: "chuck".into(),
                keys: vec![KEY.into()],
                left: vec!["9a7e5c3b1d20".into()],
            };
            let at = "2026-12-09T12:00:00Z";
            commit_all(&store, vec![taken, read.event("deneb", at)])
                .await
                .unwrap();
            let names: Vec<String> = acts(&store)
                .unwrap()
                .into_iter()
                .map(|(_, name, _)| name)
                .collect();
            assert_eq!(names, ["v5.CaptureTaken", "v2.SendRead"]);
            let (_, _, args) = acts(&store).unwrap().pop().unwrap();
            assert_eq!(args["entry"], 42);
            assert_eq!(args["keys"], serde_json::json!([KEY]));
            assert_eq!(args["left"], serde_json::json!(["9a7e5c3b1d20"]));

            // A pair whose second the generated check refuses, a send at
            // the entry 0, leaves the store holding neither.
            let (name, args) = deneb.take("boom", "0.40.0", None, "2026-11-19T10:04:00Z");
            let taken = Event::read(&name, args).unwrap();
            let refused = SendRead {
                entry: 0,
                person: "chuck".into(),
                keys: vec!["release/github/boomdrivedev/boom/0.40.0".into()],
                left: Vec::new(),
            };
            let why = commit_all(&store, vec![taken, refused.event("deneb", at)])
                .await
                .expect_err("the pair was committed");
            assert!(why.contains("v2.SendRead"), "{why}");
            assert_eq!(acts(&store).unwrap().len(), 2);
        });
    }

    #[test]
    fn a_write_whose_backend_never_confirms_returns_after_the_wait() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::with_keys(&kit.state().join("config"), Arc::new(NoKey));
            attach(accounts.folder(), "acc-a", &["family"]);
            let drive = weir_resident::store::DriveId::new("family").unwrap();
            let store = open::open(
                kit.state(),
                &drive,
                accounts.attached(&drive),
                open::spoken(),
                kit.tasks().tracker(),
                kit.tasks().token().child_token(),
            )
            .await
            .unwrap();
            let began = Instant::now();
            let taken = fixture::taken("sluice", "0.97.0", None);
            fixture::take(&store, "deneb", &taken).await;
            let waited = began.elapsed();
            assert!(waited >= PUSH_WAIT, "{waited:?}");
            assert!(waited < PUSH_WAIT + Duration::from_secs(1), "{waited:?}");
            match store.health() {
                SyncHealth::Cloud(sync) => {
                    assert!(!sync.connected);
                    assert_eq!(sync.waiting, 1);
                }
                SyncHealth::NoBackend => panic!("the store has no backend"),
            }
        });
    }
}
