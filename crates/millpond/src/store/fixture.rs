//! What the store's unit tests share: a release's capture as weir's take
//! hands it over, the family's rule, and the acts a test commits through
//! the store's own write.

use std::path::Path;

use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_capture::{
    read_import_line, take as take_lines, Bank, CameIn, Inbox, Key, RawFile, Refusal, RuleOutcome,
    Take, Taken, Wrote,
};
use weir_policy::{People, Policy};
use weir_resident::store::OpenStore;
use weir_signals::{InboxAt, Outcome, Write};

use super::read::lay;
use super::write::{self, Act, Formed, Join};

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
when = { fact = "identity", contains = "pkg:github/boomdrivedev/" }
kind = "boomdrive-update"
repository = "~/Code/boomdrive"
priority = "normal"
window = "*/10 * * * *"
"#;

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
    let at = OffsetDateTime::parse(at, &Rfc3339).unwrap();
    let mut how = Take::new(host, at, 8192, CameIn::Intake).unwrap();
    if let Some(text) = policy {
        how = how.with_policy(
            Policy::read(text).unwrap(),
            People::read(text).unwrap(),
            jiff::tz::TimeZone::UTC,
        );
    }
    let mut kept = Kept::default();
    let report = take_lines(
        [line(name, version)],
        None::<&Path>,
        &how,
        &mut kept,
        &mut Nowhere,
    );
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    kept.0.pop().expect("the take handed over its capture")
}

/// The act of taking `taken` by the intake.
pub fn act(taken: &Taken) -> Act {
    let join = taken.rule_move.as_ref().and_then(|rule_move| {
        let RuleOutcome::Join { item, .. } = &rule_move.outcome else {
            return None;
        };
        Some(Join {
            signal: format!("{}#1", taken.capture.key),
            item: item.clone(),
            rule: rule_move.rule.clone(),
        })
    });
    Act::Take {
        key: taken.capture.key.to_string(),
        adapter: None,
        join,
    }
}

/// Takes `taken` into `store` as `host`'s act, through the store's write.
pub async fn take(store: &OpenStore, host: &str, taken: &Taken) {
    write::write(store, host, &taken.capture.taken_at, |head| {
        let write = head
            .inbox
            .take(taken)
            .map_err(|refused| refused.to_string())?;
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
            item: item.into(),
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
        lay(&self.seen).unwrap().inbox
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
        head.check(&write).unwrap();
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
        let taken = taken_on(self.name, name, version, policy, at);
        let taken_at = taken.capture.taken_at.clone();
        self.act(&taken_at, act(&taken), |head| {
            head.take(&taken).map_err(|refused| refused.to_string())
        })
    }

    /// The capture under `key` imported here at `at`, with no signal.
    pub fn import(&mut self, key: &str, at: &str) -> (String, Value) {
        let line = serde_json::json!({"import": {
            "capture": {"key": key, "source": "release", "event_at": "2026-11-19T09:58:00Z", "title": key},
            "came_in": "import:partition-x",
            "signals": [],
            "moves": [],
        }})
        .to_string();
        let capture = read_import_line(&line).unwrap().into();
        let when = OffsetDateTime::parse(at, &Rfc3339).unwrap();
        let host = self.name;
        self.act(
            at,
            Act::Import {
                keys: vec![key.to_string()],
            },
            |head| {
                let imported = head
                    .import(&[capture], host, when)
                    .map_err(|refused| refused.to_string())?;
                imported
                    .write
                    .ok_or_else(|| "the import wrote nothing".to_string())
            },
        )
    }

    /// The close of `item` of `rule` here at `at`.
    pub fn close(&mut self, item: &str, rule: &str, at: &str) -> (String, Value) {
        let act = Act::Close {
            item: item.into(),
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
            item: item.into(),
            send,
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
            item: item.into(),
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
