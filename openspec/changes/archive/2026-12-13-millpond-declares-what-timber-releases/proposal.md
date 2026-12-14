# Proposal

## Why

millpond makes no version of its own. No file of its tree carries one,
and git-cliff, in timber's publish, names and tags each version of a
landing of `main` (`no-file-of-a-tree-carries-a-version@18dd08b92756`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
timber reads what it releases from `.config/timber.toml` at a landed
revision (`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
millpond's tree holds no such file. With no file, timber takes the whole
tree as one component, `repository`, under its given rule. A landing of
the site, the specs or the models alone then makes a version, and a
breaking change makes millpond 1.0.0. Main's job that runs `timber
publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`) needs
the policy to name millpond first.

## What Changes

- **`.config/timber.toml` declares millpond as one component.** Its name
  is `millpond`. It packs no output: each host takes millpond through
  Boomdrive's flake, which builds millpond's own flake at the version's
  tag, so a version is a name and a tag. Its paths are what that flake's
  package is built from: the Cargo workspace's manifest and lock, the
  folder of its one member (`crates/**`), the flake and its lock, and
  `.prototools`, which the flake reads for its Rust. Its prefix is `v`,
  as each tag of millpond's has been.
- **The policy gives millpond's bump.** Its `[version]` gives the bump
  that `cliff.toml`'s `[bump]` gave each version up to `v0.2.2`: a
  feature bumps the minor version, and a breaking change bumps the minor
  version while the major version is 0.
- **The words of the tree name the policy.** `cliff.toml`'s opening
  comment, the README's "Releases" section and its table of the
  repository, and `CLAUDE.md` say that `.config/timber.toml` declares
  what timber releases of millpond. The README names `v0.2.2` as the
  newest release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: timber's policy declares millpond as one component of no
  output, with the paths that version it and its prefix, and gives
  millpond's bump.

## Impact

- Files: a new `.config/timber.toml`; `cliff.toml`'s opening comment;
  `README.md`; `CLAUDE.md`.
- History: none. `main` already reaches `v0.2.2`, millpond's newest
  release tag, so timber's first publish of millpond counts from it.
- Other repositories: Boomdrive's flake takes millpond at its tag, as
  before. timber reads the policy once it lands on `main`.
- Out of scope: the signer of main's job (`[signers.main]`), the claims
  that accept a version (`[acceptance]`), any channel's policy, and any
  installation, such as a GitHub release that follows a channel. They
  wait on the later change of the bolt
  `millpond-publishes-through-timbers-action` that writes main's job,
  which runs `timber publish` and `timber follow` by timber's own action
  (`timber-runs-in-a-ci-job-by-its-own-action@0c68e560ce61`). Until that
  job runs, nothing publishes millpond, and `v0.2.2` stays millpond's
  newest release.
