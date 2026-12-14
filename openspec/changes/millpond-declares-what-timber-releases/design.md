# Design

## Context

See proposal.md for why. Since `millpond-is-versioned-by-timbers-publish`,
no file of millpond's tree carries a version, the binary names its
revision and its build, and nothing of millpond's makes a version, a tag
or a release. `cliff.toml` is the template of millpond's notes alone: it
holds no `[bump]` and no `tag_pattern`, and says that timber's version
rule gives the bump, the initial version and the prefix.

timber's policy profile alone reads `.config/timber.toml`, at a landed
revision of the branch that it governs
(`the-policy-is-read-from-a-landed-revision@eb34397cb996`). It answers
the repository's declarations: each `[[component]]` with its `name`,
`outputs`, `paths` and `prefix`, each output's projection and build
task, and the rule `[version]`
(`a-version-belongs-to-a-declared-component@599ce9146994`). A version is
derived for one component, over the commits since its last release tag
that touch its paths, against the tags that carry its prefix and that
the landed revision reaches. timber matches each path as a glob whose
`*` matches `/` too. With no `[[component]]`, the tree is one component,
`repository`, over `**`, and `[version]` gives each key its default:
both bump settings `true`.

The other tools of the family declare themselves the same way. crew
packs no output: a host takes crew through its flake at the version's
tag, so a version is a name and a tag. boom, flume and headwater
propose the same, each over what its package is built from
(`boom-is-one-timber-component-over-what-a-host-takes-at-its-tag@b7a6b8e49366`,
`flume-is-one-timber-component-over-what-its-package-is-built-from@a0deb3a51559`,
`headwater-is-one-timber-component-over-what-its-package-is-built-from@67563b8b6c30`,
each proposed). sluice and timber pack archives as `file` packages, each
built by a moon task whose verdict a pool on its own system signs.
millpond is released as boom is
(`millpond-is-released-as-boom-is@5fc3d61c2de4`).

Every host of the family takes millpond through Boomdrive's flake. The
set takes millpond's own flake at a release tag,
`github:boomdrivedev/millpond/v0.2.0` today, and builds its package from
the tagged tree with millpond's git crates fetched by their hashes
(`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`).
millpond's flake builds its one package with `buildRustPackage`:
`src = self`, Rust at the release that `.prototools` names, the lock
`Cargo.lock`, and `cargo build -p millpond`. Cargo reads the
workspace's manifest, its lock and its one member, `crates/millpond`.
The crate's `build.rs`, with `build/revision.rs`, takes the revision
from `MILLPOND_REVISION`, which the flake gives. The store's events,
`crates/millpond/src/events/`, are the Rust that weir's generator writes
from `schema/`, with each version's text in it, and
`millpond:schema-generated` holds the two the same. Only the crate's
tests read `schema/` itself. No moon task builds millpond's package, and
millpond has no plugin.

millpond's tags run from `v0.1.0` to `v0.2.2`. Each names a release
commit that the old `release.yml` made off `main`, and each GitHub
release holds three archives, `millpond-<system>.tar.gz`. No host of the
family installs those archives. `main` reaches `v0.2.2` since
`chore/millpond-main-reaches-its-newest-release-tag` landed, so this
change writes no history.

The claims that bind this change:

