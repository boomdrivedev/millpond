# dependency-licenses Specification

## Purpose
The gate's read of the license of each crate that millpond's build
takes, so that no dependency binds millpond's own license, MIT OR
Apache-2.0, as boom's, boomdrive's and headwater's gates read theirs.

## Requirements

### Requirement: The gate fails a crate whose license would bind millpond's

`root:licenses` SHALL read, with cargo-deny and the lock `Cargo.lock` holds, the license of each crate that the build of the workspace's crates resolves, for every target and every feature, dev-dependencies among them. It SHALL fail where a crate has no license, or only licenses that `deny.toml` does not list. It SHALL be tagged `check-static`, so each branch's gate runs it.

#### Scenario: Each crate's license is on the list

- **WHEN** `root:licenses` runs cargo-deny with `deny.toml` over the workspace
- **THEN** every crate has a license on the list, or an OR of licenses with one on it, and the task passes

#### Scenario: A crate with a license off the list

- **WHEN** a crate that the workspace's build resolves has no license, or only a license that `deny.toml` does not list, such as GPL-3.0
- **THEN** cargo-deny names the crate and `root:licenses` fails

### Requirement: deny.toml lists only licenses that leave millpond free

`deny.toml` SHALL list only permissive licenses, which leave millpond free to be MIT OR Apache-2.0, and SHALL name each crate whose license it clarifies and the file it reads the license from.

#### Scenario: The list

- **WHEN** `deny.toml` is read
- **THEN** each license it allows is permissive, none of GPL, LGPL, AGPL, MPL or another copyleft license is among them, and each clarification names its crate and its license file
