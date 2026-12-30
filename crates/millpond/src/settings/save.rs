//! `millpond settings --set`: a drive with no account takes the settings
//! unsigned, and a drive of an account only with its owner's touch
//! (millponds-settings-are-the-newest-settingsset-of-its-store).
//!
//! A signed save goes to the cloud from a copy of the store in a folder of its
//! own, which is removed after it. LiveStore takes no event back, so a save
//! that the cloud refused would stay in this computer's copy for good and hold
//! back every later event of its inbox. From the folder of its own it reaches
//! this computer's copy only as an event that the cloud took. That copy holds
//! no event of this computer that waits, so the owner signs only a head that
//! the cloud confirmed.
//!
//! No store is open while the owner's key waits for its touch
//! (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).

use std::path::Path;

use serde_json::Value;
use tokio::time::Instant;
use weir_ledger::{Held as KeyHeld, Principal};
use weir_resident::ledger_head::HeadAt;
use weir_resident::store::{DriveId, OpenStore};
use weir_resident::sync::Backend;
use weir_sign::{check_key_type, fingerprint, Keys, Signer, Touch};

use super::act::{id, saves, signed_part, Base, Holders, NAMESPACE};
use super::owner::Named;
use super::{answer, record, Settings};
use crate::events::{v1, Event};
use crate::store::hold::hold;
use crate::store::open::{self, Stores};
use crate::store::read::Recorded;
use crate::store::synced::Synced;
use crate::store::write::{self, LOOK, PUSH_WAIT};

/// How the owner signs: which key is theirs, the program that signs with it,
/// and whose key each key is. Each is asked only for a drive of an account.
pub struct Owner<'a> {
    pub named: &'a dyn Fn() -> Result<Named, String>,
    pub keys: &'a dyn Keys,
    pub holders: &'a dyn Fn() -> Result<Box<dyn Holders>, String>,
}

/// A save to make: the drive, the settings' text whole, and the host and the
/// time that it names.
#[derive(Clone, Copy)]
pub struct Save<'a> {
    pub drive: &'a DriveId,
    pub text: &'a str,
    pub host: &'a str,
    pub at: &'a str,
}

/// Saves the settings, and answers them as [`answer`] does. Settings that do
/// not read save nothing.
pub fn save(stores: &Stores, save: Save<'_>, owner: &Owner<'_>) -> Result<Value, String> {
    Settings::read(Some(save.text))?;
    // A file that does not read may be the one that names the drive's account.
    let drives = stores.accounts.drives().map_err(|why| why.to_string())?;
    if stores.accounts.naming(save.drive).is_some() {
        return signed(stores, save, owner);
    }
    let kept = |kept: &weir_attach::KeptDrive| kept.id == save.drive.as_str();
    if let Some(unread) = drives.unread.first() {
        if save.drive.as_str() != crate::store::drive::LOCAL && !drives.drives.iter().any(kept) {
            return Err(format!(
                "whether an account holds the drive {} is not known: {unread}",
                save.drive.as_str()
            ));
        }
    }
    let held = stores.hold(save.drive)?;
    let answer = record(&held, save.drive.as_str(), save.text, save.host, save.at);
    held.shut();
    answer
}

