//! What a closed item owes: each place that its rule still has to start,
//! one in each repository
//! (a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases).
//! It is read from the inbox and the policy alone, so the tick that starts
//! places and whatever else asks whether an item is due read one answer, and
//! a restart changes none of it.

use serde_json::Value;
use weir_capture::SignalId;
use weir_policy::Outcome;
use weir_resident::store::DriveId;
use weir_signals::InboxAt;

use crate::items;
use crate::send;
use crate::settings::Keeper;

/// One place to start: the work of one item in one repository.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub item: String,
    /// The send's number within its item, from 1. A repository keeps its
    /// number whatever became of the item's other sends.
    pub n: i64,
    pub rule: String,
    pub kind: String,
    /// The repository as the rule, or the version's facts, write it.
    pub repository: String,
    /// The signals that it starts on, in the order of their event times.
    pub signals: Vec<SignalId>,
    pub brief: String,
    pub params: Value,
    pub priority: i64,
}

impl Start {
    /// The place's name, `<item>--<n>`.
    pub fn name(&self) -> String {
        format!("{}--{}", self.item, self.n)
    }

    /// The mark of the place, which names the drive: two drives can each
    /// have an item of one name.
    pub fn mark(&self, drive: &DriveId) -> String {
        format!(
            "millpond {} {} send {} asked by rule:{}",
            drive.as_str(),
            self.item,
            self.n,
            self.rule
        )
    }
}

/// The places that the item `item` still has to start, by number: none where
/// it is open, has no brief, is a person's turn, or its rule is gone or has
/// no number for its level.
///
/// A rule that names its repository starts one place, on every signal, where
/// the item holds no send. A rule that names none starts one in each
/// repository that the item's versions are offered to, in the order of their
/// event times and then as stated, on the versions offered there; the nth
/// has the number n. A closed item takes no more signals and a capture's
/// facts never change, so that order stands. An item that was sent to a
/// repository not among them was sent under an earlier form of its rule, and
/// starts nothing more.
pub fn owed(inbox: &InboxAt, keeper: &Keeper, item: &str) -> Vec<Start> {
    starts(inbox, keeper, item).unwrap_or_default()
}

