//! The drive that a read takes. A read asks for a drive that this host
//! keeps: one that has a store here, else one that a `host.toml` of the
//! host lists, by its id or its name, as weir reads those files
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml). Any
//! other is refused with the list of the host's drives. The check opens
//! nothing and makes nothing, since weir's opening of a store makes the
//! store's folder.

use std::io;

use weir_attach::{DriveAsk, KeptDrive};
use weir_resident::store::DriveId;

use super::open::{folder, Stores};
use super::read::{self, Read};

/// The drive that a read takes, and whether this host keeps its store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub drive: DriveId,
    pub stored: bool,
}

impl Stores {
    /// The drive that a read of `asked` takes: `asked` itself where this
    /// host has a store of it, whatever the `host.toml` files hold; else
    /// the drive that they list by that id, else by that name. Refused
    /// otherwise, with the host's drives.
    pub fn kept(&self, asked: &DriveId) -> Result<Kept, String> {
        if self.stored(asked)? {
            return Ok(Kept {
                drive: asked.clone(),
                stored: true,
            });
        }
        let host = self.accounts.drives().map_err(|error| error.to_string())?;
        let taken = host
            .take_drive(&DriveAsk {
                named: Some(asked.as_str()),
                ..DriveAsk::default()
            })
            .map_err(|error| error.to_string())?;
        if taken.kept.is_none() {
            return Err(refusal(asked, &host.drives));
        }
        let drive = DriveId::new(&taken.id).map_err(|error| error.to_string())?;
        let stored = self.stored(&drive)?;
        Ok(Kept { drive, stored })
    }

    /// The inbox and the settings of the drive `kept`: its store's, or
    /// those of a store with no event where this host keeps none, which
    /// opens nothing.
    pub fn read_kept(&self, kept: &Kept) -> Result<Read, String> {
        if kept.stored {
            self.read(&kept.drive)
        } else {
            read::lay(&[])
        }
    }

    /// Whether this host has a store of `drive`: whether the store's folder
    /// is there.
    fn stored(&self, drive: &DriveId) -> Result<bool, String> {
        let folder = folder(&self.state, drive);
        match std::fs::metadata(&folder) {
            Ok(found) => Ok(found.is_dir()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(format!("{} cannot be read: {error}", folder.display())),
        }
    }
}

/// Why a read of `asked` is refused, on a host whose `host.toml` files list
/// `drives`.
fn refusal(asked: &DriveId, drives: &[KeptDrive]) -> String {
    let listed: Vec<String> = drives
        .iter()
        .map(|drive| match &drive.name {
            Some(name) => format!("{name} ({})", drive.id),
            None => drive.id.clone(),
        })
        .collect();
    let list = if listed.is_empty() {
        "No host.toml of the host lists a drive.".to_string()
    } else {
        format!("The host's drives: {}", listed.join(", "))
    };
    format!(
        "this host keeps no drive `{}`: it has no store here, and no host.toml of the host lists it. {list}",
        asked.as_str()
    )
}

#[cfg(test)]
mod tests {
    use weir_attach::HOST_TOML;

    use super::*;
    use crate::store::drive::local;
    use crate::store::open::tests::{attach_named, own};
    use crate::store::open::STORE;
    use crate::store::Scratch;

    fn drive(id: &str) -> DriveId {
        DriveId::new(id).unwrap()
    }

    /// A host with no store, whose account lists `d1` named `work` and
    /// whose own file lists `d2` with no name.
    fn listing() -> Scratch {
        let scratch = Scratch::new();
        let accounts = scratch.stores.accounts.folder();
        attach_named(accounts, "acc-a", &[("d1", Some("work"))], &[STORE]);
        own(
            &scratch.dir.path().join("config"),
            "[[drives]]\nid = \"d2\"\n",
        );
        scratch
    }

    /// Breaks the `host.toml` of the account `acc-0`, and gives its path.
    fn broken(scratch: &Scratch) -> String {
        let folder = scratch.stores.accounts.folder().join("acc-0");
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(HOST_TOML);
        std::fs::write(&file, "not toml [").unwrap();
        file.display().to_string()
    }

