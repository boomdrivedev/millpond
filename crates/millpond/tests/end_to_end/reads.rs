//! The three reads, `status`, `items` and `settings` without `--set`,
//! through the binary: a drive that the host does not keep is refused with
//! the list of the host's drives, and no read makes a store or a folder
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml).

use serde_json::json;

use crate::common::World;

const NOW: &str = "2026-12-22T12:00:00Z";

/// millpond's state folder in a world.
const STATE: &str = "home/state/millpond";

/// The three reads.
const READS: [&str; 3] = ["status", "items", "settings"];

#[test]
fn a_read_of_an_unknown_name_leaves_the_state_folder_as_it_was() {
    let world = World::new("");
    world.attach("acc-a", &[("d1", Some("work")), ("d2", None)]);
    let refused = || {
        for read in READS {
            let output = world.millpond(&[read, "--drive", "wrok"], NOW, "");
            assert_eq!(output.status.code(), Some(1), "{read}");
            let said = String::from_utf8_lossy(&output.stderr);
            for named in ["`wrok`", "work (d1)", "d2"] {
                assert!(said.contains(named), "{read}: {said}");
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
    let [status, items, settings] =
        READS.map(|read| world.json(&[read, "--drive", "d1", "--json"], NOW, ""));
    for answer in [&status, &items, &settings] {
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
    assert_eq!(settings.get("recorded"), Some(&json!(null)), "{settings}");
    assert!(!world.path(STATE).exists(), "a read made the state folder");
}
