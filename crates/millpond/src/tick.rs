//! A tick: one pass over a drive's inbox on this host. It runs every
//! adapter of the inbox that names this host and is due; takes each offer
//! of a member's words in the drive's store that waits, the oldest first,
//! each as a capture with its own signal, one write of its own
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! the-service-manager-ticks-millpond), the one command that takes an
//! offer; reads the merge
//! queue's record of the branch of each open send to a place, on whichever
//! branch it landed, writing a landing once; reads Boom's sends after millpond's position for the
//! drive, taking each note whose version no elaboration made as a capture
//! with its own signal and leaving each other note to flume, each send one
//! commit with the position it moves to
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act,
//! a-note-on-a-narrative-reopens-the-elaboration-that-made-it,
//! a-reader-keeps-its-own-position); and, on the host the settings name
//! for the policy, closes each rule's item whose window has come, writing
//! its brief of its signals' excerpts, and sends each closed item of a
//! rule that names a kind to a place of that kind in the rule's
//! repository, or, where the rule names none, to one in each repository
//! that the item's versions are offered to
//! (a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases).
//! It holds the drive's store only to read it or to write,
//! never while an adapter, flume, sluice or boom runs, and at its end
//! waits for every event of the host's copy to reach the cloud
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::{json, Value};
use weir_cadence::is_due;
use weir_signals::Outcome;

use crate::clock;
use crate::host::HostConfig;
use crate::items;
use crate::notes;
use crate::offers;
use crate::run;
use crate::send::{self, Launch, Place, Places};
use crate::settings::{ItemsGo, Settings};
use crate::starts::{self, Held};
use crate::state;
use crate::store::read::Read;
use crate::store::write::{Act, Formed};
use crate::take::Taker;

/// One tick, and what it did, as JSON.
pub fn tick(taker: &Taker, host: &HostConfig) -> Result<Value, String> {
    let mut errors: Vec<String> = Vec::new();
    let settings = taker.settings()?;
    let ran = run_due(taker, host, &settings);
    let offers = offers::take_waiting(taker, &mut errors)?;
    let landed = read_landings(taker, &mut errors)?;
    let notes = notes::read_sends(taker, &mut errors)?;
    let (closed, sent, policy) = match &settings.keeper {
        Err(why) => (Vec::new(), Vec::new(), json!({"refused": why})),
        Ok(keeper) if keeper.host.as_deref() == Some(taker.machine) => {
            let closed = close_due(taker, &settings, &mut errors)?;
            let sent = match settings.items_go {
                ItemsGo::Sends => send_closed(taker, &settings, &mut errors)?,
                ItemsGo::Planner => Vec::new(),
            };
            (closed, sent, json!({"host": keeper.host}))
        }
        Ok(keeper) => (Vec::new(), Vec::new(), json!({"host": keeper.host})),
    };
    let held = taker.stores.hold(&taker.inbox.drive)?;
    held.settle();
    held.shut();
    Ok(json!({
        "drive": taker.inbox.drive.as_str(),
        "host": taker.machine,
        "at": clock::stamp(),
        "ran": ran,
        "offers": offers,
        "landed": landed,
        "notes": notes,
        "policy": policy,
        "closed": closed,
        "sent": sent,
        "errors": errors,
    }))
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
            let schedule = match &setting.schedule {
                Ok(schedule) => schedule,
                Err(why) => return Some(json!({"adapter": name, "not_run": why})),
            };
            let last = state::read(dir, name)
                .status
                .and_then(|status| status.ran_at.parse::<Timestamp>().ok());
            if !is_due(schedule, last, &now) {
                return None;
            }
            Some(match run::configured(taker, host, name) {
                Ok(report) => json!({
                    "adapter": name,
                    "report": serde_json::from_str::<Value>(&report.to_json()).ok(),
                }),
                Err(why) => json!({"adapter": name, "error": why}),
            })
        })
        .collect()
}

