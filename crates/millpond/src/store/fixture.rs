//! What the store's unit tests share: a release's capture as weir's take
//! hands it over, the family's rule, and the acts a test commits through
//! the store's own write.

use std::path::Path;

use time::OffsetDateTime;
use weir_capture::{
    take as take_lines, Bank, CameIn, Inbox, Key, RawFile, Refusal, RuleOutcome, Take, Taken, Wrote,
};
use weir_policy::{People, Policy};
use weir_resident::store::OpenStore;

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
/// at 10:03 on 2026-11-19, with the policy `policy` where one is given.
pub fn taken(name: &str, version: &str, policy: Option<&str>) -> Taken {
    taken_at(name, version, policy, "2026-11-19T10:03:00Z")
}

/// What weir's take hands over of the release `name` at `version`, taken
/// at `at`, with the policy `policy` where one is given.
pub fn taken_at(name: &str, version: &str, policy: Option<&str>, at: &str) -> Taken {
    let at = OffsetDateTime::parse(at, &time::format_description::well_known::Rfc3339).unwrap();
    let mut how = Take::new("deneb", at, 8192, CameIn::Intake).unwrap();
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
