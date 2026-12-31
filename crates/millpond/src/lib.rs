//! millpond: the inbox for events outside a repository that should change
//! its work.
//!
//! It takes each offer once by key into the drive's inbox, millpond's
//! store for the drive, by weir's capture contract and records
//! (every-tools-records-for-a-drive-are-its-livestore-store); banks raw
//! material on the host that took it and keeps each adapter's cursor and
//! status there; reads the keeper's policy as each capture lands,
//! gathering what a rule matches into its item; and, on the host the policy
//! names, closes each rule's item at its window and sends it to a place of
//! the rule's kind through `flume launch`, in the rule's repository or in
//! each one that the item's versions are offered to, reading sluice's record
//! of the place's branch at each tick. `millpond host`, one process on each
//! host, leads each drive's store and runs the ticks. Every rule of the
//! capture contract, the records and the policy is weir's, in the family's
//! shared crates; millpond keeps none of its own.

pub mod advisories;
pub mod bank;
pub mod boom;
pub mod clock;
pub mod curation;
pub mod cut;
// The Rust that `weir schema gen "$MILLPOND_PUBLISHED_SCHEMAS/stores/millpond"
// --rust crates/millpond/src/events` writes from the store's schema, the
// published copy the devenv shell pins. millpond:schema-generated checks it
// byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
pub mod events;
pub mod due;
pub mod environment;
pub mod host;
pub mod intents;
pub mod items;
pub mod landings;
pub mod notes;
pub mod offers;
mod questions;
pub mod refusals;
pub mod resident;
pub mod run;
pub mod secret;
pub mod send;
pub mod settings;
pub mod starts;
pub mod state;
pub mod status;
pub mod store;
pub mod take;
pub mod tick;
pub mod updates;
