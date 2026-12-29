//! A tick: one pass over a drive's inbox on this host. It first waits for
//! the host's copy of the drive's store to hold what the cloud holds, and
//! fails where it does not in time, so it never answers that no offer
//! waits of a copy that has not caught up
//! (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up). It
//! then runs every adapter of the inbox that names this host and is due;
//! takes each offer
//! of a member's words in the drive's store that waits, the oldest first,
//! each as a capture with its own signal, one write of its own
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! the-service-manager-ticks-millpond), as a curation run's own reading
//! does in a tick's turn ([`crate::cut`]); reads the merge
//! queue's record of the branch of each open send to a place, on whichever
//! branch it landed, writing a landing once; reads Boom's sends after millpond's position for the
//! drive, taking each note whose version no elaboration made as a capture
//! with its own signal and leaving each other note to flume, each send one
//! commit with the position it moves to
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act,
//! a-note-on-a-narrative-reopens-the-elaboration-that-made-it,
//! a-reader-keeps-its-own-position); and, on the policy's host, which is
//! the host that the settings name, else the one that ran the newest
//! curation, proposes in Boom each new intent of a passed batch that the
//! cloud holds and Boom does not, once, and starts no work for it
//! (a-curation-run-opens-no-intent-and-starts-no-work), closes each rule's
//! item whose window has come, writing its brief of its signals' excerpts,
//! and sends each closed item of a rule that names a kind to a place of that
//! kind in the rule's repository, but an update that its repository's number
//! of a day, or its open line, holds until a person takes it
//! (instant-updates-have-brakes-alerts-and-an-off-switch). On any other host it says what waits for
//! the policy's host while the cloud does not show that one connected. It
//! holds the drive's store only to read it or to write,
//! never while an adapter, flume, sluice or boom runs, and after its last
//! write waits for every event of the host's copy to reach the cloud
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::{BTreeMap, HashMap};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use jiff::{Timestamp, Zoned};
use serde_json::{json, Value};
use weir_cadence::is_due;
use weir_resident::store::DriveId;
use weir_signals::{InboxAt, Outcome};

use crate::clock;
use crate::host::HostConfig;
use crate::intents;
use crate::items;
use crate::notes;
use crate::offers;
use crate::run;
use crate::send::{self, Launch};
use crate::settings::{AdapterSetting, ItemsGo, Keeper, Settings};
use crate::state;
use crate::store::open::Stores;
use crate::store::read::{self, Batch};
use crate::store::synced::{PushRefused, Synced};
use crate::store::write::{Act, Formed};
use crate::take::{settings_of, Taker};
use crate::updates::{self, Judged, Standing, Waiting};

/// One tick, which asks Boom by the program `boom`, and what it did, as
/// JSON. It is refused, with nothing done, where the drive's store
/// is not read from its source.
pub fn tick(taker: &Taker, host: &HostConfig, boom: Option<&Path>) -> Result<Value, String> {
    let mut errors: Vec<String> = Vec::new();
    let settings = taker.settings_from_source()?;
    let ran = run_due(taker, host, &settings);
    let offers::Took { taken, refused } = offers::take_waiting(taker, None)?;
    let refused = refused.into_iter();
    errors.extend(refused.map(|(key, why)| format!("{key}'s offer: {why}")));
    let landed = read_landings(taker, &mut errors)?;
    let notes = notes::read_sends(taker, boom, &mut errors)?;
    let drive = &taker.inbox.drive;
    let held = taker.stores.hold(drive)?;
    held.settle();
    // The events are read before the sync, as [`batches`] asks.
    let batches = held.acts().and_then(|acts| batches(&acts, &held.sync()?));
    held.shut();
    let batches = batches?;
    errors.extend(waits(&batches));
    let host = batches.policys_host();
    let (mut intents, mut closed) = (Vec::new(), Vec::new());
    let (mut sent, mut waiting) = (Vec::new(), Vec::new());
    if host == PolicysHost::Is(taker.machine) {
        let settings = &batches.settings;
        intents = propose_held(taker.stores, drive, boom, &batches, &mut errors);
        closed = close_due(taker, settings, &mut errors)?;
        if settings.items_go == ItemsGo::Sends {
            (sent, waiting) = send_closed(taker, settings, &mut errors)?;
        }
    } else {
        let mut left = unproposed(drive, boom, &batches, &mut errors);
        left.extend(items_left(&batches));
        tell(taker.stores, drive, &host, left, &mut errors);
    }
    let policy = match host {
        PolicysHost::Is(host) => json!({"host": host}),
        PolicysHost::None => json!({"host": null}),
        PolicysHost::Refused(why) => json!({"refused": why}),
    };
    Ok(json!({
        "drive": taker.inbox.drive.as_str(),
        "host": taker.machine,
        "at": clock::stamp(),
        "ran": ran,
        "offers": taken,
        "landed": landed,
        "notes": notes,
        "policy": policy,
        "closed": closed,
        "sent": sent,
        "waiting": waiting,
        "intents": intents,
        "errors": errors,
    }))
}

/// The batches that stand in a drive's store, by whether the cloud holds
/// each, with the settings that stood beside them, and the cloud's refusal
/// of the copy's push, where one stands.
pub(crate) struct Batches {
    settings: Settings,
    inbox: InboxAt,
    /// Those the cloud holds, or all of a store with no backend.
    held: Vec<Batch>,
    /// Those whose event still waits on the host's copy.
    waiting: Vec<Batch>,
    refusal: Option<PushRefused>,
}

