//! A curation run end to end through the binary: `signals` lists what
//! nobody sorted, and `curate` takes the run's one file, refused whole or
//! written as one passed batch
//! (a-batch-that-passes-its-gates-is-one-event-and-curation-hands-it-over-in-one-file).
//! Each signal comes from an offer that a tick took, as the palette's words
//! come, or from a landed line.

use serde_json::{json, Value};

use crate::common::{release_line, write_notes, World, HOST};

const NOW: &str = "2027-01-04T09:30:00Z";
const LATER: &str = "2027-01-04T09:40:00Z";

const RUN: &str = "0123456789ab/curate--2027-01-04-a";
const PAGE: &str = "the-shop-has-one-page";

const FIRST: &str = "dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85";
const SECOND: &str = "dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072";

/// The own signal of the palette's offer `delivery`.
fn palette(delivery: &str) -> String {
    format!("palette/{delivery}#1")
}

/// Settings whose policy's host is this one.
fn settings() -> String {
    format!("[policy]\nhost = \"{HOST}\"\n")
}

/// Offers `words` from the palette at `at`.
fn offer(world: &World, delivery: &str, words: &str, new_intent: bool, at: &str) {
    world.offer(json!({
        "delivery": delivery, "member": "member-7f3a", "surface": "palette",
        "client": null, "words": words, "new_intent": new_intent, "at": at,
    }));
}

/// A world with the repositories `acme/shop` and `acme/site` registered to
/// its drive, the settings of [`settings`], and two offers of the palette
/// that a tick took: the page, marked as a new intent, and the street.
fn world() -> World {
    world_where_the_page_is_marked(true)
}

/// The world of [`world`], where the page is `marked` as a new intent.
fn world_where_the_page_is_marked(marked: bool) -> World {
    let world = World::new(&settings());
    world.registers(&["acme/shop", "acme/site"]);
    let words = "The shop has one page with its name and one line.";
    offer(&world, FIRST, words, marked, "2027-01-04T08:58:00Z");
    let words = "The street in the footer is wrong.";
    offer(&world, SECOND, words, false, "2027-01-04T09:05:00Z");
    let answer = world.json(&["tick"], NOW, "");
    assert_eq!(answer["offers"].as_array().unwrap().len(), 2, "{answer}");
    world
}

/// Lands a release's signal and gives its name.
fn release(world: &World) -> String {
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    let line = release_line("sluice", "0.97.0", "0.95.1", "2027-01-04T08:30:00Z");
    world.json(&["land", "--raw-dir", raw.to_str().unwrap()], NOW, &line);
    "release/github/boomdrivedev/sluice/0.97.0#1".to_string()
}

/// `millpond signals --unmoved`'s entries.
fn signals(world: &World) -> Vec<Value> {
    let answer = world.json(
        &["signals", "--unmoved", "--drive", "local", "--json"],
        NOW,
        "",
    );
    assert_eq!(answer["drive"], "local");
    answer["signals"].as_array().unwrap().clone()
}

/// The names of the signals that `signals` gives.
fn unmoved(world: &World) -> Vec<String> {
    let named = signals(world);
    named
        .iter()
        .map(|entry| entry["signal"].as_str().unwrap().to_string())
        .collect()
}

/// Writes the file of `lists`, each other list empty, and gives its path.
fn file(world: &World, lists: &Value) -> String {
    let mut file = json!({
        "joins": [], "attaches": [], "chores": [],
        "others": [], "intents": [], "elaborations": [],
    });
    for (list, entries) in lists.as_object().unwrap() {
        file[list] = entries.clone();
    }
    let path = world.path("batch.json");
    std::fs::write(&path, file.to_string()).unwrap();
    path.to_str().unwrap().to_string()
}

fn curate(world: &World, lists: &Value) -> Value {
    let file = file(world, lists);
    world.json(
        &["curate", &file, "--drive", "local", "--run", RUN],
        NOW,
        "",
    )
}

