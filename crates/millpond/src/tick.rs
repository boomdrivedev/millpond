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
//! repository. It holds the drive's store only to read it or to write,
//! never while an adapter, flume, sluice or boom runs, and at its end
//! waits for every event of the host's copy to reach the cloud
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it).

use std::collections::HashMap;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{json, Value};
use weir_cadence::is_due;
use weir_policy::Outcome as RuleOutcome;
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

/// One tick, which reads Boom's sends by the program `boom`, and what it
/// did, as JSON. It is refused, with nothing done, where the drive's store
/// is not read from its source.
pub fn tick(taker: &Taker, host: &HostConfig, boom: Option<&Path>) -> Result<Value, String> {
    let mut errors: Vec<String> = Vec::new();
    let settings = taker.settings_from_source()?;
    let ran = run_due(taker, host, &settings);
    let offers = offers::take_waiting(taker, &mut errors)?;
    let landed = read_landings(taker, &mut errors)?;
    let notes = notes::read_sends(taker, boom, &mut errors)?;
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
/// whose kind names no repository is not sent").
fn send_closed(
    taker: &Taker,
    settings: &Settings,
    errors: &mut Vec<String>,
) -> Result<Vec<Value>, String> {
    let Ok(keeper) = &settings.keeper else {
        return Ok(Vec::new());
    };
    let inbox = taker.stores.read(&taker.inbox.drive)?.inbox;
    let mut sent = Vec::new();
    for name in items::names(&inbox) {
        let Some(at) = inbox.item(&name) else {
            continue;
        };
        let (Some(rule_name), Some(_), Some(brief)) =
            (&at.item.rule, &at.item.closed_at, &at.brief)
        else {
            continue;
        };
        if at.sends.iter().any(|record| record.is_send()) {
            continue;
        }
        let Some(rule) = keeper.rule(rule_name) else {
            continue;
        };
        let RuleOutcome::Launch {
            kind,
            repository: Some(repository),
        } = &rule.outcome
        else {
            continue;
        };
        let Some(priority) = rule
            .priority
            .and_then(|level| keeper.priorities.get(&level))
        else {
            continue;
        };
        let n = 1;
        let launch = Launch {
            kind: kind.clone(),
            name: format!("{name}--{n}"),
            repository: repository.clone(),
            brief: brief.clone(),
            params: items::params(&inbox, &name),
            priority: *priority,
            mark: format!(
                "millpond {} {name} send {n} asked by rule:{rule_name}",
                taker.inbox.drive.as_str()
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
        let sent_at = clock::stamp();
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
            Ok(()) => sent.push(json!({
                "item": name,
                "target": target,
                "launch": launch.args(Path::new("<brief>"), Path::new("<params>")),
                "params": launch.params,
                "flume": serde_json::from_str::<Value>(&answer).unwrap_or(Value::String(answer)),
            })),
            Err(why) => errors.push(format!("{name}'s send: {why}")),
        }
    }
    Ok(sent)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use weir_resident::kit::cloud::{Cloud, TOKEN};
    use weir_resident::store::DriveId;

    use super::*;
    use crate::host::Inbox;
    use crate::store::drive::local;
    use crate::store::fixture::{palette_offer, PALETTE};
    use crate::store::open::tests::attach_at;
    use crate::store::open::STORE;
    use crate::store::Scratch;

    /// The attached drive.
    const FAMILY: &str = "family";

    /// A host that keeps no copy yet of the drive [`FAMILY`], which its
    /// account's `host.toml` attaches to a stand-in for the cloud, whose
    /// object holds the palette's offer.
    fn attached() -> (Scratch, Cloud) {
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
        let (scratch, cloud) = attached();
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
        let (mut scratch, cloud) = attached();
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