/// Saves the settings of a drive that an account holds.
fn signed(stores: &Stores, save: Save<'_>, owner: &Owner<'_>) -> Result<Value, String> {
    let named = (owner.named)()?;
    let signer = owner
        .keys
        .signer(&named.key)
        .map_err(|why| why.to_string())?;
    if check_key_type(signer.public_key()) != Ok(Touch::Yes) {
        return Err(format!(
            "the key {} signs with no touch, and an owner saves the settings with a touch: name a \
             security key with `--key <file>`",
            named.name
        ));
    }
    let holders = (owner.holders)()?;
    let member = member(&*signer, &named, &*holders)?;

    let folder = tempfile::tempdir()
        .map_err(|error| format!("a folder for the save could not be made: {error}"))?;
    let base = |copy: &OpenStore| {
        let (acts, head) = confirmed(copy)?;
        Base::signed(&acts, head, &member, &*holders)
    };
    let copy = Copy::open(stores, folder.path(), save.drive)?;
    let over = base(&copy.store);
    copy.shut();
    let over = over?;
    if over.read_up_to.size == 0 {
        return Err(format!(
            "the inbox of the drive {} holds nothing yet, and settings signed over an empty inbox \
             could be saved again by anyone in another one: capture something first, then save the \
             settings",
            save.drive.as_str()
        ));
    }

    let mut act = over.act(save.drive.as_str(), save.text, save.host, save.at);
    let part = signed_part(&Event::SettingsSet(act.clone()).args());
    signer.tell(&format!(
        "Touch your security key to save the settings of the drive {}.\n{} · security key\n",
        save.drive.as_str(),
        named.name
    ));
    let signature = signer
        .sign(NAMESPACE, &part)
        .map_err(|why| format!("the settings are not saved: {why}"))?;
    act.signature = Some(signature);

    let copy = Copy::open(stores, folder.path(), save.drive)?;
    let taken = base(&copy.store).and_then(|now| {
        if (&now.replaces, &now.signers_last_act) != (&over.replaces, &over.signers_last_act) {
            return Err(
                "the settings are not saved: others were saved while your key signed. Read them \
                 with `millpond settings`, then save yours again"
                    .to_string(),
            );
        }
        stores.block_on(sent(&copy.store, act))
    });
    copy.shut();
    taken?;

    let recorded = Recorded {
        text: save.text.to_string(),
        host: save.host.to_string(),
        at: save.at.to_string(),
    };
    let mut said = answer(save.drive.as_str(), Some(&recorded));
    // The save stands. This computer's own copy follows, or the answer says
    // why it does not yet.
    let followed = stores.hold(save.drive).and_then(|held| {
        let followed = held.caught_up(stores.pull_wait());
        held.shut();
        followed
    });
    if let Err(why) = followed {
        said["behind"] = Value::String(why);
    }
    Ok(said)
}

/// The member whose key `signer` signs with, by the account's ledger.
fn member(signer: &dyn Signer, named: &Named, holders: &dyn Holders) -> Result<Principal, String> {
    let key = signer.public_key();
    let why = match holders.holder(key)? {
        Some(KeyHeld {
            revoked: Some(_), ..
        }) => "is revoked in the account's ledger",
        Some(KeyHeld {
            principal: principal @ Principal::Member(_),
            ..
        }) => return Ok(principal),
        Some(_) => "is no person's in the account's ledger",
        None => "is not in the account's ledger, as this computer has it",
    };
    Err(format!(
        "the settings are not saved: the key {}, {}, {why}",
        named.name,
        fingerprint(key)
    ))
}

/// The store's rows that the cloud confirmed, with its head there. The copy
/// has caught up.
fn confirmed(copy: &OpenStore) -> Result<(Vec<(u64, String, Value)>, HeadAt), String> {
    let head = copy.head().map_err(|why| why.to_string())?;
    let mut acts = open::acts(copy)?;
    acts.retain(|(number, ..)| *number <= head.size);
    Ok((acts, head))
}

/// Commits `act` to `copy` and waits until the cloud took it.
async fn sent(copy: &OpenStore, act: v1::SettingsSet) -> Result<(), String> {
    let event = Event::SettingsSet(act);
    let own = id(&event.args());
    write::commit(copy, event)
        .await
        .map_err(|why| format!("the settings are not saved: {why}"))?;
    let until = Instant::now() + PUSH_WAIT;
    loop {
        let sync = Synced::of(copy);
        if let Some(refusal) = sync.push_refusal() {
            return Err(format!(
                "the settings are not saved: the cloud refused them: {}",
                refusal.reason
            ));
        }
        if sync.waiting() == 0 {
            let (acts, head) = confirmed(copy)?;
            if saves(&acts, head.size).iter().any(|args| id(args) == own) {
                return Ok(());
            }
        }
        if Instant::now() >= until {
            return Err(format!(
                "the cloud did not say within {} seconds whether it took the settings: `millpond \
                 settings` shows whether they stand",
                PUSH_WAIT.as_secs()
            ));
        }
        tokio::time::sleep(LOOK).await;
    }
}

