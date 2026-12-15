# Design

## Context

See proposal.md for why. `.config/timber.toml` declares millpond as one
component of no output, and gives its bump and its prefix
(`millpond-declares-what-timber-releases`). It names no signer: its last
comment says that the signer, the acceptance and the installations come
with main's job. millpond's only workflow is `pages.yml`, which builds
and publishes the site, and the spec `versioning` says that
`.github/workflows/` holds it alone.

timber-action v1 runs on a `workflow_dispatch`, which the cloud starts
to apply an environment, and on a `push` of the repository's default
branch, which it publishes and follows. It refuses any other event, and
a push of another branch or of a tag, before it downloads or runs
anything. On a push it installs timber, checks out the repository with
its tags, writes timber's settings, logs in to the registry with the
job's own token, and runs:

```console
timber publish <head> --branch <default branch> --drive <drive> --json
timber follow <version> --component <component> --branch <default branch> --drive <drive> --json
```

once for the publish, and once for each component that the publish gave
a version. Its inputs name the registry and the drive. Its README gives
main's publish job as one step, in a job granted `contents: write`,
`id-token: write` and `packages: write`, in the concurrency group
`timber-publish`, with `cancel-in-progress: false`.

The other tools of the family run the same publish. crew's `release.yml`
and Boomdrive's `publish.yml` each do it by 35 to 50 lines of shell that
install timber, write its settings and run the publish and each follow.
flume's `release.yml`, since `flume-releases-through-timbers-action`,
does it by the one step of the action. Each reads the drive and the
registry from the organization's variables `TIMBER_DRIVE` and
`TIMBER_REGISTRY`, and each policy lists its workflow as the signer
`main`. Each tool's chore `<tool>-releases-through-timbers-action` makes
the same move to the action, so this design is flume's, for millpond.

millpond's component packs no output, so timber's build seam runs no
moon task for it, and the publish needs no tool beside timber.

The claims that bind this change:

- `mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`,
  proposed, which amends the accepted `@5271b38ab406`
- `timber-action-publishes-and-follows-a-push-of-the-default-branch@97fbc40fe1fa`,
  proposed
- `timbers-action-is-a-github-marketplace-action@07cf4261eb5d`
- `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`
- `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`
- `the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`
- `publish-refuses-a-revision-that-has-not-landed@329d2bd44846`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `no-file-of-a-tree-carries-a-version@18dd08b92756`
- `millpond-is-released-as-boom-is@5fc3d61c2de4`

## Goals / Non-Goals

**Goals:**

- Each landing on `main` is published by timber and followed, through
  the one step of timber's action, with no step of millpond's own around
  it.
- timber's policy lists the job's identity as its signer `main`, so each
  claim that the job signs verifies under it.

**Non-Goals:**

- An installation of millpond, such as a GitHub release that follows a
  channel, and any channel's policy. The policy declares none, so
  `timber follow` moves nothing until a change declares one. An
  installation needs a credential, which is the person's to give.
- The registration of millpond's repository with the drive, which a
  connected host makes
  (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive@314bfa633e40`).
- Archives of millpond for a host outside Nix
  (`millpond-declares-what-timber-releases`, its decision 1).
- Boomdrive's pin of millpond, which moves by Boomdrive's own change.

## Decisions

### 1. A workflow of its own, `release`, with one job `publish`

`.github/workflows/release.yml`, named `release`, runs on each push to
`main` and on no other event. Its one job, `publish`, runs on
`ubuntu-latest`. The workflow's own `permissions` are `contents: read`,
so a job added later is granted nothing unless it names it.

- Not taken: a job of `pages.yml`. That workflow runs only on a push
  that touches the site, and is granted `pages: write` and the identity
  token for GitHub Pages. timber's listing of a signer names one
  workflow on one ref
  (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`), so
  a workflow of its own keeps the signer's identity to the one job that
  publishes.
- Not taken: the name `publish.yml`, as Boomdrive's and the action's
  README name it. The chore's words name millpond's release workflow,
  and crew and flume name theirs `release.yml`.

### 2. One step, `boomdrivedev/timber-action@v1`