/// One open send to a place: its item, its number as its event records it,
/// its target and its time.
struct OpenSend {
    item: String,
    send: i64,
    target: String,
    sent_at: String,
}

/// Each open send to a place, by item, number, target and time.
fn open_sends(read: &Read) -> Vec<OpenSend> {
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
/// of its open sends.
fn read_landings(taker: &Taker, errors: &mut Vec<String>) -> Result<Vec<Value>, String> {
    let read = taker.stores.read(&taker.inbox.drive)?;
    let mut records: HashMap<String, Result<send::Landings, String>> = HashMap::new();
    let mut found = Vec::new();
    for open in open_sends(&read) {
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
            item: open.item.clone(),
            send: open.send,
            branch: onto.clone(),
            revision: revision.clone(),
        };
        let written = held.write(taker.machine, &clock::stamp(), |head| {
            let write = head
                .inbox
                .settle_send(&open.item, &open.target, &open.sent_at, &outcome)
                .map_err(|refused| refused.to_string())?;
            Ok((Some(Formed { act, write }), ()))
        });
        match written {
            Ok(()) => landed.push(json!({"item": open.item, "onto": onto, "revision": revision})),
            Err(why) => errors.push(format!("{}'s landing: {why}", open.item)),
        }
    }
    held.shut();
    Ok(landed)
}

/// Closes each rule's item whose window has come: a time the window names
/// since the item was made, the making standing for the window's last
/// run, or at once for a rule with no window. Each close is one event.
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
    let now = clock::zoned();
    let mut closed = Vec::new();
    for name in items::names(&inbox) {
        let Some(at) = inbox.item(&name) else {
            continue;
        };
        let (Some(rule_name), None) = (&at.item.rule, &at.item.closed_at) else {
            continue;
        };
        let Some(rule) = keeper.rule(rule_name) else {
            continue;
        };
        let due = match &rule.window {
            None => true,
            Some(window) => is_due(window, at.item.named_at.parse().ok(), &now),
        };
        if !due {
            continue;
        }
        let closed_at = clock::stamp();
        let act = Act::Close {
            item: name.clone(),
            rule: rule_name.clone(),
        };
        let written = held.write(taker.machine, &closed_at, |head| {
            let write = head
                .inbox
                .close_rule_item(&name, &closed_at)
                .map_err(|refused| refused.to_string())?;
            Ok((Some(Formed { act, write }), ()))
        });
        match written {
            Ok(()) => closed.push(name),
            Err(why) => errors.push(format!("{name}'s close: {why}")),
        }
    }
    held.shut();
    Ok(closed)
}

