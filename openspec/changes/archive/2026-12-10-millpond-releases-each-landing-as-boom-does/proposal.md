# Proposal

## Why

millpond cannot release. Its one workflow, `pages.yml`, publishes the
site. Its one release, `v0.1.0` of 2026-11-19, tags `7686c7e`, a release
commit that no workflow of millpond's history made, and it carries no
`schema/` folder. The Boomdrive set needs a millpond release whose store
schema is the one that production's pin names: boomdrive-cloud's
`workers/control-plane/stores/millpond/pin.json` at `0b44ea65` names
millpond `31bd37b`, with version 1 at the tree `4a42ca35` and version 2
at `0a4304b1`. The family rule says that a tool does what another tool
of the family does already in the same way. boom releases each landing on
main by its `release.yml`, which is sluice's `ci.yml` for a repository
whose gate runs no tier on GitHub. This change gives millpond that
release, so that the landing of this change cuts the next release,
`v0.2.0`.

## What Changes

- Every file that carries millpond's version gives `0.0.0` on main:
  `Cargo.toml`'s workspace version and `Cargo.lock`'s entry for
  millpond. `set-version.sh`, boom's, writes a release's version into
  each, all or none, and lists them. `root:versions`, boom's, holds them
  to `0.0.0` and holds the writer to its word.
- `.github/workflows/release.yml`, boom's, releases each landing on main
  in which git-cliff (`cliff.toml`, boom's) finds a new version. It
  builds each platform's binary by cargo from the landing with the
  version written, runs it on a runner with no Nix, commits the files
  as a release commit off main, tags it `v<x.y.z>`, pushes the tag
  alone and publishes the binaries and notes as the tag's GitHub
  release. Nothing is pushed to main. `root:release`, boom's
  `check-release.sh`, holds the workflow to these steps.
- millpond's binary names its revision and its build, never its version
  (command-line, "The binary names its revision"). So the binaries job
  holds each binary to naming the landing it was built from and its
  build, where boom's holds its binary to saying the release's version.
- The binaries job installs the Rust that `.prototools` pins, the one
  file of millpond's that names it, where boom's installs the Rust of its
  `rust-toolchain.toml`.
- shellcheck and shfmt, under `root:format`, own the release's shell
  scripts, as boom's `treefmt.nix` has them.
- `README.md` says how a machine installs a release. `CLAUDE.md` says
  that each landing with a new version is released.

## Capabilities

### New Capabilities

- `release-version`: what a millpond release is: main's tree naming
  `0.0.0`, the files that carry the version and their writer, the
  landings that are released, a release's tag on a release commit off
  main, and the binaries built by cargo, run with no Nix and naming the
  landing they were built from.

### Modified Capabilities

None. The binary names its revision as command-line has it.

## Out of scope

- A Boomdrive set that takes `v0.2.0` with boom `v0.39.0` and timber
  `v0.12.0`. That is boomdrivedev/boomdrive's change after this
  release.
- A moon project for millpond's flake. boom's `nix` project lints and
  evaluates boom's flake, and `each-part-is-a-moon-project` asks one of
  millpond's flake too. This change does not change the flake.
- A binary that says its version. boom's does and timber's and
  millpond's do not. design.md gives why this change keeps millpond's.
- Notes that name each step that a host takes by hand. The notes are
  git-cliff's, as boom's are.

## Impact

- New at the root: `cliff.toml`, `set-version.sh`, `check-versions.sh`,
  `check-release.sh` and `.github/workflows/release.yml`.
- `moon.yml`: `root:versions` and `root:release`.
- `treefmt.nix`: shellcheck and shfmt.
- `Cargo.toml`: its comment names the writer and the workflow.
- `README.md` and `CLAUDE.md`.
- No crate code, no schema and no flake change.
