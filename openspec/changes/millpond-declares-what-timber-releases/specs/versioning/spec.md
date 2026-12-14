## ADDED Requirements

### Requirement: timber's policy declares millpond as one component of no output

`.config/timber.toml` SHALL declare one `[[component]]`, named `millpond`, with no output, no projection and the prefix `v`, and SHALL declare no `[build.outputs]`, so that a version of millpond is a name and a tag on the commit that main landed (`a-version-belongs-to-a-declared-component@599ce9146994`, `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).

#### Scenario: The component as it lands

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** it holds one `component`, named `millpond`, with `outputs = []`, `prefix = "v"` and no `projections`, and no `build` table

### Requirement: The component's paths are what millpond's package is built from

The component's paths SHALL be `.prototools`, `Cargo.lock`, `Cargo.toml`, `crates/**`, `flake.lock` and `flake.nix`: the files that millpond's flake builds its package from, which Boomdrive's flake takes at the tag (`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`). A path matches as timber matches it, `*` matching `/` too, so a landing that changes none of these files makes no version of millpond.

#### Scenario: The paths as they land

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** the component's `paths` are `.prototools`, `Cargo.lock`, `Cargo.toml`, `crates/**`, `flake.lock` and `flake.nix`, in that order

#### Scenario: The files that a version is made from

- **WHEN** `git ls-files` lists the tree's files under the component's paths, each path a pathspec whose `*` matches `/` too, as timber's does
- **THEN** it lists `.prototools`, `Cargo.lock`, `Cargo.toml`, `flake.lock`, `flake.nix` and each tracked file under `crates/millpond/`, the crate's `build.rs` and the Rust that weir writes from `schema/` among them, and no other file

#### Scenario: The files that no host takes

- **WHEN** `git ls-files` lists the tree's files under the component's paths
- **THEN** none lies under `site/`, `openspec/`, `models/`, `schema/`, `docs/`, `.claude/`, `.github/`, `.config/` or `.moon/`, and none is `README.md`, `CLAUDE.md`, `cliff.toml`, `deny.toml`, `devenv.nix`, `devenv.lock`, `treefmt.nix` or the root's `moon.yml`

### Requirement: timber's policy gives millpond's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false`, the bump that `cliff.toml`'s `[bump]` gave each version up to `v0.2.2`: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0 (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).

#### Scenario: The bump as it lands

- **WHEN** nix reads the tree's `.config/timber.toml` with `builtins.fromTOML`
- **THEN** its `version` table gives `features_always_bump_minor = true` and `breaking_always_bump_major = false`
