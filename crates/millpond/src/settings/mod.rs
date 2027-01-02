//! A drive's inbox's settings, the newest `SettingsSet` of the drive's
//! store, read at the version the inbox was read at. A person records
//! them whole with `millpond settings --set`, signed by an owner where an
//! account holds the drive ([`save`]), and millpond never records settings of
//! its own
//! (millponds-settings-are-the-newest-settingsset-of-its-store). The
//! policy and the people list are read by weir's crate as it reads them;
//! millpond adds two checks of its own: each level a rule names has its
//! number in `[priorities]`, and a rule that gathers items has `[policy]`
//! naming the host that closes them.

pub mod act;
pub mod owner;
pub mod save;
pub mod signed;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::Serialize;
use toml::{Table, Value};
use weir_cadence::Schedule;
use weir_duration::{parse_duration, DurationOptions};
use weir_policy::{People, Policy, Priority};

use self::act::Base;
use crate::advisories::Trusted;
use crate::events::Event;
use crate::starts::News;
use crate::store::hold::{Held, WAIT};
use crate::store::led::Committed;
use crate::store::read::Recorded;

/// What a refusal of the settings names them by.
const SETTINGS: &str = "the settings";

/// The limit an own excerpt is cut to, in bytes, when the settings give
/// none.
pub const LIMIT: usize = 8192;

/// How old a lock grows before it is stale, when the settings give none.
pub const LOCK_STALE: Duration = Duration::from_secs(3600);

/// What `lock_stale` takes: at least one second, since with no time at all
/// each run would break the lock of another that runs
/// (a-length-of-time-is-a-whole-number-and-one-unit).
const LOCK_STALE_FORM: DurationOptions = DurationOptions::new()
    .min(Duration::from_secs(1))
    .suggest_seconds();

/// How many updates of a repository start in a day with no person's act,
/// when the settings give none
/// (instant-updates-have-brakes-alerts-and-an-off-switch).
pub const UPDATES_A_DAY: u64 = 50;

/// Where an inbox's items go: to the sends millpond makes, or to a planner
/// that takes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemsGo {
    Sends,
    Planner,
}

/// One adapter of the inbox: the one host it runs on, its schedule, its
/// configuration, and whether the drive trusts it for advisories.
#[derive(Clone, Debug)]
pub struct AdapterSetting {
    pub host: String,
    pub schedule: Result<Schedule, String>,
    pub config: serde_json::Value,
    /// Whether a version that it says answers an advisory passes the day's
    /// number ([`crate::advisories`]); not unless the settings say so.
    pub advisories: bool,
}

/// The keeper's policy, as the crates read it, with the host and the
/// priorities millpond adds.
#[derive(Clone, Debug)]
pub struct Keeper {
    pub policy: Policy,
    pub people: People,
    /// The one host whose tick proposes new intents and closes and sends
    /// every rule's item, so no item is sent twice. Where the settings name
    /// none, it is the host that ran the newest curation.
    pub host: Option<String>,
    /// Each level's number in flume's order, which a rule's send hands
    /// flume as the launch's priority.
    pub priorities: BTreeMap<Priority, i64>,
    /// Which items hold news, as [`crate::starts::settings_here`] reads it on
    /// a host: every item, where the text alone was read.
    pub news: News,
    /// The adapters whose word for an advisory counts.
    pub trusted: Trusted,
}

impl Keeper {
    /// The rule named `name`.
    pub fn rule(&self, name: &str) -> Option<&weir_policy::Rule> {
        self.policy.rules().iter().find(|rule| rule.name == name)
    }
}

