//! What the store's unit tests share: a release's capture as weir's take
//! hands it over, the family's rule, the two offers of a member's words
//! that the pinned schema gives as its examples, and the acts a test
//! commits through the store's own write.

use std::path::Path;

use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_capture::{
    read_import_line, take as take_lines, Bank, CameIn, Inbox, Key, RawFile, Refusal, Take, Taken,
    Wrote,
};
use weir_policy::{People, Policy};
use weir_resident::ledger_head::HeadAt;
use weir_resident::store::OpenStore;
use weir_signals::{ImportedCapture, InboxAt, Outcome, Write};
use weir_tree::RightEdge;

use super::read::{lay, Read};
use super::write::{self, Act, Formed, Pass};
use crate::events::{v1, Event};
use crate::settings::act::Base;

/// The key of sluice 0.97.0's release.
pub const KEY: &str = "release/github/boomdrivedev/sluice/0.97.0";

/// The item the family's rule makes of a release taken at 10:03 on
/// 2026-11-19, its window's next time.
pub const ITEM: &str = "family-20261119T101000Z";

/// The family's rule: a release of the family's own tools joins its item
/// over a ten-minute window.
pub const FAMILY: &str = r#"[policy]
host = "deneb"

[priorities]
normal = 20

[[rules]]
name = "family"
match = { identity = { contains = "pkg:github/boomdrivedev/" } }
kind = "boomdrive-update"
repository = "~/Code/boomdrive"
priority = "normal"
window = "*/10 * * * *"
"#;

/// The key of the palette's offer of the delivery
/// `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`.
pub const PALETTE: &str = "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85";

/// The key of `mcp`'s offer of the delivery
/// `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`.
pub const MCP: &str = "mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13";

/// The palette's offer, the first example of the pinned
/// `v1/CaptureOffered.schema.json`: `member-7f3a`'s words, not marked as
/// a new intent, at 09:00 on 2026-12-15.
pub fn palette_offer() -> (String, Value) {
    (
        "v1.CaptureOffered".into(),
        serde_json::json!({
            "delivery": "dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85",
            "member": "member-7f3a",
            "surface": "palette",
            "client": null,
            "words": "Globex asked whether exports can run nightly",
            "new_intent": false,
            "at": "2026-12-15T09:00:00Z",
        }),
    )
}

/// `mcp`'s offer, the second example of the pinned
/// `v1/CaptureOffered.schema.json`: `member-7f3a`'s words through Claude
/// Code, marked as a new intent, at 09:05 on 2026-12-15.
pub fn mcp_offer() -> (String, Value) {
    (
        "v1.CaptureOffered".into(),
        serde_json::json!({
            "delivery": "dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13",
            "member": "member-7f3a",
            "surface": "mcp",
            "client": "Claude Code",
            "words": "Globex wants orders exported as CSV",
            "new_intent": true,
            "at": "2026-12-15T09:05:00Z",
        }),
    )
}

/// A capture of `key` from `source`, its own signal an ask, with no raw
/// material, as the intake takes one.
pub fn capture_line(key: &str, source: &str) -> String {
    serde_json::json!({"capture": {
        "key": key,
        "source": source,
        "event_at": "2026-12-15T09:00:00Z",
        "excerpt": {
            "text": "Globex asked whether exports can run nightly",
            "kind": "ask",
            "asserted_by": "member-7f3a",
            "assertion": "member-7f3a asks this.",
            "subjects": [source],
            "argues_with": [],
            "position": "words",
        },
    }})
    .to_string()
}

/// The settings `text`, which `host` saved at `at` as a drive with no account
/// takes them, over an empty store.
pub fn settings_set(text: &str, host: &str, at: &str) -> (String, Value) {
    let base = Base {
        replaces: None,
        read_up_to: HeadAt {
            size: 0,
            root: RightEdge::default().root(),
        },
        signers_last_act: None,
    };
    let event = Event::SettingsSet(base.act("local", text, host, at));
    (event.name().to_string(), event.args())
}

/// The own signal of the capture under `key`.
pub fn signal(key: &str) -> String {
    format!("{key}#1")
}

