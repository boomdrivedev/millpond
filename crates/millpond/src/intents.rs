//! The drive's intents, which Boom alone keeps, and the tick's proposals of
//! each new intent of a passed batch
//! (a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file).
//! millpond asks `boom --drive <drive> intents --json` for each intent with
//! its state, and proposes one by `boom intent propose`. Boom's answer is
//! the record of what was proposed, so millpond keeps no mark of its own:
//! a name that Boom holds, in any state, is proposed no more.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::boom::{self, Called};
use crate::events::v7;
use crate::store::read::Batch;

/// The format and major of Boom's answer of the intents.
pub const FORMAT: &str = "boom-intents/1";

/// Boom's word for the state of an intent in progress.
pub const IN_PROGRESS: &str = "in_progress";

/// The drive's intents: the state of each, by its name, as Boom words it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Intents(BTreeMap<String, String>);

impl Intents {
    /// The state of the intent `name`, none where Boom holds none.
    pub fn state(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    /// The name of each intent that Boom holds in progress.
    pub fn in_progress(&self) -> impl Iterator<Item = &str> {
        let held = self.0.iter();
        held.filter(|(_, state)| *state == IN_PROGRESS)
            .map(|(name, _)| name.as_str())
    }

    /// The intents `held`, each a name with its state.
    #[cfg(test)]
    pub(crate) fn of(held: &[(&str, &str)]) -> Intents {
        let held = held.iter();
        Intents(held.map(|(n, s)| (n.to_string(), s.to_string())).collect())
    }
}

/// The fields of Boom's answer millpond reads.
#[derive(Deserialize)]
struct IntentsFields {
    /// The event that stopped the tables Boom answered from, null where
    /// none did.
    #[serde(default)]
    stopped: Value,
    intents: Vec<IntentFields>,
}

/// The fields of an intent millpond reads.
#[derive(Deserialize)]
struct IntentFields {
    name: String,
    state: String,
}

/// Asks `program` for the intents of `drive`. It is an error where the host
/// has no boom, where boom fails, in boom's words, and where the answer is
/// not [`FORMAT`] or comes from tables that stopped, since a name it lacks
/// could be held.
pub fn ask(program: Option<&Path>, drive: &str) -> Result<Intents, String> {
    match boom::call(program, drive, &["intents", "--json"])? {
        Called::NoBoom(why) => Err(why),
        Called::Failed(words) => Err(format!("boom refused the intents: {words}")),
        Called::Answered(stdout) => read(&stdout),
    }
}

/// Boom's answer read.
fn read(stdout: &[u8]) -> Result<Intents, String> {
    let not_intents = |why: String| format!("boom answered what is not {FORMAT}: {why}");
    let value: Value =
        serde_json::from_slice(stdout).map_err(|error| not_intents(error.to_string()))?;
    match value.get("format").and_then(Value::as_str) {
        Some(FORMAT) => {}
        Some(other) => return Err(not_intents(format!("its format is `{other}`"))),
        None => return Err(not_intents("it names no format".into())),
    }
    let fields: IntentsFields =
        serde_json::from_value(value).map_err(|error| not_intents(error.to_string()))?;
    if !fields.stopped.is_null() {
        return Err(format!(
            "boom answered the intents from tables that stopped: {}",
            fields.stopped
        ));
    }
    Ok(Intents(
        fields
            .intents
            .into_iter()
            .map(|intent| (intent.name, intent.state))
            .collect(),
    ))
}

/// Proposes `intent` in the Boom of `drive`, its brief as the body.
fn propose(
    program: Option<&Path>,
    drive: &str,
    intent: &v7::NewIntent,
    provenance: &str,
) -> Result<(), String> {
    let folder = tempfile::tempdir().map_err(|error| error.to_string())?;
    let brief = folder.path().join("brief.md");
    std::fs::write(&brief, &intent.brief)
        .map_err(|error| format!("{}: {error}", brief.display()))?;
    // The name and the subject stand after `--`, so a subject that opens
    // with a hyphen is no option.
    let args: [&OsStr; 10] = [
        "intent".as_ref(),
        "propose".as_ref(),
        "--body".as_ref(),
        brief.as_ref(),
        "--provenance".as_ref(),
        provenance.as_ref(),
        "--json".as_ref(),
        "--".as_ref(),
        intent.name.as_str().as_ref(),
        intent.subject.as_str().as_ref(),
    ];
    match boom::call(program, drive, &args)? {
        Called::Answered(_) => Ok(()),
        Called::NoBoom(why) | Called::Failed(why) => Err(why),
    }
}

/// Where a new intent of `batch` comes from, in one line: the run and the
/// batch.
fn provenance(batch: &v7::BatchPassed) -> String {
    format!("millpond run {}, batch {}", batch.run, batch.batch.as_str())
}

/// Each new intent of `batches`, in the store's order, whose name the Boom
/// of `drive` holds in no state, with its batch. Of two batches with one new
/// name, the earlier gives its words. Boom is asked for its intents once, and
/// only where a batch holds a new intent.
pub fn lacking<'a>(
    program: Option<&Path>,
    drive: &str,
    batches: &'a [Batch],
) -> Result<Vec<(&'a v7::BatchPassed, &'a v7::NewIntent)>, String> {
    let mut new: Vec<(&v7::BatchPassed, &v7::NewIntent)> = batches
        .iter()
        .flat_map(|batch| {
            let passed = &batch.passed;
            passed.intents.iter().map(move |intent| (passed, intent))
        })
        .collect();
    if new.is_empty() {
        return Ok(new);
    }
    let held = ask(program, drive)?;
    let mut seen = BTreeSet::new();
    new.retain(|(_, intent)| {
        let name = intent.name.as_str();
        held.state(name).is_none() && seen.insert(name)
    });
    Ok(new)
}

