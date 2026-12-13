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

No script and no workflow of the tree SHALL reckon a version, write one into a file, commit, tag, push a tag or make a GitHub release. A version of millpond SHALL be the name that git-cliff gives a landing of main in timber's publish, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows

- **WHEN** the tree's workflows and scripts are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, and `.github/workflows/` holds `pages.yml` alone

### Requirement: cliff.toml is the template of millpond's notes

`cliff.toml` SHALL hold git-cliff's `[changelog]` and `[git]` tables: a group for each of breaking changes, features, fixes, performance, refactors and documentation, in that order, conventional commits alone, a `chore` skipped, each `Co-Authored-By` trailer taken out, and each commit's link to millpond's repository. It SHALL hold no `[bump]` table and no `tag_pattern`.

#### Scenario: The notes of the unreleased commits

- **WHEN** git-cliff renders the commits since `v0.2.0` under `cliff.toml`
- **THEN** each line under a group names its commit's scope, its subject and its link `https://github.com/boomdrivedev/millpond/commit/<id>`, and no `chore` commit and no `Co-Authored-By` line is among them

#### Scenario: No rule of the version in the template

- **WHEN** `cliff.toml` is read
- **THEN** it holds no `[bump]` table and no `tag_pattern`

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
