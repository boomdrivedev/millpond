//! A save of the settings as the signed act `millpond-act/1`: what the owner
//! signs, the id of each save, and what a save names of the store it was
//! signed over (a-signed-act-links-only-what-is-fixed-when-it-is-signed).

use livestore_schema::Event as _;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use weir_ledger::{Held, Principal};
use weir_resident::ledger_head::HeadAt;
use weir_sign::{signing_key, verify, PublicKey, Touch};

use crate::events::v1;

/// The namespace of an owner's signature of a save.
pub const NAMESPACE: &str = "millpond";

/// The member of an act that its signature does not cover.
const SIGNATURE: &str = "signature";

/// Whose key a key is, as the account's ledger holds it.
pub trait Holders {
    /// The holder of `key`, a revoked key's among them, or none where the
    /// ledger never held it.
    fn holder(&self, key: &PublicKey) -> Result<Option<Held>, String>;
}

/// The bytes that the owner signs of the act `args`: the RFC 8785 JSON of
/// each of its members but the signature.
pub fn signed_part(args: &Value) -> Vec<u8> {
    let mut args = args.clone();
    if let Some(members) = args.as_object_mut() {
        members.remove(SIGNATURE);
    }
    serde_json_canonicalizer::to_vec(&args).expect("a JSON value has an RFC 8785 form")
}

/// The id of the act `args`, signed or not: the SHA-256 of its
/// [`signed_part`], in lowercase hex.
pub fn id(args: &Value) -> String {
    Sha256::digest(signed_part(args))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The arguments of each save among `acts` up to the event `size`, in the
/// store's order.
pub fn saves(acts: &[(u64, String, Value)], size: u64) -> Vec<&Value> {
    acts.iter()
        .filter(|(number, name, _)| *number <= size && name == v1::SettingsSet::NAME)
        .map(|(_, _, args)| args)
        .collect()
}

/// Who signed a save, with which key, and whether a touch did.
pub struct SignedBy {
    pub key: PublicKey,
    pub principal: Principal,
    pub touch: Touch,
}

/// Who signed the save `args`: the holder of the key whose signature verifies
/// over it, a revoked key's among them, or none where nobody that the ledger
/// held did (who-signed-is-read-from-the-key).
pub fn signed_by(args: &Value, holders: &dyn Holders) -> Result<Option<SignedBy>, String> {
    let Some(signature) = args[SIGNATURE].as_str() else {
        return Ok(None);
    };
    let Some(key) = signing_key(signature) else {
        return Ok(None);
    };
    let Some(held) = holders.holder(&key)? else {
        return Ok(None);
    };
    let verified = verify(NAMESPACE, &key, &signed_part(args), signature);
    Ok(verified.ok().map(|touch| SignedBy {
        key,
        principal: held.principal,
        touch,
    }))
}

/// What a save names of the store that it is made over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    /// The id of the newest save, none for the store's first.
    pub replaces: Option<String>,
    /// The store's head as it was read.
    pub read_up_to: HeadAt,
    /// The id of the signer's own save before this one, none for their first
    /// and where nobody signs.
    pub signers_last_act: Option<String>,
}

impl Base {
    /// The base that `acts` give at `head`, for a save that nobody signs.
    pub fn unsigned(acts: &[(u64, String, Value)], head: HeadAt) -> Base {
        Base {
            replaces: saves(acts, head.size).last().map(|args| id(args)),
            read_up_to: head,
            signers_last_act: None,
        }
    }

    /// The base that `acts` give at `head`, for a save that `member` signs:
    /// their save before it is the newest that any key of theirs signed.
    pub fn signed(
        acts: &[(u64, String, Value)],
        head: HeadAt,
        member: &Principal,
        holders: &dyn Holders,
    ) -> Result<Base, String> {
        let mut base = Base::unsigned(acts, head);
        for args in saves(acts, head.size).into_iter().rev() {
            if signed_by(args, holders)?.is_some_and(|by| by.principal == *member) {
                base.signers_last_act = Some(id(args));
                break;
            }
        }
        Ok(base)
    }

    /// The save of `text` as the settings of the drive `drive`, made by `host`
    /// at `at` over this base, with no signature yet.
    pub fn act(&self, drive: &str, text: &str, host: &str, at: &str) -> v1::SettingsSet {
        v1::SettingsSet {
            act: v1::SettingsSetAct::SettingsSet,
            at: v1::At(at.to_string()),
            drive: drive.to_string(),
            format: v1::SettingsSetFormat::MillpondAct1,
            host: v1::Host(host.to_string()),
            read_up_to: v1::ReadUpTo {
                head: self.read_up_to.root.to_string(),
                number: i64::try_from(self.read_up_to.size).unwrap_or(i64::MAX),
            },
            replaces: self.replaces.clone(),
            signature: None,
            signers_last_act: self.signers_last_act.clone(),
            text: text.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::check;

    /// The examples of the published `v1.SettingsSet`: each one's signature
    /// covers what millpond signs, and the second names the first by the id
    /// that millpond makes.
    #[test]
    fn the_published_examples_are_signed_and_named_as_millpond_does() {
        let path = check::schema()
            .unwrap_or_else(|why| panic!("{why}"))
            .join("v1/SettingsSet.schema.json");
        let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let examples = file["examples"].as_array().unwrap();
        assert_eq!(examples[1]["replaces"], id(&examples[0]));
        assert_eq!(examples[1]["signers_last_act"], id(&examples[0]));
        for example in &examples[..2] {
            let signature = example["signature"].as_str().unwrap();
            let key = signing_key(signature).unwrap();
            verify(NAMESPACE, &key, &signed_part(example), signature).unwrap();
        }
        assert!(examples[2]["signature"].is_null());
    }
}
