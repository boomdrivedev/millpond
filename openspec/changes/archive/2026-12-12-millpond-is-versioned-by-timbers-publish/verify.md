# Verify

The change `millpond-is-versioned-by-timbers-publish`, verified on
`change/millpond-is-versioned-by-timbers-publish` at `fd5839f`, cut from
`bolt/millpond-is-released-by-timbers-publish`.

The work holds: the checks pass, every task is done, the change is
valid, and every requirement and scenario of its specs is met.

## Checks

`sluice exec bolt/millpond-is-released-by-timbers-publish`, run once
with no command, passed: 6 tasks, 1 replayed from its cache, with 5
results recorded under their keys for `fd5839f`.

| task | outcome |
|---|---|
| `root:format` | passed: 84 files, 0 changed |
| `millpond:format` | passed |
| `millpond:lint` | passed |
| `millpond:typecheck` | passed |
| `millpond:schema-generated` | passed |
| `models:typecheck` | passed, from the cache: no findings, 4 notes |

## OpenSpec

- `openspec instructions apply --change millpond-is-versioned-by-timbers-publish --json`
  reads 8 tasks, each done, with the state `all_done`.
- `openspec validate millpond-is-versioned-by-timbers-publish --strict`
  says that the change is valid.

## Tasks

Each task's "true when" was run on the tree at `fd5839f`.

| task | evidence |
|---|---|
| 1.1 | Neither `Cargo.toml` nor `crates/millpond/Cargo.toml` holds a `version` key. `Cargo.lock` is the same as on the bolt, and gives `millpond` `0.0.0`. The `Cargo.toml` comment names `no-file-of-a-tree-carries-a-version`. `millpond:typecheck` and `root:format` passed in the checks. |
| 1.2 | `nix eval` of `.#packages.aarch64-darwin.millpond` gives `["millpond",false,"fd5839fce68e58c07c5199d2983422a1f55f72c1",true]`. The flake no longer reads `Cargo.toml`, and its opening comment names `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`. |
| 2.1 | `git ls-files '*.sh' .github/workflows` gives `.github/workflows/pages.yml` alone. The `git grep` of `.github` and `moon.yml` finds nothing. The tasks of `root` are `format`, `prose` and `hooks`. |
| 2.2 | `treefmt.nix` holds no shellcheck and no shfmt. `root:format` passed. |
| 3.1 | `cliff.toml` holds `[changelog]` and `[git]`, with no `[bump]`, no `tag_pattern` and no `output`. Its comment names both claims. `git-cliff --config cliff.toml v0.2.0..HEAD` gives `## Unreleased`, then the groups Breaking changes, Fixes and Documentation. Each line has a scope, a subject and a `https://github.com/boomdrivedev/millpond/commit/<id>` link. No `chore` subject and no `Co-Authored-By` line is in the output. |
| 4.1 | `moon run millpond:test-files -- --bin millpond version_` passed 3 tests: `version_line_names_the_revision_and_the_build`, `version_short_flag_prints_the_same_line` and `version_line_names_no_version`. `millpond:lint` passed in the checks. |
| 5.1 | `root:prose` gives 0 errors, 0 warnings and 0 suggestions. The `git grep` of `README.md` finds nothing. The "Releases" section says each point that the task names. The table loses the release's rows and has a row for `cliff.toml`. |
| 5.2 | The `git grep` of `CLAUDE.md` finds nothing. Its paragraph on main and the bolts says that no file carries a version, and that git-cliff, in timber's publish, names each version. |

The tree holds no reference to `set-version`, `check-versions`,
`check-release`, `release.yml`, `root:versions`, `root:release`,
shellcheck or shfmt outside `openspec/`.

## Specs

### versioning (added)

- **No manifest names millpond's version.** Its scenario, "The
  manifests", is met by task 1.1.
- **The tree makes no version and no tag.** Its scenario, "The
  workflows", is met: `.github/workflows/` holds `pages.yml` alone.
  `pages.yml` runs no git-cliff, no `git tag`, no push of `refs/tags/`
  and no `gh release`, and names no `set-version`.
- **cliff.toml is the template of millpond's notes.** The six groups
  are in order: breaking changes, features, fixes, performance,
  refactors and documentation. The file takes conventional commits
  alone, skips `chore` and removes each `Co-Authored-By` trailer.
  "The notes of the unreleased commits" is met by the render in task
  3.1. "No rule of the version in the template" is met: the file holds
  no `[bump]` and no `tag_pattern`.
- **millpond takes no release commit.** Its scenario, "No output", is
  met: `[changelog]` names no `output`, and the tree holds no
  `CHANGELOG.md`.
- **The flake's package names no version.** "The package's name" and
  "The revision given" are met by the evaluation in task 1.2. The
  revision is `self.rev or self.dirtyRev or "unknown"`, and the build
  takes no other variable that names a version.

### command-line (modified)

- **The binary names its revision.** The three scenarios are met by the
  tests in task 4.1, which read clap's version display through
  `Cli::try_parse_from`. "Asking the version": the line is
  `millpond revision <MILLPOND_REVISION>, built by <MILLPOND_BUILD>`,
  and `build.rs` gives `MILLPOND_BUILD` as `<rustc -V> for <target>`.
  "The short flag": `-V` gives the same line, with the kind
  `DisplayVersion` and exit code 0. "No version in the line": the line
  does not hold `CARGO_PKG_VERSION`, which is `0.0.0`.

### release-version (retired)

All five requirements are removed, each with a reason and a migration.
The change's `.openspec.yaml` sets `retire_capabilities: true`, as
design decision 9 says.

## Outcome

The checks pass and the work holds, so the change goes to
`openspec archive`.
