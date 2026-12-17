//! The one decision of whether millpond's generated events are fresh: they
//! are what weir's generator writes now from `stores/millpond/` of the
//! published schemas that the devenv shell pins, the folder
//! `MILLPOND_PUBLISHED_SCHEMAS` names
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set). The task
//! `millpond:schema-generated` makes it through
//! `examples/schema-generated.rs`, and the store's unit test through this
//! file.

use std::path::{Path, PathBuf};

use weir_schema::{check, Form, Outputs};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder weir writes millpond's events into: `src/events/`.
pub fn generated() -> PathBuf {
    crate_dir().join("src/events")
}

/// The variable that names the folder of the published schemas the devenv
/// shell pins, read only in the Nix store.
pub const PUBLISHED: &str = "MILLPOND_PUBLISHED_SCHEMAS";

/// The store's schema, `stores/millpond/` of the pinned published copy,
/// with `marks.json` beside its versions. It is refused, naming the
/// variable, where `MILLPOND_PUBLISHED_SCHEMAS` is unset or empty, as it
/// is outside the devenv shell.
pub fn schema() -> Result<PathBuf, String> {
    match std::env::var_os(PUBLISHED) {
        Some(folder) if !folder.is_empty() => Ok(PathBuf::from(folder).join("stores/millpond")),
        _ => Err(format!(
            "{PUBLISHED} is unset: it names the published schemas the devenv shell pins, so run this in `devenv shell`"
        )),
    }
}

/// Each file of the folder `rust` that differs from what weir writes from
/// `schema`, is missing, or names no version, by its path, with how. weir
/// writes the Rust in memory and compares, so the check writes nothing and
/// needs no network, no `weir` binary and no Node. It is an error where
/// weir cannot read or refuses the schema.
pub fn differences(schema: &Path, rust: &Path) -> Result<Vec<String>, String> {
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    };
    check(schema, &outputs)
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}
