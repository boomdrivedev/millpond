//! millpond's store for each drive, `millpond_<drive>`: the events of its
//! schema, `schema/` of the repository, as weir's generator writes them in
//! Rust (each-stores-events-have-one-schema-and-one-generator).

use crate::events;

/// The versions of millpond's store that the cloud speaks, each one of
/// [`events::VERSIONS`], listed apart from the versions the schema holds:
/// a version the tree holds is listed here only once the cloud's pin of the
/// store marks it, so millpond commits no event the cloud would refuse
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
pub const SPOKEN: &[u32] = &[1];

/// Each event that names its maker, `v<N>.<Name>`, with the field that
/// names it: none, since a host makes every event of millpond's and no
/// event names a member.
pub const MAKERS: &[(&str, &str)] = &[];

/// The spoken versions held to the generated ones, beside the events.
#[cfg(test)]
mod spoken {
    use super::*;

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