/// An inbox's settings.
#[derive(Clone, Debug)]
pub struct Settings {
    pub limit: usize,
    pub items_go: ItemsGo,
    pub lock_stale: Duration,
    /// How many updates of each repository start in a day, by UTC, with no
    /// person's act; 0 lets none start by itself.
    pub updates_a_day: u64,
    pub adapters: BTreeMap<String, AdapterSetting>,
    /// The policy, or why it is refused: where it is refused no rule runs
    /// and every signal stays unmoved for curation.
    pub keeper: Result<Keeper, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            limit: LIMIT,
            items_go: ItemsGo::Sends,
            lock_stale: LOCK_STALE,
            updates_a_day: UPDATES_A_DAY,
            adapters: BTreeMap::new(),
            keeper: Ok(Keeper {
                policy: Policy::default(),
                people: People::default(),
                host: None,
                priorities: BTreeMap::new(),
                news: News::default(),
                trusted: Trusted::default(),
            }),
        }
    }
}

/// The fields the settings' top level holds beside weir's tables.
const FIELDS: [&str; 10] = [
    "limit",
    "items",
    "lock_stale",
    "updates_a_day",
    "adapters",
    "policy",
    "priorities",
    "rules",
    "person",
    "org",
];

impl Settings {
    /// The settings `text` holds, the defaults where there is none. A
    /// policy refused leaves the rest of the settings standing.
    pub fn read(text: Option<&str>) -> Result<Settings, String> {
        let Some(text) = text else {
            return Ok(Settings::default());
        };
        let table: Table = toml::from_str(text).map_err(|error| format!("{SETTINGS}: {error}"))?;
        for key in table.keys() {
            if !FIELDS.contains(&key.as_str()) && key != "about" {
                return Err(format!("{SETTINGS}: `{key}` is no field of the settings"));
            }
        }
        let limit = match table.get("limit") {
            None => LIMIT,
            Some(Value::Integer(n)) if *n > 0 => *n as usize,
            Some(_) => return Err(format!("{SETTINGS}: `limit` is not a count of bytes")),
        };
        let items_go = match table.get("items").and_then(Value::as_str) {
            None | Some("sends") => ItemsGo::Sends,
            Some("planner") => ItemsGo::Planner,
            Some(other) => {
                return Err(format!(
                    "{SETTINGS}: `items` is `{other}`, not `sends` or `planner`"
                ))
            }
        };
        let lock_stale = match table.get("lock_stale") {
            None => LOCK_STALE,
            Some(value) => {
                lock_stale(value).map_err(|why| format!("{SETTINGS}: `lock_stale`{why}"))?
            }
        };
        let updates_a_day = match table.get("updates_a_day") {
            None => UPDATES_A_DAY,
            Some(Value::Integer(n)) if *n >= 0 => *n as u64,
            Some(_) => {
                return Err(format!(
                    "{SETTINGS}: `updates_a_day` is not a count of updates"
                ))
            }
        };
        let mut adapters = BTreeMap::new();
        if let Some(value) = table.get("adapters") {
            let Value::Table(entries) = value else {
                return Err(format!("{SETTINGS}: `adapters` is not a table"));
            };
            for (name, value) in entries {
                adapters.insert(name.clone(), adapter(name, value)?);
            }
        }
        let trusted = Trusted(
            adapters
                .iter()
                .filter(|(_, adapter)| adapter.advisories)
                .map(|(name, adapter)| (name.clone(), adapter.host.clone()))
                .collect(),
        );
        Ok(Settings {
            limit,
            items_go,
            lock_stale,
            updates_a_day,
            adapters,
            keeper: keeper(text, &table, trusted),
        })
    }
}

/// The length of time that `value`, the settings' `lock_stale`, gives, read
/// by weir's one reader (a-rule-two-tools-apply-has-one-owner), or why it
/// gives none and what to write, in words that follow the key's name. A
/// bare number is refused as its digits, with the same text to write in
/// quotes.
fn lock_stale(value: &Value) -> Result<Duration, String> {
    match value {
        Value::String(text) => {
            parse_duration(text, &LOCK_STALE_FORM).map_err(|error| format!(": {error}"))
        }
        Value::Integer(number) => match parse_duration(&number.to_string(), &LOCK_STALE_FORM) {
            Ok(time) => Ok(time),
            Err(error) => Err(format!(": {error}, in quotes")),
        },
        _ => Err(
            " is not a length of time: write a whole number and one unit in quotes, such as `\"1h\"`"
                .into(),
        ),
    }
}