/// The batch `batch` of a curation run: `joins`, each a signal with its intent, `chores`, each a
/// signal that is a chore of `acme/shop`, and `new`, each of the joined
/// intents that is new, in one elaboration.
pub fn pass(batch: &str, joins: &[(&str, &str)], chores: &[&str], new: &[&str]) -> Pass {
    let elaborations = (!new.is_empty()).then(|| v1::Elaboration {
        claims: Vec::new(),
        intents: new
            .iter()
            .map(|name| v1::Intent(name.to_string()))
            .collect(),
        kind: v1::ElaborationKind("ruling".into()),
        questions: Vec::new(),
        subject: "What the shop's page holds".into(),
        why: "The words state the rule whole.".into(),
    });
    Pass {
        batch: batch.into(),
        run: "0123456789ab/curate--2027-01-04-a".into(),
        joins: joins
            .iter()
            .map(|(signal, intent)| v1::Move {
                intent: v1::Intent(intent.to_string()),
                signal: signal.to_string(),
            })
            .collect(),
        attaches: Vec::new(),
        chores: chores
            .iter()
            .map(|signal| v1::Chore {
                questions: Vec::new(),
                repository: "acme/shop".into(),
                signal: v1::Signal(signal.to_string()),
                subject: "Correct the street in the page's footer".into(),
                why: "The words name the one line to change.".into(),
            })
            .collect(),
        others: Vec::new(),
        intents: new
            .iter()
            .map(|name| v1::NewIntent {
                brief: format!("## What the signal says\n\n- {name}\n"),
                name: v1::Intent(name.to_string()),
                subject: format!("The subject of {name}"),
            })
            .collect(),
        elaborations: elaborations.into_iter().collect(),
        in_progress: Vec::new(),
    }
}

/// A release of the family's tool `name` at `version`, as headwater offers
/// one, with no raw material.
pub fn line(name: &str, version: &str) -> String {
    let key = format!("release/github/boomdrivedev/{name}/{version}");
    serde_json::json!({"capture": {
        "key": key,
        "source": "release",
        "event_at": "2026-11-19T09:58:00Z",
        "title": format!("{name} {version}"),
        "url": format!("https://github.com/boomdrivedev/{name}/releases/tag/v{version}"),
        "excerpt": {
            "text": format!("## {name} v{version}\n\n- what changed\n"),
            "kind": "ask",
            "asserted_by": format!("boomdrivedev/{name}"),
            "assertion": format!("{name} {version} is released."),
            "subjects": ["release", name],
            "argues_with": ["flake.lock"],
            "position": "release notes",
        },
        "facts": {
            "identity": format!("pkg:github/boomdrivedev/{name}"),
            "version": version,
        },
    }})
    .to_string()
}

/// The inbox that keeps what weir's take hands over, and holds no key.
#[derive(Default)]
struct Kept(Vec<Taken>);

impl Inbox for Kept {
    fn holds(&self, _: &Key) -> bool {
        false
    }

    fn write(&mut self, taken: &Taken) -> Result<Wrote, Refusal> {
        self.0.push(taken.clone());
        Ok(Wrote::Taken)
    }
}

/// The bank that banks nothing, for lines with no raw material.
struct Nowhere;

impl Bank for Nowhere {
    fn bank(&mut self, _: &Key, _: &[RawFile], _: Option<&str>) -> Result<String, Refusal> {
        Ok(String::new())
    }

    fn discard(&mut self, _: &Key) {}
}

/// What weir's take hands over of the release `name` at `version`, taken
/// on deneb at 10:03 on 2026-11-19, with the policy `policy` where one is
/// given.
pub fn taken(name: &str, version: &str, policy: Option<&str>) -> Taken {
    taken_on("deneb", name, version, policy, "2026-11-19T10:03:00Z")
}

/// What weir's take hands over of the release `name` at `version`, taken
/// on `host` at `at`, with the policy `policy` where one is given.
pub fn taken_on(host: &str, name: &str, version: &str, policy: Option<&str>, at: &str) -> Taken {
    taken_of(host, &line(name, version), policy, at)
}

/// What weir's take hands over of `line`, taken by the intake on `host` at
/// `at`, with the policy `policy` where one is given.
pub fn taken_of(host: &str, line: &str, policy: Option<&str>, at: &str) -> Taken {
    taken_by(host, line, policy, at, CameIn::Intake)
}

