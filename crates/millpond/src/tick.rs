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
use weir_signals::{InboxAt, Outcome};

use crate::clock;
use crate::host::HostConfig;
use crate::items;
use crate::notes;
use crate::offers;
use crate::run;
use crate::send::{self, Launch, Places};
use crate::settings::{ItemsGo, Settings};
use crate::starts::{self, Start};
use crate::state;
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

/// One open send to a place: its item, its number on the item, its target
/// and its time. The number is the one that its place's name ends with,
/// since an item's sends can be recorded out of their order, else its place
/// among the item's sends.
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
                .filter_map(|(n, record)| Some((n, record, send::place_of(&record.target)?.1)))
                .filter(|(_, record, _)| {
                    !settled.contains(&(record.target.clone(), record.sent_at.clone()))
                })
                .map(|(n, record, place)| OpenSend {
                    item: name.clone(),
                    send: send::number_of(place).unwrap_or(n),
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

/// Starts each place that a closed item owes, as [`starts::owed`] gives them:
/// the launch first, the store let go while flume launches, then the send
/// formed again at the head and recorded as one event, so no send is
/// recorded before its place holds the brief. A tick that was cut off
/// between the two left a place that no send names, so flume is asked for
/// its places before any launch, once, and one that has the start's name and
/// mark is recorded and not made again. A start that flume refuses, or whose
/// repository has no folder here, is named in `errors` and holds up no
/// other; the next tick tries it again under the same name. While flume does
/// not say which places it holds, nothing is launched.
fn send_closed(
    taker: &Taker,
    settings: &Settings,
    errors: &mut Vec<String>,
) -> Result<Vec<Value>, String> {
    let Ok(keeper) = &settings.keeper else {
        return Ok(Vec::new());
    };
    let inbox = taker.stores.read(&taker.inbox.drive)?.inbox;
    let mut folders: HashMap<String, Result<PathBuf, String>> = HashMap::new();
    let mut places: Option<Option<Places>> = None;
    let mut sent = Vec::new();
    for start in items::names(&inbox)
        .iter()
        .flat_map(|item| starts::owed(&inbox, keeper, item))
    {
        let wrong = |why: &str| format!("{} in {}: {why}", start.item, start.repository);
        let folder = match folders
            .entry(start.repository.clone())
            .or_insert_with(|| send::folder(&start.repository))
        {
            Ok(folder) => folder.clone(),
            Err(why) => {
                errors.push(wrong(why));
                continue;
            }
        };
        let places = places.get_or_insert_with(|| match Places::read() {
            Ok(places) => Some(places),
            Err(why) => {
                errors.push(format!("no place is started: {why}"));
                None
            }
        });
        let Some(places) = places else {
            continue;
        };
        let launch = Launch {
            kind: start.kind.clone(),
            name: start.name(),
            repository: start.repository.clone(),
            folder,
            brief: start.brief.clone(),
            params: start.params.clone(),
            priority: start.priority,
            mark: start.mark(&taker.inbox.drive),
        };
        let target = launch.target();
        let mut entry = json!({
            "item": start.item,
            "target": target,
            "params": launch.params,
        });
        match places.find(&launch.name, &launch.mark) {
            Err(why) => {
                errors.push(wrong(&why));
                continue;
            }
            Ok(Some(place)) => entry["found"] = Value::String(place),
            Ok(None) => match launch.run() {
                Err(why) => {
                    errors.push(wrong(&why));
                    continue;
                }
                Ok(answer) => {
                    entry["launch"] =
                        json!(launch.args(Path::new("<brief>"), Path::new("<params>")));
                    entry["flume"] = serde_json::from_str(&answer).unwrap_or(Value::String(answer));
                }
            },
        }
        match record_send(taker, &start, &target) {
            Ok(()) => sent.push(entry),
            Err(why) => errors.push(wrong(&why)),
        }
    }
    Ok(sent)
}

/// Records `start` as sent to `target`, whose place flume made, as one event
/// formed at the head, refused where the item holds a send to that
/// repository there.
fn record_send(taker: &Taker, start: &Start, target: &str) -> Result<(), String> {
    let sent_at = clock::stamp();
    let act = Act::Send {
        item: start.item.clone(),
        send: start.n,
        target: target.to_string(),
    };
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let written = held.write(taker.machine, &sent_at, |head| {
        let holds_one = head.inbox.item(&start.item).is_some_and(|at| {
            at.sends.iter().any(|record| {
                record.is_send() && send::repository_of(&record.target) == start.repository
            })
        });
        if holds_one {
            return Err("the item holds a send there already".into());
        }
        let write = head
            .inbox
            .send(&[start.item.as_str()], target, &sent_at)
            .map_err(|refused| refused.to_string())?;
        Ok((Some(Formed { act, write }), ()))
    });
    held.shut();
    written
}
