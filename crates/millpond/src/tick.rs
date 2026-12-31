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
//! kind in the rule's repository, or, where the rule names none, to one in
//! each repository that the item's versions are offered to
//! (a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases),
//! but an update that its repository's number of a day, or its open line,
//! holds until a person takes it
//! (instant-updates-have-brakes-alerts-and-an-off-switch). In a drive of an
//! account it launches a place only by settings that a member signed
//! ([`signed`]). On any other host
//! it says what waits for the policy's host while the cloud does not show
//! that one connected. It holds the drive's store only to read it or to
//! write, never while an adapter, flume, sluice or boom runs, and after its
//! last write waits for every event of the host's copy to reach the cloud
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use jiff::{Timestamp, Zoned};
use livestore_schema::Event as _;
use serde_json::{json, Value};
use weir_cadence::is_due;
use weir_resident::store::DriveId;
use weir_signals::{InboxAt, Outcome};

use crate::clock;
use crate::events::v1;
use crate::host::HostConfig;
use crate::intents;
use crate::items;
use crate::landings::Landings;
use crate::notes;
use crate::offers;
use crate::refusals::{self, Refusals};
use crate::run;
use crate::send::{self, Launch, NoFolder, Place, Places};
use crate::settings::signed::{self, Standing as LedgerStanding};
use crate::settings::{AdapterSetting, ItemsGo, Keeper, Settings};
use crate::starts::{self, Held, Start};
use crate::state;
use crate::store::ledger;
use crate::store::open::Stores;
use crate::store::read::{self, Batch, Read};
use crate::store::synced::{PushRefused, Synced};
use crate::store::write::{Act, Formed};
use crate::take::Taker;
use crate::updates::{self, Judged, Standing, Waiting};

/// One tick, which asks Boom by the program `boom`, and what it did, as
/// JSON. It is refused, with nothing done, where the drive's store
/// is not read from its source.
pub fn tick(taker: &Taker, host: &HostConfig, boom: Option<&Path>) -> Result<Value, String> {
    let ledger = || {
        let ledger = ledger::read(taker.stores, &taker.inbox.drive)?;
        Ok(Box::new(ledger) as Box<dyn LedgerStanding>)
    };
    tick_by(taker, host, boom, &ledger)
}

/// One tick, as [`tick`] runs it, which reads the account's ledger by
/// `ledger`, only where it is about to launch.
fn tick_by(
    taker: &Taker,
    host: &HostConfig,
    boom: Option<&Path>,
    ledger: &signed::Read<'_>,
) -> Result<Value, String> {
    let mut errors: Vec<String> = Vec::new();
    let mut folders = Folders::new(&taker.inbox.state);
    let settings = taker.settings_from_source()?;
    // What this tick brings is news to the drive's rules, so the host has
    // begun before it.
    let began = state::begin(&taker.inbox.state, clock::now())?;
    let ran = run_due(taker, host, &settings);
    let offers::Took { taken, refused } = offers::take_waiting(taker, None)?;
    let refused = refused.into_iter();
    errors.extend(refused.map(|(key, why)| format!("{key}'s offer: {why}")));
    let landed = read_landings(taker, &mut folders, &mut errors)?;
    let notes = notes::read_sends(taker, boom, &mut errors)?;
    let drive = &taker.inbox.drive;
    let held = taker.stores.hold(drive)?;
    held.settle();
    // The events are read before the sync, as [`batches`] asks.
    let batches = held
        .acts()
        .and_then(|acts| batches(&acts, &held.sync()?, Some(began)));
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
            let may_start = || signed::check(taker.stores, drive, &batches.saves, ledger);
            (sent, waiting) = send_closed(
                taker,
                settings,
                &may_start,
                &closed,
                &mut folders,
                &mut errors,
            )?;
        }
    } else {
        let mut left = unproposed(drive, boom, &batches, &mut errors);
        left.extend(items_left(&batches));
        tell(taker.stores, drive, &host, left, &mut errors);
    }
    let passed_over = folders.keep(&mut errors);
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
        "passed_over": passed_over,
        "intents": intents,
        "errors": errors,
    }))
}

