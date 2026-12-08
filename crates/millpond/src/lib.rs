//! millpond: the inbox for events outside a repository that should change
//! its work.
//!
//! It takes each offer once by key into an inbox on a shared branch, by
//! weir's capture contract, records and write protocol; banks raw material
//! on the host that took it and keeps each adapter's cursor and status
//! there; reads the keeper's policy as each capture lands, gathering what a
//! rule matches into its item; and, on the host the policy names, closes
//! each rule's item at its window and sends it to a place of the rule's
//! kind through `flume launch`, reading sluice's record of the place's
//! branch at each tick. Every rule of the capture contract, the records and
//! the policy is weir's, in the family's shared crates; millpond keeps none
//! of its own.

pub mod bank;
pub mod branch;
pub mod clock;
// The Rust that `weir schema gen schema --rust crates/millpond/src/events`
// writes from the store's schema. millpond:schema-generated checks it
// byte for byte, so neither rustfmt nor a person edits it.
#[rustfmt::skip]
pub mod events;
pub mod host;
pub mod items;
pub mod run;
pub mod send;
pub mod settings;
pub mod state;
pub mod store;
pub mod take;
pub mod tick;
