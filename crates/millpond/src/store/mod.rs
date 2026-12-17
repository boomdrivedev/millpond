//! millpond's store for each drive, `millpond_<drive>`: the events of its
//! schema, `stores/millpond/` of the published schemas the devenv shell
//! pins, as weir's generator writes them in Rust
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

pub mod drive;
#[cfg(test)]
pub(crate) mod fixture;
pub mod hold;
pub mod open;
pub mod read;
pub mod write;

/// The versions of millpond's store that the cloud speaks, each one of
/// [`crate::events::VERSIONS`], listed apart from the versions the schema holds:
/// a version the tree holds is listed here only once boomdrive-cloud's pin
/// of the store on main marks it spoken, so millpond commits no event the
/// cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
/// Version 2, a send of Boom's read, is in the schema and its Rust, and
/// weir refuses its event, so no store moves millpond's position in Boom's
/// sends, until the cloud marks it and it is listed here.
pub const SPOKEN: &[u32] = &[1];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since a host makes every event of millpond's and no
/// event names a member.
pub const MAKERS: &[(&str, &str)] = &[];

/// A store that speaks versions 1 and 2, each a unit test commits,
/// whatever [`SPOKEN`] lists.
#[cfg(test)]
pub(crate) const SPEAKS_1_AND_2: weir_resident::check::Spoken = weir_resident::check::Spoken {
    versions: &[1, 2],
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
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let stores = open::Stores::at(
            &dir.path().join("state"),
            open::Accounts::at(&dir.path().join("accounts")),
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

    #[test]
    fn each_spoken_version_is_one_the_schema_holds() {
        assert_eq!(events::VERSIONS, [1, 2]);
        assert_eq!(SPOKEN, [1]);
        for spoken in SPOKEN {
            assert!(
                events::VERSIONS.contains(spoken),
                "version {spoken} is spoken but the schema holds {:?}",
                events::VERSIONS
            );
        }
        assert!(MAKERS.is_empty());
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
