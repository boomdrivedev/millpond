//! The binary tier, one test program: each test runs the `millpond`
//! binary in a scratch state folder of its own
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). `flow` runs
//! each command's main path over the drive `local`, `notes` a tick's read
//! of Boom's sends through a fake boom, `offers` a tick's take of each
//! offer of a member's words in the drive's store, `pack` holds the binary
//! to weir's conformance pack as a host, `reads` asks each read of a
//! drive that the host keeps, and of one that it does not, and `updates`
//! holds a drive's rules to the updates that a repository takes in a day.

mod common;
mod flow;
mod notes;
mod offers;
mod pack;
mod reads;
mod updates;