    /// Makes the store of `drive`, with no event.
    fn make(scratch: &Scratch, drive: &DriveId) {
        scratch.stores.hold(drive).unwrap().shut();
    }

    fn assert_no_state(scratch: &Scratch) {
        assert!(!scratch.stores.state.exists(), "the read made a folder");
    }

    #[test]
    fn an_unlisted_drive_is_refused_with_the_hosts_drives() {
        let scratch = listing();
        assert_eq!(
            scratch.stores.kept(&drive("wrok")).unwrap_err(),
            "this host keeps no drive `wrok`: it has no store here, and no host.toml of the \
             host lists it. The host's drives: work (d1), d2"
        );
        assert_no_state(&scratch);
    }

    #[test]
    fn a_host_that_lists_no_drive_says_so() {
        let scratch = Scratch::new();
        assert_eq!(
            scratch.stores.kept(&local()).unwrap_err(),
            "this host keeps no drive `local`: it has no store here, and no host.toml of the \
             host lists it. No host.toml of the host lists a drive."
        );
        assert_no_state(&scratch);
    }

    #[test]
    fn a_drive_with_a_store_is_kept_unlisted() {
        let scratch = listing();
        let family = drive("family");
        make(&scratch, &family);
        let kept = scratch.stores.kept(&family).unwrap();
        assert_eq!(
            kept,
            Kept {
                drive: family,
                stored: true
            }
        );
        scratch.stores.read_kept(&kept).unwrap();
    }

    #[test]
    fn a_listed_drive_with_no_store_reads_as_empty() {
        let scratch = listing();
        for id in ["d1", "d2"] {
            let kept = scratch.stores.kept(&drive(id)).unwrap();
            assert_eq!(
                kept,
                Kept {
                    drive: drive(id),
                    stored: false
                }
            );
            let read = scratch.stores.read_kept(&kept).unwrap();
            assert!(read.inbox.files().is_empty());
            assert!(read.settings.is_none());
            assert!(read.offers.is_empty());
            assert!(read.passed_over.is_empty());
        }
        assert_no_state(&scratch);
    }

    /// A name takes the listed drive's id, with its store where one is
    /// here.
    #[test]
    fn a_drive_is_taken_by_its_name() {
        let scratch = listing();
        let kept = scratch.stores.kept(&drive("work")).unwrap();
        assert_eq!((kept.drive.as_str(), kept.stored), ("d1", false));
        assert_no_state(&scratch);
        std::fs::create_dir_all(folder(&scratch.stores.state, &drive("d1"))).unwrap();
        let kept = scratch.stores.kept(&drive("work")).unwrap();
        assert_eq!((kept.drive.as_str(), kept.stored), ("d1", true));
    }

    #[test]
    fn a_name_of_two_drives_is_refused() {
        let scratch = listing();
        own(
            &scratch.dir.path().join("config"),
            "[[drives]]\nid = \"d2\"\nname = \"work\"\n",
        );
        let why = scratch.stores.kept(&drive("work")).unwrap_err();
        for named in ["`work`", "`d1`", "`d2`"] {
            assert!(why.contains(named), "{why}");
        }
        assert_no_state(&scratch);
    }

    #[test]
    fn an_unlisted_drive_beside_a_broken_file_is_refused_naming_it() {
        let scratch = listing();
        let file = broken(&scratch);
        let why = scratch.stores.kept(&drive("wrok")).unwrap_err();
        for named in ["`wrok`", file.as_str(), "is not TOML"] {
            assert!(why.contains(named), "{why}");
        }
        assert_eq!(
            scratch.stores.kept(&drive("work")).unwrap().drive,
            drive("d1")
        );
        assert_no_state(&scratch);
    }

    #[test]
    fn a_drive_with_a_store_reads_beside_a_broken_file() {
        let scratch = Scratch::new();
        broken(&scratch);
        make(&scratch, &local());
        let kept = scratch.stores.kept(&local()).unwrap();
        assert_eq!((kept.drive.as_str(), kept.stored), ("local", true));
        scratch.stores.read_kept(&kept).unwrap();
    }
}
