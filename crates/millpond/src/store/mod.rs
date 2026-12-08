//! millpond's store for each drive, `millpond_<drive>`: the events of its
//! schema, `schema/` of the repository, as weir's generator writes them in
//! Rust (each-stores-events-have-one-schema-and-one-generator).

pub mod drive;
#[cfg(test)]
pub(crate) mod fixture;
pub mod hold;
pub mod open;
pub mod read;
pub mod write;

/// The versions of millpond's store that the cloud speaks, each one of
/// [`crate::events::VERSIONS`], listed apart from the versions the schema holds:
/// a version the tree holds is listed here only once the cloud's pin of the
/// store marks it, so millpond commits no event the cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
pub const SPOKEN: &[u32] = &[1];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since a host makes every event of millpond's and no
/// event names a member.
pub const MAKERS: &[(&str, &str)] = &[];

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
    /// Stores in a new scratch state folder, with no account attached.
    pub fn new() -> Scratch {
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
        );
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

/// The generated events are what weir's generator writes from the schema,
/// decided by the one check `millpond:schema-generated` runs in the gate,
/// which this test takes from the example's own file
/// (each-stores-events-have-one-schema-and-one-generator).
#[cfg(test)]
mod generated {
    use std::path::Path;

    use super::check;

    fn differences(rust: &Path) -> Vec<String> {
        check::differences(&check::schema(), rust).unwrap_or_else(|why| panic!("{why}"))
    }

    #[test]
    fn the_generated_events_are_what_weir_writes() {
        let generated = check::generated();
        assert_eq!(differences(&generated), Vec::<String>::new());

        // A copy with one byte of the version's file changed is named, by
        // that file alone.
        let copy = tempfile::TempDir::new().unwrap();
        for name in ["mod.rs", "v1.rs"] {
            std::fs::copy(generated.join(name), copy.path().join(name)).unwrap();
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
