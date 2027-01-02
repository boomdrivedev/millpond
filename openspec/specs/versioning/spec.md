# versioning Specification

## Purpose
What millpond's tree, its flake's package and its notes say of
millpond's version: the tree carries none and makes none, the package
names none, `cliff.toml` gives the notes and names no output, and only
git-cliff, in timber's publish, names a version and only timber tags it
(no-file-of-a-tree-carries-a-version;
a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it).

## Requirements

### Requirement: No manifest names millpond's version

`Cargo.toml`'s `[workspace.package]` and the crate's `[package]` SHALL name no version. `Cargo.lock` SHALL keep the `0.0.0` that cargo records for a package whose manifest names none, which no person and no script writes and nothing reads as millpond's version.

#### Scenario: The manifests

- **WHEN** cargo checks the crate on the tree
- **THEN** it builds, neither manifest holds a `version` key, and `Cargo.lock` is left as the tree holds it, giving `millpond` `0.0.0`

### Requirement: The tree makes no version and no tag

No script of the tree, and no step of its workflows, SHALL by a command of its own reckon a version, write one into a file, commit, tag, push a tag or make a GitHub release. A version of millpond SHALL be the name that git-cliff gives a landing of main in timber's publish, which the workflow `timber` runs through timber's action, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows

- **WHEN** the tree's workflows and scripts are read
- **THEN** none runs git-cliff but the task `root:commits`, which names no version and writes no file, none runs `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, and `.github/workflows/` holds `sluice-pr.yml`, `sluice.yml` and `timber.yml` alone

### Requirement: cliff.toml is the template of millpond's notes

`cliff.toml` SHALL hold git-cliff's `[changelog]` and `[git]` tables: a group for each of breaking changes, features, fixes, performance, refactors and documentation, in that order, conventional commits alone, every other type skipped, a `chore` among them, each `Co-Authored-By` trailer taken out, and each commit's link to millpond's repository. It SHALL hold no `[bump]` table and no `tag_pattern`.

#### Scenario: The notes of the unreleased commits

- **WHEN** git-cliff renders the commits since `v0.2.0` under `cliff.toml`
- **THEN** each line under a group names its commit's scope, its subject and its link `https://github.com/boomdrivedev/millpond/commit/<id>`, and no `chore` commit and no `Co-Authored-By` line is among them

#### Scenario: No rule of the version in the template

- **WHEN** `cliff.toml` is read
- **THEN** it holds no `[bump]` table and no `tag_pattern`

### Requirement: The gate checks each commit's message

`cliff.toml` SHALL set `require_conventional`, and its parsers SHALL skip a merge, a revert and the commit named `sluice candidate`, in which sluice joins a base and a submission. The task `root:commits`, tagged `check-static` and `check-fast`, SHALL run git-cliff over the commits since the last `v*` tag, and SHALL fail where one that no parser skips is not a conventional commit.

#### Scenario: A conventional commit, a revert and sluice's candidate

- **WHEN** the commits since the last `v*` tag are conventional, or `git revert` wrote them, or their message is `sluice candidate`
- **THEN** `root:commits` passes

#### Scenario: A commit that is not conventional

- **WHEN** a commit since the last `v*` tag has the message `update`
- **THEN** `root:commits` fails

### Requirement: millpond takes no release commit

`cliff.toml` SHALL name no output, so that timber's publish makes no release commit for millpond, and the tree SHALL keep no changelog file.

#### Scenario: No output

- **WHEN** `cliff.toml` is read
- **THEN** its `[changelog]` names no `output`, and the tree holds no `CHANGELOG.md`

### Requirement: The flake's package names no version

The flake's package SHALL be named `millpond` and SHALL have no `version`. It SHALL give its build the revision of the flake's tree as `MILLPOND_REVISION`, `unknown` where the flake has none, and nothing else of the version.

#### Scenario: The package's name

- **WHEN** nix evaluates the flake's package for a system
- **THEN** its name is `millpond`, it has no `version` attribute, and its derivation evaluates

#### Scenario: The revision given

- **WHEN** nix evaluates the flake's package from a commit
- **THEN** its build is given `MILLPOND_REVISION` as that commit, and no variable that names a version

### Requirement: timber's policy declares millpond as a component of no output

`.config/timber.toml` SHALL declare the `[[component]]` named `millpond`, with no output, no projection and the prefix `v`, and its `[build.outputs]` SHALL name no output of millpond's, so that a version of millpond is a name and a tag on the commit that main landed (`a-version-belongs-to-a-declared-component@599ce9146994`, `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`). Its one other component is the site's (site-pages).

