//! The package of the kind `millpond/curate` reads as flume reads it, it is
//! the one package that the plugin holds, and its statechart goes from the
//! agent that sorts to the program that hands the file over. The prompt is
//! found by its path, and no test reads its words (no-task-reads-markdown).

use std::path::{Component, Path};

use millpond_boomdrive::kinds;
use toml::Value;
use weir_kinds::weir_engine::{Guard, State, Test};
use weir_kinds::{read_package_dir, Identity, StatechartKind};

const FOLDER: &str = "curate@2";

/// The package's one kind, read through weir's kinds crate.
fn curate() -> StatechartKind {
    let held: Identity = "millpond/curate@2".parse().unwrap();
    let read = read_package_dir(&kinds().join(FOLDER), &held).unwrap();
    assert_eq!(read.identity, held);
    read.kind.statechart().expect("a statechart kind").clone()
}

/// `text` read as one TOML value, for a table or a list compared whole.
fn value(text: &str) -> Value {
    toml::from_str::<toml::Table>(&format!("v = {text}")).unwrap()["v"].clone()
}

fn params(state: &State) -> Value {
    Value::Table(state.params.clone().expect("the state gives params"))
}

/// Each transition's guard, with the state that it goes to, in their order.
fn ways(state: &State) -> Vec<(Guard, &str)> {
    let ways = state.transitions.iter();
    ways.map(|way| (way.when.clone(), way.to.as_str()))
        .collect()
}

fn ended(state: &str) -> Guard {
    Guard::Final(state.to_string())
}

fn exits(code: i64) -> Guard {
    Guard::Evidence {
        ev: "stage.exit".to_string(),
        test: Test::Is(Value::Integer(code)),
    }
}

#[test]
fn the_package_reads_as_flume_reads_it() {
    let kind = curate();
    assert_eq!((kind.name(), kind.version()), ("curate", 2));
    assert_eq!(kind.label.as_deref(), Some("Sort"));
    assert!(kind.lands);
    let unknown = kind.unknown_keys();
    assert!(unknown.is_empty(), "keys that no form names: {unknown:?}");

    let states = &kind.statechart.regions["main"].states;
    let prompt = params(&states["sort"])["prompt"].clone();
    let program = params(&states["hand"])["command"][0].clone();
    for named in [prompt, program] {
        let named = Path::new(named.as_str().unwrap());
        assert!(
            named
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
            "{} lies inside the package",
            named.display()
        );
        assert!(
            kinds().join(FOLDER).join(named).is_file(),
            "{} is a file of the package",
            named.display()
        );
    }
}

#[test]
fn the_folder_holds_no_other_package() {
    let held: Vec<_> = std::fs::read_dir(kinds())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(held, [FOLDER]);
}

#[test]
fn the_statechart_is_as_stated() {
    let kind = curate();
    let regions: Vec<&String> = kind.statechart.regions.keys().collect();
    assert_eq!(regions, ["main"]);
    let main = &kind.statechart.regions["main"];
    assert_eq!(main.initial, "sort");
    let states: Vec<&String> = main.states.keys().collect();
    assert_eq!(states, ["hand", "over", "sort"]);

    // The whole table, so an agent that names a model, or that
    // loses a tool for the web, fails it.
    let sort = &main.states["sort"];
    assert_eq!(sort.machine.as_deref(), Some("stage"));
    assert_eq!(
        params(sort),
        value(
            r#"{ agents = [{ mode = "full", tools = ["search", "fetch"], programs = { claude = { settings = { autoCompactWindow = 600000 } } } }], deliverables = ["report:{{state}}/sorted.json"], prompt = "prompts/sort.md", context = ["goals", "intent", "brief"] }"#
        )
    );
    assert_eq!(ways(sort), [(ended("passed"), "hand")]);

    let hand = &main.states["hand"];
    assert_eq!(hand.machine.as_deref(), Some("command"));
    assert_eq!(
        params(hand),
        value(r#"{ command = ["bin/hand-over.sh", "{{params}}"], max_send_backs = 1 }"#)
    );
    assert_eq!(
        ways(hand),
        [
            (exits(4), "over"),
            (exits(5), "over"),
            (exits(3), "sort"),
            (ended("failed"), "over"),
        ]
    );

    let over = &main.states["over"];
    assert!(over.is_final);
    assert!(over.transitions.is_empty());
}
