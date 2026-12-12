# Proposal

## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user
chooses one of the two licenses
(`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). millpond's
tree holds the MIT license alone, under a copyright line that names
agentplot, which is not a legal person
(`each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`). A
contribution comes in with a Developer Certificate of Origin sign-off
(`a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`), and no
file of millpond's says so. And no gate reads the licenses of the
crates that millpond's build takes, so a crate under GPL-3.0, or a
crate with no license, could bind millpond's license unseen
(`a-tools-dependencies-leave-its-license-free@76620f367e51`).

boom made the same change first, and boomdrive's and headwater's follow
it; this change takes boom's two license files, its `deny.toml` list and
its cargo-deny release. The license check is a task of its own,
`root:licenses`, over the whole workspace, as boomdrive's and
headwater's are, rather than a second command in the crate's `lint`,
which runs clippy alone: one task holds one check
(`one-task-per-check@1c550fb50c1d`), and `Cargo.lock` and `deny.toml`
are the root's files.

## What Changes

- `LICENSE` becomes `LICENSE-MIT`, with the line `Copyright (c) 2026
  MadSwan LLC`, 2026 the year of the tree's first commit, and
  `LICENSE-APACHE` holds the Apache License, Version 2.0, as the Apache
  Software Foundation gives it. Both are boom's files byte for byte.
  `treefmt.nix` excludes both by name.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's
  `license`, which the crate already takes with `license.workspace =
  true`; the `meta.license` of the flake's package `millpond`, with
  `mit` and `asl20`; and the `license` of `site/package.json`.
- The README's license section names the two licenses and MadSwan LLC,
  and `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1
  and `git commit -s`.
- cargo-deny, which the gates may use
  (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`), reads
  the license of each crate that the workspace's build resolves, for
  every target and every feature, dev-dependencies among them, against
  the list that `deny.toml` holds. `root:licenses` runs it with
  `--locked`, tagged `check-fast` and `check-static`, so the gate fails
  a crate whose license is not on the list, or which has none. It runs
  without `--offline`, as headwater's does: cargo-deny reads every
  target's crates, and this host's Cargo cache lacks `windows-link`, a
  crate only Windows takes, so an offline run fails before it reads a
  license. A host fetches such a crate by the checksum `Cargo.lock`
  holds, as `cargo check` fetches what it builds. devenv.nix pins
  cargo-deny 0.20.2, boom's, and asserts nixpkgs' build is that version
  (`tools-at-their-pinned-versions@274efe1244ff`).
- LiveStore's crates, from afterthought/livestore-contrib at the
  revision weir's crates take, name no license in their manifests.
  Their repository's `LICENSE` is Apache-2.0, and `deny.toml` clarifies
  each by that file, as boom's does.

## Capabilities

### New Capabilities

- `dependency-licenses`: the gate fails a crate of millpond's build
  whose license would bind millpond's.

### Modified Capabilities

None.

## Out of scope

Each waits on no later change:

- The site's packages: they build its pages and are no part of
  millpond's binary.
- `.claude/skills/openspec-*`, OpenSpec's own skills as the pinned
  OpenSpec writes them, keep the `license: MIT` OpenSpec gives them.
- A notice of each dependency's license beside the released binaries:
  no tool of the family ships one, and no claim asks for it.
- The README's and the site's addresses that still name agentplot: they
  are addresses, not a copyright line.

## Impact

- `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `CONTRIBUTING.md`,
  `CLAUDE.md`.
- `Cargo.toml`, `flake.nix`, `site/package.json`.
- `deny.toml`, `moon.yml`, `.moon/workspace.yml`, `devenv.nix`,
  `treefmt.nix`.
- No change to millpond's behavior, its commands, its events or its
  store.
