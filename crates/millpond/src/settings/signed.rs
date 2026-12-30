//! Whether work may start by the settings that stand: in a drive of an
//! account only where a member signed their save with a touch, by a key that
//! counts for them in the account's ledger, as this computer holds it
//! (millponds-settings-are-the-newest-settingsset-of-its-store,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//! Whose key it is and whether it counts are weir's answers. weir's reader
//! answers no member's role, so whether the signer is an owner of the drive is
//! not asked here
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool).

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::Value;
use weir_ledger::{Act, Counted, Ledger, Principal, StoreHead};
use weir_resident::store::DriveId;
use weir_sign::{PublicKey, Touch};
use weir_tree::{leaf, Event, RightEdge, TreeHash};

use super::act::{id, signed_by, Holders};
use crate::store::open::{Stores, STORE};

/// What a person does where the settings that stand start no work.
const AGAIN: &str =
    "an owner of the drive saves the settings again with `millpond settings --set <file>`";

/// Whether a head of the ledger is of the store's own tree.
pub type Own<'a> = dyn FnMut(&StoreHead) -> Result<bool, String> + 'a;

/// Whether a key counted for its holder for an act, as the account's ledger
/// holds it.
pub trait Standing: Holders {
    /// Whether `key` counted for `member` for `act`, where `own` says which
    /// heads are of the store's own tree.
    fn counts(
        &self,
        key: &PublicKey,
        member: &Principal,
        act: &Act,
        own: &mut Own<'_>,
    ) -> Result<Counted, String>;
}

impl Standing for Ledger {
    fn counts(
        &self,
        key: &PublicKey,
        member: &Principal,
        act: &Act,
        own: &mut Own<'_>,
    ) -> Result<Counted, String> {
        let answer = Ledger::counts(self, key, member, act, own)?;
        match answer.stale {
            None => Ok(answer.value),
            // A revocation can lie behind what this build does not read.
            Some(stop) => Err(format!(
                "this Millpond does not know the entry `{}` of the account's ledger: update it",
                stop.event
            )),
        }
    }
}

/// How the account's ledger is read.
pub type Read<'a> = dyn Fn() -> Result<Box<dyn Standing>, String> + 'a;

/// Refuses, with what mends it, where no work may start by the last of
/// `saves`, each save of the settings of `drive` with its number, in the
/// store's order. A drive with no account is free of it.
pub fn check(
    stores: &Stores,
    drive: &DriveId,
    saves: &[(u64, Value)],
    ledger: &Read<'_>,
) -> Result<(), String> {
    let history = || {
        let held = stores.hold(drive)?;
        let history = held.history();
        held.shut();
        history
    };
    let refused = match stores.accounts.holds(drive) {
        Ok(false) => return Ok(()),
        Ok(true) => refused(drive, saves, ledger, &history),
        Err(why) => Err(why),
    };
    let name = drive.as_str();
    match refused {
        Ok(None) => Ok(()),
        Ok(Some(why)) => Err(format!(
            "no work is started in the drive {name}: {why}: {AGAIN}"
        )),
        Err(why) => Err(format!(
            "no work is started in the drive {name}: who signed its settings is not known: {why}"
        )),
    }
}

