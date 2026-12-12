# Design

## Context

See proposal.md for why. Today:

- `Cargo.toml`'s `[workspace.package]` gives `version = "0.0.0"`, and
  `crates/millpond/Cargo.toml` takes it by `version.workspace = true`.
  `Cargo.lock` gives `millpond` `0.0.0`. No code of the crate reads
  `CARGO_PKG_VERSION`.
- `flake.nix` reads `[workspace.package]` from `Cargo.toml` and gives
  its `version` to `buildRustPackage` beside `pname = "millpond"`. It
  gives the build `MILLPOND_REVISION`, the flake's `self.rev`, else
  `self.dirtyRev`, else `unknown`.
- `crates/millpond/build.rs` and `build/revision.rs` give the binary
  `MILLPOND_REVISION` and `MILLPOND_BUILD`. `src/main.rs` declares
  `version = VERSION`, where `VERSION` is `revision <MILLPOND_REVISION>,
  built by <MILLPOND_BUILD>`. So `millpond --version` already prints the
  family's line, the line of timber's binary
  (`timbers-binary-names-its-revision-and-its-build@0961172594e9`). No
  test holds it.
- `.github/workflows/release.yml` releases each landing in which
  git-cliff finds a new version: it writes the version with
  `set-version.sh`, commits it off main, tags that commit, builds the
  binaries from it and publishes a GitHub release. `check-versions.sh`
  (`root:versions`) holds the tree to `0.0.0`, and `check-release.sh`
  (`root:release`) holds the workflow to its steps. These three scripts
  are the only shell scripts of the tree.
- `cliff.toml` holds the notes' template and a `[bump]` table, a
  `tag_pattern` and no output.
- timber's publish derives a version under the rule that
  `.config/timber.toml`'s `[version]` gives, or its given rule where the
  repository keeps no such file: the prefix `v`, the initial version
  `0.1.0`, the prerelease `pre`, and both of git-cliff's bump settings
  true. It passes those bump settings to git-cliff itself and reads no
  `[bump]` of `cliff.toml`. It renders a version's notes under the
  `cliff.toml` that the landed revision holds
  (`a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`,
  `a-version-belongs-to-a-declared-component@599ce9146994`).
- No tool of the family runs timber's publish on its landings yet.
  weir's change of this name leaves that run out. sluice's change of
  this name proposes it, with prerequisites that ops and timber's setup
  must meet first.

## Goals / Non-Goals

**Goals:**