/// The refusal of `args`, with the store's events unchanged.
fn refused_args(world: &World, args: &[&str]) -> String {
    let before = world.events();
    let output = world.millpond(args, NOW, "");
    let said = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(1), "{args:?}: {said}");
    assert_eq!(world.events(), before, "{said}");
    said
}

fn refused(world: &World, lists: &Value) -> String {
    let file = file(world, lists);
    refused_args(world, &["curate", &file, "--run", RUN])
}

/// The part of a brief that quotes `words` of `signal`.
fn quote(words: &str, signal: &str) -> String {
    format!("> {words}\n\nmember-7f3a, 2027-01-04 08:58 UTC, {signal}\n")
}

/// The first signal joined into the new intent [`PAGE`].
fn page(signal: &str) -> Value {
    json!({
        "joins": [{"signal": signal, "intent": PAGE}],
        "intents": [{
            "name": PAGE,
            "subject": "The shop has one page with its name and one line",
            "brief": quote("The shop has one page with its name and one line.", signal),
        }],
        "elaborations": [{
            "subject": "What the shop's page holds", "kind": "ruling", "intents": [PAGE],
            "why": "The words state the rule whole.",
            "questions": [],
        }],
    })
}

fn chore(signal: &str, repository: &str) -> Value {
    let subject = "Correct the street in the page's footer";
    json!({
        "signal": signal, "repository": repository, "subject": subject,
        "why": "The words name the one line to change.", "questions": [],
    })
}

/// The calls of the fake boom that are about intents.
fn asked_of_intents(world: &World) -> usize {
    let asked = world.out("boom.args").unwrap_or_default();
    asked
        .lines()
        .filter(|line| line.contains(" intent"))
        .count()
}

/// Each unmoved signal with its words, by its event's time: the release of
/// 08:30, taken last, first (curation, "A member's words from the palette",
/// "Two signals taken out of order").
#[test]
fn signals_gives_each_unmoved_signal_with_its_words() {
    let world = world();
    let release = release(&world);
    let before = world.events();
    let asked = world.out("boom.args");
    let listed = signals(&world);
    assert_eq!(world.events(), before);
    assert_eq!(world.out("boom.args"), asked);
    assert_eq!(listed.len(), 3, "{listed:?}");
    assert_eq!(listed[0]["signal"], json!(release));
    assert_eq!(listed[0]["source"], "release");
    assert_eq!(listed[0]["new_intent"], json!(false));
    assert_eq!(
        listed[1],
        json!({
            "signal": palette(FIRST),
            "source": "palette",
            "event_at": "2027-01-04T08:58:00Z",
            "asserted_by": "member-7f3a",
            "excerpt": "The shop has one page with its name and one line.",
            "new_intent": true,
        })
    );
    assert_eq!(listed[2]["signal"], json!(palette(SECOND)));
    assert_eq!(listed[2]["new_intent"], json!(false));
}

/// A signal that a batch moved is given no more, and without `--unmoved`
/// the command says what to write (curation, "A signal that a batch moved").
#[test]
fn signals_gives_no_moved_signal() {
    let world = world();
    curate(
        &world,
        &json!({"chores": [chore(&palette(SECOND), "acme/shop")]}),
    );
    assert_eq!(unmoved(&world), [palette(FIRST)]);
    assert!(refused_args(&world, &["signals"]).contains("--unmoved"));
}