The job's one step is `uses: boomdrivedev/timber-action@v1`, as the
person said. `v1` is the action's major tag, at `233f1f4` with `v1.0.0`.
The job has no checkout, no Nix, no proto, no login and no `run:` step:
the action does each of these
(`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

- Not taken: the action pinned by its commit, as Boomdrive's publish job
  pins each action of another owner, since its job holds the identity
  token. timber-action is the family's own, its name and its owner kept
  (`a-repository-that-holds-an-action-others-use-keeps-its-name@52da89f4b70d`),
  and the person named the major tag.
- Not taken: crew's hand-written job, of a checkout, Nix, proto, a login
  and a shell step that writes timber's settings and runs the publish
  and the follow. The person's words of 2026-12-13 reject it.

### 3. The registry and the drive are the organization's variables

`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`. The organization `boomdrivedev` holds
both for every repository, `ghcr.io/boomdrivedev/timber` and the
family's drive, and crew, Boomdrive and flume read them so. The action's
other inputs keep their defaults: the signer `main`; the registry's
login by `github.actor` and the job's `GITHUB_TOKEN`; no credential,
since the policy declares no installation.

- Not taken: the registry and the drive written into the file. A move
  of the family's drive or registry would then be a change of each
  repository.

### 4. The job's permissions and its concurrency

- `contents: write` lets timber push each version's tag.
- `id-token: write` lets timber sign the publish and each move as `main`,
  and lets the cloud trade the token for a sync token of the drive's
  timber store
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
  `publish` is the only job of the workflow granted it.
- `packages: write` lets the job's own token push to GitHub's registry
  (`the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`).
- The concurrency group `timber-publish`, with
  `cancel-in-progress: false`, runs one publish at a time, so each
  version is named from the one before it. Where GitHub replaces a
  pending run with a later push's, that publish names a version from
  every commit since the newest tag, so no landing is lost.

### 5. The policy's signer and acceptance

`.config/timber.toml` gains:

```toml
[signers.main]
workflow = "https://github.com/boomdrivedev/millpond/.github/workflows/release.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["main"] }]
```

The listing is one workflow on one ref
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).
`main` signs the provenance of each version that it publishes and each
move that the policy makes, and a version is accepted on its provenance
by `main`. crew's and flume's policies list their signer and their
acceptance the same way. The policy's opening comment names the workflow
`release` as main's job, in place of its words that main's job comes
later.

### 6. No task holds the workflow or the signer

The workflow is a file that GitHub reads, and the policy a file that
timber reads at a landed revision. Neither is read by any code of
millpond. This is millpond's way since
`millpond-declares-what-timber-releases`, whose decision 6 took no task
that holds the policy. Each task of this change names a command that
shows it done, run once by hand: nix reads the policy with
`builtins.fromTOML` and compares it with what decision 5 gives, and
`git grep` reads the workflow's lines. `root:format` formats the
workflow with yamlfmt, as it formats `pages.yml`.

- Not taken: `root:release`, a shell script with its cases, as flume's
  is. millpond's tree holds no shell script, and a script would bring a
  file type and its linter back for one check.
- Not taken: a case of `nix:test`, as flume's `release.nix` is. millpond
  has no nix project.
- Not taken: actionlint over `.github/workflows/`. millpond's shell has
  no actionlint, and the workflow holds no expression beyond two
  variables and no script for it to read.

### 7. The words of the tree name the workflow

- The README's "Releases" section says that the workflow `release`
  publishes each landing on `main` through timber's action, and follows
  each version that the publish named. It keeps `v0.2.2` as its
  example's tag, the newest release until timber's first publish. Its
  table of the repository gains a row for
  `.github/workflows/release.yml`.
- `CLAUDE.md`'s sentence on millpond's versions names the workflow
  `release`, which runs timber's publish through timber's action.
- The policy's comments say who signs and what accepts a version, in
  place of the line that the signer comes with main's job.

No page of the site says how millpond is released, so no page of the
site changes. `cliff.toml` names no workflow, so its words stand.

## Risks / Trade-offs

- [millpond is not registered with the drive that `TIMBER_DRIVE` names]
  → The cloud refuses the sync token, and the publish fails with
  timber's words. A connected host registers millpond, as it does each
  repository of its drives.
- [`v1` moves to a later release of the action] → The person chose the
  major tag. A release of the action that breaks the publish fails the
  job, and timber's words name the failure.
- [A push of `main` that sluice did not land] → timber refuses the head,
  and the job fails with its words
  (`publish-refuses-a-revision-that-has-not-landed@329d2bd44846`).
- [No task holds the workflow or the signer, so a rename of one without
  the other lands unseen] → A claim that the job signs then fails to
  verify under the policy, so no version of that publish is accepted,
  and the spec `versioning` gives the commands that show what the
  workflow and the policy hold.

## Migration Plan

The workflow runs once it lands on `main`. The first push to `main`
after it is timber's first publish of millpond, at the version that the
commits since `v0.2.2` that touch the component's paths call for. To
roll back, a change removes `release.yml` and the policy's signer; the
tags that the job made stay.