/// What weir's take hands over of `line`, which came by `came_in`, taken on
/// `host` at `at`, with the policy `policy` where one is given.
pub fn taken_by(host: &str, line: &str, policy: Option<&str>, at: &str, came_in: CameIn) -> Taken {
    let at = OffsetDateTime::parse(at, &Rfc3339).unwrap();
    let mut how = Take::new(host, at, 8192, came_in).unwrap();
    if let Some(text) = policy {
        how = how.with_policy(
            Policy::read(text).unwrap(),
            People::read(text).unwrap(),
            jiff::tz::TimeZone::UTC,
        );
    }
    let mut kept = Kept::default();
    let report = take_lines([line], None::<&Path>, &how, &mut kept, &mut Nowhere);
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    kept.0.pop().expect("the take handed over its capture")
}

/// The act of taking `taken` by the intake.
pub fn act(taken: &Taken) -> Act {
    crate::take::act(taken, None)
}

/// Takes `taken` into `store` as `host`'s act, through the store's write.
pub async fn take(store: &OpenStore, host: &str, taken: &Taken) {
    write::write(store, host, &taken.capture.taken_at, |head| {
        let write = crate::take::write_of(&head.inbox, taken)?;
        Ok((
            Some(Formed {
                act: act(taken),
                write,
            }),
            (),
        ))
    })
    .await
    .unwrap();
}

/// Closes `item` of the rule `rule` at `at` as `host`'s act.
pub async fn close(store: &OpenStore, host: &str, item: &str, rule: &str, at: &str) {
    write::write(store, host, at, |head| {
        let write = head
            .inbox
            .close_rule_item(item, at)
            .map_err(|refused| refused.to_string())?;
        let act = Act::Close {
            window: item.into(),
            rule: rule.into(),
        };
        Ok((Some(Formed { act, write }), ()))
    })
    .await
    .unwrap();
}

/// The family's item, [`ITEM`], holding sluice 0.97.0's release and closed
/// at 10:10:30 with its brief.
pub async fn closed_item(store: &OpenStore) {
    take(store, "deneb", &taken("sluice", "0.97.0", Some(FAMILY))).await;
    close(store, "deneb", ITEM, "family", "2026-11-19T10:10:30Z").await;
}

/// One host's copy of the store, as a test makes it: the events it has
/// seen, its own and those it pulled, each act formed by weir at the head
/// they lay, as the host's write forms it, with no store opened.
pub struct Host {
    pub name: &'static str,
    seen: Vec<(u64, String, Value)>,
}

impl Host {
    /// A host that has seen no event.
    pub fn new(name: &'static str) -> Host {
        Host {
            name,
            seen: Vec::new(),
        }
    }

    /// The inbox at this host's head.
    pub fn head(&self) -> InboxAt {
        self.read().inbox
    }

    /// The read of this host's copy.
    pub fn read(&self) -> Read {
        lay(&self.seen).unwrap()
    }

    /// Each event that this host has seen, in the store's order, by its name
    /// with its arguments.
    pub fn events(&self) -> Vec<(String, Value)> {
        self.seen
            .iter()
            .map(|(_, name, args)| (name.clone(), args.clone()))
            .collect()
    }

    /// Takes in another host's event that comes to stand before the first
    /// event named `before` here, as a pull does where that host pushed
    /// first.
    pub fn sees_before(&mut self, before: &str, event: &(String, Value)) {
        let at = self.seen.iter().position(|(_, name, _)| name == before);
        let at = at.unwrap_or(self.seen.len());
        self.seen.insert(at, (0, event.0.clone(), event.1.clone()));
        for (seq, (held, _, _)) in (1..).zip(self.seen.iter_mut()) {
            *held = seq;
        }
    }

    /// Takes in another host's event, as a pull does.
    pub fn sees(&mut self, event: &(String, Value)) {
        let seq = self.seen.len() as u64 + 1;
        self.seen.push((seq, event.0.clone(), event.1.clone()));
    }

    /// The event of `act` made here at `at`, with the write `form` gives
    /// at this host's head, which this host has then seen.
    pub fn act(
        &mut self,
        at: &str,
        act: Act,
        form: impl FnOnce(&InboxAt) -> Result<Write, String>,
    ) -> (String, Value) {
        let head = self.head();
        let write = form(&head).unwrap();
        let formed = Formed { act, write };
        formed.check(&head).unwrap();
        let Formed { act, write } = formed;
        let records = write::records(&head, &write).unwrap();
        let event = write::event(act, self.name, at, records);
        let made = (event.name().to_string(), event.args());
        self.sees(&made);
        made
    }