/// Starts each place that a closed item owes, as [`starts::owed`] gives them:
/// the launch first, the store let go while flume launches, then the send
/// formed again at the head and recorded as one event, so no send is
/// recorded before its place holds the brief.
///
/// A tick that was cut off between the two left a place that no send names.
/// So flume is asked for its places before any launch, once, and each place
/// of the item that no send names is recorded first, for the repository that
/// it runs in, and what the item owes is asked again. A start takes its
/// number only as it is launched. One that flume refuses, or whose repository
/// has no folder here, is named in `errors` and holds up no other; the next
/// tick tries it again. A place that no send names is recorded by the next
/// tick that can start work of its item on this host. A start whose
/// repository has no folder here does not count, so until one can be made
/// millpond does not know the place, and `flume list` shows it. While flume
/// does not say which places it holds, nothing is launched, and while it does
/// not say who asked for a place that is named for an item, nothing of that
/// item is.
fn send_closed(
    taker: &Taker,
    settings: &Settings,
    errors: &mut Vec<String>,
) -> Result<Vec<Value>, String> {
    let Ok(keeper) = &settings.keeper else {
        return Ok(Vec::new());
    };
    let drive = &taker.inbox.drive;
    let mut read = taker.stores.read(drive)?;
    let mut folders = Folders::default();
    let mut places: Option<Option<Places>> = None;
    let mut sent = Vec::new();
    for item in items::names(&read.inbox) {
        let mut owed = starts::owed(&read.inbox, keeper, &item);
        if owed.is_empty() {
            continue;
        }
        let mut found = None;
        if owed
            .iter()
            .any(|start| folders.of(&start.repository).is_ok())
        {
            let places = places.get_or_insert_with(|| {
                Places::read()
                    .map_err(|why| errors.push(format!("no place is started: {why}")))
                    .ok()
            });
            if let Some(places) = places {
                found = places
                    .of(drive, &item)
                    .map_err(|why| errors.push(format!("{item}: {why}")))
                    .ok();
            }
        }
        let unrecorded = starts::unrecorded(&read, &item, found.as_deref().unwrap_or_default());
        if !unrecorded.is_empty() {
            for (n, place) in unrecorded {
                let target = place.target();
                match record_send(taker, &item, n, &target) {
                    Ok(()) => sent.push(json!({
                        "item": item,
                        "target": target,
                        "found": place.place,
                    })),
                    Err(why) => errors.push(format!("{item} in {}: {why}", place.repository)),
                }
            }
            read = taker.stores.read(drive)?;
            owed = starts::owed(&read.inbox, keeper, &item);
        }
        let mut held = Held::of(&read, &item);
        held.see(found.as_deref().unwrap_or_default());
        for start in owed {
            let wrong = |why: &str| format!("{item} in {}: {why}", start.repository);
            let folder = match folders.of(&start.repository) {
                Ok(folder) => folder,
                Err(why) => {
                    errors.push(wrong(&why));
                    continue;
                }
            };
            // A place found there whose record was refused above is the start.
            let started = |places: &Vec<Place>| {
                let there = |place: &Place| place.repository == start.repository;
                places.iter().any(there)
            };
            if found.as_ref().is_none_or(started) {
                continue;
            }
            let n = held.take();
            let launch = Launch {
                kind: start.kind.clone(),
                name: send::name(&item, n),
                repository: start.repository.clone(),
                folder,
                brief: start.brief.clone(),
                params: start.params.clone(),
                priority: start.priority,
                mark: send::mark(drive, &item, n, &start.rule, &start.repository),
            };
            let target = launch.target();
            let answer = match launch.run() {
                Ok(answer) => answer,
                Err(why) => {
                    errors.push(wrong(&why));
                    continue;
                }
            };
            match record_send(taker, &item, n, &target) {
                Ok(()) => sent.push(json!({
                    "item": item,
                    "target": target,
                    "params": launch.params,
                    "launch": launch.args(Path::new("<brief>"), Path::new("<params>")),
                    "flume": serde_json::from_str(&answer).unwrap_or(Value::String(answer)),
                })),
                Err(why) => errors.push(wrong(&why)),
            }
        }
    }
    Ok(sent)
}

/// The folder of each repository that a tick asked for, or why there is
/// none, each asked once.
#[derive(Default)]
struct Folders(HashMap<String, Result<PathBuf, String>>);

impl Folders {
    fn of(&mut self, repository: &str) -> Result<PathBuf, String> {
        self.0
            .entry(repository.to_string())
            .or_insert_with(|| send::folder(repository))
            .clone()
    }
}

/// Records the send `n` of `item` to `target`, whose place flume made, as
/// one event formed at the head, refused where the item holds that number
/// there or a send to that repository. The next tick settles a place whose
/// record was refused, as [`starts::unrecorded`] says.
fn record_send(taker: &Taker, item: &str, n: i64, target: &str) -> Result<(), String> {
    let sent_at = clock::stamp();
    let act = Act::Send {
        item: item.to_string(),
        send: n,
        target: target.to_string(),
    };
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let written = held.write(taker.machine, &sent_at, |head| {
        Held::of(head, item).admits(n, send::repository_of(target))?;
        let write = head
            .inbox
            .send(&[item], target, &sent_at)
            .map_err(|refused| refused.to_string())?;
        Ok((Some(Formed { act, write }), ()))
    });
    held.shut();
    written
}
