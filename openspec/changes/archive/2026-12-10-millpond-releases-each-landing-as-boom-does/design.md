# Design

## Context

boom releases each landing on main with a new version
(boomdrivedev/boom `c2e8baa3`: `.github/workflows/release.yml`,
`cliff.toml`, `set-version.sh`, `check-versions.sh`,
`check-release.sh`). boom's workflow is sluice's `ci.yml` at
boomdrivedev/sluice `b6c30e78` with only its release jobs, since boom's
gate runs no tier on GitHub. millpond's gate runs no tier on GitHub
either: `.config/sluice.toml` requires `#check-static` alone, and the
user ruled on 2026-12-03 that no test runs in a gate. So millpond takes
boom's files, each file's opening comment names boom's revision and
what differs, and this change says why each difference holds.

The claims that bind the release are the family's:
`a-release-tags-a-release-commit-off-main`, `main-names-version-0-0-0`
and `a-build-takes-its-version-from-its-tree`.

## Decisions

### 1. boom's workflow, job for job

The four jobs of boom's workflow: `landing`, `version`, `binaries` and
`release`, in one concurrency group, `release`, with no run in progress
cancelled. Only a push that has a `Sluice-Tested` trailer is released.
millpond's landings carry the trailer, as `31bd37b` does.

The other path is sluice's whole `ci.yml`, which also builds and tests
a push that no landing made. millpond's main takes only landings, and
no gate runs a test, so boom left those jobs out and so does millpond.

### 2. Two files carry the version

`Cargo.toml`'s `[workspace.package]` version, which the crate takes,
and `Cargo.lock`'s entry for `millpond`, the package of the lock with no
source. millpond has no plugin, so boom's plugin manifest and its
marketplace checks are dropped. `check-versions.sh` refuses a file with
no version on a copy of `Cargo.toml` with no version line.

### 3. The binary names the landing that it was built from

millpond's binary says `millpond revision <commit>, built by <rustc> for
<target>` (command-line, "The binary names its revision"), as timber's
does (`timbers-binary-names-its-revision-and-its-build`, which quotes
the user on 2026-11-17: "we don't compile the version into the binary
and instead print the Git SHA"). The binaries job builds the landing's
checkout with the version written, so its binary names the landing, the
one parent of the release commit. The job fails unless the binary says
`millpond revision $(git rev-parse HEAD), built by $(rustc -V) for
$TARGET`. That check proves the build that the release publishes, as
boom's test of `boom <x.y.z>` does. A build of the flake at the tag
names the release commit, since the flake gives `self.rev`.

The other paths:

- The binary says its version, as boom's does. That changes millpond's
  command-line requirement against the user's ruling that timber's claim
  quotes.
- timber's release commit, made the same in the version, binaries and
  release jobs (timber's `release-commit.sh`), so a binary names the
  commit that the tag names. That is a second release design beside
  boom's, which boom's workflow does not take.

### 4. Rust from `.prototools`

The binaries job reads `rust` from `.prototools`, installs that
toolchain with the job's target, and sets `RUSTUP_TOOLCHAIN` for the
later steps, as `devenv.nix` sets it. `.prototools` is the one file of
millpond's that names Rust's version.

The other path is a `rust-toolchain.toml`, as boom has, with a check
that holds it to `.prototools`. That is a second file that names the
version.

### 5. No build is handed what it names itself

`check-release.sh` fails a workflow that names `--impure` or
`MILLPOND_REVISION`. A release's build takes its version from its tree
and its revision from its checkout. boom's check fails `BOOM_VERSION`
for the same reason.

### 6. shellcheck and shfmt own the scripts

`treefmt.nix` gains shellcheck, then shfmt with an indent of 2, in one
pipeline, as boom's has them (`each-tracked-file-has-a-formatter`).
`root:versions` and `root:release` are tagged `check-fast`, as boom's
are. No gate runs them, and `root:format` holds the scripts' form in
the gate.

### 7. The first release is `v0.2.0`

git-cliff 2.14.2, the flake's nixpkgs', reckons `v0.2.0` from the newest
tag, `v0.1.0`. That tag is off main, and its parent is `8c03517`. The
range `v0.1.0..31bd37b` holds 79 commits. They hold features and one
breaking change, `6736a8c` `feat(millpond)!`. Under 1.0,
`breaking_always_bump_major = false` makes the breaking change a minor
bump, as each feature is, so the version is `0.2.0`. The commits of
this change add no breaking change. The release carries `schema/v1` at
`4a42ca35` and `schema/v2` at `0a4304b1`, the trees that the cloud's pin
names.

## Risks

- The binaries' builds have not run on GitHub for millpond. boom's
  identical jobs build the same LiveStore and weir crates for the same
  three targets. A failed build fails the run before any tag is pushed,
  and the next landing releases the range again.
- The binary's revision is the landing's, not the tagged commit's. The
  release commit differs from the landing only in the version of the two
  files, and the binary carries no version.
