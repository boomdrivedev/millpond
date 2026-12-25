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
//! repository, but an update that its repository's number of a day, or its
//! open line, holds until a person takes it
//! (instant-updates-have-brakes-alerts-and-an-off-switch). It holds the
//! drive's store only to read it or to write, never while an adapter, flume, sluice or boom runs, and at its end
//! waits for every event of the host's copy to reach the cloud
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use jiff::Timestamp;
use serde_json::{json, Value};
use weir_cadence::is_due;
use weir_signals::{InboxAt, Outcome};

use crate::clock;
use crate::host::HostConfig;
use crate::items;
use crate::notes;
use crate::offers;
use crate::run;
use crate::send::{self, Launch};
use crate::settings::{ItemsGo, Settings};
use crate::state;
use crate::store::write::{Act, Formed};
use crate::take::Taker;
use crate::updates::{self, Judged, Standing, Waiting};

/// One tick, and what it did, as JSON.
pub fn tick(taker: &Taker, host: &HostConfig) -> Result<Value, String> {
    let mut errors: Vec<String> = Vec::new();
    let settings = taker.settings()?;
    let ran = run_due(taker, host, &settings);
    let offers = offers::take_waiting(taker, &mut errors)?;
    let landed = read_landings(taker, &mut errors)?;
    let notes = notes::read_sends(taker, &mut errors)?;
    let (closed, sent, waiting, policy) = match &settings.keeper {
        Err(why) => (Vec::new(), Vec::new(), Vec::new(), json!({"refused": why})),
        Ok(keeper) if keeper.host.as_deref() == Some(taker.machine) => {
            let closed = close_due(taker, &settings, &mut errors)?;
            let (sent, waiting) = match settings.items_go {
                ItemsGo::Sends => send_closed(taker, &settings, &mut errors)?,
                ItemsGo::Planner => (Vec::new(), Vec::new()),
            };
            (closed, sent, waiting, json!({"host": keeper.host}))
        }
        Ok(keeper) => (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            json!({"host": keeper.host}),
        ),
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
        "waiting": waiting,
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

/// One open send to a place: its item, its number on the item, its target
/// and its time.
struct OpenSend {
    item: String,
    send: i64,
    target: String,
    sent_at: String,
}

/// Each open send to a place, by item, number, target and time.
fn open_sends(inbox: &InboxAt) -> Vec<OpenSend> {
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

/// Sends each closed item of a rule that names a kind, with a brief and no
/// send yet, to a place of that kind in the rule's repository: the launch
/// first, the store let go while flume launches, then the send formed
/// again at the head and recorded as one event, so no send is recorded
/// before its place holds the brief. An item of a person's turn stays
/// proposed, for a person to send, and an item of a rule whose kind names
/// no repository is passed over, unsent (rule-sends, "An item of a rule
/// whose kind names no repository is not sent"). Right before each launch
/// [`updates::judge`] says whether the item starts: an update that waits is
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
        let n = 1;
        let launch = Launch {
            kind: send.kind.to_string(),
            name: format!("{name}--{n}"),
            repository: send.repository.to_string(),
            brief: send.brief.to_string(),
            params: items::params(&inbox, &name),
            priority: send.priority,
            mark: format!(
                "millpond {} {name} send {n} asked by rule:{}",
                taker.inbox.drive.as_str(),
                send.rule
            ),
        };
        let answer = match launch.run() {
            Ok(answer) => answer,
            Err(why) => {
                errors.push(why);
                continue;
            }
        };
        let target = launch.target();
        let at = clock::now();
        let sent_at = clock::stamp_of(at);
        // The place has started, so it counts in this tick even where the
        // store refuses its send; the next tick asks flume for it again.
        if counted {
            standing.count(send.repository, at);
        }
        let act = Act::Send {
            item: name.clone(),
            send: n,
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
                Ok((Some(Formed { act, write }), ()))
            });
            held.shut();
            written
        });
        match written {
            Ok(()) => {
                let mut entry = json!({
                    "item": name,
                    "target": target,
                    "launch": launch.args(std::path::Path::new("<brief>"), std::path::Path::new("<params>")),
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
