//! millpond's store for each drive, `millpond_<drive>`: the events of its
//! schema, `stores/millpond/` of the published schemas the devenv shell
//! pins, as weir's generator writes them in Rust
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

use livestore_schema::Event as _;

use crate::events::{v1, v3, v4, v5, v6, v7};

pub mod drive;
#[cfg(test)]
pub(crate) mod fixture;
pub mod hold;
pub mod kept;
pub mod led;
pub mod open;
pub mod read;
pub mod synced;
pub mod write;

/// The events of its store that millpond speaks, each by the name its
/// generated type carries: every event of versions 1, 5 and 7, which the
/// pinned published copy's `marks.json` marks stable, or beta for version 7
/// while a bolt builds on it, listed apart from the events the copy holds,
/// so millpond commits no event the cloud would refuse (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// a-reader-names-each-event-by-its-stores-generated-definition). Version
/// 2's one event, a send of Boom's read, is in the copy and its Rust, and
/// weir refuses it, so no store moves millpond's position in Boom's sends;
/// listing it is the note intake's own change. Versions 3, 4 and 6 hold
/// events millpond does not write.
pub const SPEAKS: &[&str] = &[
    v1::CaptureTaken::NAME,
    v1::CapturesImported::NAME,
    v1::ItemClosed::NAME,
    v1::ItemSent::NAME,
    v1::SendLanded::NAME,
    v1::SettingsSet::NAME,
    v5::CaptureOffered::NAME,
    v5::CaptureTaken::NAME,
    v7::BatchPassed::NAME,
];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it, as the cloud's definition names them: `v5.CaptureOffered`,
/// whose `member` names its maker. millpond never commits it; a host
/// makes every event that millpond commits. The event's name is the one
/// its generated type carries, so a renamed offer fails the build
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub const MAKERS: &[(&str, &str)] = &[(v5::CaptureOffered::NAME, "member")];

/// Each field of the store's events that holds words which a person or an
/// agent wrote for others: the settings, a member's words, curation's words,
/// a send's target, which holds the repository as its rule names it, and
/// weir's records, which hold any of these. weir lets a path of the computer
/// stand there, in a store that syncs too, and refuses a secret
/// ([`weir_resident::check::Fields::written`]).
pub const WRITTEN: &[(&str, &str)] = &[
    (v1::CaptureTaken::NAME, "/records/*/text"),
    (v1::CapturesImported::NAME, "/records/*/text"),
    (v1::ItemClosed::NAME, "/records/*/text"),
    (v1::ItemSent::NAME, "/target"),
    (v1::ItemSent::NAME, "/records/*/text"),
    (v1::SendLanded::NAME, "/records/*/text"),
    (v1::SettingsSet::NAME, "/text"),
    (v3::CaptureRead::NAME, "/records/*/text"),
    (v4::ItemHanded::NAME, "/places/*/brief"),
    (v4::ItemHanded::NAME, "/places/*/parameters"),
    (v4::ItemHanded::NAME, "/records/*/text"),
    (v5::CaptureOffered::NAME, "/words"),
    (v5::CaptureTaken::NAME, "/records/*/text"),
    (v6::CaptureTaken::NAME, "/records/*/text"),
    (v6::SendLanded::NAME, "/records/*/text"),
    (v6::WindowClosed::NAME, "/records/*/text"),
    (v6::WindowHanded::NAME, "/places/*/brief"),
    (v6::WindowHanded::NAME, "/places/*/parameters"),
    (v6::WindowHanded::NAME, "/records/*/text"),
    (v6::WindowSent::NAME, "/target"),
    (v6::WindowSent::NAME, "/records/*/text"),
    (v7::BatchPassed::NAME, "/records/*/text"),
    (v7::BatchPassed::NAME, "/chores/*/subject"),
    (v7::BatchPassed::NAME, "/chores/*/why"),
    (v7::BatchPassed::NAME, "/chores/*/questions/*/text"),
    (
        v7::BatchPassed::NAME,
        "/chores/*/questions/*/options/*/label",
    ),
    (
        v7::BatchPassed::NAME,
        "/chores/*/questions/*/options/*/detail",
    ),
    (v7::BatchPassed::NAME, "/chores/*/questions/*/draft"),
    (
        v7::BatchPassed::NAME,
        "/chores/*/questions/*/suggestions/*/text",
    ),
    (
        v7::BatchPassed::NAME,
        "/chores/*/questions/*/suggestions/*/from",
    ),
    (v7::BatchPassed::NAME, "/chores/*/questions/*/unit"),
    (v7::BatchPassed::NAME, "/others/*/why"),
    (v7::BatchPassed::NAME, "/intents/*/subject"),
    (v7::BatchPassed::NAME, "/intents/*/brief"),
    (v7::BatchPassed::NAME, "/elaborations/*/subject"),
    (v7::BatchPassed::NAME, "/elaborations/*/why"),
    (v7::BatchPassed::NAME, "/elaborations/*/questions/*/text"),
    (
        v7::BatchPassed::NAME,
        "/elaborations/*/questions/*/options/*/label",
    ),
    (
        v7::BatchPassed::NAME,
        "/elaborations/*/questions/*/options/*/detail",
    ),
    (v7::BatchPassed::NAME, "/elaborations/*/questions/*/draft"),
    (
        v7::BatchPassed::NAME,
        "/elaborations/*/questions/*/suggestions/*/text",
    ),
    (
        v7::BatchPassed::NAME,
        "/elaborations/*/questions/*/suggestions/*/from",
    ),
    (v7::BatchPassed::NAME, "/elaborations/*/questions/*/unit"),
];