/// Proposes in the Boom of `drive` each new intent that is [`lacking`]
/// there, and gives the names proposed. What boom refuses goes to `errors`
/// in boom's words, and the rest are proposed all the same.
pub fn propose_new(
    program: Option<&Path>,
    drive: &str,
    batches: &[Batch],
    errors: &mut Vec<String>,
) -> Vec<String> {
    let lacking = match lacking(program, drive, batches) {
        Ok(lacking) => lacking,
        Err(why) => {
            errors.push(format!("Boom's intents: {why}"));
            return Vec::new();
        }
    };
    let mut proposed = Vec::new();
    for (batch, intent) in lacking {
        let name = intent.name.as_str();
        match propose(program, drive, intent, &provenance(batch)) {
            Ok(()) => proposed.push(name.to_string()),
            Err(why) => errors.push(format!(
                "the intent {name} of the batch {} is not proposed: {why}",
                batch.batch.as_str()
            )),
        }
    }
    proposed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boom::tests::script;

    /// What [`ask`] answers of a boom that runs `body`.
    fn asked(body: &str) -> Result<Intents, String> {
        let dir = tempfile::tempdir().unwrap();
        let boom = script(dir.path(), "boom", body);
        ask(Some(&boom), "local")
    }

    #[test]
    fn each_intent_is_read_with_its_state() {
        let intents = asked(
            r#"[ "$*" = "--drive local intents --json" ] || exit 3
echo '{"format": "boom-intents/1", "store": "/s", "stopped": null, "intents": [
  {"name": "the-shop-has-one-page", "state": "proposed", "words": null, "claims": []},
  {"name": "orders-ship-in-a-day", "state": "in_progress", "words": null, "claims": []}]}'"#,
        )
        .unwrap();
        assert_eq!(intents.state("the-shop-has-one-page"), Some("proposed"));
        assert_eq!(intents.state("orders-ship-in-a-day"), Some("in_progress"));
        assert_eq!(intents.state("the-shop"), None);
        let in_progress: Vec<&str> = intents.in_progress().collect();
        assert_eq!(in_progress, ["orders-ship-in-a-day"]);
    }

    #[test]
    fn another_format_is_refused() {
        for (body, said) in [
            (r#"echo '{"format": "boom-claims/1"}'"#, "boom-claims/1"),
            ("echo 'not json'", "expected"),
            (r#"echo '{"intents": []}'"#, "names no format"),
            (
                r#"echo '{"format": "boom-intents/1", "intents": [{"name": "a"}]}'"#,
                "state",
            ),
        ] {
            let why = asked(body).expect_err("another format was read");
            assert!(why.contains("not boom-intents/1"), "{why}");
            assert!(why.contains(said), "{why}");
        }
    }

    #[test]
    fn a_failure_is_given_in_booms_words() {
        let why = asked("echo 'boom: no store for the drive local' >&2; exit 1")
            .expect_err("a failing boom was read");
        assert!(why.contains("no store for the drive local"), "{why}");
        let why = ask(None, "local").expect_err("no boom answered");
        assert!(why.contains("this host has no boom"), "{why}");
    }

    #[test]
    fn an_answer_of_stopped_tables_is_refused() {
        let why = asked(
            r#"echo '{"format": "boom-intents/1", "stopped": {"event": "v9.Later"}, "intents": []}'"#,
        )
        .expect_err("stopped tables were read");
        assert!(why.contains("stopped"), "{why}");
        assert!(why.contains("v9.Later"), "{why}");
    }
}
