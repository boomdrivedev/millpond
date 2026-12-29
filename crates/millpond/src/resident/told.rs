//! What a tick's answer tells the log: what the tick did, in one line, or
//! none where it did nothing, and what failed.

use serde_json::Value;

/// What a tick did and what failed of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// What it did, none where it did nothing.
    pub did: Option<String>,
    /// Each failure of the tick itself.
    pub failures: Vec<String>,
    /// Each adapter that was due, with the failures of its run. One that was
    /// not due is absent, so a failure of its last run stands.
    pub adapters: Vec<(String, Vec<String>)>,
}

/// What `answer`, the JSON that `millpond tick` prints, tells.
pub fn told(answer: &Value) -> Told {
    let mut did = Vec::new();
    let mut adapters = Vec::new();
    for ran in list(&answer["ran"]) {
        let name = text(&ran["adapter"]);
        let report = &ran["report"];
        let taken = list(&report["taken"]).len();
        if taken > 0 {
            did.push(format!("`{name}` took {}", count(taken, "capture")));
        }
        if let Some(why) = ran["without_trust"].as_str() {
            did.push(format!("`{name}` ran without trust: {why}"));
        }
        adapters.push((name, run_failures(ran)));
    }
    for (field, what) in [("offers", "offer"), ("landed", "landing")] {
        let taken = list(&answer[field]).len();
        if taken > 0 {
            did.push(format!("took {}", count(taken, what)));
        }
    }
    let sends = list(&answer["notes"]["read"]).len();
    if sends > 0 {
        did.push(format!("read {} of Boom's", count(sends, "send")));
    }
    let named = |field: &str| list(&answer[field]).iter().map(text).collect::<Vec<_>>();
    let sent = list(&answer["sent"]).iter().map(|sent| text(&sent["item"]));
    for (what, names) in [
        ("closed", named("closed")),
        ("sent", sent.collect()),
        ("proposed", named("intents")),
    ] {
        if !names.is_empty() {
            did.push(format!("{what} {}", names.join(", ")));
        }
    }
    did.extend(list(&answer["passed_over"]).iter().map(text));
    let mut failures: Vec<String> = list(&answer["errors"]).iter().map(text).collect();
    if let Some(why) = answer["policy"]["refused"].as_str() {
        failures.push(format!("the policy is refused: {why}"));
    }
    Told {
        did: (!did.is_empty()).then(|| did.join(", ")),
        failures,
        adapters,
    }
}

/// What failed of one adapter's run, as the tick's answer gives it.
fn run_failures(ran: &Value) -> Vec<String> {
    for field in ["not_run", "error"] {
        if let Some(why) = ran[field].as_str() {
            return vec![why.to_string()];
        }
    }
    let report = &ran["report"];
    let mut failures: Vec<String> =
        list(&report["refused"])
            .iter()
            .map(|refused| format!("a line is refused: {}", text(&refused["reason"])))
            .chain(list(&report["failed"]).iter().map(|failed| {
                format!("{} failed: {}", text(&failed["what"]), text(&failed["why"]))
            }))
            .collect();
    if report["complete"] == false {
        failures.push("its run did not complete; `millpond status` gives what it said".into());
    }
    failures
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// A text as it is, and any other value as JSON.
fn text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_string)
}

fn count(count: usize, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The answer of a tick that found nothing to do.
    fn idle() -> Value {
        json!({
            "drive": "d1", "host": "altair", "at": "2026-01-01T00:00:00Z",
            "ran": [], "offers": [], "landed": [],
            "notes": {"read": [], "position": 4},
            "policy": {"host": "altair"},
            "closed": [], "sent": [], "intents": [], "errors": [],
        })
    }

    /// Work that is passed over is said, and is no failure (rule-sends, "No
    /// clone on this host").
    #[test]
    fn work_passed_over_is_no_failure() {
        let mut answer = idle();
        let said = "work in acme/docs is passed over: this host has no clone of acme/docs";
        answer["passed_over"] = json!([said]);
        let told = told(&answer);
        assert_eq!(told.did.as_deref(), Some(said));
        assert_eq!(told.failures, Vec::<String>::new());
    }

    #[test]
    fn a_tick_that_did_nothing_tells_nothing() {
        assert_eq!(told(&idle()), Told::default());
        // Nor does a run that found nothing new, or a host with no boom.
        let mut answer = idle();
        answer["ran"] = json!([{"adapter": "releases", "report": {
            "taken": [], "held": 3, "refused": [], "failed": [], "complete": true,
        }}]);
        answer["notes"] = json!({"not_read": "this host has no boom"});
        let told = told(&answer);
        assert_eq!(told.did, None);
        assert_eq!(told.failures, Vec::<String>::new());
        assert_eq!(told.adapters, [("releases".to_string(), Vec::new())]);
    }

    #[test]
    fn a_tick_tells_what_it_did_in_one_line() {
        let mut answer = idle();
        answer["ran"] = json!([{"adapter": "releases", "report": {
            "taken": ["a", "b"], "refused": [], "failed": [], "complete": true,
        }}]);
        answer["offers"] = json!(["palette/1"]);
        answer["notes"]["read"] = json!([{"entry": 5}]);
        answer["closed"] = json!(["family-1"]);
        answer["sent"] = json!([{"item": "family-1"}]);
        answer["intents"] = json!(["the-shop-has-one-page"]);
        assert_eq!(
            told(&answer).did.unwrap(),
            "`releases` took 2 captures, took 1 offer, read 1 send of Boom's, closed family-1, \
             sent family-1, proposed the-shop-has-one-page"
        );
    }

    #[test]
    fn each_failure_of_a_tick_is_told() {
        let mut answer = idle();
        answer["errors"] = json!(["Boom's intents: no"]);
        answer["policy"] = json!({"refused": "no such kind"});
        answer["ran"] = json!([
            {"adapter": "a", "not_run": "no schedule"},
            {"adapter": "b", "error": "`b` was not run: no secret"},
            {"adapter": "c", "report": {
                "taken": [], "refused": [{"line": 1, "reason": "no key"}],
                "failed": [{"what": "x", "why": "HTTP 502"}], "complete": false,
            }},
        ]);
        let told = told(&answer);
        assert_eq!(told.did, None);
        assert_eq!(
            told.failures,
            ["Boom's intents: no", "the policy is refused: no such kind"]
        );
        let failed: Vec<usize> = told.adapters.iter().map(|(_, all)| all.len()).collect();
        assert_eq!(failed, [1, 1, 3]);
    }
}