#### Scenario: The component as it lands

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** it holds two `component` entries, `millpond`, with `outputs = []`, `prefix = "v"` and no `projections`, and `site`, and its `build.outputs` names `millpond-site.tar.gz` alone

### Requirement: The component's paths are what millpond's package is built from

The component's paths SHALL be `.prototools`, `Cargo.lock`, `Cargo.toml`, `crates/**`, `flake.lock`, `flake.nix` and `plugins/boomdrive/**`: the files that millpond's package is built from, which Boomdrive's flake takes at the tag (`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`), and its Boomdrive plugin, which the same tag holds. A path matches as timber matches it, `*` matching `/` too, so a landing that changes none of these files makes no version of millpond.

#### Scenario: The paths as they land

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** the component's `paths` are `.prototools`, `Cargo.lock`, `Cargo.toml`, `crates/**`, `flake.lock`, `flake.nix` and `plugins/boomdrive/**`, in that order

#### Scenario: The files that a version is made from

- **WHEN** `git ls-files` lists the tree's files under the component's paths, each path a pathspec whose `*` matches `/` too, as timber's does
- **THEN** it lists `.prototools`, `Cargo.lock`, `Cargo.toml`, `flake.lock`, `flake.nix`, each tracked file under `crates/millpond/`, the crate's `build.rs` and the Rust that weir writes from `schema/` among them, and each tracked file under `plugins/boomdrive/`, and no other file

#### Scenario: The files that no host takes

- **WHEN** `git ls-files` lists the tree's files under the component's paths
- **THEN** none lies under `site/`, `openspec/`, `models/`, `schema/`, `docs/`, `.claude/`, `.github/`, `.config/` or `.moon/`, and none is `README.md`, `CLAUDE.md`, `cliff.toml`, `deny.toml`, `devenv.nix`, `devenv.lock`, `treefmt.nix` or the root's `moon.yml`

### Requirement: timber's policy gives millpond's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false`, the bump that `cliff.toml`'s `[bump]` gave each version up to `v0.2.2`: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0 (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).

#### Scenario: The bump as it lands

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** its `version` table gives `features_always_bump_minor = true` and `breaking_always_bump_major = false`

### Requirement: The workflow timber publishes each landing and applies each installation through timber's action

`.github/workflows/timber.yml` SHALL be the file that `timber init actions` writes from the policy at main's landed head, and the input `registry: ${{ vars.TIMBER_REGISTRY }}`, which timber-action's current major requires and timber does not write. It SHALL run on each push to `main` and on the cloud's dispatch, its one job's one step `boomdrivedev/timber-action`, running no command (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflow as it lands

- **WHEN** `.github/workflows/timber.yml` is read
- **THEN** it runs on a push to `main` and on `workflow_dispatch`, its own `permissions` are `{}`, its one job `timber` is granted `contents: write`, `deployments: write`, `id-token: write` and `packages: write` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action`, named by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit, with `registry: ${{ vars.TIMBER_REGISTRY }}`, `drive: ${{ vars.TIMBER_DRIVE }}` and `credentials: ${{ secrets.TIMBER_CREDENTIALS }}`, and no line holds `run:`

#### Scenario: timber writes it again

- **WHEN** `timber init actions` runs on the tree with the registry line taken out and the step named `@v1`
- **THEN** it reports the file as timber writes it

### Requirement: The workflow timber names timber's action by its major version or a fix build's commit

The one step of `.github/workflows/timber.yml` SHALL be `boomdrivedev/timber-action`, named by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).

#### Scenario: The step's name while v1 is stuck

- **WHEN** `.github/workflows/timber.yml` is read while timber-action's `v1` is stuck
- **THEN** its one step names `boomdrivedev/timber-action` by the full hash of its fix build's commit, under a comment that cites the claim and says why

### Requirement: timber's policy lists the workflow timber as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/millpond/.github/workflows/timber.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main` (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`). Its one other signer is `forge`, the pool's, of the site's archive alone (site-pages).

#### Scenario: The signer as it lands

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** its `signers` table holds `main`, with `workflow = "https://github.com/boomdrivedev/millpond/.github/workflows/timber.yml@refs/heads/main"` and `kinds = ["provenance", "promotion"]`, and `forge`, and its `acceptance.require` holds an entry of the kind `provenance` and the signers `["main"]`

#### Scenario: The workflow at the signer's listing

- **WHEN** `git ls-files` lists `.github/workflows/`
- **THEN** it lists `.github/workflows/timber.yml`, the file that the signer `main` lists
