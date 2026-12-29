//! The drive that a read, or a curation run's file, takes. It asks for a drive that this host
//! keeps: one that has a store here, else one that a `host.toml` of the
//! host lists, by its id or its name, as weir reads those files
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml). Any
//! other is refused with the list of the host's drives. The check opens
//! nothing and makes nothing, since weir's opening of a store makes the
//! store's folder.

use std::io;

use weir_attach::{DriveAsk, DriveError, KeptDrive};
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
    /// otherwise, with the host's drives. A text that is not of an id's
    /// form is only ever a name, and no path is made from it.
    pub fn kept(&self, asked: &str) -> Result<Kept, String> {
        if let Ok(drive) = DriveId::new(asked) {
            if self.stored(&drive)? {
                return Ok(Kept {
                    drive,
                    stored: true,
                });
            }
        }
        let host = self.accounts.drives().map_err(|error| error.to_string())?;
        // weir gives a drive that no file lists as an id with `kept` none,
        // or as `NotADrive` where the text is not of an id's form.
        let taken = match host.take_drive(&DriveAsk {
            named: Some(asked),
            ..DriveAsk::default()
        }) {
            Ok(taken) if taken.kept.is_some() => taken,
            Ok(_) | Err(DriveError::NotADrive { .. }) => return Err(refusal(asked, &host.drives)),
            Err(error) => return Err(error.to_string()),
        };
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
fn refusal(asked: &str, drives: &[KeptDrive]) -> String {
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
        "this host keeps no drive `{asked}`: it has no store here, and no host.toml of the host lists it. {list}"
    )
}

#[cfg(test)]
mod tests {
    use weir_attach::HOST_TOML;

    use super::*;
    use crate::store::drive::{local, LOCAL};
    use crate::store::open::tests::{attach_named, own};
    use crate::store::open::STORE;
    use crate::store::Scratch;

    fn drive(id: &str) -> DriveId {
        DriveId::new(id).unwrap()
    }

    /// A host with no store, whose account lists `d1` named `work` and `d3`
    /// named `Boomdrive Ops`, and whose own file lists `d2` with no name.
    fn listing() -> Scratch {
        let scratch = Scratch::new();
        let accounts = scratch.stores.accounts.folder();
        attach_named(
            accounts,
            "acc-a",
            &[("d1", Some("work")), ("d3", Some("Boomdrive Ops"))],
            &[STORE],
        );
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

    /// The refusal is one, whether or not the text is of an id's form, and
    /// a read takes each name and each id that it lists.
    #[test]
    fn an_unlisted_drive_is_refused_with_the_hosts_drives() {
        let scratch = listing();
        for asked in ["wrok", "my drive", "../d1", "über"] {
            assert_eq!(
                scratch.stores.kept(asked).unwrap_err(),
                format!(
                    "this host keeps no drive `{asked}`: it has no store here, and no host.toml \
                     of the host lists it. The host's drives: work (d1), Boomdrive Ops (d3), d2"
                )
            );
        }
        for (listed, id) in [
            ("work", "d1"),
            ("d1", "d1"),
            ("Boomdrive Ops", "d3"),
            ("d3", "d3"),
            ("d2", "d2"),
        ] {
            assert_eq!(scratch.stores.kept(listed).unwrap().drive, drive(id));
        }
        assert_no_state(&scratch);
    }

    /// A text that is not of an id's form reaches no folder, also where a
    /// path made from it would name one.
    #[test]
    fn a_text_of_no_ids_form_is_never_a_path() {
        let scratch = listing();
        std::fs::create_dir_all(scratch.stores.state.join("stores/millpond_my drive")).unwrap();
        let why = scratch.stores.kept("my drive").unwrap_err();
        assert!(why.contains("keeps no drive `my drive`"), "{why}");
    }

    #[test]
    fn a_host_that_lists_no_drive_says_so() {
        let scratch = Scratch::new();
        assert_eq!(
            scratch.stores.kept(LOCAL).unwrap_err(),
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
        let kept = scratch.stores.kept("family").unwrap();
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
            let kept = scratch.stores.kept(id).unwrap();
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
        for (name, id) in [("work", "d1"), ("Boomdrive Ops", "d3")] {
            let taken = |stored| Kept {
                drive: drive(id),
                stored,
            };
            assert_eq!(scratch.stores.kept(name).unwrap(), taken(false));
            std::fs::create_dir_all(folder(&scratch.stores.state, &drive(id))).unwrap();
            assert_eq!(scratch.stores.kept(name).unwrap(), taken(true));
        }
    }

    #[test]
    fn a_name_of_two_drives_is_refused() {
        let scratch = listing();
        own(
            &scratch.dir.path().join("config"),
            "[[drives]]\nid = \"d2\"\nname = \"work\"\n",
        );
        let why = scratch.stores.kept("work").unwrap_err();
        for named in ["`work`", "`d1`", "`d2`"] {
            assert!(why.contains(named), "{why}");
        }
        assert_no_state(&scratch);
    }

    #[test]
    fn an_unlisted_drive_beside_a_broken_file_is_refused_naming_it() {
        let scratch = listing();
        let file = broken(&scratch);
        let why = scratch.stores.kept("wrok").unwrap_err();
        for named in ["`wrok`", file.as_str(), "is not TOML"] {
            assert!(why.contains(named), "{why}");
        }
        assert_eq!(scratch.stores.kept("work").unwrap().drive, drive("d1"));
        assert_no_state(&scratch);
    }

    #[test]
    fn a_drive_with_a_store_reads_beside_a_broken_file() {
        let scratch = Scratch::new();
        broken(&scratch);
        make(&scratch, &local());
        let kept = scratch.stores.kept(LOCAL).unwrap();
        assert_eq!((kept.drive.as_str(), kept.stored), ("local", true));
        scratch.stores.read_kept(&kept).unwrap();
    }
}
