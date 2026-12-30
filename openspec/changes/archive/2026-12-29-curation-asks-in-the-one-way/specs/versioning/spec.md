# Spec Delta

## MODIFIED Requirements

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