/// A plain look takes nothing. A run's reading takes what waits, leaves
/// what came after the press for the next sort, and says so in words where
/// `--json` is not given (curation, "Words that still wait at the press",
/// "Words from after the press", "One who only looks").
#[test]
fn a_runs_reading_takes_what_waits() {
    let world = World::new(&settings());
    let words = "The shop has one page with its name and one line.";
    offer(&world, FIRST, words, true, "2027-01-04T08:58:00Z");
    let words = "The street in the footer is wrong.";
    offer(&world, SECOND, words, false, "2027-01-04T09:05:00Z");
    let before = world.events();
    assert_eq!(unmoved(&world), Vec::<String>::new());
    assert_eq!(world.events(), before);

    let pressed = "2027-01-04T09:00:00Z";
    let read = ["signals", "--unmoved", "--take", "--pressed-at", pressed];
    let output = world.millpond(&read, NOW, "");
    assert!(output.status.success());
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["signals"][0]["signal"], json!(palette(FIRST)));
    assert_eq!(answer["signals"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["untaken"], json!([]));
    assert_eq!(answer["next"][0]["key"], json!(format!("palette/{SECOND}")));
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains(words) && said.contains("next sort"), "{said}");

    let output = world.millpond(&[&read[..], &["--json"]].concat(), NOW, "");
    assert!(output.status.success() && output.stderr.is_empty());
    let output = world.millpond(&["signals", "--unmoved", "--pressed-at", pressed], NOW, "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("--take"));
}