/// The one host that does what the drive's policy asks of one host: it
/// proposes new intents, closes and sends.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PolicysHost<'a> {
    Is(&'a str),
    /// The settings name none, and no curation that the cloud holds ran.
    None,
    /// The policy is refused, for this reason, so nobody can tell.
    Refused(&'a str),
}

/// The host that `settings` name, else the one that ran the newest curation
/// of `held`, the batches that the cloud holds. No other batch counts, since
/// only the place of one of these in the store's order is the same for every
/// host.
pub(crate) fn policys_host<'a>(settings: &'a Settings, held: &'a [Batch]) -> PolicysHost<'a> {
    let keeper = match &settings.keeper {
        Ok(keeper) => keeper,
        Err(why) => return PolicysHost::Refused(why),
    };
    let newest = held.last().map(|batch| batch.passed.host.as_str());
    match keeper.host.as_deref().or(newest) {
        Some(host) => PolicysHost::Is(host),
        None => PolicysHost::None,
    }
}

impl Batches {
    fn policys_host(&self) -> PolicysHost<'_> {
        policys_host(&self.settings, &self.held)
    }
}

/// The batches that stand in a store whose events are `acts` and whose
/// sync is `sync`. The caller reads the events before the sync, so an event
/// that the cloud takes between the two is held in both, or waits until the
/// next tick.
pub(crate) fn batches(acts: &[(u64, String, Value)], sync: &Synced) -> Result<Batches, String> {
    let read = read::lay(acts)?;
    let settings = settings_of(&read)?;
    let (waiting, held) = standing(acts, read.batches, sync);
    Ok(Batches {
        settings,
        inbox: read.inbox,
        held,
        waiting,
        refusal: sync.push_refusal().cloned(),
    })
}

/// `batches`, which the events `acts` hold, as those that wait on the host's
/// copy and those that the cloud holds. The events that the cloud lacks are
/// the last of the copy, as many as the sync says wait
/// (a-refused-push-waits-on-its-copy-and-is-shown).
pub(crate) fn standing(
    acts: &[(u64, String, Value)],
    batches: Vec<Batch>,
    sync: &Synced,
) -> (Vec<Batch>, Vec<Batch>) {
    let lacks: Vec<u64> = acts
        .iter()
        .rev()
        .take(sync.waiting())
        .map(|(seq, _, _)| *seq)
        .collect();
    batches
        .into_iter()
        .partition(|batch| lacks.contains(&batch.seq))
}

/// How long a proposal waits for another process of this computer that
/// proposes for the same drive.
const TURN: Duration = Duration::from_secs(30);

/// How long it waits between its tries.
const TURN_AGAIN: Duration = Duration::from_millis(100);

/// This computer's turn to propose for `drive`, which ends with the file or
/// with its process. A tick and a sort that run at once would each find
/// that Boom lacks an intent, and each propose it.
fn turn(stores: &Stores, drive: &DriveId, within: Duration) -> Result<File, String> {
    let folder = stores.state.join("proposals");
    let path = folder.join(format!("{}.lock", drive.as_str()));
    let named = |error: std::io::Error| format!("{}: {error}", path.display());
    std::fs::create_dir_all(&folder).map_err(named)?;
    let file = File::create(&path).map_err(named)?;
    let until = Instant::now() + within;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if Instant::now() < until => {
                std::thread::sleep(TURN_AGAIN);
            }
            Err(TryLockError::WouldBlock) => {
                return Err(format!(
                    "another millpond of this computer still proposed after {} seconds; the next \
                     tick proposes what is left",
                    within.as_secs()
                ))
            }
            Err(TryLockError::Error(error)) => return Err(named(error)),
        }
    }
}

/// Proposes in Boom, by the program `boom`, each new intent of the batches
/// of `drive` that the cloud holds, where `machine` is the policy's host,
/// and gives the names proposed. On another host it says in `errors` what
/// waits, as [`tell`] does. A batch that the cloud lacks goes to `errors`
/// too, on whichever host's copy it waits: an intent proposed before its
/// batch reaches the cloud would show a card whose batch no other reader
/// has.
pub(crate) fn propose(
    stores: &Stores,
    drive: &DriveId,
    machine: &str,
    boom: Option<&Path>,
    batches: &Batches,
    errors: &mut Vec<String>,
) -> Vec<String> {
    errors.extend(waits(batches));
    let host = batches.policys_host();
    if host == PolicysHost::Is(machine) {
        return propose_held(stores, drive, boom, batches, errors);
    }
    let left = unproposed(drive, boom, batches, errors);
    tell(stores, drive, &host, left, errors);
    Vec::new()
}

/// Proposes each new intent of the batches that the cloud holds, in this
/// computer's turn, on the policy's host.
fn propose_held(
    stores: &Stores,
    drive: &DriveId,
    boom: Option<&Path>,
    batches: &Batches,
    errors: &mut Vec<String>,
) -> Vec<String> {
    let new = |batch: &Batch| !batch.passed.intents.is_empty();
    if !batches.held.iter().any(new) {
        return Vec::new();
    }
    // Boom is asked what it holds only within the turn, so it answers with
    // what the turn before this one proposed.
    let _turn = match turn(stores, drive, TURN) {
        Ok(turn) => turn,
        Err(why) => {
            errors.push(format!("the new intents are not proposed: {why}"));
            return Vec::new();
        }
    };
    intents::propose_new(boom, drive.as_str(), &batches.held, errors)
}

/// Each new intent of the batches that the cloud holds and Boom does not,
/// as [`tell`] words it.
fn unproposed(
    drive: &DriveId,
    boom: Option<&Path>,
    batches: &Batches,
    errors: &mut Vec<String>,
) -> Vec<String> {
    match intents::lacking(boom, drive.as_str(), &batches.held) {
        Ok(lacking) => lacking
            .into_iter()
            .map(|(batch, intent)| {
                let (intent, batch) = (intent.name.as_str(), batch.batch.as_str());
                format!("the new intent {intent} of the batch {batch}")
            })
            .collect(),
        Err(why) => {
            errors.push(format!("Boom's intents: {why}"));
            Vec::new()
        }
    }
}