/// A copy of the drive's store in a folder of its own, caught up with the
/// cloud.
struct Copy<'a> {
    stores: &'a Stores,
    store: OpenStore,
}

impl<'a> Copy<'a> {
    fn open(stores: &'a Stores, folder: &Path, drive: &DriveId) -> Result<Copy<'a>, String> {
        let store = stores.block_on(hold(
            folder,
            drive,
            stores.accounts.attached(drive),
            stores.spoken(),
            stores.tasks(),
            stores.stop(),
        ))?;
        let copy = Copy { stores, store };
        if *copy.store.backend() == Backend::None {
            copy.shut();
            return Err(format!(
                "the account of the drive {} keeps no store of millpond's for it, so its settings \
                 cannot be saved",
                drive.as_str()
            ));
        }
        let caught_up = stores.block_on(copy.store.caught_up(stores.pull_wait()));
        if let Err(behind) = caught_up {
            copy.shut();
            return Err(format!("the settings are not saved: {behind}"));
        }
        Ok(copy)
    }

    /// Shuts the copy. Its folder is its own, so a lock that is left on it
    /// holds nobody.
    fn shut(self) {
        let _ = self.stores.block_on(self.store.shut());
    }
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::Cloud;
    use weir_sign::soft::{Made, SoftKey};
    use weir_sign::{verify, Key, PublicKey, SignError};

    use super::*;
    use crate::store::fixture::palette_offer;
    use crate::store::open::tests::attach_at;
    use crate::store::open::STORE;
    use crate::store::Scratch;
    use crate::tick::tests::{Door, REFUSED};

    const AT: &str = "2026-12-30T09:00:00Z";

    /// The members of the tests' ledger: each key with whose it is, and the
    /// entry of its revocation where it has one.
    #[derive(Clone)]
    struct Members(Vec<(SoftKey, &'static str, Option<u64>)>);

    impl Holders for Members {
        fn holder(&self, key: &PublicKey) -> Result<Option<KeyHeld>, String> {
            let mut held = self.0.iter();
            let held = held.find(|(soft, ..)| soft.public_key().key_data() == key.key_data());
            Ok(held.map(|(_, member, revoked)| KeyHeld {
                principal: Principal::Member(member.to_string()),
                registered: 1,
                revoked: *revoked,
                forbidden: false,
            }))
        }
    }

    /// An owner's key made in software, and what happens while it signs.
    struct Soft<'a> {
        key: SoftKey,
        public: PublicKey,
        meanwhile: &'a dyn Fn(),
    }

    impl Keys for Soft<'_> {
        fn signer(&self, _: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
            Ok(Box::new(Soft {
                key: self.key,
                public: self.public.clone(),
                meanwhile: self.meanwhile,
            }))
        }
    }

    impl Signer for Soft<'_> {
        fn public_key(&self) -> &PublicKey {
            &self.public
        }

        fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
            (self.meanwhile)();
            Ok(self.key.sign(namespace, act))
        }
    }

    fn drive() -> DriveId {
        DriveId::new("d1").unwrap()
    }

    /// A computer whose drive `d1` syncs with `cloud` at `origin`.
    fn computer(cloud: &Cloud, origin: &str, mut scratch: Scratch) -> Scratch {
        let folder = scratch.stores.accounts.folder().to_path_buf();
        attach_at(origin, &folder, "acc-a", &[("d1", None)], &[STORE]);
        let tokens = cloud.attached(scratch.dir.path(), "acc-a").tokens;
        scratch.stores.accounts = scratch.stores.accounts.clone().given(tokens);
        scratch
    }

    /// Saves `text` signed by `key`, with `meanwhile` while it signs.
    fn saved(
        stores: &Stores,
        members: &Members,
        key: SoftKey,
        text: &str,
        meanwhile: &dyn Fn(),
    ) -> Result<Value, String> {
        let keys = Soft {
            key,
            public: key.public_key(),
            meanwhile,
        };
        let owner = Owner {
            named: &|| Ok(Named::file(Path::new("/keys/owner"))),
            keys: &keys,
            holders: &|| Ok(Box::new(members.clone())),
        };
        let drive = drive();
        let made = Save {
            drive: &drive,
            text,
            host: "altair",
            at: AT,
        };
        save(stores, made, &owner)
    }

    /// The arguments of each save that this computer's own copy holds, and how
    /// many of its events wait on the cloud.
    fn own_copy(stores: &Stores) -> (Vec<Value>, usize) {
        let held = stores.hold(&drive()).unwrap();
        held.caught_up(stores.pull_wait()).unwrap();
        let acts = held.acts().unwrap();
        let waiting = held.sync().unwrap().waiting();
        held.shut();
        (
            saves(&acts, u64::MAX).into_iter().cloned().collect(),
            waiting,
        )
    }

    /// Two saves by two keys of one owner: each signature holds, and the
    /// second names the first as what it replaces and as its signer's own last
    /// act (inbox-settings, "An owner's second key").
    #[test]
    fn a_save_is_signed_and_names_the_owners_last_by_any_key() {
        let scratch = Scratch::new();
        let cloud = scratch.stores.block_on(Cloud::serve());
        let scratch = computer(&cloud, &cloud.origin, scratch);
        let (name, args) = palette_offer();
        cloud.write(&name, args);
        let first = SoftKey::new(Made::Ed25519Sk, 1);
        let second = SoftKey::new(Made::EcdsaSk, 2);
        let members = Members(vec![(first, "mbr-a", None), (second, "mbr-a", None)]);

        let answer = saved(&scratch.stores, &members, first, "limit = 4096\n", &|| {}).unwrap();
        assert_eq!(answer["recorded"]["text"], "limit = 4096\n");
        assert_eq!(answer.get("behind"), None);
        saved(&scratch.stores, &members, second, "limit = 2048\n", &|| {}).unwrap();

        let (acts, waiting) = own_copy(&scratch.stores);
        assert_eq!((acts.len(), waiting), (2, 0));
        for (args, key) in acts.iter().zip([first, second]) {
            let signature = args["signature"].as_str().unwrap();
            verify(NAMESPACE, &key.public_key(), &signed_part(args), signature).unwrap();
            assert_eq!(args["drive"], "d1");
        }
        assert_eq!(acts[0]["replaces"], Value::Null);
        assert_eq!(acts[0]["signers_last_act"], Value::Null);
        assert_eq!(acts[0]["read_up_to"]["number"], 1);
        assert_eq!(acts[1]["replaces"], id(&acts[0]));
        assert_eq!(acts[1]["signers_last_act"], id(&acts[0]));
        assert_eq!(acts[1]["read_up_to"]["head"], cloud.root_at(2).to_string());
    }

    /// A save after another owner's names that one as replaced, and none as
    /// its signer's own.
    #[test]
    fn a_save_after_another_owners_names_no_act_of_its_signer() {
        let scratch = Scratch::new();
        let cloud = scratch.stores.block_on(Cloud::serve());
        let scratch = computer(&cloud, &cloud.origin, scratch);
        let (name, args) = palette_offer();
        cloud.write(&name, args);
        let one = SoftKey::new(Made::Ed25519Sk, 1);
        let other = SoftKey::new(Made::Ed25519Sk, 2);
        let members = Members(vec![(one, "mbr-a", None), (other, "mbr-b", None)]);
        saved(&scratch.stores, &members, one, "limit = 4096\n", &|| {}).unwrap();
        saved(&scratch.stores, &members, other, "limit = 2048\n", &|| {}).unwrap();
        let (acts, _) = own_copy(&scratch.stores);
        assert_eq!(acts[1]["replaces"], id(&acts[0]));
        assert_eq!(acts[1]["signers_last_act"], Value::Null);
    }

    /// The cloud refuses the save: the person reads why, and this computer's
    /// copy holds no save and nothing that waits (inbox-settings, "The cloud
    /// refuses a save").
    #[test]
    fn a_save_that_the_cloud_refuses_is_not_kept() {
        let scratch = Scratch::new();
        let cloud = scratch.stores.block_on(Cloud::serve());
        let door = scratch.stores.block_on(Door::before(&cloud));
        let scratch = computer(&cloud, &door.origin, scratch);
        let (name, args) = palette_offer();
        cloud.write(&name, args);
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        let members = Members(vec![(key, "mbr-a", None)]);
        let why = saved(&scratch.stores, &members, key, "limit = 4096\n", &|| {}).unwrap_err();
        assert!(why.contains("not saved") && why.contains(REFUSED), "{why}");
        assert_eq!(own_copy(&scratch.stores), (Vec::new(), 0));
    }

    /// Another save lands while the key waits for its touch: this one is not
    /// sent (inbox-settings, "Another save meanwhile").
    #[test]
    fn a_save_over_settings_that_changed_meanwhile_is_not_sent() {
        let scratch = Scratch::new();
        let cloud = scratch.stores.block_on(Cloud::serve());
        let scratch = computer(&cloud, &cloud.origin, scratch);
        let (name, args) = palette_offer();
        cloud.write(&name, args);
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        let members = Members(vec![(key, "mbr-a", None)]);
        let (name, other) = crate::store::fixture::settings_set("limit = 1024\n", "vega", AT);
        let meanwhile = || {
            cloud.write(&name, other.clone());
        };
        let text = "limit = 4096\n";
        let why = saved(&scratch.stores, &members, key, text, &meanwhile).unwrap_err();
        assert!(why.contains("while your key signed"), "{why}");
        let (acts, _) = own_copy(&scratch.stores);
        assert_eq!(acts, [other]);
    }

    /// Each save that is refused before the key signs, and writes nothing
    /// (inbox-settings, "Who signs a save").
    #[test]
    fn a_save_that_no_owners_touch_can_sign_asks_for_none() {
        let sk = SoftKey::new(Made::Ed25519Sk, 1);
        let plain = SoftKey::new(Made::Plain, 1);
        for (key, members, events, word) in [
            (plain, vec![(plain, "mbr-a", None)], 1, "with no touch"),
            (sk, vec![], 1, "is not in the account's ledger"),
            (sk, vec![(sk, "mbr-a", Some(3))], 1, "is revoked"),
            (sk, vec![(sk, "mbr-a", None)], 0, "holds nothing yet"),
        ] {
            let scratch = Scratch::new();
            let cloud = scratch.stores.block_on(Cloud::serve());
            let scratch = computer(&cloud, &cloud.origin, scratch);
            for _ in 0..events {
                let (name, args) = palette_offer();
                cloud.write(&name, args);
            }
            let asked = std::cell::Cell::new(false);
            let touch = || asked.set(true);
            let text = "limit = 4096\n";
            let why = saved(&scratch.stores, &Members(members), key, text, &touch).unwrap_err();
            assert!(why.contains(word), "{why}");
            assert!(!asked.get(), "the key was asked: {word}");
            assert_eq!(cloud.log().len(), events);
        }
    }

    /// A drive of no account takes its settings with no key asked, and the
    /// next save names the one before it (inbox-settings, "A drive with no
    /// account").
    #[test]
    fn a_drive_with_no_account_takes_an_unsigned_save() {
        let scratch = Scratch::new();
        let owner = Owner {
            named: &|| panic!("the key was asked"),
            keys: &weir_sign::SshKeygen::default(),
            holders: &|| panic!("the ledger was read"),
        };
        let local = crate::store::drive::local();
        for text in ["limit = 4096\n", "limit = 2048\n"] {
            let made = Save {
                drive: &local,
                text,
                host: "altair",
                at: AT,
            };
            save(&scratch.stores, made, &owner).unwrap();
        }
        let held = scratch.stores.hold(&local).unwrap();
        let acts = held.acts().unwrap();
        held.shut();
        let made = saves(&acts, u64::MAX);
        assert_eq!(made[1]["replaces"], id(made[0]));
        assert_eq!(made[1]["read_up_to"]["number"], 1);
        assert!(made.iter().all(|args| args["signature"].is_null()));
        assert_eq!(made[1]["drive"], "local");
    }
}
