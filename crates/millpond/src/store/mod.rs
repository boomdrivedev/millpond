//! millpond's store for each drive, `millpond_<drive>`: the events of its
//! schema, `stores/millpond/` of the published schemas the devenv shell
//! pins, as weir's generator writes them in Rust
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

use livestore_schema::Event as _;

use crate::events::v1;

pub mod drive;
#[cfg(test)]
pub(crate) mod fixture;
pub mod hold;
pub mod kept;
pub mod led;
pub mod ledger;
pub mod open;
pub mod read;
pub mod synced;
pub mod write;

/// The events of its store that millpond speaks, each by the name its
/// generated type carries: those it writes, and the offer, listed apart from
/// the events the pinned copy holds, so weir refuses a commit of any other
/// (a-reader-names-each-event-by-its-stores-generated-definition). A send of
/// Boom's read, `v1.SendRead`, is not listed, so no store moves millpond's
/// position in Boom's sends; listing it is the note intake's own change.
pub const SPEAKS: &[&str] = &[
    v1::BatchPassed::NAME,
    v1::CaptureOffered::NAME,
    v1::CaptureTaken::NAME,
    v1::CapturesImported::NAME,
    v1::SendLanded::NAME,
    v1::SettingsSet::NAME,
    v1::WindowClosed::NAME,
    v1::WindowSent::NAME,
];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it, as the cloud's definition names them: `v1.CaptureOffered`,
/// whose `member` names its maker. millpond never commits it; a host
/// makes every event that millpond commits. The event's name is the one
/// its generated type carries, so a renamed offer fails the build
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub const MAKERS: &[(&str, &str)] = &[(v1::CaptureOffered::NAME, "member")];

/// Each field of the store's events that holds words which a person or an
/// agent wrote for others: the settings, a member's words, curation's words,
/// a send's target, which holds the repository as its rule names it, and
/// weir's records, which hold any of these. weir lets a path of the computer
/// stand there, in a store that syncs too, and refuses a secret
/// ([`weir_resident::check::Fields::written`]).
pub const WRITTEN: &[(&str, &str)] = &[
    (v1::CaptureOffered::NAME, "/words"),
    (v1::CaptureRead::NAME, "/records/*/text"),
    (v1::CaptureTaken::NAME, "/records/*/text"),
    (v1::CapturesImported::NAME, "/records/*/text"),
    (v1::SendLanded::NAME, "/records/*/text"),
    (v1::SettingsSet::NAME, "/text"),
    (v1::WindowClosed::NAME, "/records/*/text"),
    (v1::WindowHanded::NAME, "/places/*/brief"),
    (v1::WindowHanded::NAME, "/places/*/parameters"),
    (v1::WindowHanded::NAME, "/records/*/text"),
    (v1::WindowSent::NAME, "/target"),
    (v1::WindowSent::NAME, "/records/*/text"),
    (v1::BatchPassed::NAME, "/records/*/text"),
    (v1::BatchPassed::NAME, "/chores/*/subject"),
    (v1::BatchPassed::NAME, "/chores/*/why"),
    (v1::BatchPassed::NAME, "/chores/*/questions/*/text"),
    (
        v1::BatchPassed::NAME,
        "/chores/*/questions/*/options/*/label",
    ),
    (
        v1::BatchPassed::NAME,
        "/chores/*/questions/*/options/*/detail",
    ),
    (v1::BatchPassed::NAME, "/chores/*/questions/*/draft"),
    (
        v1::BatchPassed::NAME,
        "/chores/*/questions/*/suggestions/*/text",
    ),
    (
        v1::BatchPassed::NAME,
        "/chores/*/questions/*/suggestions/*/from",
    ),
    (v1::BatchPassed::NAME, "/chores/*/questions/*/unit"),
    (v1::BatchPassed::NAME, "/others/*/why"),
    (v1::BatchPassed::NAME, "/intents/*/subject"),
    (v1::BatchPassed::NAME, "/intents/*/brief"),
    (v1::BatchPassed::NAME, "/elaborations/*/subject"),
    (v1::BatchPassed::NAME, "/elaborations/*/why"),
    (v1::BatchPassed::NAME, "/elaborations/*/questions/*/text"),
    (
        v1::BatchPassed::NAME,
        "/elaborations/*/questions/*/options/*/label",
    ),
    (
        v1::BatchPassed::NAME,
        "/elaborations/*/questions/*/options/*/detail",
    ),
    (v1::BatchPassed::NAME, "/elaborations/*/questions/*/draft"),
    (
        v1::BatchPassed::NAME,
        "/elaborations/*/questions/*/suggestions/*/text",
    ),
    (
        v1::BatchPassed::NAME,
        "/elaborations/*/questions/*/suggestions/*/from",
    ),
    (v1::BatchPassed::NAME, "/elaborations/*/questions/*/unit"),
];

/// Each field of [`SPEAKS`]'s events that holds a hash or a signature, or a
/// window's name, or a branch made from one: a rule's name with the time that its window closed at, a
/// long run of mixed characters that is no secret
/// ([`weir_resident::check::Fields::identifiers`]).
pub const IDENTIFIERS: &[(&str, &str)] = &[
    (v1::CaptureTaken::NAME, "/join/window"),
    (v1::WindowClosed::NAME, "/window"),
    (v1::WindowSent::NAME, "/window"),
    (v1::SendLanded::NAME, "/window"),
    (v1::SendLanded::NAME, "/branch"),
    (v1::SettingsSet::NAME, "/read_up_to/head"),
    (v1::SettingsSet::NAME, "/replaces"),
    (v1::SettingsSet::NAME, "/signature"),
    (v1::SettingsSet::NAME, "/signers_last_act"),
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
        Scratch::over(tempfile::tempdir().unwrap(), spoken)
    }

    /// Stores opened again on this scratch's folder, with a runtime of
    /// their own, as another process opens them once this one has ended.
    pub fn again(self) -> Scratch {
        let Scratch { stores, dir, .. } = self;
        let spoken = stores.spoken();
        drop(stores);
        Scratch::over(dir, spoken)
    }

    /// Stores in the folder `dir`, each speaking `spoken`.
    fn over(dir: tempfile::TempDir, spoken: weir_resident::check::Spoken) -> Scratch {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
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

    /// The store has one version, and [`SPEAKS`] lists every event of it but
    /// those that the cloud alone writes and those that no build writes yet
    /// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
    #[test]
    fn each_event_is_spoken_or_is_one_that_millpond_does_not_write() {
        assert_eq!(events::VERSIONS, [1]);
        let unspoken: Vec<&str> = events::NAMES
            .iter()
            .copied()
            .filter(|name| !SPEAKS.contains(name))
            .collect();
        assert_eq!(
            unspoken,
            [
                "v1.BatchAnswered",
                "v1.BatchApplied",
                "v1.BatchProposed",
                "v1.BatchWritten",
                "v1.CaptureRead",
                "v1.CursorMoved",
                "v1.SendRead",
                "v1.TriggerReceived",
                "v1.WindowHanded",
            ]
        );
        assert!(SPEAKS.iter().all(|name| events::NAMES.contains(name)));
        assert_eq!(MAKERS, [("v1.CaptureOffered", "member")]);
    }
}

/// The check of `millpond:schema-generated`, the example's own file.
#[cfg(test)]
#[path = "../../examples/schema-generated/check.rs"]
pub(crate) mod check;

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

        // A copy with one byte of the version's file changed is named, by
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