/// Each item that is due to close or to be sent, as [`tell`] words it.
fn items_left(batches: &Batches) -> Vec<String> {
    let Ok(keeper) = &batches.settings.keeper else {
        return Vec::new();
    };
    let closes = to_close(&batches.inbox, keeper, &clock::zoned()).into_iter();
    let mut left: Vec<String> = closes
        .map(|(item, _)| format!("the close of the item {item}"))
        .collect();
    if batches.settings.items_go == ItemsGo::Sends {
        let number = batches.settings.updates_a_day;
        let sends = updates::due(&batches.inbox, keeper, number, clock::now()).into_iter();
        left.extend(sends.map(|item| format!("the send of the item {item}")));
    }
    left
}

/// How long the ask waits whether the policy's host is connected.
const CONNECTED: Duration = Duration::from_secs(10);

/// Says in `errors` what each of `left` waits for and what to do, where
/// this host is not `host`, the policy's. It says nothing while the cloud
/// shows that host connected to the drive's store, since that one then does
/// it. The cloud is asked only where something is left.
pub(crate) fn tell(
    stores: &Stores,
    drive: &DriveId,
    host: &PolicysHost,
    left: Vec<String>,
    errors: &mut Vec<String>,
) {
    if left.is_empty() {
        return;
    }
    let why = match host {
        PolicysHost::Is(host) => {
            let unknown = match connected(stores, drive, host) {
                Ok(true) => return,
                Ok(false) => String::new(),
                Err(why) => format!(". Whether it is connected is not known: {why}"),
            };
            format!(
                "waits for the computer {host}. Run Millpond there, or name another computer in \
                 the settings, as `[policy] host`{unknown}"
            )
        }
        PolicysHost::None => "waits for a computer that may do it. Sort the drive once, or name \
                              a computer in the settings, as `[policy] host`"
            .to_string(),
        PolicysHost::Refused(why) => format!(
            "waits while the drive's settings are refused: {why}. Correct them, and record them \
             with `millpond settings --set`"
        ),
    };
    errors.extend(left.into_iter().map(|what| format!("{what} {why}")));
}

/// Whether the cloud shows `host` connected to the store of `drive`, or why
/// that is not known.
fn connected(stores: &Stores, drive: &DriveId, host: &str) -> Result<bool, String> {
    let held = stores.hold(drive)?;
    let hosts = held.connected_hosts(CONNECTED);
    held.shut();
    Ok(hosts?.iter().any(|connected| connected == host))
}

/// What the tick says of each batch that waits on the host's copy, with
/// the event that the cloud refused and its reason, where it refused one.
fn waits(batches: &Batches) -> Vec<String> {
    let why = match &batches.refusal {
        Some(refusal) => format!("the cloud refused `{}`: {}", refusal.event, refusal.reason),
        None => "the cloud has not taken its event yet".to_string(),
    };
    batches
        .waiting
        .iter()
        .map(|batch| {
            format!(
                "the batch {} waits on this host's copy, and no intent of it is proposed: {why}",
                batch.passed.batch.as_str()
            )
        })
        .collect()
}

/// Runs every adapter that names this host and is due: never run here, or
/// a time its schedule names has come since its last run, missed times
/// caught up once.
fn run_due(taker: &Taker, host: &HostConfig, settings: &Settings) -> Vec<Value> {
    let now = clock::zoned();
    let dir = &taker.inbox.state;
    settings
        .adapters
        .iter()
        .filter(|(_, setting)| setting.host == taker.machine)
        .filter_map(|(name, setting)| {
            if let Err(why) = &setting.schedule {
                return Some(json!({"adapter": name, "not_run": why}));
            }
            if !adapter_is_due(dir, name, setting, &now) {
                return None;
            }
            Some(match run::configured(taker, host, settings, name) {
                Ok(report) => json!({
                    "adapter": name,
                    "report": serde_json::from_str::<Value>(&report.to_json()).ok(),
                }),
                Err(why) => json!({"adapter": name, "error": why}),
            })
        })
        .collect()
}

/// Whether the adapter `name`, whose state lies in `dir`, is due at `now`:
/// never run here, or a time its schedule names has come since its last
/// run. One whose schedule does not read is never due.
pub(crate) fn adapter_is_due(
    dir: &Path,
    name: &str,
    setting: &AdapterSetting,
    now: &Zoned,
) -> bool {
    let Ok(schedule) = &setting.schedule else {
        return false;
    };
    let last = state::read(dir, name)
        .status
        .and_then(|status| status.ran_at.parse::<Timestamp>().ok());
    is_due(schedule, last, now)
}

/// One open send to a place: its item, its number on the item, its target
/// and its time.
pub(crate) struct OpenSend {
    pub(crate) item: String,
    send: i64,
    target: String,
    sent_at: String,
}

