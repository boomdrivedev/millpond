//! Each new intent of a passed batch, end to end through the binary: the
//! policy's host, or the host that ran the newest curation where the settings
//! name none, proposes it in Boom once, a fake boom that keeps what was proposed,
//! and no batch starts work
//! (a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file,
//! a-curation-run-opens-no-intent-and-starts-no-work). Each batch is
//! written to the store by the world itself, through millpond's own write.

use millpond::events::v1;
use millpond::store::write::Pass;
use serde_json::{json, Value};

use crate::common::{World, HOST};

const NOW: &str = "2027-01-04T09:30:00Z";
const LATER: &str = "2027-01-04T09:40:00Z";

const PAGE: &str = "the-shop-has-one-page";
const ORDERS: &str = "orders-ship-in-a-day";

/// Settings whose policy's host is `host`.
fn settings(host: &str) -> String {
    format!("[policy]\nhost = \"{host}\"\n")
}

/// A world that holds `settings` and an unmoved signal of each of `keys`.
fn world(settings: &str, keys: &[&str]) -> World {
    let world = World::new(settings);
    let lines: Vec<String> = keys
        .iter()
        .map(|key| {
            json!({"capture": {
                "key": key,
                "source": "palette",
                "event_at": "2027-01-04T09:00:00Z",
                "excerpt": {
                    "text": "The shop has one page",
                    "kind": "ask",
                    "asserted_by": "member-7f3a",
                    "assertion": "member-7f3a asks this in the palette.",
                    "subjects": ["palette"],
                    "argues_with": [],
                    "position": "words",
                },
            }})
            .to_string()
        })
        .collect();
    world.json(&["land"], NOW, &(lines.join("\n") + "\n"));
    world
}

/// The batch `batch` that joins the signal of each key of `joins` into its
/// new intent, and makes the signal of each key of
/// `chores` a chore of `acme/shop`.
fn batch(batch: &str, joins: &[(&str, &str)], chores: &[&str]) -> Pass {
    let signal = |key: &str| format!("{key}#1");
    let mut names: Vec<&str> = joins.iter().map(|(_, intent)| *intent).collect();
    names.dedup();
    Pass {
        batch: batch.into(),
        run: "0123456789ab/curate--2027-01-04-a".into(),
        joins: joins
            .iter()
            .map(|(key, intent)| v1::Move {
                intent: v1::Intent(intent.to_string()),
                signal: signal(key),
            })
            .collect(),
        attaches: Vec::new(),
        chores: chores
            .iter()
            .map(|key| v1::Chore {
                questions: Vec::new(),
                repository: "acme/shop".into(),
                signal: v1::Signal(signal(key)),
                subject: "Correct the street in the page's footer".into(),
                why: "The words name the one line to change.".into(),
            })
            .collect(),
        others: Vec::new(),
        intents: names
            .iter()
            .map(|name| v1::NewIntent {
                brief: brief(name),
                name: v1::Intent(name.to_string()),
                subject: subject(name),
            })
            .collect(),
        elaborations: names
            .iter()
            .map(|name| v1::Elaboration {
                claims: Vec::new(),
                intents: vec![v1::Intent(name.to_string())],
                kind: v1::ElaborationKind("ruling".into()),
                questions: Vec::new(),
                subject: format!("What {name} asks for"),
                why: "The words state the rule whole.".into(),
            })
            .collect(),
        in_progress: Vec::new(),
    }
}

fn subject(name: &str) -> String {
    format!("The subject of {name}")
}

fn brief(name: &str) -> String {
    format!("## What the signals say\n\n- {name}\n")
}

/// One tick at `now`.
fn tick(world: &World, now: &str) -> Value {
    world.json(&["tick"], now, "")
}

/// Each call of the fake boom that `word` names, in order.
fn asked(world: &World, word: &str) -> Vec<String> {
    world
        .out("boom.args")
        .unwrap_or_default()
        .lines()
        .filter(|line| line.starts_with(&format!("--drive local {word}")))
        .map(str::to_string)
        .collect()
}

