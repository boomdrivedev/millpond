//! What a closed item owes: each place that its rule still has to start,
//! one in each repository
//! (a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases).
//! It is read from the inbox and the policy alone, so the tick that starts
//! places and whatever else asks whether an item is due read one answer, and
//! a restart changes none of it.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::Value;
use weir_capture::{Key, SignalId};
use weir_policy::Outcome;
use weir_signals::InboxAt;

use crate::advisories::{Advisories, Trusted};
use crate::items;
use crate::send::{self, Place};
use crate::settings::{ItemsGo, Keeper, Settings};
use crate::store::read::Read;
use crate::take::settings_of;
use crate::updates;

/// What is still to come of a closed item.
#[derive(Clone, Debug, PartialEq)]
pub struct ToCome {
    /// Each repository that the item's versions name, whatever its rule
    /// says now. One with no send and not in `owed` was left out by the rule.
    /// A place can stand there that a stopped tick left with no send before
    /// the rule changed. The next tick with work of the item to start records
    /// it. Work in an `<owner>/<name>` does not count while this host has no
    /// clone of it. Until some counts, millpond does not know the place, and
    /// `flume list` shows it.
    pub offered_to: Vec<String>,
    /// Each repository where the next tick of the policy's host starts work,
    /// but for an update that its repository's number of a day holds, which
    /// [`crate::updates`] says.
    pub owed: Vec<String>,
}

/// What is still to come of `item`, or none where it is open or its rule is
/// gone or names no place kind.
pub fn to_come(inbox: &InboxAt, settings: &Settings, item: &str) -> Option<ToCome> {
    let keeper = settings.keeper.as_ref().ok()?;
    let at = inbox.item(item)?;
    at.item.closed_at.as_ref()?;
    let rule = keeper.rule(at.item.rule.as_deref()?)?;
    let Outcome::Launch { kind, .. } = &rule.outcome else {
        return None;
    };
    let each = Outcome::Launch {
        kind: kind.clone(),
        repository: None,
    };
    let owed = match settings.items_go {
        ItemsGo::Sends => owed(inbox, keeper, item),
        ItemsGo::Planner => Vec::new(),
    };
    let repositories = |to: Vec<(String, Vec<SignalId>)>| to.into_iter().map(|(to, _)| to);
    Some(ToCome {
        offered_to: repositories(offered(inbox, &each, item)).collect(),
        owed: owed.into_iter().map(|start| start.repository).collect(),
    })
}

/// Each repository where `outcome` runs for a version of `item`, with the
/// signals of those versions, in the order of their event times and then as
/// stated.
fn offered(inbox: &InboxAt, outcome: &Outcome, item: &str) -> Vec<(String, Vec<SignalId>)> {
    let mut to: Vec<(String, Vec<SignalId>)> = Vec::new();
    for signal in items::by_time(inbox, item) {
        let Some(capture) = inbox.capture(&signal.key) else {
            continue;
        };
        for repository in outcome.repositories(&capture.facts) {
            match to.iter_mut().find(|(listed, _)| *listed == repository) {
                Some((_, signals)) => signals.push(signal.clone()),
                None => to.push((repository, vec![signal.clone()])),
            }
        }
    }
    to
}

/// Which items hold news. A rule starts work for news that came after it
/// took effect on this computer, and what lay in the inbox before stays
/// where it is. An item is news where one of its captures is.
#[derive(Clone, Debug, Default)]
pub struct News {
    /// The earliest take that is news, of each rule that names no repository.
    /// An earlier millpond started nothing for such a rule and left its items
    /// closed.
    from: BTreeMap<String, Timestamp>,
    /// Each signal that its rule joined while it named no place kind.
    old: BTreeSet<String>,
    /// Each item that a person's act named, which starts whatever its age.
    taken: BTreeSet<String>,
    /// Each signal that a rule joined while the settings did not trust what
    /// brought it for advisories. Trust that a person gives later says
    /// nothing of what came before.
    untrusted: BTreeSet<String>,
}