- No manifest of millpond's tree names a version, and no script or
  workflow of the tree makes one
  (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
- The binary names its revision and its build, and a test holds the
  line (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
- The tree holds what timber's publish reads to name and note a
  version: Conventional Commits, which the commit-msg hook already
  holds, and `cliff.toml`
  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
- millpond takes no release commit
  (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

**Non-Goals:**

- The run of timber's publish on each landing of main. The proposal
  names what it holds and what it waits on.
- A version that millpond reads at run time. millpond has no resident
  and gives no hello, so
  `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
  does not bind it, and the flake writes no version beside the binary.
- A check in the gate that a manifest names no version. See decision 6.

## Decisions

### 1. Each manifest leaves its version out

`[workspace.package]` keeps `edition` and `license` and drops
`version`. The crate's `[package]` drops `version.workspace = true`.
Cargo has taken a manifest with no version since 1.75 and reads it as
`0.0.0`. millpond pins Rust 1.99.1 in `.prototools`.

`Cargo.lock` stays byte for byte: cargo records `0.0.0` for a package
whose manifest names none, and the lock already gives `millpond`
`0.0.0`. No person and no script writes that line, and nothing reads it
as millpond's version. This departs from the letter of
`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, which names `0.0.0`
in a tracked file as a break. The claim has a manifest leave its
version out "where its ecosystem allows it", and Cargo's lock format
holds a version for each package. weir's and sluice's changes of this
name read the claim the same way.

- Not taken: `0.0.0` kept in `[workspace.package]`. The claim names it
  as a break.
- Not taken: `Cargo.lock` left untracked. `--locked` builds and the
  flake's `cargoLock` need it.

### 2. The version line stays, and a unit test holds it

The line is built already, and this change keeps `build.rs`,
`build/revision.rs` and `VERSION` as they are. The commit is
`MILLPOND_REVISION` where the build is given a value that is not empty,
else the HEAD of the build's checkout, else `unknown`.

A unit test module in `crates/millpond/src/main.rs` reads clap's answer
through the command's parser, with no process started
(`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`):

- `--version` and `-V` each end the parse with clap's version display,
  and its text is `millpond revision <MILLPOND_REVISION>, built by
  <MILLPOND_BUILD>` and a newline;
- `MILLPOND_BUILD` begins `rustc ` and holds ` for `;
- the line does not hold `CARGO_PKG_VERSION`, which reads `0.0.0` for a
  manifest with no version.

The test compares the line with the values that the same build gave, so
it reads no HEAD of the tree, and a replay of `millpond:test` after
HEAD moves still stands
(`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`).

- Not taken: an end-to-end test that runs `millpond --version`. The
  parser's answer is the line, and a process adds nothing to it.

### 3. The flake's package is named `millpond` and names no version

`buildRustPackage` takes `name = "millpond"` in place of `pname` and
`version`, and the flake no longer reads `Cargo.toml`. It keeps
`env.MILLPOND_REVISION = revision` and `cargoLock`. Its derivation
evaluates as `millpond` with no `version` attribute.

- Not taken: `version = "unversioned"` or a version from the flake's
  tag. The first is a placeholder in a tracked file, and the second
  hands the build what it names, which breaks
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`.
- Not taken: a `withVersion` that writes the version beside the binary,
  as sluice's flake does. millpond reads no version at run time
  (Non-Goals).

### 4. millpond's own workflow goes

`.github/workflows/release.yml` goes whole, with `set-version.sh`,
`check-versions.sh`, `check-release.sh`, and the root's tasks `versions`
and `release`. `pages.yml` is the one workflow left.

- Not taken: the workflow kept until timber's publish runs. It writes a
  version into the tree and tags a commit off main, so each landing
  while it stays breaks
  `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac` and
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`.
- Not taken: the workflow rewritten to tag the landed commit with
  git-cliff's version and to build the binaries from it. That makes
  millpond's workflow a second tagger beside timber, which
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
  gives the tag to, and the publish change would take it out again.
- Not taken: the run of timber's publish in this change, as sluice's
  change of this name runs it. It needs millpond's registration with
  the drive, which ops makes, a build of the archives in main's gate,
  which millpond's gate does not run, and timber's signers for millpond.
  The brief names none of these.

### 5. `cliff.toml`: the notes, and no release commit

`cliff.toml` keeps its `[changelog]` and `[git]` tables: the body heads
each version and its date, then a group for each of breaking changes,
features, fixes, performance, refactors and documentation, in that
order. Each commit is a line of its scope, its subject and its link to
`https://github.com/boomdrivedev/millpond/commit/<id>`. It reads
conventional commits alone, skips a `chore`, and takes out each
`Co-Authored-By` trailer.

It drops the `[bump]` table and `tag_pattern`: timber's version rule
gives the bump, the initial version and the prefix, and a bump in
`cliff.toml` would be a second rule that timber does not read. It names
no `output`, so millpond takes no release commit and keeps no changelog
file. Its opening comment says these three things and names
`a-versions-notes-are-rendered-by-the-version-rules-tool` and
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.

- Not taken: a release commit with `CHANGELOG.md`. millpond keeps no
  changelog file, and each version would wait one more landing for its
  tag.
- Not taken: `cliff.toml` removed. timber's publish would render
  millpond's notes in git-cliff's default form, with each landing's
  `chore` line, unlike the family's notes.

### 6. No check of the manifests in the gate

No task searches the manifests or the workflows for a version. A
pattern of the code lives in code that is written right, and no gate
task checks it (`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`).
So `root:versions` goes, and is not written again. weir's change of
this name takes the same course. flume's and sluice's changes of this
name keep a `root:versions`, outside the gate, that fails a manifest
that names a version. The person refused that kind of check on
2026-12-02, in the words that the claim quotes, so millpond follows
weir.

- Not taken: a `root:versions` tagged `check-fast` alone, as flume's
  and sluice's. It is a script to keep that checks a pattern was
  followed, which the claim's source refuses for every task, in the gate
  or not.

### 7. treefmt's shell formatters go

shellcheck and shfmt are in `treefmt.nix` for the release's three
scripts alone, which this change removes. With no shell script left,
they go with them. `settings.on-unmatched = "fatal"` still fails a new
shell script that no formatter claims, so the change that adds one
decides its formatter.

### 8. The words of the tree

The README's "Releases" section says that a version is git-cliff's name
for a landing, in timber's publish, which tags the landed commit; that
no file of the tree carries a version; that `millpond --version` names
the revision and the build; and that the run of timber's publish for
millpond is still to come, with `v0.2.0` the newest release. Its table
of the repository loses the rows of the release workflow and its
scripts, and names `cliff.toml`. `CLAUDE.md`'s paragraph on releases
says the same in one sentence. The comments of `Cargo.toml`,
`flake.nix`, `moon.yml` and `treefmt.nix` name the claims they rest on,
and none names `0.0.0`, `set-version.sh` or a release commit.

### 9. The specs

A delta cannot rewrite a spec's Purpose, and `release-version`'s Purpose
describes the release that millpond's own workflow made. So the change
retires the capability (`retire_capabilities: true`) and adds
`versioning`, whose Purpose says what holds now. `command-line`'s
requirement on the version line gains the target and the short flag,
and says that the line names no version.

## Risks / Trade-offs

- [No landing of millpond takes a version until timber's publish runs
  for it] → The proposal names the gap and the change it waits on.
  `v0.2.0` stays the newest release, and its tag and binaries stay.
- [timber's given rule differs from millpond's old `[bump]` table: a
  breaking change bumps the major version, and a landing with no
  feature or fix is a prerelease of the next patch] → Both are timber's
  given rule. A `[version]` table in `.config/timber.toml`, in the
  publish change, sets them for millpond.
- [A flake that took millpond's package's `version` reads none] → The
  derivation's name is `millpond`, and a version is the tag that the
  flake is taken at.
- [A build with neither `.git` nor `MILLPOND_REVISION` names `unknown`]
  → The line says so, and names no false commit.

## Migration Plan

- The change lands with its bolt. Nothing on a host moves: the binary's
  line is the same, and a host that runs `v0.2.0` keeps it.
- The rollback is a revert of the change.

## Claims

This design's own choices, decisions 1 to 9, are proposed to Boom as
one decision that binds millpond,
`millpond-names-no-version-in-its-tree-and-takes-no-release-commit`.

This design relies on:

- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, with the
  departure that decision 1 names.
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`.
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`.
- `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`.
- `a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`
  and `a-version-belongs-to-a-declared-component@599ce9146994`, for
  what timber reads of the tree.
- `timbers-binary-names-its-revision-and-its-build@0961172594e9` and
  `millpond-is-released-as-boom-is@5fc3d61c2de4`, for the line.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`,
  for the test.
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for no check
  of the manifests.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`, for the
  comments.
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406` and
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`,
  for what this change leaves out.