/// The errors of a tick's answer.
fn errors(answer: &Value) -> Vec<&str> {
    answer["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| error.as_str().unwrap())
        .collect()
}

/// The policy's host proposes a batch's new intent with its subject, its
/// brief and a provenance that names the run and the batch, and
/// the tick's answer names it (curation, "A batch that stands").
#[test]
fn a_new_intent_is_proposed_with_its_words_and_its_provenance() {
    let world = world(&settings(HOST), &["palette/a", "palette/b", "palette/c"]);
    let joins = [
        ("palette/a", PAGE),
        ("palette/b", PAGE),
        ("palette/c", PAGE),
    ];
    world.pass(batch("2027-01-04-a", &joins, &[]), NOW);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    let proposed = asked(&world, "intent propose");
    assert_eq!(proposed.len(), 1, "{proposed:?}");
    assert!(
        proposed[0].contains(
            "--provenance millpond run 0123456789ab/curate--2027-01-04-a, batch 2027-01-04-a \
             --json "
        ),
        "{proposed:?}"
    );
    assert_eq!(
        world.out(&format!("boom/{PAGE}/subject")),
        Some(subject(PAGE))
    );
    assert_eq!(world.out(&format!("boom/{PAGE}/brief")), Some(brief(PAGE)));
}

/// A name that Boom holds, in whichever state, is proposed no more
/// (curation, "The next tick").
#[test]
fn an_intent_that_boom_holds_is_proposed_no_more() {
    let world = world(&settings(HOST), &["palette/a", "palette/b"]);
    let joins = [("palette/a", PAGE)];
    world.pass(batch("2027-01-04-a", &joins, &[]), NOW);
    assert_eq!(tick(&world, NOW)["intents"], json!([PAGE]));
    assert_eq!(tick(&world, LATER)["intents"], json!([]));

    world.boom_holds(ORDERS, "rejected");
    let joins = [("palette/b", ORDERS)];
    world.pass(batch("2027-01-04-b", &joins, &[]), LATER);
    let answer = tick(&world, LATER);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    assert_eq!(asked(&world, "intent propose").len(), 1);
}

/// Of two batches with new intents, each is proposed in the store's order,
/// and Boom is asked for its intents once a tick (curation, "The tick
/// proposes each new intent that Boom lacks").
#[test]
fn two_batches_are_proposed_in_the_stores_order() {
    let world = world(&settings(HOST), &["palette/a", "palette/b"]);
    for (name, key, intent) in [
        ("2027-01-04-a", "palette/a", PAGE),
        ("2027-01-04-b", "palette/b", ORDERS),
    ] {
        world.pass(batch(name, &[(key, intent)], &[]), NOW);
    }
    assert_eq!(tick(&world, NOW)["intents"], json!([PAGE, ORDERS]));
    assert_eq!(asked(&world, "intents").len(), 1);
}

/// A host that is not the policy's proposes nothing, and says what waits for
/// the one that is, until Boom holds the intent (curation, "A host that is
/// not the policy's").
#[test]
fn a_host_that_is_not_the_policys_proposes_nothing() {
    let world = world(&settings("another"), &["palette/a"]);
    let joins = [("palette/a", PAGE)];
    world.pass(batch("2027-01-04-a", &joins, &[]), NOW);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(answer["policy"], json!({"host": "another"}), "{answer}");
    let said = errors(&answer);
    assert_eq!(said.len(), 1, "{said:?}");
    for word in [
        PAGE,
        "2027-01-04-a",
        "the computer another",
        "[policy] host",
    ] {
        assert!(said[0].contains(word), "{said:?}");
    }
    assert_eq!(asked(&world, "intent propose"), Vec::<String>::new());
    world.boom_holds(PAGE, "proposed");
    assert_eq!(tick(&world, LATER)["errors"], json!([]));
}

/// Where no batch holds a new intent, Boom is asked nothing of intents
/// (curation, "No new intent").
#[test]
fn no_new_intent_asks_boom_nothing() {
    let world = world(&settings(HOST), &["palette/a"]);
    world.pass(batch("2027-01-04-a", &[], &["palette/a"]), NOW);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(asked(&world, "intent"), Vec::<String>::new());
}

/// A batch with a new intent and a chore launches nothing, and the store
/// records no send (curation, "A tick after a batch with a chore").
#[test]
fn a_batch_starts_no_work() {
    let world = world(&settings(HOST), &["palette/a", "palette/b"]);
    let joins = [("palette/a", PAGE)];
    world.pass(batch("2027-01-04-a", &joins, &["palette/b"]), NOW);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
    assert_eq!(answer["sent"], json!([]), "{answer}");
    tick(&world, LATER);
    assert_eq!(world.out("flume/calls"), None);
    assert!(!world.events().iter().any(|name| name == "v1.WindowSent"));
}

/// Boom refuses one of two new intents: the other is proposed, the refused
/// one is named in boom's words, and the next tick asks for it again
/// (curation, "Boom refuses one of two").
#[test]
fn an_unproposed_intent_is_named_and_asked_for_again() {
    let world = world(&settings(HOST), &["palette/a", "palette/b"]);
    let joins = [("palette/a", PAGE), ("palette/b", ORDERS)];
    world.pass(batch("2027-01-04-a", &joins, &[]), NOW);
    world.boom_refuses(PAGE, true);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([ORDERS]), "{answer}");
    let said = errors(&answer);
    assert_eq!(said.len(), 1, "{said:?}");
    for word in [PAGE, "2027-01-04-a", "boom: the fake refuses it"] {
        assert!(said[0].contains(word), "{said:?}");
    }

    world.boom_refuses(PAGE, false);
    let answer = tick(&world, LATER);
    assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    assert_eq!(asked(&world, "intent propose").len(), 3);
}