impl News {
    /// What is news in `read` for the rules of `keeper` on a host that began
    /// to start the drive's work at `began`, or has not begun. Where an item
    /// of a rule has a send or opened a line, the rule was in effect at that
    /// item's news, so another computer, or this one with its state lost,
    /// goes on from there.
    fn of(read: &Read, keeper: &Keeper, began: Option<Timestamp>) -> News {
        let inbox = &read.inbox;
        let mut from = BTreeMap::new();
        for rule in keeper.policy.rules() {
            if let Outcome::Launch {
                repository: None, ..
            } = &rule.outcome
            {
                from.insert(rule.name.clone(), began.unwrap_or(Timestamp::MAX));
            }
        }
        let opened = updates::openers(inbox);
        for item in items::names(inbox) {
            let Some(at) = inbox.item(&item) else {
                continue;
            };
            let Some(from) = at.item.rule.as_ref().and_then(|rule| from.get_mut(rule)) else {
                continue;
            };
            if at.is_sent() || opened.contains(&item) {
                let newest = inbox.item_signals(&item).into_iter();
                if let Some(newest) = newest.filter_map(|id| taken_at(inbox, id)).max() {
                    *from = newest.min(*from);
                }
            }
        }
        let mut then: BTreeMap<usize, Option<Then>> = BTreeMap::new();
        let (mut old, mut untrusted) = (BTreeSet::new(), BTreeSet::new());
        for (signal, (rule, stood)) in &read.joined {
            let then = then
                .entry(*stood)
                .or_insert_with(|| Then::read(&read.recorded[*stood]));
            if then
                .as_ref()
                .is_some_and(|then| !then.launching.contains(rule))
            {
                old.insert(signal.clone());
            }
            let capture = signal
                .rsplit_once('#')
                .and_then(|(key, _)| inbox.capture(&Key::parse(key).ok()?));
            let is_trusted = then
                .as_ref()
                .zip(capture)
                .is_some_and(|(then, capture)| then.trusted.brought(capture));
            if !is_trusted {
                untrusted.insert(signal.clone());
            }
        }
        News {
            from,
            old,
            taken: updates::named(inbox),
            untrusted,
        }
    }

    /// Whether `item` of the rule `rule` holds news.
    fn holds(&self, inbox: &InboxAt, rule: &str, item: &str) -> bool {
        self.taken.contains(item)
            || inbox.item_signals(item).into_iter().any(|id| {
                !self.old.contains(&id.to_string())
                    && self
                        .from
                        .get(rule)
                        .is_none_or(|from| taken_at(inbox, id).is_some_and(|at| at >= *from))
            })
    }
}

/// When the capture of the signal `id` was taken.
fn taken_at(inbox: &InboxAt, id: &SignalId) -> Option<Timestamp> {
    inbox.capture(&id.key)?.taken_at.parse().ok()
}

/// What settings said while they stood.
struct Then {
    /// The rules that named a place kind.
    launching: BTreeSet<String>,
    trusted: Trusted,
}

impl Then {
    /// What the settings `text` said, none where the text is refused.
    fn read(text: &str) -> Option<Then> {
        let keeper = Settings::read(Some(text)).ok()?.keeper.ok()?;
        let rules = keeper.policy.rules().iter();
        Some(Then {
            launching: rules
                .filter(|rule| matches!(rule.outcome, Outcome::Launch { .. }))
                .map(|rule| rule.name.clone())
                .collect(),
            trusted: keeper.trusted,
        })
    }
}

/// The settings that `read` holds, as they stand on a host that began to
/// start the drive's work at `began` ([`crate::state::began`]): its rules
/// start work for news alone.
pub fn settings_here(read: &Read, began: Option<Timestamp>) -> Result<Settings, String> {
    let mut settings = settings_of(read)?;
    if let Ok(keeper) = &mut settings.keeper {
        keeper.news = News::of(read, keeper, began);
    }
    Ok(settings)
}

/// One place to start: the work of one item in one repository. It has no
/// number: the start takes one only as it is launched, from [`Held`].
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub item: String,
    pub rule: String,
    pub kind: String,
    /// The repository as the rule, or the version's facts, write it.
    pub repository: String,
    /// The signals that it starts on, in the order of their event times.
    pub signals: Vec<SignalId>,
    /// What its versions state of advisories.
    pub advisories: Advisories,
    pub brief: String,
    pub params: Value,
    pub priority: i64,
}

