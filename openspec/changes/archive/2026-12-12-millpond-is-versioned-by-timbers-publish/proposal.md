# Proposal

## Why

No file of a tree carries a version. git-cliff, in timber's publish,
names each landing's version, and timber tags the landed commit. A
binary names its revision and its build. A release commit holds only
git-cliff's outputs (design.md lists the five claims).

millpond's tree breaks these rules. `Cargo.toml` gives `0.0.0`, which
the flake reads. `.github/workflows/release.yml` writes each version
with `set-version.sh` into a commit off main, tags it and builds the
binaries again from it. Only `millpond --version` keeps the rules
already: it names its revision and its build.

## What Changes

- **No manifest names a version.** `Cargo.toml`'s `[workspace.package]`
  and the crate's `[package]` name none. Cargo reads a manifest with no
  version as `0.0.0`, so `Cargo.lock` does not change.
- **The flake's package names no version.** It is named `millpond`, and
  it gives its build the revision of the flake's tree, as before.
- **BREAKING** millpond's own workflow makes no version, no tag and no
  release. `.github/workflows/release.yml` goes, with `set-version.sh`,
  `check-versions.sh`, `check-release.sh`, and the tasks `root:versions`
  and `root:release`. treefmt's shell formatters go with the last shell
  scripts of the tree.
- **`cliff.toml` is the template of millpond's notes, and nothing more.**
  It names no output, so millpond takes no release commit and keeps no
  changelog file. It holds no bump settings and no tag pattern, which
  timber's version rule gives.
- **`millpond --version` and `millpond -V` are held to the family's
  line,** `millpond revision <commit>, built by <rustc -V> for <target>`,
  which names no version, by a unit test of the line.
- The README, `CLAUDE.md` and the comments of `Cargo.toml`, `flake.nix`,
  `moon.yml` and `treefmt.nix` say how millpond is versioned now.

## Capabilities

### New Capabilities

- `versioning`: what millpond's tree, its flake's package and its notes
  say of millpond's version. The tree carries none and makes none, the
  package names none, `cliff.toml` gives the notes and names no output,
  and only git-cliff, in timber's publish, names a version.

### Modified Capabilities

- `release-version`: retired. Each of its requirements describes the
  release that millpond's own workflow made, and a delta cannot rewrite
  its Purpose. `versioning` replaces it.
- `command-line`: `millpond --version` and `millpond -V` print the
  family's whole line, with the target, and name no version.

## Impact

- `Cargo.toml`, `crates/millpond/Cargo.toml` and `flake.nix`.
  `Cargo.lock` stays byte for byte.
- `crates/millpond/src/main.rs`: unit tests of the version line.
- `cliff.toml`, `moon.yml`, `treefmt.nix`, `README.md` and `CLAUDE.md`.
- Removed: `.github/workflows/release.yml`, `set-version.sh`,
  `check-versions.sh` and `check-release.sh`.
- Releases: millpond's tags `v0.1.0` and `v0.2.0`, and their GitHub
  releases, stay. They name release commits made before these rules,
  which `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
  allows.
- Other repositories: a flake that takes millpond's package reads no
  `version` from it.

Out of scope: the run of timber's publish on each landing of main. That
is millpond's `.config/timber.toml`, with its component, outputs,
signers, acceptance and `[version]` rule; main's job that runs `timber
publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`); the
archives that main's gate builds for timber to pack; and ops'
registration of millpond with the drive
(`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
It waits on a later change of millpond's, which the planner orders after
sluice's change of this name settles the family's pattern for it. Until
that change lands, no landing of millpond takes a version, and `v0.2.0`
stays millpond's newest release.
