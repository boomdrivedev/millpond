//! The binary tier, one test program: each test runs the `millpond`
//! binary in a scratch state folder of its own
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). `flow` runs
//! each command's main path over the drive `local`, and `pack` holds the
//! binary to weir's conformance pack as a host.

mod common;
mod flow;
mod pack;