/// Each field of [`SPEAKS`]'s events that holds an item's name, or a branch
/// made from one: a rule's name with the time that its window closed at, a
/// long run of mixed characters that is no secret
/// ([`weir_resident::check::Fields::identifiers`]).
pub const IDENTIFIERS: &[(&str, &str)] = &[
    (v1::CaptureTaken::NAME, "/join/item"),
    (v1::ItemClosed::NAME, "/item"),
    (v1::ItemSent::NAME, "/item"),
    (v1::SendLanded::NAME, "/item"),
    (v1::SendLanded::NAME, "/branch"),
    (v5::CaptureTaken::NAME, "/join/item"),
];

/// A store that speaks each event of [`crate::events::NAMES`], so a unit
/// test commits any event's example, whatever [`SPEAKS`] lists.
#[cfg(test)]
pub(crate) const SPEAKS_EVERY_EVENT: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: crate::events::NAMES,
    checker: crate::events::checker,
    makers: MAKERS,
};

/// A scratch state folder and runtime for a unit test of the crate's
/// synchronous code over a store, which blocks on the runtime from the
/// test's own thread.
#[cfg(test)]
pub(crate) struct Scratch {
    pub stores: open::Stores,
    pub dir: tempfile::TempDir,
    _runtime: tokio::runtime::Runtime,
}

#[cfg(test)]
impl Scratch {
    /// Stores in a new scratch state folder, with no account attached,
    /// each store speaking what every build of millpond speaks.
    pub fn new() -> Scratch {
        Scratch::speaking(open::spoken())
    }

    /// Stores in a new scratch state folder, with no account attached,
    /// each store speaking `spoken`.
    pub fn speaking(spoken: weir_resident::check::Spoken) -> Scratch {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let stores = open::Stores::at(
            &dir.path().join("state"),
            open::Accounts::at(&dir.path().join("config"), &dir.path().join("state")),
            runtime.handle().clone(),
        )
        .speaking(spoken);
        Scratch {
            stores,
            dir,
            _runtime: runtime,
        }
    }

    /// The names of the drive `local`'s events, in the store's order.
    pub fn events(&self) -> Vec<String> {
        let held = self.stores.hold(&drive::local()).unwrap();
        let acts = held.acts().unwrap();
        held.shut();
        acts.into_iter().map(|(_, name, _)| name).collect()
    }
}

/// The spoken events held to the generated ones, beside the events.
#[cfg(test)]
mod spoken {
    use super::*;
    use crate::events;

    /// The versions whose events [`SPEAKS`] lists, each with the marks that
    /// it may have: version 7 is beta until production speaks it.
    const VERSIONS: [(u32, &[&str]); 3] =
        [(1, &["stable"]), (5, &["stable"]), (7, &["stable", "beta"])];

    /// [`SPEAKS`] lists each event of versions 1, 5 and 7 that the pinned
    /// copy holds and no other, and the copy's `marks.json` marks versions 1
    /// and 5 stable and version 7 stable or beta
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks). It reads
    /// the copy, so it fails outside the devenv shell.
    #[test]
    fn each_spoken_version_is_one_the_schema_holds() {
        assert_eq!(events::VERSIONS, [1, 2, 3, 4, 5, 6, 7]);
        let held: Vec<&str> = events::NAMES
            .iter()
            .copied()
            .filter(|name| {
                VERSIONS
                    .iter()
                    .any(|(version, _)| name.starts_with(&format!("v{version}.")))
            })
            .collect();
        assert_eq!(SPEAKS, held);
        let schema = super::check::schema().unwrap_or_else(|why| panic!("{why}"));
        let marks: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(schema.join("marks.json")).unwrap()).unwrap();
        for (spoken, allowed) in VERSIONS {
            let mark = marks
                .iter()
                .find(|mark| mark["version"] == spoken)
                .unwrap_or_else(|| panic!("marks.json marks no version {spoken}"));
            let marked = mark["mark"].as_str().unwrap_or_default();
            assert!(allowed.contains(&marked), "version {spoken}: {mark}");
        }
        assert_eq!(MAKERS, [("v5.CaptureOffered", "member")]);
    }
}

/// The check of `millpond:schema-generated`, the example's own file.
#[cfg(test)]
#[path = "../../examples/schema-generated/check.rs"]
mod check;

/// The generated events are what weir's generator writes from the pinned
/// published copy, decided by the one check `millpond:schema-generated`
/// runs in the gate, which this test takes from the example's own file
/// (each-stores-events-have-one-schema-and-one-generator). It reads the
/// copy, so it fails outside the devenv shell.
#[cfg(test)]
mod generated {
    use std::path::Path;

    use super::check;

    fn differences(rust: &Path) -> Vec<String> {
        let schema = check::schema().unwrap_or_else(|why| panic!("{why}"));
        check::differences(&schema, rust).unwrap_or_else(|why| panic!("{why}"))
    }

    #[test]
    fn the_generated_events_are_what_weir_writes() {
        let generated = check::generated();
        assert_eq!(differences(&generated), Vec::<String>::new());

        // A copy with one byte of version 1's file changed is named, by
        // that file alone.
        let copy = tempfile::TempDir::new().unwrap();
        for entry in std::fs::read_dir(&generated).unwrap() {
            let path = entry.unwrap().path();
            std::fs::copy(&path, copy.path().join(path.file_name().unwrap())).unwrap();
        }
        let mut bytes = std::fs::read(copy.path().join("v1.rs")).unwrap();
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.path().join("v1.rs"), bytes).unwrap();
        let named = differences(copy.path());
        assert_eq!(named.len(), 1, "{named:?}");
        assert!(
            named[0].contains("v1.rs") && named[0].contains("differs"),
            "{named:?}"
        );
    }
}
