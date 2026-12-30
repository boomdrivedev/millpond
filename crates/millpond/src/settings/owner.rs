//! The owner who signs a save: the key that timber says signs on this
//! computer, and whose key it is by the host's copy of the account's ledger
//! (a-person-names-their-key-once-and-timber-asks-for-it,
//! timbers-key-store-decides-which-key-signs). millpond keeps no key and no
//! name of one.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use weir_ledger::{At, Held, Ledger};
use weir_sign::{Key, PublicKey};

use super::act::Holders;

/// The variable naming the program run in place of `timber`.
pub const TIMBER: &str = "MILLPOND_TIMBER";

/// What the person does where timber names no key.
const NAME_ONE: &str = "name your key's file with `--key <file>`";

/// The key that signs, and the name that shows it to the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub key: Key,
    pub name: String,
}

impl Named {
    /// The key of the file `path`, shown by the file's name.
    pub fn file(path: &Path) -> Named {
        let name = path.file_name().unwrap_or(path.as_os_str());
        Named {
            key: Key::at(path),
            name: name.to_string_lossy().into_owned(),
        }
    }
}

/// The timber that this host runs: the program that [`TIMBER`] names, else
/// `timber` of `PATH`.
pub fn timber() -> OsString {
    std::env::var_os(TIMBER)
        .filter(|named| !named.is_empty())
        .unwrap_or_else(|| "timber".into())
}

/// The key that `timber` says signs for the person on this computer.
pub fn asked(timber: &OsString) -> Result<Named, String> {
    let output = Command::new(timber)
        .args(["keys", "signing", "--json"])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| {
            format!("timber, which knows which key is yours, could not be run: {error}: {NAME_ONE}")
        })?;
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    named(&answer).ok_or_else(|| {
        let why = match answer["error"]["message"].as_str() {
            Some(message) => message.to_string(),
            None => String::from_utf8_lossy(&output.stderr).trim().to_string(),
        };
        format!("timber names no key that signs for you on this computer: {why}: {NAME_ONE}")
    })
}

/// The key in timber's answer: the object with the key's `file`, which lies
/// at the top of the answer or in one of its members.
fn named(answer: &Value) -> Option<Named> {
    let members = answer.as_object()?;
    let Some(file) = members.get("file").and_then(Value::as_str) else {
        return members.values().find_map(named);
    };
    let text = |member: &str| {
        members
            .get(member)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    };
    let mut named = Named::file(Path::new(file));
    named.key.askpass = text("askpass").map(PathBuf::from);
    if let Some(name) = text("name") {
        named.name = name.to_string();
    }
    Some(named)
}

impl Holders for Ledger {
    fn holder(&self, key: &PublicKey) -> Result<Option<Held>, String> {
        Ledger::holder(self, key, At::Head)
            .map(|answer| answer.value)
            .map_err(|behind| behind.to_string())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::boom::tests::script;

    /// timber's answer, with its members at the top or in one member, and
    /// where it names no key (inbox-settings, "timber names the key").
    #[test]
    fn timber_names_the_key_or_says_why_it_names_none() {
        let dir = tempfile::tempdir().unwrap();
        let key =
            json!({"name": "my key", "file": "/keys/a", "touch": true, "askpass": "/bin/ask"});
        for answer in [key.clone(), json!({"answer": "ok", "value": key})] {
            let timber = script(dir.path(), "timber", &format!("echo '{answer}'"));
            let named = asked(&timber.into()).unwrap();
            assert_eq!(named.name, "my key");
            assert_eq!(named.key.path, Path::new("/keys/a"));
            assert_eq!(named.key.askpass.as_deref(), Some(Path::new("/bin/ask")));
        }
        let none = r#"echo '{"error": {"message": "it holds no key"}, "version": 1}'; exit 1"#;
        let refused = asked(&script(dir.path(), "timber", none).into()).unwrap_err();
        for word in ["it holds no key", "--key"] {
            assert!(refused.contains(word), "{refused}");
        }
        let refused = asked(&dir.path().join("nowhere").into()).unwrap_err();
        assert!(refused.contains("--key"), "{refused}");
    }
}