- `no-file-of-a-tree-carries-a-version@18dd08b92756`
- `the-policy-is-read-from-a-landed-revision@eb34397cb996`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-version-belongs-to-a-declared-component@599ce9146994`
- `the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`
- `millpond-is-released-as-boom-is@5fc3d61c2de4`
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for decision 6

## Goals / Non-Goals

**Goals:**

- timber's publish names, tags and records each version of millpond
  from a policy that the tree declares, and from nothing a publisher
  supplies.
- A landing makes a version of millpond where it changes what millpond's
  package is built from, and no other landing makes one.
- The first version that timber names counts on from `v0.2.2`, under the
  bump that each version before it took.

**Non-Goals:**

- The signer of main's job, `[signers.main]`, and `[acceptance]`. The
  signer is the workflow identity of the job that runs `timber publish`
  and `timber follow`
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).
  That job's change writes the job and names its identity.
- An installation, such as a GitHub release that follows a channel, and
  any channel's policy.
- Archives of millpond for a host outside Nix, and the moon tasks and
  the pool that would build them.
- A change to the flake, to `cliff.toml`'s tables or to the history.
- Boomdrive's pin of millpond, which moves by Boomdrive's own change.

## Decisions

### 1. One component, `millpond`, that packs no output

`.config/timber.toml` declares one `[[component]]`, named `millpond`,
with `outputs = []`, and no `projections` and no `[build.outputs]`. A
version of millpond is a name and a tag, as a version of crew is, and as
boom's is under its proposed policy. Each host takes the tagged tree
through Boomdrive's flake, which builds millpond from millpond's flake
at the tag.

- Not taken: three archives, `millpond-<system>.tar.gz`, packed as
  `file`, as the old `release.yml` attached them and as sluice packs
  its own. Each archive needs a moon task that builds it on its own
  system and a verdict of that task signed by a pool on that system, so
  that a publish builds nothing
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`).
  millpond has neither, and no host of the family installs an archive.
  A later policy can add outputs, and the versions keep their names.
- Not taken: no `[[component]]`. timber would take the whole tree as
  `repository`, so a landing of the site, the specs or the models alone
  would make a version, and a breaking change would make millpond 1.0.0.

### 2. The paths are what millpond's package is built from

```toml
paths = [
  ".prototools",
  "Cargo.lock",
  "Cargo.toml",
  "crates/**",
  "flake.lock",
  "flake.nix",
]
```

These are what millpond's flake reads, from the list in Context:
`.prototools` for its Rust, the flake and its lock, and the Cargo
workspace, which is its manifest, its lock and the folder of its one
member. `crates/**` names the members' folder whole, so a new member
under it, a new module of the build script or a new file of the events
is held with no change to the policy. Each landing that changes what a
version of millpond is made from moves the version, and no other
landing makes one.

The paths leave out:

- `schema/**`. The build reads the Rust that weir writes from `schema/`
  into `crates/millpond/src/events/`, and only the crate's tests read
  `schema/` itself. A change of the events changes `crates/**`.
- `devenv.nix`, `devenv.lock` and `devenv.yaml`. They give the shell its
  tools. The flake takes its Rust from `.prototools`.
- The site, the specs, the models, the docs, `.claude/`, `.github/`,
  `.moon/`, the moon files at the root, `treefmt.nix`, `deny.toml`,
  `cliff.toml`, the policy itself, the licenses and the pages at the
  root.

- Not taken: `crates/millpond/src/**`, `crates/millpond/build.rs`,
  `crates/millpond/build/**` and `crates/millpond/Cargo.toml` in place
  of `crates/**`. A landing of the crate's tests alone would make no
  version. But a new member of the workspace, or a file that the build
  comes to read elsewhere in the crate, would fall outside the
  component, and the set would never take the change.
- Not taken: every path but the site's, as Boomdrive's flake names. A
  landing of the specs or the models would make a version of millpond
  that changes nothing a host runs.

### 3. The prefix is `v`

`prefix = "v"`, as each of millpond's tags from `v0.1.0` has been, and
as `cliff.toml`'s old `tag_pattern`, `^v[0-9]+\.[0-9]+\.[0-9]+$`, read
them. timber's derivation then finds `v0.2.2` among the tags that carry
the prefix and that `main` reaches.

### 4. The bump is the one that `cliff.toml`'s `[bump]` gave

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

A feature bumps the minor version, and a breaking change bumps the minor
version while the major version is 0, as `cliff.toml`'s `[bump]` gave
each version up to `v0.2.2`. The table gives no `initial`: the component
has a release tag, and timber's given `0.1.0` was the old `initial_tag`
anyway. It gives no `prerelease`, so a prerelease is timber's given
`pre`. It gives no `prefix`, which only the one component of a policy
with no `[[component]]` takes.

- Not taken: timber's given rule. A breaking change would make millpond
  1.0.0, which no one has decided.
- Not taken: `[bump]` back in `cliff.toml`. timber reads the bump from
  its policy, and `cliff.toml` stays the template of the notes alone, as
  the spec `versioning` says.