    /// The release `name` at `version` taken here at `at`.
    pub fn take(
        &mut self,
        name: &str,
        version: &str,
        policy: Option<&str>,
        at: &str,
    ) -> (String, Value) {
        self.take_line(&line(name, version), policy, at)
    }

    /// The capture `line` offers taken here at `at`.
    pub fn take_line(&mut self, line: &str, policy: Option<&str>, at: &str) -> (String, Value) {
        self.takes(&taken_of(self.name, line, policy, at), None)
    }

    /// The capture `line` that a run of the adapter `adapter` offers here at
    /// `at`.
    pub fn run_line(
        &mut self,
        adapter: &str,
        line: &str,
        policy: Option<&str>,
        at: &str,
    ) -> (String, Value) {
        let came_in = CameIn::Run(adapter.into());
        let taken = taken_by(self.name, line, policy, at, came_in);
        self.takes(&taken, Some(adapter.into()))
    }

    fn takes(&mut self, taken: &Taken, adapter: Option<String>) -> (String, Value) {
        let act = crate::take::act(taken, adapter);
        self.act(&taken.capture.taken_at, act, |head| {
            crate::take::write_of(head, taken)
        })
    }

    /// The capture under `key` imported here at `at`, with no signal.
    pub fn import(&mut self, key: &str, at: &str) -> (String, Value) {
        self.import_keys(&[key], at)
    }

    /// The captures under `keys` imported here at `at` in one write, each
    /// with no signal.
    pub fn import_keys(&mut self, keys: &[&str], at: &str) -> (String, Value) {
        let captures: Vec<ImportedCapture> = keys
            .iter()
            .map(|key| {
                let line = serde_json::json!({"import": {
                    "capture": {"key": key, "source": "release", "event_at": "2026-11-19T09:58:00Z", "title": key},
                    "came_in": "import:partition-x",
                    "signals": [],
                    "moves": [],
                }})
                .to_string();
                read_import_line(&line).unwrap().into()
            })
            .collect();
        let when = OffsetDateTime::parse(at, &Rfc3339).unwrap();
        let host = self.name;
        self.act(
            at,
            Act::Import {
                keys: keys.iter().map(|key| key.to_string()).collect(),
            },
            |head| {
                let imported = head
                    .import(&captures, host, when)
                    .map_err(|refused| refused.to_string())?;
                imported
                    .write
                    .ok_or_else(|| "the import wrote nothing".to_string())
            },
        )
    }

    /// The batch `pass` written here at `at`.
    pub fn pass(&mut self, pass: Pass, at: &str) -> (String, Value) {
        let formed = pass.form(&self.head(), at).unwrap();
        self.act(at, formed.act, |_| Ok(formed.write))
    }

    /// The close of `item` of `rule` here at `at`.
    pub fn close(&mut self, item: &str, rule: &str, at: &str) -> (String, Value) {
        let act = Act::Close {
            window: item.into(),
            rule: rule.into(),
        };
        self.act(at, act, |head| {
            head.close_rule_item(item, at)
                .map_err(|refused| refused.to_string())
        })
    }

    /// The send `send` of `item` to `target` here at `at`.
    pub fn send(&mut self, item: &str, send: i64, target: &str, at: &str) -> (String, Value) {
        let act = Act::Send {
            window: item.into(),
            send,
            by: "rule:family".into(),
            target: target.into(),
        };
        self.act(at, act, |head| {
            head.send(&[item], target, at)
                .map_err(|refused| refused.to_string())
        })
    }

    /// The landing of `item`'s send `send`, to `target` at `sent_at`, onto
    /// `branch` as `revision`, here at 11:00.
    pub fn land(
        &mut self,
        item: &str,
        send: i64,
        target: &str,
        sent_at: &str,
        branch: &str,
        revision: &str,
    ) -> (String, Value) {
        let act = Act::Land {
            window: item.into(),
            send,
            branch: branch.into(),
            revision: revision.into(),
        };
        let outcome = Outcome::Landing(format!("{branch} {revision}"));
        self.act("2026-11-19T11:00:00Z", act, |head| {
            head.settle_send(item, target, sent_at, &outcome)
                .map_err(|refused| refused.to_string())
        })
    }
}
