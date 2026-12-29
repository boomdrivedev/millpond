//! The reads, `status`, `items`, `signals`, `updates` without `--take` and
//! `settings` without `--set`, and `curate`, which takes its drive as they
//! do, through the binary: a drive that the host does not keep is refused with
//! the list of the host's drives, and no read makes a store or a folder
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml).

use serde_json::json;

use crate::common::{release_line, write_notes, World};

const NOW: &str = "2026-12-22T12:00:00Z";

/// millpond's state folder in a world.
const STATE: &str = "home/state/millpond";

/// The five reads.
const READS: [&[&str]; 5] = [
    &["status"],
    &["items"],
    &["settings"],
    &["signals", "--unmoved"],
    &["updates"],
];

/// `curate` of a file that is not there: its drive is refused first.
const CURATE: &[&str] = &["curate", "batch.json", "--run", "r1"];

/// The arguments `command` with `more` after them.
fn args<'a>(command: &[&'a str], more: &[&'a str]) -> Vec<&'a str> {
    [command, more].concat()
}

/// Lands sluice 0.97.0's release to the drive `drive` of `world`.
fn land(world: &World, drive: &str) {
    let raw = world.path("raw");
    write_notes(&raw, "sluice", "0.97.0");
    let report = world.json(
        &["land", "--drive", drive, "--raw-dir", raw.to_str().unwrap()],
        NOW,
        &release_line("sluice", "0.97.0", "0.95.1", "2026-12-22T11:58:00Z"),
    );
    assert_eq!(
        report["taken"],
        json!(["release/github/boomdrivedev/sluice/0.97.0"])
    );
}

#[test]
fn a_read_of_an_unknown_name_leaves_the_state_folder_as_it_was() {
    let world = World::new("");
    world.attach("acc-a", &[("d1", Some("work")), ("d2", None)]);
    let refused = || {
        for read in READS.into_iter().chain([CURATE]) {
            let output = world.millpond(&args(read, &["--drive", "wrok"]), NOW, "");
            assert_eq!(output.status.code(), Some(1), "{read:?}");
            let said = String::from_utf8_lossy(&output.stderr);
            for named in ["`wrok`", "work (d1)", "d2"] {
                assert!(said.contains(named), "{read:?}: {said}");
            }
        }
    };
    refused();
    assert!(!world.path(STATE).exists(), "a read made the state folder");

    world.set_settings("limit = 4096\n");
    let before = world.tree(STATE);
    assert!(
        before.contains_key(std::path::Path::new("stores/millpond_local")),
        "{:?}",
        before.keys()
    );
    refused();
    assert!(
        world.tree(STATE) == before,
        "a read changed the state folder"
    );
}

#[test]
fn a_listed_drive_with_no_store_reads_as_empty() {
    let world = World::new("");
    world.attach("acc-a", &[("d1", Some("work"))]);
    let [status, items, settings, signals, updates] =
        READS.map(|read| world.json(&args(read, &["--drive", "d1", "--json"]), NOW, ""));
    for answer in [&status, &items, &settings, &signals, &updates] {
        assert_eq!(answer["drive"], "d1", "{answer}");
    }
    assert_eq!(status["unmoved"], json!({}));
    assert_eq!(status["offers"], json!([]));
    assert_eq!(status["passed_over"], json!([]));
    assert_eq!(
        status["sync"],
        json!({"backend": null, "said": "this host keeps no store of the drive yet"})
    );
    assert_eq!(items["items"], json!([]));
    assert_eq!(items["new_intents"], json!([]));
    assert_eq!(updates["repositories"], json!([]));
    assert_eq!(settings.get("recorded"), Some(&json!(null)), "{settings}");
    assert_eq!(signals["signals"], json!([]));
    let file = world.path("batch.json");
    let lists =
        r#"{"joins":[],"attaches":[],"chores":[],"others":[],"intents":[],"elaborations":[]}"#;
    std::fs::write(&file, lists).unwrap();
    let curate = ["curate", file.to_str().unwrap(), "--run", "r1"];
    let curated = world.json(&args(&curate, &["--drive", "d1"]), NOW, "");
    assert_eq!(curated["drive"], "d1");
    assert_eq!(curated["batch"], json!(null));
    assert!(!world.path(STATE).exists(), "a read made the state folder");
}

#[test]
fn a_drive_is_read_by_its_name() {
    let world = World::new("");
    world.own(&[("d1", Some("work"))]);
    land(&world, "d1");
    let status = world.json(&["status", "--drive", "work", "--json"], NOW, "");
    assert_eq!(status["drive"], "d1");
    assert_eq!(status["store"], "millpond_d1");
    assert_eq!(status["unmoved"]["release"]["count"], 1, "{status}");
}

/// A name that is not of an id's form names a listed drive, from `--drive`
/// and from `MILLPOND_DRIVE`.
#[test]
fn a_drive_is_read_by_a_name_with_a_space() {
    let world = World::new("");
    world.own(&[("d1", Some("Boomdrive Ops"))]);
    land(&world, "d1");
    for read in READS {
        let named = world.json(
            &args(read, &["--drive", "Boomdrive Ops", "--json"]),
            NOW,
            "",
        );
        assert_eq!(named["drive"], "d1", "{read:?}: {named}");
        let output = world.millpond_with(
            &args(read, &["--json"]),
            NOW,
            "",
            &[("MILLPOND_DRIVE", Some("Boomdrive Ops"))],
        );
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{read:?}: {said}");
        let from_variable: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(from_variable, named, "{read:?}");
    }
    let status = world.json(&["status", "--drive", "Boomdrive Ops", "--json"], NOW, "");
    assert_eq!(status["store"], "millpond_d1");
    assert_eq!(status["unmoved"]["release"]["count"], 1, "{status}");
}

/// A read refuses an unlisted text of no id's form with the host's drives,
/// and a write refuses it for its form. Neither makes a folder.
#[test]
fn an_unknown_name_with_a_space_is_refused_with_the_hosts_drives() {
    let world = World::new("");
    world.own(&[("d1", Some("Boomdrive Ops"))]);
    let refused = |args: &[&str], envs: &[(&str, Option<&str>)], why: &str| {
        let output = world.millpond_with(args, NOW, "", envs);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(said.contains("`my drive`"), "{args:?}: {said}");
        assert!(said.contains(why), "{args:?}: {said}");
    };
    let list = "The host's drives: Boomdrive Ops (d1)";
    for read in READS.into_iter().chain([CURATE]) {
        refused(&args(read, &["--drive", "my drive"]), &[], list);
        refused(read, &[("MILLPOND_DRIVE", Some("my drive"))], list);
    }
    refused(&["land", "--drive", "my drive"], &[], "is not a drive's id");
    refused(
        &["updates", "--take", "~/Code/web", "--drive", "my drive"],
        &[],
        "is not a drive's id",
    );
    assert!(
        !world.path(STATE).exists(),
        "a command made the state folder"
    );
}

#[test]
fn a_write_makes_the_store_of_an_unlisted_drive() {
    let world = World::new("");
    land(&world, "d3");
    assert!(world.path(STATE).join("stores/millpond_d3").is_dir());
    let status = world.json(&["status", "--drive", "d3", "--json"], NOW, "");
    assert_eq!(status["drive"], "d3");
    assert_eq!(status["unmoved"]["release"]["count"], 1, "{status}");
}
