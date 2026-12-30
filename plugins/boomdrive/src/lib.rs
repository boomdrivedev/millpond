//! Millpond's Boomdrive plugin: the packages of its kinds, which flume reads
//! from the plugin's kinds folder by the source `millpond`. It holds the kind
//! `millpond/curate`, whose one agent sorts a drive's inbox into one file and
//! whose program hands that file to `millpond curate`.
//!
//! No test reads a prompt (no-task-reads-markdown). Each example in a prompt
//! equals its file in `tests/examples/`, which a test of the crate `millpond`
//! reads as `millpond curate` reads a sort's file. So whoever changes one of
//! the two changes the other in the same commit.

use std::path::{Path, PathBuf};

/// The plugin's kinds folder, which holds a package for each kind's version,
/// `<kind>@<version>`.
pub fn kinds() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("flume/kinds")
}