/// Why the last of `saves` starts no work, or none where it does. The ledger
/// is read only for a save with a signature over this drive's newest settings.
fn refused(
    drive: &DriveId,
    saves: &[(u64, Value)],
    ledger: &Read<'_>,
    history: &dyn Fn() -> Result<Vec<Event>, String>,
) -> Result<Option<String>, String> {
    let because = |why: &str| Ok(Some(why.to_string()));
    let Some(((number, save), before)) = saves.split_last() else {
        return because("it has no settings");
    };
    if !save["signature"].is_string() {
        return because("nobody signed its settings");
    }
    // An old signature saves nothing again, here or in another drive.
    let replaced = before.last().map(|(_, args)| id(args));
    if save["drive"] != drive.as_str() || save["replaces"].as_str() != replaced.as_deref() {
        return because("the signature of its settings was made for another save");
    }
    let ledger = ledger()?;
    let holders: &dyn Holders = &*ledger;
    let Some(by) = signed_by(save, holders)? else {
        return because("no key that the account's ledger holds signed its settings");
    };
    if !matches!(by.principal, Principal::Member(_)) || by.touch != Touch::Yes {
        return because("no person signed its settings with a touch");
    }
    let act = Act {
        store: STORE.to_string(),
        drive: drive.as_str().to_string(),
        host: String::new(),
        number: *number,
    };
    let mut log = None;
    let mut own = |head: &StoreHead| {
        let log = match &mut log {
            Some(log) => log,
            none => none.insert(history()?),
        };
        Ok(root_at(log, head.size).is_some_and(|root| STANDARD.encode(root.0) == head.root))
    };
    match ledger.counts(&by.key, &by.principal, &act, &mut own)? {
        Counted::ForGood { .. } | Counted::HostOnly => Ok(None),
        Counted::Revoked { .. } => because("the key that signed its settings is revoked"),
        Counted::Forbidden { .. } | Counted::NeverHeld => {
            because("the key that signed its settings did not count for its holder")
        }
    }
}

/// The root of the tree over the first `size` of `events`, or none where there
/// are fewer.
fn root_at(events: &[Event], size: u64) -> Option<TreeHash> {
    let mut edge = RightEdge::default();
    for event in events.get(..usize::try_from(size).ok()?)? {
        edge.push(leaf(event));
    }
    Some(edge.root())
}

#[cfg(test)]
pub(crate) mod tests {
    use weir_ledger::Held;
    use weir_resident::kit::Cloud;
    use weir_sign::soft::{Made, SoftKey};

    use super::*;
    use crate::events;
    use crate::settings::act::{signed_part, Base, NAMESPACE};
    use crate::store::fixture::{mcp_offer, palette_offer};
    use crate::store::open::tests::attach_at;
    use crate::store::Scratch;

    /// The tests' ledger: each key, whose it is, and how it counts.
    #[derive(Clone)]
    pub(crate) struct Keys(pub(crate) Vec<(SoftKey, Principal, Counted)>);

    impl Keys {
        fn of(&self, key: &PublicKey) -> Option<&(SoftKey, Principal, Counted)> {
            let mut keys = self.0.iter();
            keys.find(|(soft, ..)| soft.public_key().key_data() == key.key_data())
        }
    }

    impl Holders for Keys {
        fn holder(&self, key: &PublicKey) -> Result<Option<Held>, String> {
            Ok(self.of(key).map(|(_, principal, _)| Held {
                principal: principal.clone(),
                registered: 1,
                revoked: None,
                forbidden: false,
            }))
        }
    }

    impl Standing for Keys {
        fn counts(
            &self,
            key: &PublicKey,
            _: &Principal,
            _: &Act,
            _: &mut Own<'_>,
        ) -> Result<Counted, String> {
            Ok(self.of(key).map_or(Counted::NeverHeld, |held| held.2))
        }
    }

    pub(crate) fn member() -> Principal {
        Principal::Member("mbr-a".into())
    }

    /// The arguments of a save of `text` in `drive` after `before`, signed by
    /// `key` where there is one.
    pub(crate) fn saved(
        drive: &str,
        text: &str,
        before: Option<&Value>,
        key: Option<SoftKey>,
    ) -> Value {
        let base = Base {
            replaces: before.map(id),
            read_up_to: weir_ledger::HeadAt {
                size: 0,
                root: RightEdge::default().root(),
            },
            signers_last_act: None,
        };
        let act = base.act(drive, text, "deneb", "2026-12-30T09:00:00Z");
        let mut args = events::Event::SettingsSet(act).args();
        if let Some(key) = key {
            args["signature"] = Value::String(key.sign(NAMESPACE, &signed_part(&args)));
        }
        args
    }