/// A boom that cannot answer its intents has nothing proposed, the tick
/// says why and goes on, and the next tick tries again: a boom that fails,
/// one whose tables stopped, and none on the host (curation, "An intent
/// that could not be proposed waits for the next tick").
#[test]
fn an_unproposed_intent_waits_where_boom_cannot_answer() {
    let world = world(&settings(HOST), &["palette/a"]);
    let joins = [("palette/a", PAGE)];
    world.pass(batch("2027-01-04-a", &joins, &[]), NOW);
    let nowhere = world.path("nowhere/boom");
    for (how, boom, word) in [
        ("fails", None, "boom: the fake fails"),
        ("stops", None, "stopped"),
        ("", nowhere.to_str(), "this host has no boom"),
    ] {
        world.boom_answers_intents(how);
        let envs = boom.map(|boom| ("MILLPOND_BOOM", Some(boom)));
        let answer = world.json_with(&["tick"], NOW, "", envs.as_slice());
        assert_eq!(answer["intents"], json!([]), "{answer}");
        assert!(
            errors(&answer).iter().any(|error| error.contains(word)),
            "{word}: {answer}"
        );
    }
    assert_eq!(asked(&world, "intent propose"), Vec::<String>::new());
    assert_eq!(tick(&world, LATER)["intents"], json!([PAGE]));
}

/// Settings that name no policy's host: the host that ran the newest
/// curation proposes at its tick, also where it ended between the batch and
/// the proposal, and once (curation, "The host that sorted last", "The host
/// ended after the batch").
#[test]
fn an_intent_of_no_named_host_is_proposed_where_it_was_sorted() {
    let world = world("limit = 4096\n", &["palette/a"]);
    world.pass(batch("2027-01-04-a", &[("palette/a", PAGE)], &[]), NOW);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
    assert_eq!(answer["policy"], json!({"host": HOST}), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    let answer = tick(&world, LATER);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(asked(&world, "intent propose").len(), 1);
}

/// With no host named, a batch of another host waits for that host. Once
/// this host sorts, it takes up that batch too (curation, "A host that is
/// gone").
#[test]
fn the_next_sort_takes_up_what_a_gone_host_left() {
    let world = world("limit = 4096\n", &["palette/a", "palette/b"]);
    let joins = [("palette/a", PAGE)];
    world.pass_from("another", batch("2027-01-04-a", &joins, &[]), NOW);
    let answer = tick(&world, NOW);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    let said = errors(&answer);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("the computer another"), "{said:?}");

    world.pass(batch("2027-01-04-b", &[], &["palette/b"]), LATER);
    let answer = tick(&world, LATER);
    assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
}

/// Where the settings name this host, it proposes the batch that another
/// host wrote (curation, "A batch that stands").
#[test]
fn the_policys_host_proposes_what_another_host_sorted() {
    let world = world(&settings(HOST), &["palette/a"]);
    let joins = [("palette/a", PAGE)];
    world.pass_from("another", batch("2027-01-04-a", &joins, &[]), NOW);
    assert_eq!(tick(&world, NOW)["intents"], json!([PAGE]));
}

/// Two ticks at once propose an intent once (curation, "A tick beside a
/// sort").
#[test]
fn two_ticks_at_once_propose_an_intent_once() {
    let world = world("limit = 4096\n", &["palette/a"]);
    world.pass(batch("2027-01-04-a", &[("palette/a", PAGE)], &[]), NOW);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| tick(&world, NOW));
        }
    });
    assert_eq!(asked(&world, "intent propose").len(), 1);
}