/// The batches that stand in a drive's store, by whether the cloud holds
/// each, with the settings that stood beside them, and the cloud's refusal
/// of the copy's push, where one stands.
pub(crate) struct Batches {
    settings: Settings,
    /// The number and the arguments of each save of the settings, in the
    /// store's order: `settings` are the last one's.
    saves: Vec<(u64, Value)>,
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
pub(crate) fn batches(
    acts: &[(u64, String, Value)],
    sync: &Synced,
    began: Option<Timestamp>,
) -> Result<Batches, String> {
    let read = read::lay(acts)?;
    let settings = starts::settings_here(&read, began)?;
    let (waiting, held) = standing(acts, read.batches, sync);
    let saves = acts
        .iter()
        .filter(|(_, name, _)| name == v1::SettingsSet::NAME)
        .map(|(number, _, args)| (*number, args.clone()))
        .collect();
    Ok(Batches {
        settings,
        saves,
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
        let sends = updates::due(
            &batches.inbox,
            keeper,
            number,
            clock::now(),
            &BTreeSet::new(),
            &Refusals::default(),
        )
        .into_iter();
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
                Ok(ran) => {
                    let mut entry = json!({
                        "adapter": name,
                        "report": ran.report.to_json().ok(),
                    });
                    if let Some(why) = ran.without_trust {
                        entry["without_trust"] = Value::String(why);
                    }
                    entry
                }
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

/// One open send to a place: its item, its number as its event records it,
/// its target and its time.
pub(crate) struct OpenSend {
    pub(crate) item: String,
    send: i64,
    pub(crate) target: String,
    sent_at: String,
}

/// Each open send to a place, by item, number, target and time.
pub(crate) fn open_sends(read: &Read) -> Vec<OpenSend> {
    let inbox = &read.inbox;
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
            at.sends
                .iter()
                .filter(|record| record.is_send() && send::place_of(&record.target).is_some())
                .filter(|record| {
                    !settled.contains(&(record.target.clone(), record.sent_at.clone()))
                })
                .filter_map(|record| {
                    Some(OpenSend {
                        send: *read.numbers.get(&name)?.get(&record.target)?,
                        item: name.clone(),
                        target: record.target.clone(),
                        sent_at: record.sent_at.clone(),
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Reads sluice's record of each open send's branch, the store let go,
/// and then writes each landing found, once, each one event: the landing
/// closes the send, so no later tick reads its branch again, and one that
/// would not close it is refused by the write and named in `errors`. Each
/// repository's records are read once for the tick, whatever the number
/// of its open sends, and each branch's only where sluice changed them since
/// the last tick read them ([`crate::landings`]).
fn read_landings(
    taker: &Taker,
    folders: &mut Folders,
    errors: &mut Vec<String>,
) -> Result<Vec<Value>, String> {
    let read = taker.stores.read(&taker.inbox.drive)?;
    let before = state::landings(&taker.inbox.state);
    let mut kept = before.clone();
    let mut records: HashMap<String, Result<Option<Landings>, String>> = HashMap::new();
    let mut found = Vec::new();
    for open in open_sends(&read) {
        let Some((_, name, repository)) = send::place_of(&open.target) else {
            continue;
        };
        let records =
            records
                .entry(repository.to_string())
                .or_insert_with(|| match folders.of(repository) {
                    Ok(dir) => Landings::read(dir, &mut kept).map(Some),
                    Err(NoFolder::NoClone(_)) => Ok(None),
                    Err(NoFolder::Unknown(why)) => Err(why),
                });
        match records
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|read| read.as_ref().map_or(Ok(None), |read| read.of(name)))
        {
            Ok(None) => {}
            Ok(Some(landing)) => found.push((open, landing)),
            Err(why) => errors.push(format!("{}'s landing: {why}", open.item)),
        }
    }
    if kept != before {
        if let Err(why) = state::keep_landings(&taker.inbox.state, &kept) {
            errors.push(why);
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

/// Starts each place that a closed item owes, as [`starts::all_owed`] gives
/// them: the launch first, the store let go while flume launches, then the
/// send formed again at the head and recorded as one event, so no send is
/// recorded before its place holds the brief. Gives what was sent, and what
/// waits of each repository.
///
/// A tick that was cut off between the two left a place that no send names.
/// So flume is asked for its places before any launch, once, and
/// [`record_found`] records each first. Such a place was made, so none is
/// held for its repository's number of the day, and each update among them
/// counts in it. Then [`updates::judge`] says of each start whether it goes:
/// an update that waits is asked of flume by no launch, and the first of a
/// repository with no open line opens it. A start takes its number only as
/// it is launched. One that flume refuses is named in `errors` and holds up
/// no other; its repository's line in the Inbox says why, and a later tick
/// tries it again, at growing distances ([`crate::refusals`]). One whose repository has no clone
/// here is passed over ([`Folders`]). While flume does not say which places
/// it holds, nothing is launched, and while it does not say who asked for a place that is named
/// for an item, nothing of that item is.
///
/// `may_start` says whether work may start by `settings`, or why not. It is asked
/// once, right before the first launch. Where it refuses, `errors` says why
/// once, and no start is launched, counted or refused.
///
/// A text that an item states as an advisory and that is none is said by the
/// tick that closed the item, one of `closed`, and so once.
fn send_closed(
    taker: &Taker,
    settings: &Settings,
    may_start: &dyn Fn() -> Result<(), String>,
    closed: &[String],
    folders: &mut Folders,
    errors: &mut Vec<String>,
) -> Result<(Vec<Value>, Vec<Waiting>), String> {
    let Ok(keeper) = &settings.keeper else {
        return Ok((Vec::new(), Vec::new()));
    };
    let drive = &taker.inbox.drive;
    let number = settings.updates_a_day;
    let mut sent = Vec::new();
    let read = taker.stores.read(drive)?;
    let (found, unsent) = record_found(taker, keeper, &read, folders, &mut sent, errors);
    let read = taker.stores.read(drive)?;
    let mut standing = Standing::read(&read.inbox, clock::now());
    for (item, repository) in unsent {
        // Where the store holds a send there, that send is counted.
        if !Held::of(&read, &item).is_sent_to(&repository) {
            standing.count_update(&read.inbox, &item, &repository, clock::now());
        }
    }
    let mut waiting: BTreeMap<PathBuf, Waiting> = BTreeMap::new();
    let mut numbers: HashMap<String, Held> = HashMap::new();
    let owed = starts::all_owed(&read.inbox, keeper);
    let mut refusals = Refusals::read(&taker.inbox.state);
    refusals.forget_settled(&owed);
    // The repositories with a start that this tick could not ask flume for.
    let mut unknown: BTreeSet<PathBuf> = BTreeSet::new();
    let mut may_launch: Option<bool> = None;
    for start in owed {
        let item = &start.item;
        if closed.contains(item) {
            folders.say(updates::unknown_advisories(&start));
        }
        if let Some(why) = unrecorded(&target_of(&start, 1)) {
            errors.push(format!("{item}'s send by the rule {}: {why}", start.rule));
            unknown.insert(send::expand(&start.repository));
            continue;
        }
        let wrong = |why: &str| format!("{item} in {}: {why}", start.repository);
        let folder = match folders.of(&start.repository) {
            Ok(folder) => folder,
            Err(why) => {
                unknown.insert(send::expand(&start.repository));
                if let NoFolder::Unknown(why) = why {
                    errors.push(wrong(&why));
                }
                continue;
            }
        };
        let Some(places) = found.get(item) else {
            unknown.insert(send::expand(&start.repository));
            continue;
        };
        // A place found there whose record was refused above is the start.
        if places
            .iter()
            .any(|place| place.repository == start.repository)
        {
            continue;
        }
        let now = clock::now();
        let said = match updates::judge(&standing, &read.inbox, &start, number, now) {
            Judged::Start { said, .. } => said,
            Judged::Later => {
                held_back(&mut waiting, &start.repository).taken += 1;
                continue;
            }
            Judged::Wait { line } => {
                let held = held_back(&mut waiting, &start.repository);
                held.updates += 1;
                if held.updates > 1 {
                    continue;
                }
                let line = match line {
                    Some(line) => Some(line),
                    None => match updates::open_line(taker, &start, number, now) {
                        Ok(line) => {
                            standing.open(line.clone());
                            Some(line.key)
                        }
                        Err(why) => {
                            errors.push(format!("{}'s line: {why}", start.repository));
                            None
                        }
                    },
                };
                held.line = line.map(|line| line.to_string());
                continue;
            }
        };
        if refusals.hold(&start, now) {
            continue;
        }
        let may_launch =
            *may_launch.get_or_insert_with(|| may_start().map_err(|why| errors.push(why)).is_ok());
        if !may_launch {
            unknown.insert(send::expand(&start.repository));
            continue;
        }
        let held = numbers.entry(item.clone()).or_insert_with(|| {
            let mut held = Held::of(&read, item);
            held.see(places);
            held
        });
        let n = held.take();
        let launch = Launch {
            kind: start.kind.clone(),
            name: send::name(item, n),
            repository: start.repository.clone(),
            folder,
            brief: start.brief.clone(),
            params: start.params.clone(),
            priority: start.priority,
            mark: send::mark(drive, item, n, &start.rule, &start.repository),
        };
        let target = launch.target();
        let answer = match launch.run() {
            Ok(answer) => answer,
            Err(why) => {
                errors.push(wrong(&why));
                let now = clock::now();
                refusals.refused(&start, now);
                if let Err(why) =
                    refusals::open_line(taker, &start, &why, refusals.lasts(&start), now)
                {
                    errors.push(format!("{}'s line: {why}", start.repository));
                }
                continue;
            }
        };
        refusals.took(&start);
        // The place has started, so it counts in this tick even where the
        // store refuses its send; the next tick finds the place.
        standing.count_update(&read.inbox, item, &start.repository, clock::now());
        match record_send(taker, item, &start.rule, n, &target) {
            Ok(()) => {
                let mut entry = json!({
                    "item": item,
                    "target": target,
                    "launch": launch.args(Path::new("<brief>"), Path::new("<params>")),
                    "params": launch.params,
                    "flume": serde_json::from_str(&answer).unwrap_or(Value::String(answer)),
                });
                if let Some(said) = said {
                    entry["said"] = Value::String(said);
                }
                sent.push(entry);
            }
            Err(why) => errors.push(wrong(&why)),
        }
    }
    if let Err(why) = refusals.keep(&taker.inbox.state) {
        errors.push(why);
    }
    let now = clock::now();
    if let Err(why) = refusals::answer_lines(taker, &read.inbox, &refusals, &unknown, now) {
        errors.push(format!("a line of refused work is not answered: {why}"));
    }
    Ok((sent, waiting.into_values().collect()))
}

/// What `waiting` holds of `repository`, whose start this tick holds back.
fn held_back<'a>(waiting: &'a mut BTreeMap<PathBuf, Waiting>, repository: &str) -> &'a mut Waiting {
    waiting
        .entry(send::expand(repository))
        .or_insert_with(|| Waiting {
            repository: repository.to_string(),
            line: None,
            updates: 0,
            taken: 0,
        })
}

/// The target of `start`'s send, were `n` its number.
fn target_of(start: &Start, n: i64) -> String {
    send::target(&start.kind, &send::name(&start.item, n), &start.repository)
}

/// The places that flume holds of each item, by the item.
type Found = HashMap<String, Vec<Place>>;

/// Records the send of each place of an item with work to start that no send
/// of `read` names, for the repository that the place runs in, and adds each
/// to `sent`. It gives the places that flume holds of each such item, and
/// the item and the repository of each place whose send the store refused.
/// An item is left out where flume does not say which are its places, which
/// `errors` names, or where this host has no clone of any repository that it
/// is still to start in: until one stands millpond does not know a place
/// that a stopped tick left, and `flume list` shows it.
fn record_found(
    taker: &Taker,
    keeper: &Keeper,
    read: &Read,
    folders: &mut Folders,
    sent: &mut Vec<Value>,
    errors: &mut Vec<String>,
) -> (Found, Vec<(String, String)>) {
    let mut places: Option<Option<Places>> = None;
    let (mut found, mut unsent) = (Found::new(), Vec::new());
    for item in starts::closed(&read.inbox) {
        let owed = starts::owed(&read.inbox, keeper, &item);
        let Some(rule) = owed.first().map(|start| start.rule.clone()) else {
            continue;
        };
        let mut can_start = owed
            .iter()
            .filter(|start| unrecorded(&target_of(start, 1)).is_none());
        if !can_start.any(|start| folders.of(&start.repository).is_ok()) {
            continue;
        }
        let places = places.get_or_insert_with(|| {
            Places::read()
                .map_err(|why| errors.push(format!("no place is started: {why}")))
                .ok()
        });
        let Some(places) = places else {
            continue;
        };
        let of_item = match places.of(&taker.inbox.drive, &item) {
            Ok(of_item) => of_item,
            Err(why) => {
                errors.push(format!("{item}: {why}"));
                continue;
            }
        };
        for (n, place) in starts::unrecorded(read, &item, &of_item) {
            let target = place.target();
            match record_send(taker, &item, &rule, n, &target) {
                Ok(()) => sent.push(json!({
                    "item": item,
                    "target": target,
                    "found": place.place,
                })),
                Err(why) => {
                    errors.push(format!("{item} in {}: {why}", place.repository));
                    unsent.push((item.clone(), place.repository));
                }
            }
        }
        found.insert(item, of_item);
    }
    (found, unsent)
}

/// The folder of each repository that a tick asked for, or why there is
/// none, each asked once. One that this host has no clone of is no error,
/// since another host may have it: its work here is passed over, and the
/// first tick that finds so says it, once until a clone has stood.
struct Folders<'a> {
    /// The folder of the drive's files on this host.
    dir: &'a Path,
    asked: HashMap<String, Result<PathBuf, NoFolder>>,
    without: BTreeMap<String, Timestamp>,
    said: Vec<String>,
}

impl<'a> Folders<'a> {
    fn new(dir: &'a Path) -> Folders<'a> {
        Folders {
            dir,
            asked: HashMap::new(),
            without: state::without_clone(dir),
            said: Vec::new(),
        }
    }

    fn of(&mut self, repository: &str) -> Result<PathBuf, NoFolder> {
        if let Some(asked) = self.asked.get(repository) {
            return asked.clone();
        }
        let folder = send::folder(repository).and_then(|folder| {
            if folder.is_dir() {
                Ok(folder)
            } else {
                Err(NoFolder::NoClone(format!(
                    "this host has no folder {}",
                    folder.display()
                )))
            }
        });
        match &folder {
            Ok(_) => {
                self.without.remove(repository);
            }
            Err(NoFolder::NoClone(why)) => {
                let before = self.without.insert(repository.to_string(), clock::now());
                if before.is_none() {
                    self.said
                        .push(format!("work in {repository} is passed over: {why}"));
                }
            }
            Err(NoFolder::Unknown(_)) => {}
        }
        self.asked.insert(repository.to_string(), folder.clone());
        folder
    }

    /// Says each of `words` among what the tick passed over, once.
    fn say(&mut self, words: Vec<String>) {
        for word in words {
            if !self.said.contains(&word) {
                self.said.push(word);
            }
        }
    }

    /// Keeps which repositories have no clone here, and gives what no earlier
    /// tick said of them.
    fn keep(self, errors: &mut Vec<String>) -> Vec<String> {
        if self.without != state::without_clone(self.dir) {
            if let Err(why) = state::keep_without_clone(self.dir, &self.without) {
                errors.push(why);
            }
        }
        self.said
    }
}

/// Records the send `n` of `item`, which `rule` asked for, to `target`, whose
/// place flume made, as one event formed at the head, refused where the item
/// holds that number or a send to that repository. The next tick settles a
/// place whose record was refused, as [`starts::unrecorded`] says.
fn record_send(taker: &Taker, item: &str, rule: &str, n: i64, target: &str) -> Result<(), String> {
    let sent_at = clock::stamp();
    let act = Act::Send {
        window: item.to_string(),
        send: n,
        by: format!("rule:{rule}"),
        target: target.to_string(),
    };
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let written = held.write(taker.machine, &sent_at, |head| {
        Held::of(head, item).admits(n, send::repository_of(target))?;
        let write = head
            .inbox
            .send(&[item], target, &sent_at)
            .map_err(|refused| refused.to_string())?;
        let act = act.clone();
        Ok((Some(Formed { act, write }), ()))
    });
    held.shut();
    written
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
pub(crate) mod tests {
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
    use weir_ledger::Counted;
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::cloud::{HOST, TOKEN};
    use weir_resident::kit::Cloud;
    use weir_resident::store::OpenStore;
    use weir_resident::sync::Attached;
    use weir_sign::soft::{Made, SoftKey};

    use super::*;
    use crate::boom::tests::script;
    use crate::events::Event;
    use crate::host::Inbox;
    use crate::settings::signed::tests::{member, saved, Keys};
    use crate::store::drive::local;
    use crate::store::fixture::{self, palette_offer, signal, PALETTE};
    use crate::store::hold::hold;
    use crate::store::open::tests::attach_at;
    use crate::store::open::{self, STORE};
    use crate::store::{write, Scratch};

    /// Why the object refuses an event. The cloud words a refusal as the
    /// event's name, then why.
    pub(crate) const REFUSED: &str = "is of no version that the cloud speaks for the store";

    /// The new intent of the tests' batch.
    const INTENT: &str = "the-shop-has-one-page";

    /// How long a test waits for a step of the sync.
    const STEP: Duration = Duration::from_secs(20);

    /// A door before weir's fake cloud, which passes each frame both ways
    /// and, while it refuses, answers each push in the object's place that
    /// it is refused, as the cloud's object answers one that fails its
    /// checks. weir's fake cloud refuses no push.
    pub(crate) struct Door {
        pub(crate) origin: String,
        refuses: Arc<AtomicBool>,
    }

    impl Door {
        /// A door to `cloud`, which refuses each push until it is opened.
        pub(crate) async fn before(cloud: &Cloud) -> Door {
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

    /// The object's refusal of the push that `frame` asks, at its first
    /// event, none where it asks no push. weir reads an answer as a refusal
    /// only where its words begin with the name of an event of the push.
    fn refused(frame: &Message) -> Option<Message> {
        let asked: Value = serde_json::from_str(frame.to_text().ok()?).ok()?;
        if !asked["tag"].as_str()?.ends_with("Push") {
            return None;
        }
        let event = asked["payload"]["batch"][0]["name"].as_str()?;
        let error = json!({
            "_tag": "UnknownError",
            "cause": {"name": "PushRefused", "message": format!("{event} {REFUSED}")},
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

            let stand = batches(&open::acts(&store).unwrap(), &Synced::of(&store), None).unwrap();
            let mut errors = Vec::new();
            assert_eq!(propose(&stand, &mut errors), Vec::<String>::new());
            assert_eq!(errors.len(), 1, "{errors:?}");
            let reason = format!("v1.BatchPassed {REFUSED}");
            for word in ["2027-01-04-a", "`v1.BatchPassed`", &reason] {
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
            let stand = batches(&open::acts(&store).unwrap(), &Synced::of(&store), None).unwrap();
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
            saves: Vec::new(),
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
            saves: Vec::new(),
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
        ticked_by(scratch, drive, &|| panic!("the ledger was read"))
    }

    /// One tick as [`ticked`] runs it, by the ledger that `ledger` gives.
    fn ticked_by(
        scratch: &Scratch,
        drive: DriveId,
        ledger: &signed::Read<'_>,
    ) -> Result<Value, String> {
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
        tick_by(&taker, &HostConfig::default(), None, ledger)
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

    /// Work starts in a drive of an account only by settings that a member
    /// signed (inbox-settings, "Work starts only by settings that a member
    /// signed"). The ticks launch by the flume that the environment names, so
    /// [`ticks_by_unsigned_and_signed_settings`] runs them in a process of
    /// its own.
    #[test]
    fn no_place_is_launched_by_settings_that_nobody_signed() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("web")).unwrap();
        let flume = script(
            home.path(),
            "flume",
            r#"case "$1" in
  list) echo '{"list":{"places":[]}}' ;;
  *) echo "$1" >> "$HOME/launched"; echo '{"place":"made"}' ;;
esac"#,
        );
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "tick::tests::ticks_by_unsigned_and_signed_settings",
            ])
            .env("HOME", home.path())
            .env(send::FLUME, flume)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{said}");
        assert!(said.contains("1 passed"), "{said}");
    }

    /// The ticks that [`no_place_is_launched_by_settings_that_nobody_signed`]
    /// starts, in the home folder that its environment names.
    #[test]
    #[ignore = "no_place_is_launched_by_settings_that_nobody_signed starts it"]
    fn ticks_by_unsigned_and_signed_settings() {
        let launched = PathBuf::from(std::env::var_os("HOME").unwrap()).join("launched");
        let mut text = String::from("[policy]\nhost = \"deneb\"\n\n[priorities]\nnormal = 20\n");
        for source in ["palette", "mcp"] {
            text += &format!(
                "\n[[rules]]\nname = \"{source}\"\nmatch = {{ source = \"{source}\" }}\n\
                 kind = \"chore\"\nrepository = \"~/web\"\npriority = \"normal\"\n"
            );
        }
        let (scratch, cloud) = family();
        let (name, args) = fixture::mcp_offer();
        cloud.write(&name, args);
        let unsigned = saved(FAMILY, &text, None, None);
        cloud.write(v1::SettingsSet::NAME, unsigned.clone());

        let drive = DriveId::new(FAMILY).unwrap();
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        let ledger = || {
            let keys = Keys(vec![(key, member(), Counted::HostOnly)]);
            Ok(Box::new(keys) as Box<dyn LedgerStanding>)
        };
        let answer = ticked_by(&scratch, drive.clone(), &ledger).unwrap();
        assert!(!launched.exists(), "{answer}");
        assert_eq!(answer["sent"], json!([]), "{answer}");
        // The rest of the tick goes on, and two starts give one error.
        assert_eq!(answer["offers"].as_array().unwrap().len(), 2, "{answer}");
        assert_eq!(answer["closed"].as_array().unwrap().len(), 2, "{answer}");
        let errors = answer["errors"].as_array().unwrap();
        assert_eq!(errors.len(), 1, "{answer}");
        let error = errors[0].as_str().unwrap();
        assert!(error.contains("nobody signed"), "{error}");
        assert!(error.contains("millpond settings --set"), "{error}");

        let signed = saved(FAMILY, &text, Some(&unsigned), Some(key));
        cloud.write(v1::SettingsSet::NAME, signed);
        let answer = ticked_by(&scratch, drive, &ledger).unwrap();
        assert_eq!(answer["errors"], json!([]), "{answer}");
        assert_eq!(answer["sent"].as_array().unwrap().len(), 2, "{answer}");
        let launched = std::fs::read_to_string(launched).unwrap();
        assert_eq!(launched, "launch\nlaunch\n");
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