/// The numbers and the repositories that an item's sends hold, and the
/// numbers that its places hold.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    numbers: BTreeSet<i64>,
    repositories: BTreeSet<String>,
}

impl Held {
    /// What the sends that `read` holds of `item` hold.
    pub fn of(read: &Read, item: &str) -> Held {
        let mut held = Held::default();
        for (target, n) in read.numbers.get(item).into_iter().flatten() {
            held.numbers.insert(*n);
            held.repositories
                .insert(send::repository_of(target).to_string());
        }
        held
    }

    /// Holds the number of each of `places` too, whether or not a send names
    /// the place.
    pub fn see(&mut self, places: &[Place]) {
        self.numbers.extend(places.iter().map(|place| place.n));
    }

    /// Takes the lowest number that is free. A number stays held for a start
    /// that flume then refuses, since a refusal does not say that no place
    /// was made.
    pub fn take(&mut self) -> i64 {
        let mut n = 1;
        while !self.numbers.insert(n) {
            n += 1;
        }
        n
    }

    /// Whether a send of the item to `repository` is held.
    pub fn is_sent_to(&self, repository: &str) -> bool {
        self.repositories.contains(repository)
    }

    /// Whether a send `n` to `repository` can be recorded beside what is
    /// held, or why not.
    pub fn admits(&self, n: i64, repository: &str) -> Result<(), String> {
        if self.is_sent_to(repository) {
            return Err("the item holds a send there already".into());
        }
        if self.numbers.contains(&n) {
            return Err(format!("the item holds a send of the number {n} already"));
        }
        Ok(())
    }
}

/// Each of `found`, the places of `item`, that no send of `read` names, with
/// the number to record it under: the one that its name ends with, or, where
/// another send or place took that number, the lowest that is free. A place
/// in a repository that the item holds a send to is none of them, since that
/// send stands for the work there.
pub fn unrecorded(read: &Read, item: &str, found: &[Place]) -> Vec<(i64, Place)> {
    let mut held = Held::of(read, item);
    let mut free = held.clone();
    free.see(found);
    let mut unrecorded = Vec::new();
    for place in found {
        if held.repositories.contains(&place.repository) {
            continue;
        }
        let n = if held.numbers.contains(&place.n) {
            free.take()
        } else {
            place.n
        };
        held.numbers.insert(n);
        held.repositories.insert(place.repository.clone());
        unrecorded.push((n, place.clone()));
    }
    unrecorded
}

/// The places that the item `item` still has to start, in the order of their
/// repositories: none where it is open, has no brief, is a person's turn,
/// holds no news ([`News`]), or its rule is gone or has no number for its
/// level.
///
/// A rule that names its repository starts one place, on every signal, where
/// the item holds no send. A rule that names none starts one in each
/// repository that the item's versions are offered to, in the order of their
/// event times and then as stated, on the versions offered there. That order
/// can change after the item's first send: another host's take can come to
/// stand before the close, or before the take of the same key. So no start
/// has a number here. An item that was sent to a repository not among them
/// was sent under an earlier form of its rule, and starts nothing more.
pub fn owed(inbox: &InboxAt, keeper: &Keeper, item: &str) -> Vec<Start> {
    starts(inbox, keeper, item).unwrap_or_default()
}

/// The closed items of `inbox`, the first closed first and then by name, so a
/// place that a stopped tick left goes before what closed after it.
pub fn closed(inbox: &InboxAt) -> Vec<String> {
    let mut closed: Vec<(Option<Timestamp>, String)> = items::names(inbox)
        .into_iter()
        .filter_map(|item| {
            let closed_at = inbox.item(&item)?.item.closed_at.as_ref()?.parse().ok();
            Some((closed_at, item))
        })
        .collect();
    closed.sort();
    closed.into_iter().map(|(_, item)| item).collect()
}

/// What every closed item of `inbox` still has to start, as [`owed`] gives
/// it, in the order of [`closed`]. An update among them starts only where
/// [`crate::updates::judge`] says so.
pub fn all_owed(inbox: &InboxAt, keeper: &Keeper) -> Vec<Start> {
    closed(inbox)
        .iter()
        .flat_map(|item| owed(inbox, keeper, item))
        .collect()
}

