//! A drive's store that `millpond host` leads, as a command of this host
//! reaches it: by one connection to the resident's socket, with weir's
//! commit and the asks of [`Ask`] beside it, and no store opened
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it,
//! each-resident-serves-its-stores-to-a-caller-on-the-host). The lines
//! that both ends write are here.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use livestore_schema::EventInput;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::net::UnixStream;
use tokio::sync::Mutex;
use tokio::time::timeout;
use weir_resident::ledger_head::HeadAt;
use weir_resident::serve::wire::{self, CallerHello, Code, NewEvent, Refusal};
use weir_resident::serve::Connection;
use weir_tree::TreeHash;

use super::read::Offered;
use super::synced::Synced;
use crate::events::NAMES;

/// The resident's socket in millpond's state folder.
const SOCKET: &str = "host.sock";

/// The version of [`Ask`] and [`Line`]: a change of a line that either end
/// reads takes the next. A new ask takes none, since a resident that does not
/// know it refuses it alone, and answers every other.
pub const PROTOCOL: u32 = 1;

/// How long a command waits for one line of the resident. The longest that
/// the resident takes for an answer is its wait of 30 seconds for a commit,
/// a push or a pull.
const LINE_WITHIN: Duration = Duration::from_secs(60);

/// The path of the resident's socket in millpond's state folder `state`.
pub fn socket(state: &Path) -> PathBuf {
    state.join(SOCKET)
}

/// What a command asks of a store beside weir's three asks. Each names the
/// store by its id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
pub enum Ask {
    /// The rows of the store's tables: each act, each offer, then
    /// [`Line::Read`].
    Read { store: String },
    /// The store's sync now.
    Sync { store: String },
    /// Waits at most `within_ms` for the copy to catch up with its object.
    CaughtUp { store: String, within_ms: u64 },
    /// Waits as a write waits for its push.
    Settle { store: String },
    /// The store's head.
    Head { store: String },
    /// Who is connected to the store, asked of the cloud for at most
    /// `within_ms`.
    Connected { store: String, within_ms: u64 },
}

impl Ask {
    /// The id of the store that the ask names.
    pub fn store(&self) -> &str {
        match self {
            Ask::Read { store }
            | Ask::Sync { store }
            | Ask::CaughtUp { store, .. }
            | Ask::Settle { store }
            | Ask::Head { store }
            | Ask::Connected { store, .. } => store,
        }
    }
}

/// One line of the answer to an [`Ask`], an object with one key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Line {
    /// An event's number, name and arguments.
    Act(u64, String, Value),
    Offer(Offered),
    /// The read has given each row.
    Read {},
    Sync(Synced),
    CaughtUp {},
    /// The copy did not catch up, in weir's words.
    Behind(String),
    Settled {},
    /// The number of the store's events, and the root of its hash tree.
    Head(u64, TreeHash),
    /// The name of each host that the cloud shows connected.
    Connected(Vec<String>),
    /// The cloud did not say who is connected, in weir's words.
    Unsaid(String),
    Refused(Refusal),
}

/// The refusal of an ask by `code`, for `why`.
pub fn refusal(code: Code, why: String, store: Option<&str>) -> Refusal {
    Refusal {
        code,
        why,
        store: store.map(str::to_string),
        at: None,
        event: None,
        last: None,
    }
}

/// How a commit that names the last event read went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Committed {
    Written,
    /// Another write came since the read, so nothing is written.
    Moved,
}

/// A connection to `millpond host`, which leads the store `id`.
pub struct Led {
    id: String,
    lines: Mutex<Connection>,
}

impl Led {
    /// The store `id` as the `millpond host` of the state folder `state`
    /// leads it; none where no resident answers there, or it does not lead
    /// the store.
    pub async fn reach(state: &Path, id: &str) -> Result<Option<Led>, String> {
        let path = socket(state);
        let stream = match UnixStream::connect(&path).await {
            Ok(stream) => stream,
            // No process listens, or none can at a path too long for one.
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound
                        | io::ErrorKind::ConnectionRefused
                        | io::ErrorKind::InvalidInput
                ) =>
            {
                return Ok(None)
            }
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        let mut lines =
            Connection::new(stream).map_err(|error| format!("{}: {error}", path.display()))?;
        let hello = CallerHello {
            client: "millpond".into(),
            version: env!("MILLPOND_REVISION").into(),
        };
        // A resident that ends as this command comes answers nothing.
        if lines.write(&hello).await.is_err() {
            return Ok(None);
        }
        let hello = match next(&mut lines).await {
            Ok(wire::Line::Hello(hello)) => hello,
            Ok(_) => return Err("millpond host answered with no hello".into()),
            Err(Lost::Ended) => return Ok(None),
            Err(lost) => return Err(lost.words()),
        };
        if (hello.protocol, hello.stores) != (PROTOCOL, wire::STORES) {
            return Err(format!(
                "millpond host, pid {}, is of another build, revision {}, whose lines this \
                 millpond does not read: restart it",
                hello.pid, hello.revision
            ));
        }
        let led = Led {
            id: id.to_string(),
            lines: Mutex::new(lines),
        };
        let store = led.id.clone();
        match led.one(&Ask::Sync { store }).await? {
            Line::Sync(_) => Ok(Some(led)),
            Line::Refused(refusal) if refusal.code == Code::Unserved => Ok(None),
            other => Err(unexpected(other)),
        }
    }