/// A new intent and a chore are one passed batch, which names its run
/// (curation, "A new intent and a chore", "A chore with its reason").
#[test]
fn curate_writes_a_new_intent_and_a_chore_as_one_batch() {
    let world = world();
    let mut lists = page(&palette(FIRST));
    lists["chores"] = json!([chore(&palette(SECOND), "acme/shop")]);
    let answer = curate(&world, &lists);
    assert_eq!(answer["drive"], "local");
    assert_eq!(answer["batch"], "2027-01-04-a");
    assert_eq!(answer["passed"], json!([palette(FIRST), palette(SECOND)]));
    assert_eq!(answer["intents"], json!([PAGE]));
    assert_eq!(answer["proposed"], json!([PAGE]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    assert_eq!(answer["sync"], json!({"backend": null}));
    assert_eq!(unmoved(&world), Vec::<String>::new());

    let (name, args) = world.acts().pop().unwrap();
    assert_eq!(name, "v7.BatchPassed");
    for (field, value) in [
        ("batch", json!("2027-01-04-a")),
        ("run", json!(RUN)),
        ("host", json!(HOST)),
        ("at", json!(NOW)),
        ("withdraws", json!([])),
        (
            "rules",
            json!([
                {"signal": palette(FIRST), "rule": null},
                {"signal": palette(SECOND), "rule": null},
            ]),
        ),
        ("joins", lists["joins"].clone()),
        ("chores", lists["chores"].clone()),
        ("intents", lists["intents"].clone()),
        ("elaborations", lists["elaborations"].clone()),
    ] {
        assert_eq!(args[field], value, "{field}");
    }
}

/// A new intent whose ruling lacks one fact, and a chore that lacks one:
/// the batch holds each with its question (curation, "A ruling that lacks
/// one fact", "A chore that lacks one fact").
#[test]
fn curate_writes_the_questions_that_only_a_member_can_answer() {
    let world = world();
    let intent = "visitors-can-reach-the-shop-by-email";
    let mut street = chore(&palette(SECOND), "acme/shop");
    street["questions"] = json!([{"text": "What is the street now?"}]);
    let lists = json!({
        "joins": [{"signal": palette(FIRST), "intent": intent}],
        "chores": [street],
        "intents": [{
            "name": intent,
            "subject": "Visitors can reach the shop by email",
            "brief": quote("Visitors can reach the shop by email at", &palette(FIRST)),
        }],
        "elaborations": [{
            "subject": "The address that visitors write to",
            "kind": "ruling",
            "intents": [intent],
            "why": "The address is missing, and only you know it.",
            "questions": [{"text": "Which address do visitors write to?"}],
        }],
    });
    let answer = curate(&world, &lists);
    assert_eq!(answer["intents"], json!([intent]), "{answer}");
    let (name, args) = world.acts().pop().unwrap();
    assert_eq!(name, "v7.BatchPassed");
    assert_eq!(
        args["elaborations"][0]["questions"],
        json!([{"text": "Which address do visitors write to?"}])
    );
    assert_eq!(args["elaborations"], lists["elaborations"]);
    assert_eq!(args["chores"], lists["chores"]);
}

/// Two notes that disagree are one intent, whose question gives each side
/// with where it came from, beside the rule that it is about. The batch holds
/// the question whole, and both commands say it in plain words with no side
/// picked. A file with a misspelled word writes nothing (curation, "Two notes
/// that disagree", "A word that the form does not know", "What a batch
/// asks").
#[test]
fn curate_asks_which_of_two_notes_holds() {
    let world = world_where_the_page_is_marked(false);
    let mut lists = page(&palette(FIRST));
    let second = json!({"signal": palette(SECOND), "intent": PAGE});
    lists["joins"].as_array_mut().unwrap().push(second);
    let brief = [
        quote("The shop has one page.", &palette(FIRST)),
        quote("The street is wrong.", &palette(SECOND)),
    ];
    lists["intents"][0]["brief"] = json!(brief.join("\n"));
    lists["elaborations"][0]["claims"] = json!(["a-page-has-one-line@fcead2aaae5b"]);
    lists["elaborations"][0]["questions"] = json!([
        {
            "id": "cost", "text": "Should the page show the price?", "answer": "onee",
            "options": [
                {"id": "show", "label": "Show the price", "detail": "From the call on Monday"},
                {"id": "leave", "label": "Leave it out", "detail": "From the mail on Tuesday"},
            ],
        },
        {
            "id": "who", "text": "Who answers for it?", "takes": "email", "optional": true,
            "suggestions": [{"text": "help@example.com", "from": "The page's footer"}],
            "only_if": {"question": "cost", "option": "show"},
        },
    ]);
    let said = refused(&world, &lists);
    for word in ["`elaborations[0]`", "`questions[0].answer`", "`onee`"] {
        assert!(said.contains(word), "{said}");
    }

    lists["elaborations"][0]["questions"][0]["answer"] = json!("one");
    let answer = curate(&world, &lists);
    let (name, args) = world.acts().pop().unwrap();
    assert_eq!(name, "v7.BatchPassed");
    assert_eq!(args["elaborations"], lists["elaborations"]);
    let asked = json!([{
        "batch": "2027-01-04-a",
        "entry": "elaborations[0]",
        "about": [PAGE],
        "asks": [
            [
                "Should the page show the price?",
                "Pick one of these, or answer in your own words:",
                "- Show the price: From the call on Monday",
                "- Leave it out: From the mail on Tuesday",
            ],
            [
                "Who answers for it?",
                "Asked only if you pick \"Show the price\" for \"Should the page show the price?\"",
                "Answer with an email address.",
                "Suggested: help@example.com (found in: The page's footer)",
                "It can stay empty.",
            ],
        ],
    }]);
    assert_eq!(answer["questions"], asked, "{answer}");
    let listed = world.json(&["signals", "--unmoved", "--json"], NOW, "");
    assert_eq!(listed["signals"], json!([]));
    assert_eq!(listed["questions"], asked, "{listed}");
}

/// A chore takes a number and several options too, and the batch holds each
/// (curation, "A chore with a number").
#[test]
fn curate_writes_a_number_and_several_options_of_a_chore() {
    let world = world();
    let mut street = chore(&palette(SECOND), "acme/shop");
    street["questions"] = json!([
        {"text": "How many streets?", "answer": "number", "least": 1.0, "most": 9.0, "unit": "streets"},
        {
            "text": "On which pages?", "answer": "several", "least": 1.0,
            "options": [
                {"id": "home", "label": "The home page", "detail": "Its footer"},
                {"id": "contact", "label": "The contact page", "detail": "Its first line"},
            ],
        },
    ]);
    let answer = curate(&world, &json!({"chores": [street]}));
    let (_, args) = world.acts().pop().unwrap();
    let held = args["chores"][0]["questions"].as_array().unwrap();
    assert_eq!(held[0]["most"].as_f64(), Some(9.0));
    assert_eq!(held[0]["unit"], "streets");
    assert_eq!(held[1]["options"], street["questions"][1]["options"]);
    let asks = &answer["questions"][0]["asks"];
    assert_eq!(asks[0][1], "Answer with a number, 1 to 9, in streets.");
    assert_eq!(
        asks[1][1],
        "Pick 1 or more of these, or answer in your own words:"
    );
}

/// Two captures of one intent that Boom holds in progress: both are
/// attached in one batch, none is left unmoved, and the next tick proposes
/// nothing (curation, "Two captures of one intent in progress").
#[test]
fn curate_attaches_two_captures_to_an_intent_in_progress() {
    let world = world_where_the_page_is_marked(false);
    world.boom_holds(PAGE, "in_progress");
    let lists = json!({"attaches": [
        {"signal": palette(FIRST), "intent": PAGE},
        {"signal": palette(SECOND), "intent": PAGE},
    ]});
    let answer = curate(&world, &lists);
    assert_eq!(answer["batch"], "2027-01-04-a", "{answer}");
    assert_eq!(answer["passed"], json!([palette(FIRST), palette(SECOND)]));
    assert_eq!(answer["intents"], json!([]));
    assert_eq!(unmoved(&world), Vec::<String>::new());
    let (name, args) = world.acts().pop().unwrap();
    assert_eq!(name, "v7.BatchPassed");
    assert_eq!(args["attaches"], lists["attaches"]);

    let answer = world.json(&["tick"], LATER, "");
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    let asked = world.out("boom.args").unwrap_or_default();
    assert!(!asked.contains("intent propose"), "{asked}");
}

/// Each refusal leaves the store as it was: a list left out, a field that
/// the form does not hold, two wrong entries, a brief that retells, an
/// attach onto an intent that is done and an empty run (curation, "Curate
/// takes one file of six lists", "Two wrong entries", "A brief that
/// retells", "An attach to an intent that is not in progress").
#[test]
fn curate_refuses_a_wrong_file_whole() {
    let world = world();
    let short = world.path("short.json");
    std::fs::write(&short, "{\"joins\": []}").unwrap();
    let args = ["curate", short.to_str().unwrap(), "--run", RUN];
    assert!(refused_args(&world, &args).contains("`attaches`"));

    let mut bolt = chore(&palette(FIRST), "acme/shop");
    bolt["bolt"] = json!("b1");
    let said = refused(&world, &json!({"chores": [bolt]}));
    assert!(
        said.contains("`chores[0]`") && said.contains("`bolt`"),
        "{said}"
    );

    let mut unasked = page(&palette(FIRST));
    let elaboration = unasked["elaborations"][0].as_object_mut().unwrap();
    elaboration.remove("questions");
    let said = refused(&world, &unasked);
    assert!(
        said.contains("`elaborations[0]`") && said.contains("`questions`"),
        "{said}"
    );

    let mut unnamed = page(&palette(FIRST));
    let elaboration = unnamed["elaborations"][0].as_object_mut().unwrap();
    elaboration.remove("subject");
    let said = refused(&world, &unnamed);
    assert!(
        said.contains("`elaborations[0]`: it holds no `subject`: write in one line"),
        "{said}"
    );

    let mut unsaid = chore(&palette(FIRST), "acme/shop");
    unsaid.as_object_mut().unwrap().remove("why");
    let said = refused(&world, &json!({"chores": [unsaid]}));
    assert!(
        said.contains("`chores[0]`") && said.contains("`why`"),
        "{said}"
    );

    let mut lists = page(&palette(FIRST));
    let second = json!({"signal": "palette/none#1", "intent": PAGE});
    lists["joins"].as_array_mut().unwrap().push(second);
    lists["chores"] = json!([chore(&palette(SECOND), "acme/shopp")]);
    let said = refused(&world, &lists);
    for word in ["`joins[1]`", "`chores[0]`", "acme/shop, acme/site"] {
        assert!(said.contains(word), "{said}");
    }

    let mut retold = page(&palette(FIRST));
    retold["intents"][0]["brief"] = json!("Someone wants the shop to have a single page.");
    let said = refused(&world, &retold);
    for word in ["`intents[0]`", PAGE, "does not quote", &palette(FIRST)] {
        assert!(said.contains(word), "{said}");
    }

    world.boom_holds(PAGE, "done");
    let attach = json!({"attaches": [{"signal": palette(FIRST), "intent": PAGE}]});
    let said = refused(&world, &attach);
    assert!(
        said.contains("`attaches[0]`") && said.contains("`done`"),
        "{said}"
    );
    assert_eq!(unmoved(&world), [palette(FIRST), palette(SECOND)]);

    let file = file(&world, &json!({}));
    let said = refused_args(&world, &["curate", &file, "--run", ""]);
    assert!(said.contains("`--run`"), "{said}");
    let long = "r".repeat(201);
    let said = refused_args(&world, &["curate", &file, "--run", &long]);
    assert!(said.contains("`--run` is longer than 200"), "{said}");
}

/// The same file given twice writes one batch (curation, "The same file
/// twice").
#[test]
fn curate_refuses_the_same_file_twice() {
    let world = world_where_the_page_is_marked(false);
    let lists = json!({"chores": [
        chore(&palette(FIRST), "acme/shop"),
        chore(&palette(SECOND), "acme/shop"),
    ]});
    curate(&world, &lists);
    let said = refused(&world, &lists);
    for word in [&palette(FIRST), &palette(SECOND), "standing move"] {
        assert!(said.contains(word), "{said}");
    }
    let passed = world.events();
    let passed = passed.iter().filter(|name| *name == "v7.BatchPassed");
    assert_eq!(passed.count(), 1);
}

/// Boom is asked only where the file names an intent, and where it cannot
/// answer such a file is refused (curation, "Curate asks Boom only where the
/// file needs it").
#[test]
fn curate_asks_boom_only_where_the_file_names_an_intent() {
    let world = world();
    let nowhere = world.path("nowhere/boom");
    let before = world.events();
    let page = file(&world, &page(&palette(FIRST)));
    let args = ["curate", &page, "--run", RUN];
    let envs = [("MILLPOND_BOOM", nowhere.to_str())];
    let output = world.millpond_with(&args, NOW, "", &envs);
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("this host has no boom"), "{said}");
    assert_eq!(world.events(), before);

    for how in ["fails", "stops"] {
        world.boom_answers_intents(how);
        refused_args(&world, &args);
    }
    let asked = asked_of_intents(&world);
    let answer = curate(
        &world,
        &json!({"chores": [chore(&palette(SECOND), "acme/shop")]}),
    );
    assert_eq!(answer["batch"], "2027-01-04-a", "{answer}");
    assert_eq!(asked_of_intents(&world), asked);
}

/// A signal of any source stands in the batch, and a file of six empty
/// lists writes nothing (curation, "Signals of two sources", "Six empty
/// lists").
#[test]
fn curate_moves_a_signal_of_any_source() {
    let world = world();
    let release = release(&world);
    let before = world.events();
    let answer = curate(&world, &json!({}));
    assert_eq!(answer["batch"], json!(null), "{answer}");
    assert_eq!(answer["passed"], json!([]));
    assert_eq!(world.events(), before);

    let mut lists = page(&palette(FIRST));
    let second = json!({"signal": release, "intent": PAGE});
    lists["joins"].as_array_mut().unwrap().push(second);
    let first = lists["intents"][0]["brief"].as_str().unwrap();
    let both = format!("{first}\n{}", quote("sluice 0.97.0", &release));
    lists["intents"][0]["brief"] = json!(both);
    let answer = curate(&world, &lists);
    assert_eq!(answer["passed"], json!([palette(FIRST), release]));
    assert_eq!(answer["intents"], json!([PAGE]));
    assert_eq!(unmoved(&world), [palette(SECOND)]);
}

/// The walk: two offers of the palette, the tick that takes them, the list
/// of what nobody sorted, one file, one batch, whose new intent is in Boom at
/// once, and two ticks that propose and launch nothing
/// (curation, "A new intent and a chore", "A batch that stands", "The next
/// tick", "A tick after a batch with a chore").
#[test]
fn the_walk_from_captured_words_to_a_proposed_intent_and_a_chore() {
    let world = world();
    let listed = signals(&world);
    assert_eq!(listed.len(), 2, "{listed:?}");
    let marked = listed.iter().find(|entry| entry["new_intent"] == true);
    let other = listed.iter().find(|entry| entry["new_intent"] == false);
    let mut lists = page(marked.unwrap()["signal"].as_str().unwrap());
    let small = other.unwrap()["signal"].as_str().unwrap();
    lists["chores"] = json!([chore(small, "acme/shop")]);
    let answer = curate(&world, &lists);
    assert_eq!(answer["batch"], "2027-01-04-a", "{answer}");
    assert_eq!(answer["proposed"], json!([PAGE]), "{answer}");

    let answer = world.json(&["tick"], LATER, "");
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
    let brief = lists["intents"][0]["brief"].as_str().map(str::to_string);
    assert_eq!(world.out(&format!("boom/{PAGE}/brief")), brief);

    let answer = world.json(&["tick"], "2027-01-04T09:50:00Z", "");
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(world.out("flume/calls"), None);
    assert_eq!(
        world.events(),
        [
            "v1.SettingsSet",
            "v5.CaptureOffered",
            "v5.CaptureOffered",
            "v5.CaptureTaken",
            "v5.CaptureTaken",
            "v7.BatchPassed",
        ]
    );
}

/// With no policy's host named, the host that sorts proposes at once. With
/// another named, it proposes nothing and says which one the intent waits
/// for (curation, "A sort on the host that may propose", "A sort on another
/// host").
#[test]
fn curate_proposes_at_once_only_on_the_policys_host() {
    for (settings, proposed, waits) in [
        ("limit = 4096\n", json!([PAGE]), 0),
        ("[policy]\nhost = \"another\"\n", json!([]), 1),
    ] {
        let world = world();
        world.set_settings(settings);
        let answer = curate(&world, &page(&palette(FIRST)));
        assert_eq!(answer["batch"], "2027-01-04-a", "{answer}");
        assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
        assert_eq!(answer["proposed"], proposed, "{answer}");
        let said = answer["errors"].as_array().unwrap();
        assert_eq!(said.len(), waits, "{answer}");
        for why in said {
            assert!(why.as_str().unwrap().contains("the computer another"));
        }
        let asked = world.out("boom.args").unwrap_or_default();
        assert_eq!(asked.contains("intent propose"), waits == 0);
    }
}

/// Boom refuses the new intent: the batch stands all the same, the answer
/// says why, and the next tick proposes it (curation, "Boom refuses the
/// intent of a sort").
#[test]
fn curate_leaves_an_unproposed_intent_to_the_next_tick() {
    let world = world();
    world.boom_refuses(PAGE, true);
    let answer = curate(&world, &page(&palette(FIRST)));
    assert_eq!(answer["batch"], "2027-01-04-a", "{answer}");
    assert_eq!(answer["proposed"], json!([]), "{answer}");
    let said = answer["errors"].to_string();
    assert!(
        said.contains(PAGE) && said.contains("the fake refuses it"),
        "{said}"
    );

    world.boom_refuses(PAGE, false);
    let answer = world.json(&["tick"], LATER, "");
    assert_eq!(answer["intents"], json!([PAGE]), "{answer}");
    assert_eq!(answer["errors"], json!([]), "{answer}");
}