fn adapter(name: &str, value: &Value) -> Result<AdapterSetting, String> {
    let field = |key: &str| format!("{SETTINGS}: `adapters.{name}.{key}`");
    let Value::Table(table) = value else {
        return Err(format!("{SETTINGS}: `adapters.{name}` is not a table"));
    };
    for key in table.keys() {
        if !["host", "schedule", "config", "advisories"].contains(&key.as_str()) {
            return Err(format!("{} is no field of an adapter", field(key)));
        }
    }
    let host = table
        .get("host")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            format!(
                "{} is missing: an adapter names the one host it runs on",
                field("host")
            )
        })?
        .to_string();
    let schedule = table
        .get("schedule")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{} is missing", field("schedule")))?;
    let schedule =
        Schedule::parse(schedule).map_err(|error| format!("{}: {error}", field("schedule")));
    let config = match table.get("config") {
        None => serde_json::json!({}),
        Some(value) => serde_json::to_value(value).map_err(|error| error.to_string())?,
    };
    let advisories = match table.get("advisories") {
        None => false,
        Some(Value::Boolean(trusted)) => *trusted,
        Some(_) => return Err(format!("{} is not true or false", field("advisories"))),
    };
    Ok(AdapterSetting {
        host,
        schedule,
        config,
        advisories,
    })
}

fn keeper(text: &str, table: &Table, trusted: Trusted) -> Result<Keeper, String> {
    let policy = Policy::read(text).map_err(|error| format!("the policy is refused: {error}"))?;
    let people =
        People::read(text).map_err(|error| format!("the people list is refused: {error}"))?;
    let host = match table.get("policy") {
        None => None,
        Some(Value::Table(policy)) => {
            if let Some(key) = policy.keys().find(|key| key.as_str() != "host") {
                return Err(format!("the policy is refused: `policy.{key}` is no field"));
            }
            match policy.get("host") {
                None => None,
                Some(Value::String(host)) if !host.is_empty() => Some(host.clone()),
                Some(_) => {
                    return Err("the policy is refused: `policy.host` is not a host's name".into())
                }
            }
        }
        Some(_) => return Err("the policy is refused: `policy` is not a table".into()),
    };
    let mut priorities = BTreeMap::new();
    match table.get("priorities") {
        None => {}
        Some(Value::Table(levels)) => {
            for (level, number) in levels {
                let priority = Priority::parse(level).ok_or_else(|| {
                    format!("the policy is refused: `priorities.{level}` names no level")
                })?;
                let Value::Integer(number) = number else {
                    return Err(format!(
                        "the policy is refused: `priorities.{level}` is not a number"
                    ));
                };
                priorities.insert(priority, *number);
            }
        }
        Some(_) => return Err("the policy is refused: `priorities` is not a table".into()),
    }
    for (n, rule) in policy.rules().iter().enumerate() {
        if let Some(level) = rule.priority {
            if !priorities.contains_key(&level) {
                return Err(format!(
                    "the policy is refused: `rules[{n}].priority` is `{level}`, which `[priorities]` gives no number"
                ));
            }
        }
    }
    Ok(Keeper {
        policy,
        people,
        host,
        priorities,
        news: News::default(),
        trusted,
    })
}

/// What `settings` holds, as `millpond settings` answers it: the limit,
/// where items go, the lock's age as a number of seconds, which its field
/// names (a-length-of-time-is-a-whole-number-and-one-unit), the updates of
/// a day, each adapter's host and why its schedule is refused where it is,
/// and the policy's rules and host, or why it is refused.
pub fn summary(settings: &Settings) -> serde_json::Value {
    let adapters: serde_json::Map<String, serde_json::Value> = settings
        .adapters
        .iter()
        .map(|(name, adapter)| {
            let refused = adapter.schedule.as_ref().err();
            (
                name.clone(),
                serde_json::json!({"host": adapter.host, "schedule_refused": refused}),
            )
        })
        .collect();
    let policy = match &settings.keeper {
        Ok(keeper) => {
            serde_json::json!({"rules": keeper.policy.rules().len(), "host": keeper.host})
        }
        Err(why) => serde_json::json!({"refused": why}),
    };
    serde_json::json!({
        "limit": settings.limit,
        "items": settings.items_go,
        "lock_stale_seconds": settings.lock_stale.as_secs(),
        "updates_a_day": settings.updates_a_day,
        "adapters": adapters,
        "policy": policy,
    })
}