/// Each open send to a place, by item, number, target and time.
pub(crate) fn open_sends(inbox: &InboxAt) -> Vec<OpenSend> {
    items::names(inbox)
        .into_iter()
        .filter_map(|name| inbox.item(&name).map(|at| (name, at)))
        .flat_map(|(name, at)| {
            let settled: Vec<(String, String)> = at
                .sends
                .iter()
                .filter(|record| !record.is_send())
                .map(|record| (record.target.clone(), record.sent_at.clone()))
                .collect();
            (1..)
                .zip(at.sends.iter().filter(|record| record.is_send()))
                .filter(|(_, record)| send::place_of(&record.target).is_some())
                .filter(|(_, record)| {
                    !settled.contains(&(record.target.clone(), record.sent_at.clone()))
                })
                .map(|(n, record)| OpenSend {
                    item: name.clone(),
                    send: n,
                    target: record.target.clone(),
                    sent_at: record.sent_at.clone(),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Reads sluice's record of each open send's branch, the store let go,
/// and then writes each landing found, once, each one event: the landing
/// closes the send, so no later tick reads its branch again. Each
/// repository's records are read once for the tick, whatever the number
/// of its open sends.
fn read_landings(taker: &Taker, errors: &mut Vec<String>) -> Result<Vec<Value>, String> {
    let read = taker.stores.read(&taker.inbox.drive)?;
    let mut records: HashMap<String, Result<send::Landings, String>> = HashMap::new();
    let mut found = Vec::new();
    for open in open_sends(&read.inbox) {
        let Some((_, name, repository)) = send::place_of(&open.target) else {
            continue;
        };
        let records = records
            .entry(repository.to_string())
            .or_insert_with(|| send::Landings::read(repository));
        match records
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|r| r.of(name))
        {
            Ok(None) => {}
            Ok(Some(landing)) => found.push((open, landing)),
            Err(why) => errors.push(format!("{}'s landing: {why}", open.item)),
        }
    }
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let mut landed = Vec::new();
    for (open, (onto, revision)) in found {
        let outcome = Outcome::Landing(format!("{onto} {revision}"));
        let act = Act::Land {
            window: open.item.clone(),
            send: open.send,
            branch: onto.clone(),
            revision: revision.clone(),
        };
        let written = held.write(taker.machine, &clock::stamp(), |head| {
            let write = head
                .inbox
                .settle_send(&open.item, &open.target, &open.sent_at, &outcome)
                .map_err(|refused| refused.to_string())?;
            Ok((
                Some(Formed {
                    act: act.clone(),
                    write,
                }),
                (),
            ))
        });
        match written {
            Ok(()) => landed.push(json!({"item": open.item, "onto": onto, "revision": revision})),
            Err(why) => errors.push(format!("{}'s landing: {why}", open.item)),
        }
    }
    held.shut();
    Ok(landed)
}

/// Each open item of a rule whose window has come at `now`, with its rule:
/// a time the window names since the item was made, the making standing for
/// the window's last run, or at once for a rule with no window.
pub(crate) fn to_close(inbox: &InboxAt, keeper: &Keeper, now: &Zoned) -> Vec<(String, String)> {
    let mut due = Vec::new();
    for name in items::names(inbox) {
        let Some(at) = inbox.item(&name) else {
            continue;
        };
        let (Some(rule_name), None) = (&at.item.rule, &at.item.closed_at) else {
            continue;
        };
        let Some(rule) = keeper.rule(rule_name) else {
            continue;
        };
        let has_come = match &rule.window {
            None => true,
            Some(window) => is_due(window, at.item.named_at.parse().ok(), now),
        };
        if has_come {
            due.push((name, rule_name.clone()));
        }
    }
    due
}

/// Closes each rule's item whose window has come, as [`to_close`] gives
/// them. Each close is one event.
fn close_due(
    taker: &Taker,
    settings: &Settings,
    errors: &mut Vec<String>,
) -> Result<Vec<String>, String> {
    let Ok(keeper) = &settings.keeper else {
        return Ok(Vec::new());
    };
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let inbox = held.read()?.inbox;
    let mut closed = Vec::new();
    for (name, rule_name) in to_close(&inbox, keeper, &clock::zoned()) {
        let closed_at = clock::stamp();
        let act = Act::Close {
            window: name.clone(),
            rule: rule_name,
        };
        let written = held.write(taker.machine, &closed_at, |head| {
            let write = head
                .inbox
                .close_rule_item(&name, &closed_at)
                .map_err(|refused| refused.to_string())?;
            Ok((
                Some(Formed {
                    act: act.clone(),
                    write,
                }),
                (),
            ))
        });
        match written {
            Ok(()) => closed.push(name),
            Err(why) => errors.push(format!("{name}'s close: {why}")),
        }
    }
    held.shut();
    Ok(closed)
}

/// The number of a rule's one send of an item.
const SEND: i64 = 1;

/// Sends each item of [`updates::to_send`] to a place of its rule's kind in
/// the rule's repository: the launch first, the store let go while flume
/// launches, then the send formed again at the head and recorded as one
/// event, so no send is recorded before its place holds the brief. Right
/// before each launch [`updates::judge`] says whether the item starts: an update that waits is
/// asked of flume by no launch, and the first of a repository with no open
/// line opens it. Gives what was sent, and what waits of each repository.
fn send_closed(
    taker: &Taker,
    settings: &Settings,
    errors: &mut Vec<String>,
) -> Result<(Vec<Value>, Vec<Waiting>), String> {
    let Ok(keeper) = &settings.keeper else {
        return Ok((Vec::new(), Vec::new()));
    };
    let number = settings.updates_a_day;
    let inbox = taker.stores.read(&taker.inbox.drive)?.inbox;
    let mut standing = Standing::read(&inbox, clock::now());
    let mut waiting: BTreeMap<PathBuf, Waiting> = BTreeMap::new();
    let mut sent = Vec::new();
    for send in updates::to_send(&inbox, keeper) {
        let now = clock::now();
        let (counted, said) = match updates::judge(&standing, &send, number, now) {
            Judged::Start { counted, said } => (counted, said),
            Judged::Wait { line } => {
                let folder = send::expand(send.repository);
                if let Some(held) = waiting.get_mut(&folder) {
                    held.updates += 1;
                    continue;
                }
                let line = match line {
                    Some(line) => Some(line),
                    None => match updates::open_line(taker, &send, number, now) {
                        Ok(line) => {
                            standing.open(line.clone());
                            Some(line.key)
                        }
                        Err(why) => {
                            errors.push(format!("{}'s line: {why}", send.repository));
                            None
                        }
                    },
                };
                let held = Waiting {
                    repository: send.repository.to_string(),
                    line: line.map(|line| line.to_string()),
                    updates: 1,
                };
                waiting.insert(folder, held);
                continue;
            }
        };
        let name = send.item.clone();
        let by = format!("rule:{}", send.rule);
        let launch = Launch {
            kind: send.kind.to_string(),
            name: format!("{name}--{SEND}"),
            repository: send.repository.to_string(),
            brief: send.brief.to_string(),
            params: items::params(&inbox, &name),
            priority: send.priority,
            mark: format!(
                "millpond {} {name} send {SEND} asked by {by}",
                taker.inbox.drive.as_str()
            ),
        };
        let target = launch.target();
        if let Some(why) = unrecorded(&target) {
            errors.push(format!("{name}'s send by the rule {}: {why}", send.rule));
            continue;
        }
        let answer = match launch.run() {
            Ok(answer) => answer,
            Err(why) => {
                errors.push(why);
                continue;
            }
        };
        let at = clock::now();
        let sent_at = clock::stamp_of(at);
        // The place has started, so it counts in this tick even where the
        // store refuses its send; the next tick asks flume for it again.
        if counted {
            standing.count(send.repository, at);
        }
        let act = Act::Send {
            window: name.clone(),
            send: SEND,
            by,
            target: target.clone(),
        };
        let written = taker.stores.hold(&taker.inbox.drive).and_then(|held| {
            let written = held.write(taker.machine, &sent_at, |head| {
                let holds_a_send = head
                    .inbox
                    .item(&name)
                    .is_some_and(|at| at.sends.iter().any(|record| record.is_send()));
                if holds_a_send {
                    return Err(format!("{name} holds a send already"));
                }
                let write = head
                    .inbox
                    .send(&[name.as_str()], &target, &sent_at)
                    .map_err(|refused| refused.to_string())?;
                Ok((
                    Some(Formed {
                        act: act.clone(),
                        write,
                    }),
                    (),
                ))
            });
            held.shut();
            written
        });
        match written {
            Ok(()) => {
                let mut entry = json!({
                    "item": name,
                    "target": target,
                    "launch": launch.args(Path::new("<brief>"), Path::new("<params>")),
                    "params": launch.params,
                    "flume": serde_json::from_str::<Value>(&answer).unwrap_or(Value::String(answer)),
                });
                if let Some(said) = said {
                    entry["said"] = Value::String(said);
                }
                sent.push(entry);
            }
            Err(why) => errors.push(format!("{name}'s send: {why}")),
        }
    }
    Ok((sent, waiting.into_values().collect()))
}

/// Why a send to `target` is not launched, where weir reads a secret in the
/// target and so refuses the send's record. flume launches before the send
/// is recorded, so each later tick would launch it again.
fn unrecorded(target: &str) -> Option<&'static str> {
    weir_words::first_secret_in_written(target).map(|_| {
        "its target reads as a secret, which the drive's store does not record, so nothing is \
         launched"
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use futures::{SinkExt, StreamExt};
    use time::OffsetDateTime;
    use tokio::net::{TcpListener, TcpStream};
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
    use tokio_tungstenite::tungstenite::Message;
    use tokio_util::sync::CancellationToken;
    use tokio_util::task::TaskTracker;
    use weir_attach::{ConnectedHost, HostFacts};
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::cloud::{HOST, TOKEN};
    use weir_resident::kit::Cloud;
    use weir_resident::store::OpenStore;
    use weir_resident::sync::Attached;

    use super::*;
    use crate::boom::tests::script;
    use crate::events::Event;
    use crate::host::Inbox;
    use crate::store::drive::local;
    use crate::store::fixture::{self, palette_offer, signal, PALETTE};
    use crate::store::hold::hold;
    use crate::store::open::tests::attach_at;
    use crate::store::open::{self, STORE};
    use crate::store::{write, Scratch};

    /// The object's words where it refuses a batch, as the cloud words a
    /// refusal: the event's name, then why.
    const REFUSED: &str = "v1.BatchPassed is of no version that the cloud speaks for the store";

    /// The new intent of the tests' batch.
    const INTENT: &str = "the-shop-has-one-page";

    /// How long a test waits for a step of the sync.
    const STEP: Duration = Duration::from_secs(20);

    /// A door before weir's fake cloud, which passes each frame both ways
    /// and, while it refuses, answers each push in the object's place that
    /// it is refused, as the cloud's object answers one that fails its
    /// checks. weir's fake cloud refuses no push.
    struct Door {
        origin: String,
        refuses: Arc<AtomicBool>,
    }

    impl Door {
        /// A door to `cloud`, which refuses each push until it is opened.
        async fn before(cloud: &Cloud) -> Door {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let origin = format!("http://{}", listener.local_addr().unwrap());
            let refuses = Arc::new(AtomicBool::new(true));
            let (behind, refusing) = (cloud.origin.replace("http://", "ws://"), refuses.clone());
            tokio::spawn(async move {
                while let Ok((stream, _)) = listener.accept().await {
                    tokio::spawn(pass(stream, behind.clone(), refusing.clone()));
                }
            });
            Door { origin, refuses }
        }

        fn open(&self) {
            self.refuses.store(false, Ordering::SeqCst);
        }
    }

    /// Passes the frames of one socket to the cloud at `behind` and back.
    async fn pass(stream: TcpStream, behind: String, refuses: Arc<AtomicBool>) {
        let mut asked = None;
        let accepted =
            tokio_tungstenite::accept_hdr_async(stream, |request: &Request, response: Response| {
                let token = request.headers().get("authorization").cloned();
                asked = Some((request.uri().to_string(), token));
                Ok(response)
            })
            .await;
        let (Ok(host), Some((uri, token))) = (accepted, asked) else {
            return;
        };
        let mut request = format!("{behind}{uri}").into_client_request().unwrap();
        if let Some(token) = token {
            request.headers_mut().insert("authorization", token);
        }
        let (cloud, _) = tokio_tungstenite::connect_async(request).await.unwrap();
        let (mut to_host, mut from_host) = host.split();
        let (mut to_cloud, mut from_cloud) = cloud.split();
        loop {
            tokio::select! {
                frame = from_host.next() => {
                    let Some(Ok(frame)) = frame else { return };
                    let sent = match refused(&frame).filter(|_| refuses.load(Ordering::SeqCst)) {
                        Some(answer) => to_host.send(answer).await,
                        None => to_cloud.send(frame).await,
                    };
                    if sent.is_err() {
                        return;
                    }
                }
                frame = from_cloud.next() => {
                    let Some(Ok(frame)) = frame else { return };
                    if to_host.send(frame).await.is_err() {
                        return;
                    }
                }
            }
        }
    }

    /// The object's refusal of the push that `frame` asks, none where it
    /// asks no push.
    fn refused(frame: &Message) -> Option<Message> {
        let asked: Value = serde_json::from_str(frame.to_text().ok()?).ok()?;
        if !asked["tag"].as_str()?.ends_with("Push") {
            return None;
        }
        let error = json!({
            "_tag": "UnknownError",
            "cause": {"name": "PushRefused", "message": REFUSED},
        });
        let answer = json!({
            "_tag": "Exit",
            "requestId": asked["id"],
            "exit": {"_tag": "Failure", "cause": [{"_tag": "Fail", "error": error}]},
        });
        Some(Message::text(answer.to_string()))
    }

    /// The drive of the test's store, which its `host.toml` names.
    fn drive() -> DriveId {
        DriveId::new("d1").unwrap()
    }

    /// The attachment that syncs the drive's store with `cloud` through
    /// `door`, its `host.toml` in `folder`.
    fn attached(folder: &Path, cloud: &Cloud, door: &Door) -> Attached {
        let attached = cloud.attached(folder, "acme");
        let attachment = weir_attach::Attachment {
            host_id: HOST.into(),
            account_id: "acme".into(),
            cloud_origin: weir_attach::Origin::of_address(&door.origin).unwrap(),
            drives: vec![weir_attach::Drive {
                id: "d1".into(),
                name: None,
                stores: vec!["millpond".into()],
            }],
            tools: Default::default(),
        };
        weir_attach::write_attachment(&attached.host_toml, &attachment).unwrap();
        attached
    }

    /// Opens the drive's store in `state`, syncing through the cloud's
    /// attachment `attached`.
    async fn opened(state: &Path, attached: &Attached, tasks: &TaskTracker) -> OpenStore {
        let stop = CancellationToken::new();
        hold(
            state,
            &drive(),
            Some(attached.clone()),
            open::spoken(),
            tasks,
            &stop,
        )
        .await
        .unwrap()
    }

    /// Waits for `done` of the store's sync, for at most [`STEP`].
    async fn until(store: &OpenStore, what: &str, done: impl Fn(&SyncHealth) -> bool) {
        let end = tokio::time::Instant::now() + STEP;
        while !done(&store.health()) {
            let health = store.health();
            assert!(
                tokio::time::Instant::now() < end,
                "no {what} came: {health:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Whether the cloud holds each event of the copy.
    fn settled(health: &SyncHealth) -> bool {
        matches!(health, SyncHealth::Cloud(sync) if sync.waiting == 0)
    }

    /// A send to a folder is recorded, and one whose target reads as a
    /// secret is not launched.
    #[test]
    fn a_send_that_the_store_refuses_to_record_is_not_launched() {
        let mixed = ["Qx7Lm2Vt9Rb4", "Nc8Hs3Wd6Kf1", "Zp5Jy0Gu7Te2"].concat();
        for (repository, refused) in [
            ("~/Code/boomdrive".to_string(), false),
            ("acme/web".to_string(), false),
            (format!("~/{mixed}"), true),
        ] {
            let target = crate::send::target("update", "family--1", &repository);
            assert_eq!(unrecorded(&target).is_some(), refused, "{repository}");
        }
    }

    /// The cloud refuses the push of a batch: the tick names the batch, the
    /// event and the cloud's reason and hands Boom no batch, and the event
    /// waits on the copy. Once the cloud takes it, the next tick's batches
    /// are held and Boom is asked for the intent (curation, "A cloud that
    /// does not take the event yet", "The cloud takes it later").
    #[test]
    fn a_batch_the_cloud_refuses_waits_and_then_is_proposed() {
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let said = dir.path().join("said");
        let body = r#"case "$*" in *" intents --json") echo '{"format": "boom-intents/1", "stopped": null, "intents": []}' ;;
*) printf '%s\n' "$*" >> 'SAID' ;; esac"#
            .replace("SAID", said.to_str().unwrap());
        let boom = script(dir.path(), "boom", &body);
        let propose = |batches: &Batches, errors: &mut Vec<String>| {
            errors.extend(waits(batches));
            intents::propose_new(Some(&boom), "d1", &batches.held, errors)
        };
        runtime.block_on(async {
            let tasks = TaskTracker::new();
            let cloud = Cloud::serve().await;
            let door = Door::before(&cloud).await;
            let attached = attached(dir.path(), &cloud, &door);

            // The cloud holds the capture, which the host's copy pulls.
            let mut host = fixture::Host::new(HOST);
            let line = fixture::capture_line(PALETTE, "palette");
            let (name, args) = host.take_line(&line, None, "2026-12-15T09:10:00Z");
            cloud.write(&name, args);
            let store = opened(dir.path(), &attached, &tasks).await;
            until(&store, "event of the cloud", SyncHealth::caught_up).await;

            let joins = [(signal(PALETTE), INTENT)];
            let joins = joins
                .each_ref()
                .map(|(signal, intent)| (signal.as_str(), *intent));
            let passed = fixture::pass("2027-01-04-a", &joins, &[], &[INTENT]);
            let (name, args) = host.pass(passed, "2027-01-04T09:30:00Z");
            let event = Event::read(&name, args).unwrap();
            write::commit(&store, event).await.unwrap();
            until(
                &store,
                "refusal",
                |health| matches!(health, SyncHealth::Cloud(sync) if sync.push_refusal.is_some()),
            )
            .await;

            let stand = batches(&open::acts(&store).unwrap(), &Synced::of(&store)).unwrap();
            let mut errors = Vec::new();
            assert_eq!(propose(&stand, &mut errors), Vec::<String>::new());
            assert_eq!(errors.len(), 1, "{errors:?}");
            for word in ["2027-01-04-a", "`v1.BatchPassed`", REFUSED] {
                assert!(errors[0].contains(word), "{errors:?}");
            }
            assert!(!said.exists(), "boom was asked to propose");
            assert!(!settled(&store.health()));
            let names: Vec<String> = open::acts(&store)
                .unwrap()
                .into_iter()
                .map(|(_, name, _)| name)
                .collect();
            assert_eq!(names, ["v1.CaptureTaken", "v1.BatchPassed"]);
            store.shut().await.unwrap();

            door.open();
            let store = opened(dir.path(), &attached, &tasks).await;
            until(&store, "push taken", |health| {
                health.caught_up() && settled(health)
            })
            .await;
            let stand = batches(&open::acts(&store).unwrap(), &Synced::of(&store)).unwrap();
            let mut errors = Vec::new();
            assert_eq!(propose(&stand, &mut errors), [INTENT]);
            assert_eq!(errors, Vec::<String>::new());
            let said = std::fs::read_to_string(&said).unwrap();
            assert_eq!(said.lines().count(), 1, "{said}");
            store.shut().await.unwrap();
        });
    }

    /// The cloud has not answered the push yet: the tick names the batch,
    /// and proposes nothing of it (curation, "A batch that the cloud does
    /// not hold yet waits").
    #[test]
    fn a_batch_the_cloud_has_not_answered_waits() {
        let passed = fixture::pass("2027-01-04-a", &[("a#1", INTENT)], &[], &[INTENT]);
        let mut host = fixture::Host::new("altair");
        host.take_line(
            &fixture::capture_line("a", "palette"),
            None,
            "2026-12-15T09:10:00Z",
        );
        let (_, args) = host.pass(passed, "2027-01-04T09:30:00Z");
        let Ok(Event::BatchPassed(passed)) = Event::read("v1.BatchPassed", args) else {
            panic!("the batch was not read");
        };
        let said = waits(&Batches {
            settings: Settings::read(None).unwrap(),
            inbox: read::lay(&[]).unwrap().inbox,
            held: Vec::new(),
            waiting: vec![Batch { seq: 2, passed }],
            refusal: None,
        });
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("2027-01-04-a"), "{said:?}");
        assert!(said[0].contains("has not taken"), "{said:?}");
    }

    /// The batches of `hosts`, one each in the store's order, that the
    /// cloud holds, the last `waiting` of them not, beside `settings`.
    fn sorted_by(hosts: &[&'static str], waiting: usize, settings: &str) -> Batches {
        let mut stand: Vec<Batch> = Vec::new();
        for (n, name) in hosts.iter().enumerate() {
            let mut host = fixture::Host::new(name);
            let line = fixture::capture_line("a", "palette");
            host.take_line(&line, None, "2026-12-15T09:10:00Z");
            let passed = fixture::pass("2027-01-04-a", &[("a#1", INTENT)], &[], &[INTENT]);
            let (_, args) = host.pass(passed, "2027-01-04T09:30:00Z");
            let Ok(Event::BatchPassed(passed)) = Event::read("v1.BatchPassed", args) else {
                panic!("the batch was not read");
            };
            let seq = n as u64 + 1;
            stand.push(Batch { seq, passed });
        }
        let waiting = stand.split_off(hosts.len() - waiting);
        Batches {
            settings: Settings::read(Some(settings)).unwrap(),
            inbox: read::lay(&[]).unwrap().inbox,
            held: stand,
            waiting,
            refusal: None,
        }
    }

    /// The policy's host is the one that the settings name, else the one
    /// that ran the newest curation that the cloud holds (curation, "One
    /// host carries out the policy").
    #[test]
    fn the_policys_host_is_the_named_one_else_the_newest_curations() {
        let named = "[policy]\nhost = \"rigel\"\n";
        for (hosts, waiting, settings, host) in [
            (&["altair", "vega"][..], 0, "", PolicysHost::Is("vega")),
            (&["altair", "vega"], 1, "", PolicysHost::Is("altair")),
            (&["altair", "vega"], 0, named, PolicysHost::Is("rigel")),
            (&["altair"], 1, "", PolicysHost::None),
            (&[], 0, "", PolicysHost::None),
            (&[], 0, named, PolicysHost::Is("rigel")),
        ] {
            let batches = sorted_by(hosts, waiting, settings);
            assert_eq!(batches.policys_host(), host, "{hosts:?} {settings}");
        }
        let refused = "[policy]\nhosts = \"altair\"\n";
        let batches = sorted_by(&["altair"], 0, refused);
        let mut errors = Vec::new();
        let left = vec!["the new intent a".to_string()];
        let scratch = Scratch::new();
        let host = batches.policys_host();
        tell(&scratch.stores, &local(), &host, left, &mut errors);
        assert_eq!(errors.len(), 1);
        for word in ["`policy.hosts`", "millpond settings --set"] {
            assert!(errors[0].contains(word), "{errors:?}");
        }
    }

    /// What waits for the policy's host is told while the cloud does not
    /// show that host connected, and not while it does (curation, "The
    /// policy's host is connected").
    #[test]
    fn what_waits_is_told_only_while_its_host_is_not_connected() {
        let (scratch, cloud) = family();
        let drive = DriveId::new(FAMILY).unwrap();
        let told = || {
            let mut errors = Vec::new();
            let left = vec!["the close of the item a".to_string()];
            let host = PolicysHost::Is("vega");
            tell(&scratch.stores, &drive, &host, left, &mut errors);
            errors
        };
        let said = told();
        assert_eq!(said.len(), 1, "{said:?}");
        for word in [
            "the close of the item a",
            "the computer vega",
            "[policy] host",
        ] {
            assert!(said[0].contains(word), "{said:?}");
        }
        cloud.say_connected(vec![ConnectedHost {
            facts: HostFacts {
                host: "vega".into(),
                signer: None,
                signer_key_fingerprint: None,
                platforms: Vec::new(),
                free_cpu_cores: 1.0,
                free_memory_bytes: 0,
                is_draining: false,
                unpushable_repositories: Vec::new(),
            },
            last_seen_at: OffsetDateTime::UNIX_EPOCH,
        }]);
        assert_eq!(told(), Vec::<String>::new());
    }

    /// A second process of the computer has no turn to propose for a drive
    /// while the first has it, one for another drive has its own, and the
    /// turn is free once the first ends (curation, "A tick beside a sort").
    #[test]
    fn one_process_of_a_computer_proposes_for_a_drive_at_a_time() {
        let scratch = Scratch::new();
        let taken = |drive: &DriveId| turn(&scratch.stores, drive, Duration::ZERO);
        let first = taken(&local()).unwrap();
        let why = taken(&local()).unwrap_err();
        assert!(why.contains("another millpond of this computer"), "{why}");
        taken(&drive()).unwrap();
        drop(first);
        taken(&local()).unwrap();
    }

    /// The attached drive.
    const FAMILY: &str = "family";

    /// A host that keeps no copy yet of the drive [`FAMILY`], which its
    /// account's `host.toml` attaches to a stand-in for the cloud, whose
    /// object holds the palette's offer.
    fn family() -> (Scratch, Cloud) {
        let mut scratch = Scratch::new();
        let cloud = scratch.stores.block_on(Cloud::serve());
        attach_at(
            &cloud.origin,
            scratch.stores.accounts.folder(),
            "acc-a",
            &[(FAMILY, None)],
            &[STORE],
        );
        let tokens = cloud.attached(scratch.dir.path(), "acc-a").tokens;
        scratch.stores.accounts = scratch.stores.accounts.clone().given(tokens);
        let (name, args) = palette_offer();
        cloud.write(&name, args);
        (scratch, cloud)
    }

    /// One tick of `drive` on the host deneb, which has no boom.
    fn ticked(scratch: &Scratch, drive: DriveId) -> Result<Value, String> {
        let inbox = Inbox {
            drive,
            bank: scratch.dir.path().join("bank"),
            state: scratch.dir.path().join("adapters"),
        };
        let taker = Taker {
            inbox: &inbox,
            stores: &scratch.stores,
            machine: "deneb",
            limit: None,
        };
        tick(&taker, &HostConfig::default(), None)
    }

    /// The first tick of a fresh copy takes the offer that the cloud holds,
    /// and its take reaches the cloud (offer-intake, "An offer that only
    /// the cloud holds").
    #[test]
    fn a_tick_on_a_fresh_copy_takes_the_offer_the_cloud_holds() {
        let (scratch, cloud) = family();
        let answer = ticked(&scratch, DriveId::new(FAMILY).unwrap()).unwrap();
        assert_eq!(answer["offers"], json!([PALETTE]), "{answer}");
        assert_eq!(answer["errors"], json!([]), "{answer}");
        assert_eq!(cloud.log().len(), 2, "{:?}", cloud.log());
    }

    /// A tick whose first pull never ends is refused once its wait ends,
    /// saying why, and takes nothing (drive-store, "A tick whose first
    /// pull does not end").
    #[test]
    fn a_tick_whose_pull_never_ends_is_refused() {
        let (mut scratch, cloud) = family();
        scratch.stores = scratch.stores.clone().waiting(Duration::from_millis(500));
        cloud.hold_pulls_of(TOKEN);
        let why = ticked(&scratch, DriveId::new(FAMILY).unwrap()).unwrap_err();
        assert!(why.contains("millpond_family has not caught up"), "{why}");
        assert!(why.contains("after a wait of 500 ms"), "{why}");
        assert_eq!(cloud.log().len(), 1, "{:?}", cloud.log());
    }

    /// A drive with no cloud waits for no pull (drive-store, "A tick of a
    /// drive with no cloud").
    #[test]
    fn a_tick_of_a_drive_with_no_cloud_waits_for_nothing() {
        let mut scratch = Scratch::new();
        scratch.stores = scratch.stores.clone().waiting(Duration::ZERO);
        let answer = ticked(&scratch, local()).unwrap();
        assert_eq!(answer["offers"], json!([]), "{answer}");
    }
}
