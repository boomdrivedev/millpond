//! The binary tier, one test program: each test runs the `millpond`
//! binary in a scratch state folder of its own
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). `curation` lists
//! the unmoved signals and hands over a curation run's file, `flow` runs
//! each command's main path over the drive `local`, `host` keeps `millpond
//! host` running while a member offers words, `intents` a tick's
//! proposals of each new intent of a passed batch, `notes` a tick's read
//! of Boom's sends through a fake boom, `offers` a tick's take of each
//! offer of a member's words in the drive's store, `pack` holds the binary
//! to weir's conformance pack as a host, `reads` asks each read of a
//! drive that the host keeps, and of one that it does not, `repositories`
//! starts a rule's work in each repository that uses a version, `secrets`
//! refuses a capture that holds a secret at each way in, and
//! `updates` holds a drive's rules to the updates that a repository takes in
//! a day.

mod common;
mod curation;
mod flow;
mod host;
mod intents;
mod notes;
mod offers;
mod pack;
mod reads;
mod repositories;
mod secrets;
mod updates;