### 5. The history stands as it is

`main` reaches `v0.2.2`, so timber's first publish of millpond counts
from it, at the version that the commits since `v0.2.2` that touch the
component's paths call for. Each tag after it names a commit that `main`
landed (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).

- Not taken: a check that `HEAD` reaches `v0.2.2`. `main`'s history only
  grows, so what holds now holds for good.

### 6. No task holds the policy

The policy is a file that only timber reads, at a landed revision, and
timber refuses a policy that it cannot read, naming the file. No task of
millpond's checks the policy. Each task of this change names a command
that shows it done, run once by hand: nix reads the policy with
`builtins.fromTOML` and compares it with what decisions 1 to 4 give, and
`git ls-files` lists the files under the paths, its pathspecs matching
as timber's do, `*` matching `/` too. This is millpond's way since
`millpond-is-versioned-by-timbers-publish`, whose design took no check
of the manifests (`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`).

- Not taken: `root:release`, a shell script with its cases, as sluice's,
  flume's and headwater's are. millpond's tree holds no shell script
  since `millpond-is-versioned-by-timbers-publish` removed the last one
  with treefmt's shell formatters. A script would bring a file type and
  its linter back for one check.
- Not taken: a case of `nix:test`, as boom's is. millpond has no nix
  project.
- Not taken: a test of the crate. The crate's tests prove millpond's
  logic, and no code of millpond reads the policy.
- Not taken: `timber policy --branch <branch>`. It refuses a revision
  that has not landed, so it reads the policy only once `main` holds it.

### 7. The words of the tree name the policy

- `cliff.toml`'s opening comment says that timber's policy,
  `.config/timber.toml`, gives the bump and the prefix of the tag, so
  this file names neither, in place of its words on timber's version
  rule.
- The README's "Releases" section says that `.config/timber.toml`
  declares millpond to timber as one component, so a landing makes a
  version where it changes what millpond's flake builds its package
  from. It names `v0.2.2` as the newest release, in its words and in its
  example, since main's job that runs timber's publish comes later. Its
  table of the repository gains a row for `.config/timber.toml`.
- `CLAUDE.md`'s sentence on millpond's versions names
  `.config/timber.toml` as the policy that declares millpond as one
  component, with the paths that version it, its prefix and its bump.
- The policy's comments say what each table declares and why, naming
  the claims by name, in the form of crew's, and say that the signer,
  the acceptance and the installations come with main's job.

No page of the site says how millpond is released, so no page of the
site changes.

### 8. The claim

Decisions 1 to 6 are proposed to Boom as one decision that binds
millpond,
`millpond-is-one-timber-component-over-what-its-package-is-built-from@5ea86d668264`,
with this design as its origin. It waits for the person's accept.

## Risks / Trade-offs

- [A landing that changes only a test or an example of the crate makes a
  version, though the binary is the same] → The rule stays one: what the
  package is built from. Such a version is a prerelease unless its
  commits are a feature or a fix, and a prerelease waits for the next
  release. boom, flume and headwater take the same cost.
- [No version after `v0.2.2` carries an archive] → No host of the family
  installs an archive of millpond. A person who installs millpond alone
  takes it through millpond's flake at the tag, as the README says.
- [The flake comes to read a file outside the paths, such as a new file
  at the root] → The change that makes the flake read it adds it to the
  paths. A folder that the build reads is named whole, so a new file in
  it needs nothing.
- [No task holds the policy, so a change can break it unseen] → timber
  refuses a policy that it cannot read, naming the file, and the spec
  `versioning` gives the commands that show what the policy declares.
- [The policy names no signer until main's job lands] → Nothing runs
  `timber publish` for millpond before that job. The job's change adds
  `[signers.main]` and `[acceptance]`.

## Migration Plan

The policy binds only once it lands on `main`, and timber reads it from
there. The first landing on `main` after main's job exists is the first
that timber publishes, at the version that the commits since `v0.2.2`
that touch the component's paths call for. To roll back, a change
removes `.config/timber.toml`, and timber again takes the tree as one
component under its given rule.
