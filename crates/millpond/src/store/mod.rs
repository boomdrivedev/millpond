//! millpond's store for each drive, `millpond_<drive>`: the events of its
//! schema, `stores/millpond/` of the published schemas the devenv shell
//! pins, as weir's generator writes them in Rust
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

use livestore_schema::Event as _;

use crate::events::v5;

pub mod drive;
#[cfg(test)]
pub(crate) mod fixture;
pub mod hold;
pub mod kept;
pub mod open;
pub mod read;
pub mod write;

/// The versions of millpond's store that millpond speaks, each one of
/// [`crate::events::VERSIONS`] that the pinned published copy's
/// `marks.json` marks stable, listed apart from the versions the copy
/// holds, so millpond commits no event the cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks). Version 2, a
/// send of Boom's read, is in the copy and its Rust, and weir refuses its
/// event, so no store moves millpond's position in Boom's sends; listing it
/// is the note intake's own change. Versions 3 and 4 hold events millpond
/// does not write.
pub const SPOKEN: &[u32] = &[1, 5];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it, as the cloud's definition names them: `v5.CaptureOffered`,
/// whose `member` names its maker. millpond never commits it; a host
/// makes every event that millpond commits. The event's name is the one
/// its generated type carries, so a renamed offer fails the build
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub const MAKERS: &[(&str, &str)] = &[(v5::CaptureOffered::NAME, "member")];

/// A store that speaks each version of [`crate::events::VERSIONS`], so a
/// unit test commits any event's example, whatever [`SPOKEN`] lists.
#[cfg(test)]
pub(crate) const SPEAKS_EVERY_VERSION: weir_resident::check::Spoken =
    weir_resident::check::Spoken {
        versions: crate::events::VERSIONS,
        check: crate::events::check,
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
            open::Accounts::at(&dir.path().join("config")),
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

/// The spoken versions held to the generated ones, beside the events.
#[cfg(test)]
mod spoken {
    use super::*;
    use crate::events;

    /// Each version [`SPOKEN`] lists is one the pinned copy holds, and its
    /// `marks.json` marks it stable
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks). It reads
    /// the copy, so it fails outside the devenv shell.
    #[test]
    fn each_spoken_version_is_one_the_schema_holds() {
        assert_eq!(events::VERSIONS, [1, 2, 3, 4, 5]);
        assert_eq!(SPOKEN, [1, 5]);
        let schema = super::check::schema().unwrap_or_else(|why| panic!("{why}"));
        let marks: Vec<serde_json::Value> =
            serde_json::from_slice(&std::fs::read(schema.join("marks.json")).unwrap()).unwrap();
        for spoken in SPOKEN {
            assert!(
                events::VERSIONS.contains(spoken),
                "version {spoken} is spoken but the schema holds {:?}",
                events::VERSIONS
            );
            let mark = marks
                .iter()
                .find(|mark| mark["version"] == *spoken)
                .unwrap_or_else(|| panic!("marks.json marks no version {spoken}"));
            assert_eq!(mark["mark"], "stable", "version {spoken}: {mark}");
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