/// The answer of `millpond settings` for the drive `drive`: the newest
/// settings `recorded`, their text as recorded, who recorded them and
/// when, and what they hold or why they are refused; or that none are
/// recorded, with the defaults that stand.
pub fn answer(drive: &str, recorded: Option<&Recorded>) -> serde_json::Value {
    let Some(recorded) = recorded else {
        return serde_json::json!({
            "drive": drive,
            "recorded": null,
            "said": "no settings are recorded, and the defaults stand",
            "settings": summary(&Settings::default()),
        });
    };
    let mut answer = serde_json::json!({
        "drive": drive,
        "recorded": {"text": recorded.text, "host": recorded.host, "at": recorded.at},
    });
    match Settings::read(Some(&recorded.text)) {
        Ok(settings) => answer["settings"] = summary(&settings),
        Err(why) => answer["refused"] = serde_json::Value::String(why),
    }
    answer
}

/// Records `text` whole as the settings of the drive `drive`, which no
/// account holds, one unsigned `SettingsSet` made by `host` at `at` in the
/// store `held`, only where the settings read: settings refused whole record nothing, and a refused
/// policy is recorded, the answer saying why it is refused
/// (millponds-settings-are-the-newest-settingsset-of-its-store).
pub fn record(
    held: &Held,
    drive: &str,
    text: &str,
    host: &str,
    at: &str,
) -> Result<serde_json::Value, String> {
    Settings::read(Some(text))?;
    if held.sync()?.backend.is_some() {
        return Err("a drive of an account takes its settings only signed by its owner".into());
    }
    // It names the head that it was formed on, so it is formed again where
    // another write came first.
    let until = Instant::now() + WAIT;
    loop {
        let head = held.head()?;
        let base = Base::unsigned(&held.acts()?, head);
        let event = Event::SettingsSet(base.act(drive, text, host, at));
        if held.commit_all(vec![event], head.size)? == Committed::Written {
            break;
        }
        if Instant::now() >= until {
            return Err(format!(
                "the store {} took another write before each try of this one, for {} seconds",
                held.id(),
                WAIT.as_secs()
            ));
        }
    }
    let recorded = Recorded {
        text: text.to_string(),
        host: host.to_string(),
        at: at.to_string(),
    };
    Ok(answer(drive, Some(&recorded)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Inbox;
    use crate::store::drive::local;
    use crate::store::Scratch;
    use crate::take::Taker;

    /// Each case of `wrong/`, settings given to `millpond settings --set`
    /// with one kind of refusal, or with a refused policy, which is
    /// recorded, or that read, its answer compared with its snapshot
    /// (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_settings_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.toml", |path| {
                let text = std::fs::read_to_string(path).unwrap();
                let answer = match Settings::read(Some(&text)) {
                    Err(why) => format!("refused, and nothing is recorded: {why}"),
                    Ok(settings) => match settings.keeper {
                        Err(why) => format!("recorded, its policy refused: {why}"),
                        Ok(_) => "recorded".to_string(),
                    },
                };
                insta::assert_snapshot!(answer);
            });
        });
    }

    /// A rule that gathers items stands with no host named (inbox-settings,
    /// "A rule with no host named").
    #[test]
    fn a_rule_that_gathers_items_needs_no_named_host() {
        let text = "[priorities]\nnormal = 20\n\n[[rules]]\nname = \"family\"\nmatch = { level = \"patch\" }\nkind = \"update\"\nrepository = \"~/a\"\npriority = \"normal\"\n";
        let keeper = Settings::read(Some(text)).unwrap().keeper.unwrap();
        assert_eq!(keeper.host, None);
        assert_eq!(keeper.policy.rules().len(), 1);
    }

    /// An adapter is trusted for advisories only where its own table says so
    /// (inbox-settings, "An adapter that is trusted for advisories").
    #[test]
    fn an_adapter_is_trusted_only_where_its_table_says_so() {
        for (line, trusted) in [
            ("", false),
            ("advisories = false\n", false),
            ("advisories = true\n", true),
        ] {
            let text =
                format!("[adapters.headwater]\nhost = \"deneb\"\nschedule = \"0 * * * *\"\n{line}");
            let settings = Settings::read(Some(&text)).unwrap();
            assert_eq!(settings.adapters["headwater"].advisories, trusted);
            let hosts: Vec<String> = settings.keeper.unwrap().trusted.0.into_values().collect();
            assert_eq!(hosts == ["deneb"], trusted, "{line:?}");
        }
    }

    fn set(scratch: &Scratch, text: &str, at: &str) -> Result<serde_json::Value, String> {
        let held = scratch.stores.hold(&local()).unwrap();
        let answer = record(&held, "local", text, "deneb", at);
        held.shut();
        answer
    }

    fn newest(scratch: &Scratch) -> serde_json::Value {
        let read = scratch.stores.read(&local()).unwrap();
        answer("local", read.settings.as_ref())
    }

    #[test]
    fn no_settings_recorded_answers_the_defaults() {
        let scratch = Scratch::new();
        let answer = newest(&scratch);
        assert_eq!(answer["recorded"], serde_json::Value::Null);
        assert_eq!(answer["settings"]["limit"], LIMIT);
        assert_eq!(answer["settings"]["adapters"], serde_json::json!({}));
        assert_eq!(answer["settings"]["policy"]["rules"], 0);
    }

    /// The number of updates in a day, over none given, 200 and 0, and one
    /// below none, which records nothing (inbox-settings, "The settings give
    /// the number of updates in a day").
    #[test]
    fn the_updates_of_a_day_are_answered() {
        for (text, number) in [
            ("limit = 4096\n", 50),
            ("updates_a_day = 200\n", 200),
            ("updates_a_day = 0\n", 0),
        ] {
            let scratch = Scratch::new();
            set(&scratch, text, "2026-12-19T09:00:00Z").unwrap();
            assert_eq!(newest(&scratch)["settings"]["updates_a_day"], number);
        }
        let scratch = Scratch::new();
        assert_eq!(newest(&scratch)["settings"]["updates_a_day"], 50);
        let refused = set(&scratch, "updates_a_day = -1\n", "2026-12-19T09:00:00Z").unwrap_err();
        assert!(
            refused.contains("`updates_a_day` is not a count of updates"),
            "{refused}"
        );
        assert!(scratch.events().is_empty());
    }

    #[test]
    fn settings_that_do_not_read_record_nothing() {
        let scratch = Scratch::new();
        let text = "[adapters.releases]\nschedule = \"0 * * * *\"\n";
        let refused = set(&scratch, text, "2026-11-19T09:00:00Z").unwrap_err();
        assert!(
            refused.contains("`adapters.releases.host` is missing"),
            "{refused}"
        );
        assert!(scratch.events().is_empty());
    }

    #[test]
    fn the_newest_settings_stand() {
        let scratch = Scratch::new();
        set(&scratch, "limit = 4096\n", "2026-11-19T09:00:00Z").unwrap();
        set(&scratch, "limit = 2048\n", "2026-11-19T09:05:00Z").unwrap();
        assert_eq!(scratch.events(), ["v1.SettingsSet", "v1.SettingsSet"]);
        let answer = newest(&scratch);
        assert_eq!(answer["recorded"]["text"], "limit = 2048\n");
        assert_eq!(answer["recorded"]["host"], "deneb");
        assert_eq!(answer["recorded"]["at"], "2026-11-19T09:05:00Z");
        assert_eq!(answer["settings"]["limit"], 2048);
    }

    #[test]
    fn a_locks_age_is_answered_in_seconds() {
        let scratch = Scratch::new();
        let none = newest(&scratch);
        assert_eq!(none["settings"]["lock_stale_seconds"], 3600);
        assert_eq!(none["settings"].get("lock_stale"), None);
        set(&scratch, "lock_stale = \"90m\"\n", "2026-11-19T09:00:00Z").unwrap();
        let given = newest(&scratch);
        assert_eq!(given["settings"]["lock_stale_seconds"], 5400);
        assert_eq!(given["settings"].get("lock_stale"), None);
    }

    /// Settings recorded in an old form, as an earlier millpond recorded
    /// them, are refused as the same text is at a save, and no older ones
    /// stand in their place, until a person saves new ones
    /// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
    #[test]
    fn an_old_form_recorded_stands_refused_until_saved_again() {
        let scratch = Scratch::new();
        let old = "limit = 2048\nlock_stale = 3600\n";
        let held = scratch.stores.hold(&local()).unwrap();
        for (text, at) in [
            ("limit = 4096\n", "2026-11-19T09:00:00Z"),
            (old, "2026-11-19T09:05:00Z"),
        ] {
            let base = Base::unsigned(&held.acts().unwrap(), held.head().unwrap());
            held.commit(Event::SettingsSet(base.act("local", text, "deneb", at)))
                .unwrap();
        }
        held.shut();

        let inbox = Inbox::of(local());
        let taker = Taker {
            inbox: &inbox,
            stores: &scratch.stores,
            machine: "deneb",
            limit: None,
        };
        let refused = taker.settings().unwrap_err();
        assert!(refused.contains("`lock_stale`"), "{refused}");
        assert!(refused.contains("`3600s`"), "{refused}");
        let answer = newest(&scratch);
        assert_eq!(answer["recorded"]["text"], old);
        assert_eq!(answer["refused"], refused);
        assert_eq!(answer.get("settings"), None);

        let new = old.replace("3600", "\"3600s\"");
        let saved = set(&scratch, &new, "2026-11-19T09:10:00Z").unwrap();
        assert_eq!(saved.get("refused"), None);
        assert_eq!(newest(&scratch), saved);
        assert_eq!(saved["recorded"]["text"], new);
        let settings = taker.settings().unwrap();
        assert_eq!(settings.limit, 2048);
        assert_eq!(settings.lock_stale, Duration::from_secs(3600));
    }

    /// A refused policy is recorded, and the answer says why: a level that
    /// has no number, and each condition of the old form, with the key to
    /// change and what to write (every-condition-is-a-match-in-one-form).
    #[test]
    fn a_refused_policy_is_recorded_and_says_why() {
        let scratch = Scratch::new();
        let conditions: [(&str, &[&str]); 3] = [
            (
                "match = { identity = { contains = \"pkg:\" } }",
                &["`rules[0].priority`", "`[priorities]` gives no number"],
            ),
            (
                "when = { fact = \"level\", is = \"patch\" }",
                &["`rules[0].when`", "write the condition under `match`"],
            ),
            (
                "match = { fact = \"level\", is = \"patch\" }",
                &["`rules[0].match.fact`", "`level = \"patch\"`"],
            ),
        ];
        for (n, (condition, words)) in conditions.into_iter().enumerate() {
            let text = format!(
                "[[rules]]\nname = \"family\"\n{condition}\nkind = \"update\"\nrepository = \"~/a\"\npriority = \"normal\"\n"
            );
            let answer = set(&scratch, &text, &format!("2026-11-19T09:0{n}:00Z")).unwrap();
            let refused = answer["settings"]["policy"]["refused"].as_str().unwrap();
            assert!(refused.contains("the policy is refused"), "{refused}");
            for word in words {
                assert!(refused.contains(word), "{refused}");
            }
            assert_eq!(scratch.events(), vec!["v1.SettingsSet"; n + 1]);
        }
    }
}