    /// The store's id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The rows of the store's tables now, with the number of the store's
    /// last event. An event that this build does not name has a number and
    /// no row, and a commit names it all the same.
    pub async fn rows(&self) -> Result<Rows, String> {
        let mut lines = self.lines.lock().await;
        loop {
            let (acts, offers) = tables(&mut lines, &self.id).await?;
            let read = acts.last().map_or(0, |(seq, _, _)| *seq);
            // None where an event with a row came after the tables were read.
            if let Some(last) = last(&mut lines, &self.id, read).await? {
                return Ok(Rows { acts, offers, last });
            }
        }
    }

    /// The store's sync now.
    pub async fn sync(&self) -> Result<Synced, String> {
        let store = self.id.clone();
        match self.one(&Ask::Sync { store }).await? {
            Line::Sync(sync) => Ok(sync),
            other => Err(unexpected(other)),
        }
    }

    /// Waits at most `within` for the copy to catch up with its object, or
    /// says why it has not.
    pub async fn caught_up(&self, within: Duration) -> Result<(), String> {
        let ask = Ask::CaughtUp {
            store: self.id.clone(),
            within_ms: millis(within),
        };
        match self.one(&ask).await? {
            Line::CaughtUp {} => Ok(()),
            Line::Behind(why) => Err(why),
            other => Err(unexpected(other)),
        }
    }

    /// Waits as a write waits for its push.
    pub async fn settle(&self) -> Result<(), String> {
        let store = self.id.clone();
        match self.one(&Ask::Settle { store }).await? {
            Line::Settled {} => Ok(()),
            other => Err(unexpected(other)),
        }
    }

    /// The store's head. A resident of an older build does not know the ask.
    pub async fn head(&self) -> Result<HeadAt, String> {
        let store = self.id.clone();
        match self.one(&Ask::Head { store }).await? {
            Line::Head(size, root) => Ok(HeadAt { size, root }),
            Line::Refused(refusal) if refusal.code == Code::Unread => Err(
                "the millpond host that runs here is of an older build, which does not give the \
                 store's head: restart it"
                    .into(),
            ),
            other => Err(unexpected(other)),
        }
    }

    /// The events of the store up to its settled number, after which an
    /// event's number can still change.
    pub async fn history(&self) -> Result<Vec<weir_tree::Event>, String> {
        let ask = wire::Ask::After {
            store: self.id.clone(),
            after: 0,
        };
        let mut lines = self.lines.lock().await;
        send(&mut lines, &ask).await?;
        let mut events: Vec<weir_tree::Event> = Vec::new();
        loop {
            match next(&mut lines).await.map_err(Lost::words)? {
                wire::Line::Event(event) => events.push(weir_tree::Event {
                    number: event.number,
                    parent: event.parent,
                    name: event.name,
                    args: event.args,
                    client: event.client,
                    session: event.session,
                }),
                // Each event after it follows as the log now holds it.
                wire::Line::Renumbered(kept) => events.retain(|event| event.number <= kept),
                wire::Line::At(at) => {
                    events.retain(|event| event.number <= at.settled);
                    return Ok(events);
                }
                wire::Line::Refused(refusal) => return Err(refusal.why),
                _ => return Err("millpond host answered a read with another line".into()),
            }
        }
    }

    /// The name of each host that the cloud shows connected to the store,
    /// asked of the cloud for at most `within`, or why that is not known. A
    /// resident of an older build does not know the ask.
    pub async fn connected_hosts(&self, within: Duration) -> Result<Vec<String>, String> {
        let ask = Ask::Connected {
            store: self.id.clone(),
            within_ms: millis(within),
        };
        match self.one(&ask).await? {
            Line::Connected(hosts) => Ok(hosts),
            Line::Unsaid(why) => Err(why),
            Line::Refused(refusal) if refusal.code == Code::Unread => Err(
                "the millpond host that runs here is of an older build, which does not tell who \
                 is connected: restart it"
                    .into(),
            ),
            other => Err(unexpected(other)),
        }
    }