fn starts(inbox: &InboxAt, keeper: &Keeper, item: &str) -> Option<Vec<Start>> {
    let at = inbox.item(item)?;
    at.item.closed_at.as_ref()?;
    let whole = at.brief.as_ref()?;
    let rule = keeper.rule(at.item.rule.as_deref()?)?;
    if !keeper.news.holds(inbox, &rule.name, item) {
        return None;
    }
    let Outcome::Launch { kind, repository } = &rule.outcome else {
        return None;
    };
    let priority = *keeper.priorities.get(&rule.priority?)?;
    let start = |repository: String, signals: Vec<SignalId>, brief: String| Start {
        item: item.to_string(),
        rule: rule.name.clone(),
        kind: kind.clone(),
        repository,
        params: items::params(inbox, &signals),
        advisories: Advisories::of(inbox, &signals, &keeper.trusted, &keeper.news.untrusted),
        signals,
        brief,
        priority,
    };
    if let Some(repository) = repository {
        if at.is_sent() {
            return None;
        }
        return Some(vec![start(
            repository.clone(),
            items::by_time(inbox, item),
            whole.clone(),
        )]);
    }
    let to = offered(inbox, &rule.outcome, item);
    let sent: Vec<&str> = at
        .sends
        .iter()
        .filter(|record| record.is_send())
        .map(|record| send::repository_of(&record.target))
        .collect();
    if !sent.iter().all(|sent| to.iter().any(|(to, _)| to == sent)) {
        return None;
    }
    Some(
        to.iter()
            .filter(|(repository, _)| !sent.contains(&repository.as_str()))
            .map(|(repository, signals)| {
                let brief = items::excerpts(inbox, signals);
                start(repository.clone(), signals.clone(), brief)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::settings::Settings;
    use crate::store::fixture::Host;

    /// The item of the rule `acme-patches` of versions taken at 10:03 on
    /// 2026-12-24.
    const ITEM: &str = "acme-patches-20261224T101000Z";

    /// The settings of the rule `acme-patches`, whose outcome is `outcome`,
    /// over a ten-minute window.
    fn settings(outcome: &str) -> String {
        format!(
            r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "acme-patches"
match = {{ source = "release" }}
{outcome}
priority = "normal"
window = "*/10 * * * *"
"#
        )
    }

    const EACH: &str = "kind = \"update\"";
    const NAMED: &str = "kind = \"update\"\nrepository = \"~/Code/web\"";
    const PERSON: &str = "person = \"look at it\"";

    fn keeper(outcome: &str) -> Keeper {
        Settings::read(Some(&settings(outcome)))
            .unwrap()
            .keeper
            .unwrap()
    }

    /// The release of the npm package `package` at `version`, `event_at` its
    /// time, offered to `offered_to`.
    fn line(package: &str, version: &str, event_at: &str, offered_to: &[&str]) -> String {
        json!({"capture": {
            "key": format!("release/npm/{package}/{version}"),
            "source": "release",
            "event_at": event_at,
            "title": format!("{package} {version}"),
            "excerpt": {
                "text": format!("## {package} v{version}\n\n- what changed\n"),
                "kind": "ask",
                "asserted_by": package,
                "assertion": format!("{package} {version} is released."),
                "subjects": ["release", package],
                "argues_with": ["package.json"],
                "position": "release notes",
            },
            "facts": {
                "identity": format!("pkg:npm/{package}"),
                "version": version,
                "offered_to": offered_to,
            },
        }})
        .to_string()
    }

    fn lodash(offered_to: &[&str]) -> String {
        line("lodash", "4.17.21", "2026-12-24T09:00:00Z", offered_to)
    }

    fn zod(offered_to: &[&str]) -> String {
        line("zod", "3.23.10", "2026-12-24T09:30:00Z", offered_to)
    }

    /// A host whose item [`ITEM`] holds `lines`, taken under the rule whose
    /// outcome is `outcome`.
    fn open(outcome: &str, lines: &[String]) -> Host {
        let mut host = Host::new("deneb");
        for line in lines {
            host.take_line(line, Some(&settings(outcome)), "2026-12-24T10:03:00Z");
        }
        host
    }

    /// The same, with the item closed.
    fn closed(outcome: &str, lines: &[String]) -> Host {
        let mut host = open(outcome, lines);
        host.close(ITEM, "acme-patches", "2026-12-24T10:10:30Z");
        host
    }

    /// Records the send of `n` of the item to `repository`.
    fn sent(host: &mut Host, n: i64, repository: &str) {
        let target = send::target("update", &format!("{ITEM}--{n}"), repository);
        host.send(ITEM, n, &target, &format!("2026-12-24T10:11:{n:02}Z"));
    }

    /// The repository of each start that the item owes.
    fn owes(host: &Host, outcome: &str) -> Vec<String> {
        owed(&host.head(), &keeper(outcome), ITEM)
            .into_iter()
            .map(|start| start.repository)
            .collect()
    }

    /// The place `n` of the item in `repository`, as flume holds it.
    fn place(n: i64, repository: &str) -> Place {
        Place {
            place: format!("/places/{n}/{repository}"),
            kind: "update".into(),
            name: send::name(ITEM, n),
            n,
            repository: repository.into(),
        }
    }

    /// The repositories come in the order of their versions' event times,
    /// whatever the order they were taken in, and then as stated.
    #[test]
    fn one_start_for_each_repository_in_order() {
        let host = closed(
            EACH,
            &[
                zod(&["acme/docs", "acme/web"]),
                lodash(&["acme/web", "acme/api"]),
            ],
        );
        assert_eq!(owes(&host, EACH), ["acme/web", "acme/api", "acme/docs"]);
        let first = &owed(&host.head(), &keeper(EACH), ITEM)[0];
        assert_eq!((first.kind.as_str(), first.priority), ("update", 20));
        assert_eq!(first.rule, "acme-patches");
    }

    #[test]
    fn a_repository_that_was_sent_to_is_owed_no_more() {
        let mut host = closed(EACH, &[lodash(&["acme/web", "acme/api", "acme/docs"])]);
        sent(&mut host, 1, "acme/web");
        sent(&mut host, 3, "acme/docs");
        assert_eq!(owes(&host, EACH), ["acme/api"]);
        sent(&mut host, 2, "acme/api");
        assert!(owes(&host, EACH).is_empty());
    }

    #[test]
    fn a_named_repository_owes_one_start() {
        let mut host = closed(
            NAMED,
            &[lodash(&["acme/web", "acme/api"]), zod(&["acme/api"])],
        );
        assert_eq!(owes(&host, NAMED), ["~/Code/web"]);
        let inbox = host.head();
        let start = owed(&inbox, &keeper(NAMED), ITEM).remove(0);
        assert_eq!(Some(&start.brief), inbox.item(ITEM).unwrap().brief.as_ref());
        assert_eq!(start.signals.len(), 2);
        sent(&mut host, 1, "~/Code/web");
        assert!(owes(&host, NAMED).is_empty());
    }

    #[test]
    fn a_rule_that_dropped_its_repository_owes_nothing() {
        let mut host = closed(NAMED, &[lodash(&["acme/web", "acme/api"])]);
        sent(&mut host, 1, "~/Code/web");
        assert!(owes(&host, EACH).is_empty());
    }

    #[test]
    fn a_rule_that_gained_a_repository_owes_nothing_more() {
        let mut host = closed(EACH, &[lodash(&["acme/web", "acme/api"])]);
        sent(&mut host, 1, "acme/web");
        assert!(owes(&host, NAMED).is_empty());
    }

    #[test]
    fn an_open_item_owes_nothing() {
        let host = open(EACH, &[lodash(&["acme/web"])]);
        assert!(host.head().item(ITEM).is_some());
        assert!(owes(&host, EACH).is_empty());
    }

    #[test]
    fn a_persons_turn_owes_nothing() {
        let host = closed(PERSON, &[lodash(&["acme/web"])]);
        assert!(host.head().item(ITEM).is_some());
        assert!(owes(&host, PERSON).is_empty());
    }

    /// Each place holds the words and the facts of the versions offered to
    /// its repository, and of no other (rule-sends, "Two versions of one
    /// window").
    #[test]
    fn words_and_facts_of_the_repositorys_versions_alone() {
        let host = closed(
            EACH,
            &[lodash(&["acme/web", "acme/api"]), zod(&["acme/web"])],
        );
        let starts = owed(&host.head(), &keeper(EACH), ITEM);
        let versions = |start: &Start| -> Vec<String> {
            let params = start.params.as_array().unwrap();
            let version = |facts: &Value| facts["version"].as_str().unwrap().to_string();
            params.iter().map(version).collect()
        };
        assert_eq!(starts[0].repository, "acme/web");
        assert_eq!(
            starts[0].brief,
            "## lodash v4.17.21\n\n- what changed\n\n\n## zod v3.23.10\n\n- what changed\n"
        );
        assert_eq!(versions(&starts[0]), ["4.17.21", "3.23.10"]);
        assert_eq!(starts[1].repository, "acme/api");
        assert_eq!(starts[1].brief, "## lodash v4.17.21\n\n- what changed\n");
        assert_eq!(versions(&starts[1]), ["4.17.21"]);
    }

    /// The brief of a repository that every version is offered to is the one
    /// that weir's close wrote, to the byte, two of one event time among
    /// them.
    #[test]
    fn words_of_every_version_are_the_items_brief() {
        let astro = line("astro", "5.1.0", "2026-12-24T09:30:00Z", &["acme/web"]);
        let host = closed(EACH, &[zod(&["acme/web"]), lodash(&["acme/web"]), astro]);
        let inbox = host.head();
        let starts = owed(&inbox, &keeper(EACH), ITEM);
        assert_eq!(starts.len(), 1);
        assert_eq!(starts[0].signals.len(), 3);
        assert_eq!(
            Some(&starts[0].brief),
            inbox.item(ITEM).unwrap().brief.as_ref()
        );
    }

    /// The write at the head refuses a number that the item holds, beside a
    /// repository that it holds (design 4).
    #[test]
    fn a_held_number_or_repository_is_refused() {
        let mut host = closed(EACH, &[lodash(&["acme/web", "acme/api"])]);
        sent(&mut host, 1, "acme/web");
        let held = Held::of(&host.read(), ITEM);
        assert_eq!(
            held.admits(2, "acme/web"),
            Err("the item holds a send there already".into())
        );
        assert_eq!(
            held.admits(1, "acme/api"),
            Err("the item holds a send of the number 1 already".into())
        );
        assert_eq!(held.admits(2, "acme/api"), Ok(()));
        assert_eq!(Held::of(&host.read(), "acme-patches"), Held::default());
    }

    /// Each place is recorded under its own number where that is free, else
    /// under one that no send and no other place has, and one place alone in
    /// each repository.
    #[test]
    fn a_found_place_that_no_send_names_is_recorded() {
        let mut host = closed(EACH, &[lodash(&["acme/web", "acme/api"])]);
        sent(&mut host, 1, "acme/web");
        let found = [
            place(1, "acme/docs"),
            place(1, "acme/web"),
            place(2, "acme/api"),
            place(3, "acme/api"),
        ];
        assert_eq!(
            unrecorded(&host.read(), ITEM, &found),
            [(4, place(1, "acme/docs")), (2, place(2, "acme/api"))]
        );
    }

    /// What becomes of one launch.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Launched {
        Recorded,
        Refused,
        /// flume made the place and answered with an error.
        MadeUnderAnError,
        /// The tick ended before the place was made.
        CutBefore,
        /// The tick ended once the place was made.
        CutAfter,
    }

    #[derive(Clone, Debug)]
    enum Step {
        /// Another version comes to stand before the close, offered to these.
        Version(Vec<usize>),
        /// The first version is taken elsewhere with these repositories
        /// first, and that take comes to stand first.
        Facts(Vec<usize>),
        Tick(Vec<Launched>),
    }

    fn step() -> impl Strategy<Value = Step> {
        let some = || prop::collection::vec(0usize..6, 1..4);
        let launched = prop::sample::select(vec![
            Launched::Recorded,
            Launched::Refused,
            Launched::MadeUnderAnError,
            Launched::CutBefore,
            Launched::CutAfter,
        ]);
        prop_oneof![
            some().prop_map(Step::Version),
            some().prop_map(Step::Facts),
            prop::collection::vec(launched, 6).prop_map(Step::Tick),
        ]
    }

    /// The part of a tick that `tick::send_closed` makes of an item, over a
    /// flume that holds `places`.
    fn ticks(host: &mut Host, places: &mut Vec<Place>, launches: &[Launched]) {
        let mut found = places.clone();
        found.sort_by_key(|place| place.n);
        for (n, place) in unrecorded(&host.read(), ITEM, &found) {
            let held = Held::of(&host.read(), ITEM);
            held.admits(n, &place.repository).unwrap();
            host.send(ITEM, n, &place.target(), "2026-12-24T10:12:00Z");
        }
        let mut held = Held::of(&host.read(), ITEM);
        held.see(&found);
        for (start, launched) in owed(&host.head(), &keeper(EACH), ITEM).iter().zip(launches) {
            let made = place(held.take(), &start.repository);
            match launched {
                Launched::Refused => continue,
                Launched::CutBefore => return,
                _ => places.push(made.clone()),
            }
            match launched {
                Launched::CutAfter => return,
                Launched::Recorded => {
                    let at = Held::of(&host.read(), ITEM);
                    at.admits(made.n, &made.repository).unwrap();
                    host.send(ITEM, made.n, &made.target(), "2026-12-24T10:12:00Z");
                }
                _ => {}
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Whatever the list of repositories does between ticks and wherever
        /// a tick ends, each repository gets one place, each place one send
        /// that names it, and each send a number of its own.
        #[test]
        fn each_repository_gets_one_place_while_the_list_grows_and_moves(
            first in prop::collection::vec(0usize..6, 1..4),
            steps in prop::collection::vec(step(), 1..8),
        ) {
            const ALL: [&str; 6] = [
                "acme/web", "acme/api", "acme/docs", "acme/infra", "acme/site", "acme/jobs",
            ];
            let named = |to: &[usize]| to.iter().map(|at| ALL[*at]).collect::<Vec<_>>();
            let elsewhere = |line: &str| {
                Host::new("vega").take_line(line, Some(&settings(EACH)), "2026-12-24T10:03:00Z")
            };
            let mut facts = first.clone();
            let mut offered: BTreeSet<usize> = first.iter().copied().collect();
            let mut host = closed(EACH, &[lodash(&named(&first))]);
            let mut places = Vec::new();
            let clean = [Launched::Recorded; 6];
            let steps = steps.into_iter().chain([Step::Tick(clean.to_vec())]);
            for (at, step) in steps.enumerate() {
                match step {
                    Step::Version(to) => {
                        offered.extend(&to);
                        let time = format!("2026-12-24T0{}:30:00Z", 8 + at % 2);
                        let zod = line("zod", &format!("3.23.{at}"), &time, &named(&to));
                        host.sees_before("v1.WindowClosed", &elsewhere(&zod));
                    }
                    Step::Facts(to) => {
                        offered.extend(&to);
                        facts = to.into_iter().chain(facts).collect();
                        let again = lodash(&named(&facts));
                        host.sees_before("v1.CaptureTaken", &elsewhere(&again));
                    }
                    Step::Tick(launches) => ticks(&mut host, &mut places, &launches),
                }
                let mut repositories: Vec<&str> =
                    places.iter().map(|place| place.repository.as_str()).collect();
                repositories.sort();
                let count = repositories.len();
                repositories.dedup();
                prop_assert_eq!(repositories.len(), count, "two places: {:?}", places);
            }
            prop_assert!(owes(&host, EACH).is_empty());
            let read = host.read();
            let sends = &read.numbers[ITEM];
            let numbers: BTreeSet<i64> = sends.values().copied().collect();
            prop_assert_eq!(numbers.len(), offered.len());
            let targets: BTreeSet<String> = sends.keys().cloned().collect();
            let made: BTreeSet<String> = places.iter().map(Place::target).collect();
            prop_assert_eq!(targets, made);
            prop_assert_eq!(places.len(), offered.len());
        }
    }
}
