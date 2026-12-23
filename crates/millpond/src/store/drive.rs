//! The drive a command reaches: `--drive`, else `MILLPOND_DRIVE`, else
//! `local`, as boom and timber take theirs
//! (millpond-takes-its-drive-from-drive-millpond-drive-or-local).

use weir_resident::store::DriveId;

/// The drive whose store never syncs, and the one a command reaches where
/// it names none: millpond's own, since weir names no drive `local`.
pub const LOCAL: &str = "local";

/// The variable that names a command's drive where `--drive` does not.
pub const MILLPOND_DRIVE: &str = "MILLPOND_DRIVE";

/// The text that names a command's drive: `named`, its `--drive`, else
/// `variable`, `MILLPOND_DRIVE`, else `local`, each empty one passed over.
fn text<'a>(named: Option<&'a str>, variable: Option<&'a str>) -> &'a str {
    named
        .filter(|drive| !drive.is_empty())
        .or(variable.filter(|drive| !drive.is_empty()))
        .unwrap_or(LOCAL)
}

/// The drive a write names: [`text`] as a drive's id. A drive that is not
/// letters, digits, `-` and `_` is refused naming it, before anything is
/// read.
pub fn drive(named: Option<&str>, variable: Option<&str>) -> Result<DriveId, String> {
    DriveId::new(text(named, variable)).map_err(|error| error.to_string())
}

/// The drive a write names with `named`, its `--drive`, else
/// `MILLPOND_DRIVE` as this process's environment sets it, else `local`.
pub fn command_drive(named: Option<&str>) -> Result<DriveId, String> {
    drive(named, std::env::var(MILLPOND_DRIVE).ok().as_deref())
}

/// The text a read names its drive with, from the same places as
/// [`command_drive`]. It is a drive's id or its name, so any text is given
/// as it is, for [`Stores::kept`](super::open::Stores::kept) to take.
pub fn read_drive(named: Option<&str>) -> String {
    text(named, std::env::var(MILLPOND_DRIVE).ok().as_deref()).to_string()
}

/// The drive `local`.
pub fn local() -> DriveId {
    DriveId::new(LOCAL).expect("local is a drive")
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    /// One case of `wrong/drive/`: the drive `--drive` names and the one
    /// `MILLPOND_DRIVE` names, each where the case gives it.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Case {
        named: Option<String>,
        variable: Option<String>,
    }

    /// Each case of `wrong/drive/`, one for each kind of answer and of
    /// refusal, its answer compared with its snapshot
    /// (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_drive_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/drive/*.toml", |path| {
                let text = std::fs::read_to_string(path).unwrap();
                let case: Case = toml::from_str(&text).unwrap();
                let answer = match drive(case.named.as_deref(), case.variable.as_deref()) {
                    Ok(drive) => format!("drive: {}", drive.as_str()),
                    Err(why) => format!("refused: {why}"),
                };
                insta::assert_snapshot!(answer);
            });
        });
    }

    #[test]
    fn the_drive_local_is_local() {
        assert_eq!(local().as_str(), LOCAL);
        assert_eq!(LOCAL, "local");
    }
}