    /// Commits `events` as one, and, where `last` names the last event that
    /// the caller read, only where that is still the store's last.
    pub async fn commit(
        &self,
        events: Vec<EventInput>,
        last: Option<u64>,
    ) -> Result<Committed, String> {
        let ask = wire::Ask::Commit {
            store: self.id.clone(),
            events: events
                .into_iter()
                .map(|event| {
                    let (name, args) = event.into_parts();
                    NewEvent { name, args }
                })
                .collect(),
            last,
        };
        let mut lines = self.lines.lock().await;
        send(&mut lines, &ask).await?;
        match next(&mut lines).await.map_err(Lost::words)? {
            wire::Line::Committed(_) => Ok(Committed::Written),
            wire::Line::Refused(refusal) if refusal.code == Code::Moved => Ok(Committed::Moved),
            wire::Line::Refused(refusal) => Err(refusal.why),
            _ => Err("millpond host answered a commit with another line".into()),
        }
    }

    /// The one line that answers `ask`.
    async fn one(&self, ask: &Ask) -> Result<Line, String> {
        let mut lines = self.lines.lock().await;
        send(&mut lines, ask).await?;
        next(&mut lines).await.map_err(Lost::words)
    }
}

/// `within` in whole milliseconds, as an ask gives it.
fn millis(within: Duration) -> u64 {
    u64::try_from(within.as_millis()).unwrap_or(u64::MAX)
}

/// The rows of a store's tables at one time.
pub struct Rows {
    /// Each event's number, name and arguments, in the store's order.
    pub acts: Vec<(u64, String, Value)>,
    pub offers: Vec<Offered>,
    /// The number of the store's last event.
    pub last: u64,
}

/// Each act and each offer of the tables of the store `id`.
async fn tables(
    lines: &mut Connection,
    id: &str,
) -> Result<(Vec<(u64, String, Value)>, Vec<Offered>), String> {
    let store = id.to_string();
    send(lines, &Ask::Read { store }).await?;
    let (mut acts, mut offers) = (Vec::new(), Vec::new());
    loop {
        match next(lines).await.map_err(Lost::words)? {
            Line::Act(seq, name, args) => acts.push((seq, name, args)),
            Line::Offer(offer) => offers.push(offer),
            Line::Read {} => return Ok((acts, offers)),
            other => return Err(unexpected(other)),
        }
    }
}

/// The number of the last event of the store `id`, where no event after
/// `read` is one that this build names; none otherwise.
async fn last(lines: &mut Connection, id: &str, read: u64) -> Result<Option<u64>, String> {
    let ask = wire::Ask::After {
        store: id.to_string(),
        after: read,
    };
    send(lines, &ask).await?;
    let mut named = false;
    loop {
        match next(lines).await.map_err(Lost::words)? {
            wire::Line::Event(event) => named |= NAMES.contains(&event.name.as_str()),
            wire::Line::At(at) => return Ok((!named).then_some(at.last)),
            // The numbers changed since the read, so the rows are old.
            wire::Line::Renumbered(_) => named = true,
            wire::Line::Refused(refusal) if refusal.code == Code::PastEnd => return Ok(None),
            wire::Line::Refused(refusal) => return Err(refusal.why),
            _ => return Err("millpond host answered a read with another line".into()),
        }
    }
}

/// What a line that answers no ask of its kind says: its refusal's words.
fn unexpected(line: Line) -> String {
    match line {
        Line::Refused(refusal) => refusal.why,
        _ => "millpond host answered with a line of another ask".into(),
    }
}

/// Why no line came.
enum Lost {
    Ended,
    Late,
    Unread(String),
}

impl Lost {
    fn words(self) -> String {
        match self {
            Lost::Ended => "millpond host ended before it answered".into(),
            Lost::Late => format!(
                "millpond host did not answer within {} seconds",
                LINE_WITHIN.as_secs()
            ),
            Lost::Unread(why) => format!("a line of millpond host does not read: {why}"),
        }
    }
}

async fn send<T: Serialize + Sync>(lines: &mut Connection, ask: &T) -> Result<(), String> {
    lines
        .write(ask)
        .await
        .map_err(|error| format!("millpond host took no ask: {error}"))
}

async fn next<T: DeserializeOwned>(lines: &mut Connection) -> Result<T, Lost> {
    let line = timeout(LINE_WITHIN, lines.next())
        .await
        .map_err(|_| Lost::Late)?
        .ok_or(Lost::Ended)?;
    serde_json::from_value(line).map_err(|error| Lost::Unread(error.to_string()))
}