fn starts(inbox: &InboxAt, keeper: &Keeper, item: &str) -> Option<Vec<Start>> {
    let at = inbox.item(item)?;
    at.item.closed_at.as_ref()?;
    let whole = at.brief.as_ref()?;
    let rule = keeper.rule(at.item.rule.as_deref()?)?;
    let Outcome::Launch { kind, repository } = &rule.outcome else {
        return None;
    };
    let priority = *keeper.priorities.get(&rule.priority?)?;
    let signals = items::by_time(inbox, item);
    let start = |n: i64, repository: String, signals: Vec<SignalId>, brief: String| Start {
        item: item.to_string(),
        n,
        rule: rule.name.clone(),
        kind: kind.clone(),
        repository,
        params: items::params(inbox, &signals),
        signals,
        brief,
        priority,
    };
    if let Some(repository) = repository {
        if at.is_sent() {
            return None;
        }
        return Some(vec![start(1, repository.clone(), signals, whole.clone())]);
    }
    let mut to: Vec<(String, Vec<SignalId>)> = Vec::new();
    for signal in signals {
        let Some(capture) = inbox.capture(&signal.key) else {
            continue;
        };
        for repository in rule.outcome.repositories(&capture.facts) {
            match to.iter_mut().find(|(listed, _)| *listed == repository) {
                Some((_, signals)) => signals.push(signal.clone()),
                None => to.push((repository, vec![signal.clone()])),
            }
        }
    }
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
        (1..)
            .zip(to)
            .filter(|(_, (repository, _))| !sent.contains(&repository.as_str()))
            .map(|(n, (repository, signals))| {
                let brief = items::excerpts(inbox, &signals);
                start(n, repository, signals, brief)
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
when = {{ fact = "source", is = "release" }}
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

    /// The number and the repository of each start that the item owes.
    fn owes(host: &Host, outcome: &str) -> Vec<(i64, String)> {
        owed(&host.head(), &keeper(outcome), ITEM)
            .into_iter()
            .map(|start| (start.n, start.repository))
            .collect()
    }

    fn pairs(expected: &[(i64, &str)]) -> Vec<(i64, String)> {
        expected
            .iter()
            .map(|(n, repository)| (*n, repository.to_string()))
            .collect()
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
        assert_eq!(
            owes(&host, EACH),
            pairs(&[(1, "acme/web"), (2, "acme/api"), (3, "acme/docs")])
        );
        let first = &owed(&host.head(), &keeper(EACH), ITEM)[0];
        assert_eq!(first.name(), format!("{ITEM}--1"));
        assert_eq!((first.kind.as_str(), first.priority), ("update", 20));
        assert_eq!(
            first.mark(&DriveId::new("d1").unwrap()),
            format!("millpond d1 {ITEM} send 1 asked by rule:acme-patches")
        );
    }

    #[test]
    fn a_repository_that_was_sent_to_is_owed_no_more() {
        let mut host = closed(EACH, &[lodash(&["acme/web", "acme/api", "acme/docs"])]);
        sent(&mut host, 1, "acme/web");
        sent(&mut host, 3, "acme/docs");
        assert_eq!(owes(&host, EACH), pairs(&[(2, "acme/api")]));
        sent(&mut host, 2, "acme/api");
        assert_eq!(owes(&host, EACH), []);
    }

    #[test]
    fn a_named_repository_owes_one_start() {
        let mut host = closed(
            NAMED,
            &[lodash(&["acme/web", "acme/api"]), zod(&["acme/api"])],
        );
        assert_eq!(owes(&host, NAMED), pairs(&[(1, "~/Code/web")]));
        let inbox = host.head();
        let start = owed(&inbox, &keeper(NAMED), ITEM).remove(0);
        assert_eq!(Some(&start.brief), inbox.item(ITEM).unwrap().brief.as_ref());
        assert_eq!(start.signals.len(), 2);
        sent(&mut host, 1, "~/Code/web");
        assert_eq!(owes(&host, NAMED), []);
    }

    #[test]
    fn a_rule_that_dropped_its_repository_owes_nothing() {
        let mut host = closed(NAMED, &[lodash(&["acme/web", "acme/api"])]);
        sent(&mut host, 1, "~/Code/web");
        assert_eq!(owes(&host, EACH), []);
    }

    #[test]
    fn a_rule_that_gained_a_repository_owes_nothing_more() {
        let mut host = closed(EACH, &[lodash(&["acme/web", "acme/api"])]);
        sent(&mut host, 1, "acme/web");
        assert_eq!(owes(&host, NAMED), []);
    }

    #[test]
    fn an_open_item_owes_nothing() {
        let host = open(EACH, &[lodash(&["acme/web"])]);
        assert!(host.head().item(ITEM).is_some());
        assert_eq!(owes(&host, EACH), []);
    }

    #[test]
    fn a_persons_turn_owes_nothing() {
        let host = closed(PERSON, &[lodash(&["acme/web"])]);
        assert!(host.head().item(ITEM).is_some());
        assert_eq!(owes(&host, PERSON), []);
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

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Whatever each version is offered to and whichever starts were
        /// made, each repository is sent to or owed once, under the number
        /// that it had before any was made.
        #[test]
        fn each_repository_is_owed_once_under_one_number(
            offered in prop::collection::vec(prop::collection::vec(0usize..6, 1..6), 1..4),
            made in prop::collection::vec(any::<bool>(), 6),
        ) {
            const ALL: [&str; 6] = [
                "acme/web", "acme/api", "acme/docs", "acme/infra", "acme/site", "acme/jobs",
            ];
            let lines: Vec<String> = offered
                .iter()
                .enumerate()
                .map(|(n, to)| {
                    let to: Vec<&str> = to.iter().map(|at| ALL[*at]).collect();
                    line("lodash", &format!("4.17.{n}"), &format!("2026-12-24T09:0{}:00Z", n % 2), &to)
                })
                .collect();
            let mut host = closed(EACH, &lines);
            let before = owes(&host, EACH);
            let numbers: Vec<i64> = before.iter().map(|(n, _)| *n).collect();
            prop_assert_eq!(numbers, (1..=before.len() as i64).collect::<Vec<_>>());
            let mut repositories: Vec<&str> = before.iter().map(|(_, to)| to.as_str()).collect();
            repositories.sort();
            let mut expected: Vec<&str> = offered.iter().flatten().map(|at| ALL[*at]).collect();
            expected.sort();
            expected.dedup();
            prop_assert_eq!(repositories, expected);
            let (sends, left): (Vec<_>, Vec<_>) = before
                .into_iter()
                .partition(|(n, _)| made[*n as usize - 1]);
            for (n, repository) in sends.iter().rev() {
                sent(&mut host, *n, repository);
            }
            prop_assert_eq!(owes(&host, EACH), left);
        }
    }
}
