//! The host's configuration: the adapters' declarations it can run, where
//! its secrets lie, and its folders for a drive under XDG's.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Deserialize;
use weir_resident::store::DriveId;

/// The variable naming the host's configuration file in place of
/// `$XDG_CONFIG_HOME/millpond/config.toml`.
pub const CONFIG: &str = "MILLPOND_CONFIG";

/// The host's configuration file, as written.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostConfig {
    /// The machine's name in pointers and settings; its short hostname
    /// where none is given.
    pub host: Option<String>,
    /// The folder holding one file per secret, named as declared.
    pub secrets: Option<PathBuf>,
    /// The adapters' declaration files this host can run, each giving an
    /// adapter's command, the schema of its configuration and the secrets
    /// it needs.
    #[serde(default)]
    pub declarations: Vec<PathBuf>,
    #[serde(default)]
    pub inbox: Vec<InboxEntry>,
}

/// One inbox this host keeps: its name, its repository, and its branch.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InboxEntry {
    pub name: String,
    /// A local repository's path, or a remote's address.
    pub repository: String,
    #[serde(default = "default_branch")]
    pub branch: String,
}

fn default_branch() -> String {
    "inbox".to_string()
}

/// One XDG base directory, or its default under `$HOME`.
pub fn xdg(variable: &str, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(fallback)
        })
}

impl HostConfig {
    /// The host's configuration, or none where the file is missing.
    pub fn load() -> Result<HostConfig, String> {
        let path = std::env::var_os(CONFIG)
            .map(PathBuf::from)
            .unwrap_or_else(|| xdg("XDG_CONFIG_HOME", ".config").join("millpond/config.toml"));
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                toml::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HostConfig::default()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    /// This machine's name: the configuration's, or its short hostname.
    pub fn machine(&self) -> Result<String, String> {
        if let Some(host) = &self.host {
            return Ok(host.clone());
        }
        let output = Command::new("hostname")
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("hostname could not be run: {error}"))?;
        let name = String::from_utf8_lossy(&output.stdout);
        let short = name.trim().split('.').next().unwrap_or_default();
        if short.is_empty() {
            return Err("hostname named no machine".into());
        }
        Ok(short.to_string())
    }
}

/// A drive's inbox as a command reaches it on this host: the drive, whose
/// store holds the inbox's records, and the host's folders for it, which
/// hold what stays on the host that took a capture or runs an adapter
/// (millponds-raw-bank-and-each-adapters-state-stay-on-their-host).
#[derive(Clone, Debug)]
pub struct Inbox {
    pub drive: DriveId,
    /// The raw bank, `$XDG_DATA_HOME/millpond/<drive>/`.
    pub bank: PathBuf,
    /// Each adapter's cursor, status and lock,
    /// `$XDG_STATE_HOME/millpond/adapters/<drive>/`, apart from the stores'
    /// folder.
    pub state: PathBuf,
}

impl Inbox {
    /// The inbox of `drive`, its folders under XDG's.
    pub fn of(drive: DriveId) -> Inbox {
        let bank = xdg("XDG_DATA_HOME", ".local/share")
            .join("millpond")
            .join(drive.as_str());
        let state = xdg("XDG_STATE_HOME", ".local/state")
            .join("millpond/adapters")
            .join(drive.as_str());
        Inbox { drive, bank, state }
    }
}