    /// Which saves start work in a drive of an account (inbox-settings, "Work
    /// starts only by settings that a member signed").
    #[test]
    fn only_a_members_signature_over_the_newest_save_starts_work() {
        let drive = DriveId::new("d1").unwrap();
        let sk = SoftKey::new(Made::Ed25519Sk, 1);
        let plain = SoftKey::new(Made::Plain, 1);
        let old = saved("d1", "limit = 1\n", None, None);
        let good = saved("d1", "limit = 2\n", Some(&old), Some(sk));
        let mut changed = good.clone();
        changed["text"] = "limit = 3\n".into();
        // As an earlier millpond saved them, before the signed form.
        let early = serde_json::json!({
            "text": "limit = 2\n", "host": "deneb", "at": "2026-12-01T09:00:00Z",
        });
        let machine = Principal::Machine("m".into());
        let counts = Counted::HostOnly;
        let for_good = Counted::ForGood { entry: 4 };
        let revoked = Counted::Revoked { entry: 3 };
        let other = saved("d2", "limit = 2\n", Some(&old), Some(sk));
        let replayed = saved("d1", "limit = 2\n", None, Some(sk));
        let by_plain = saved("d1", "limit = 2\n", Some(&old), Some(plain));
        for (save, keys, word) in [
            (&good, vec![(sk, member(), counts)], None),
            (&good, vec![(sk, member(), for_good)], None),
            (&early, vec![(sk, member(), counts)], Some("nobody signed")),
            (&old, vec![(sk, member(), counts)], Some("nobody signed")),
            (&other, vec![(sk, member(), counts)], Some("another save")),
            (
                &replayed,
                vec![(sk, member(), counts)],
                Some("another save"),
            ),
            (&changed, vec![(sk, member(), counts)], Some("no key")),
            (&good, vec![], Some("no key")),
            (&good, vec![(sk, machine, counts)], Some("no person")),
            (&by_plain, vec![(plain, member(), counts)], Some("a touch")),
            (&good, vec![(sk, member(), revoked)], Some("is revoked")),
        ] {
            let saves = [(1, old.clone()), (2, save.clone())];
            let ledger = || Ok(Box::new(Keys(keys.clone())) as Box<dyn Standing>);
            let why = refused(&drive, &saves, &ledger, &|| Ok(Vec::new())).unwrap();
            match (word, &why) {
                (None, None) => {}
                (Some(word), Some(why)) => assert!(why.contains(word), "{why}"),
                _ => panic!("{word:?}: {why:?}"),
            }
        }
    }

    /// A drive with no account starts work by unsigned settings, and no
    /// ledger is read (inbox-settings, "Work in a drive with no account").
    #[test]
    fn a_drive_with_no_account_is_free_of_it() {
        let scratch = Scratch::new();
        let saves = [(1, saved("local", "limit = 1\n", None, None))];
        let ledger = || panic!("the ledger was read");
        let local = crate::store::drive::local();
        check(&scratch.stores, &local, &saves, &ledger).unwrap();
    }

    /// The roots that this computer's copy gives are the cloud's own, so a
    /// head that the cloud wrote into the ledger is known as the store's.
    #[test]
    fn the_copys_roots_are_the_clouds() {
        let mut scratch = Scratch::new();
        let cloud = scratch.stores.block_on(Cloud::serve());
        let folder = scratch.stores.accounts.folder().to_path_buf();
        attach_at(&cloud.origin, &folder, "acc-a", &[("d1", None)], &[STORE]);
        let tokens = cloud.attached(scratch.dir.path(), "acc-a").tokens;
        scratch.stores.accounts = scratch.stores.accounts.clone().given(tokens);
        for (name, args) in [palette_offer(), mcp_offer()] {
            cloud.write(&name, args);
        }
        let held = scratch.stores.hold(&DriveId::new("d1").unwrap()).unwrap();
        held.caught_up(scratch.stores.pull_wait()).unwrap();
        let history = held.history().unwrap();
        held.shut();
        for size in [1, 2] {
            assert_eq!(root_at(&history, size), Some(cloud.root_at(size)));
        }
        assert_eq!(root_at(&history, 3), None);
    }
}
