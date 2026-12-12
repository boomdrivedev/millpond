# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Every command runs from the place's root. Each
comment that this change writes or rewrites says its point or names the
claims it rests on, by the names design.md gives, and none names `0.0.0`,
`set-version.sh` or a release commit as millpond's.

## 1. No manifest names a version

- [x] 1.1 `Cargo.toml`'s `[workspace.package]` holds `edition` and
  `license` and no `version`, and its comment says that no manifest
  names millpond's version and that cargo records `0.0.0` in
  `Cargo.lock` for a package with none, naming
  `no-file-of-a-tree-carries-a-version`.
  `crates/millpond/Cargo.toml`'s `[package]` holds no `version` key
  (design decision 1). `Cargo.lock` is left as it is. True when
  `devenv shell -- moon run millpond:typecheck` passes, then
  `git diff --exit-code -- Cargo.lock` prints nothing, and
  `devenv shell -- treefmt --ci Cargo.toml crates/millpond/Cargo.toml`
  passes.
- [x] 1.2 `flake.nix`'s package takes `name = "millpond"` in place of
  `pname` and `version`, and the flake no longer reads `Cargo.toml`; it
  keeps `env.MILLPOND_REVISION = revision` and its `cargoLock` (design
  decision 3). Its opening comment says that the package names no
  version and gives the build the revision of the flake's tree, naming
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  True when
  `devenv shell -- nix eval --json .#packages.aarch64-darwin.millpond --apply 'p: [p.name (p ? version) p.MILLPOND_REVISION (builtins.isString p.drvPath)]'`
  prints `["millpond",false,"<the HEAD commit, or it with -dirty>",true]`,
  and `devenv shell -- treefmt --ci flake.nix` passes.

## 2. The tree makes no version and no tag

- [x] 2.1 `.github/workflows/release.yml`, `set-version.sh`,
  `check-versions.sh` and `check-release.sh` are removed with `git rm`,
  and `moon.yml` loses the tasks `versions` and `release` and their
  comments (design decision 4). True when
  `git ls-files '*.sh' .github/workflows` prints
  `.github/workflows/pages.yml` alone,
  `git grep -nE 'git-cliff|git tag|refs/tags/|gh release|set-version|check-versions|check-release' -- .github moon.yml`
  prints nothing, and
  `devenv shell -- moon query tasks 'project=root'` names the tasks
  `format`, `prose` and `hooks` alone.
- [x] 2.2 `treefmt.nix` loses `programs.shellcheck`, `programs.shfmt`,
  their `settings.formatter` entries and the comment that names the
  release's scripts (design decision 7). True when
  `devenv shell -- moon run root:format` passes.

## 3. cliff.toml gives the notes and no release commit

- [x] 3.1 `cliff.toml` keeps its `[changelog]` and `[git]` tables, drops
  its `[bump]` table and its `tag_pattern`, and names no `output`
  (design decision 5). Its opening comment says that timber's publish
  renders millpond's notes under it, that timber's version rule gives
  the bump, the initial version and the prefix, and that millpond takes
  no release commit since the file names no output, naming
  `a-versions-notes-are-rendered-by-the-version-rules-tool` and
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.
  True when `devenv shell -- treefmt --ci cliff.toml` passes, and
  `devenv shell -- nix shell --inputs-from . nixpkgs#git-cliff -c git-cliff --config cliff.toml v0.2.0..HEAD`
  prints `## Unreleased`, then groups whose lines each name a scope, a
  subject and a link `https://github.com/boomdrivedev/millpond/commit/<id>`,
  with no `chore` subject and no `Co-Authored-By` line among them.

## 4. The version line is held

- [ ] 4.1 `crates/millpond/src/main.rs` gains a test module whose doc
  says that `millpond --version` names the revision and the build and
  no version, naming
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  It holds `version_line_names_the_revision_and_the_build`,
  `version_short_flag_prints_the_same_line` and
  `version_line_names_no_version`, each reading clap's answer to
  `millpond --version` or `millpond -V` through `Cli::try_parse_from`,
  with no process started: the parse ends with clap's version display,
  whose text is `millpond revision <MILLPOND_REVISION>, built by
  <MILLPOND_BUILD>` and a newline; `MILLPOND_BUILD` begins `rustc ` and
  holds ` for `; and the line does not hold `CARGO_PKG_VERSION` (design
  decision 2; `command-line`'s "The binary names its revision"). True
  when `devenv shell -- moon run millpond:test-files -- --bin millpond version_`
  passes its three tests and `devenv shell -- moon run millpond:lint`
  passes.

## 5. The words of the tree

- [ ] 5.1 The README's "Releases" section says that a version of
  millpond is the name that git-cliff gives a landing of main in
  timber's publish, which tags the landed commit; that no file of the
  tree carries a version; that `millpond --version` names the revision
  and the build; and that timber's publish does not run for millpond
  yet, so `v0.2.0` stays the newest release. Its example keeps
  `millpond --version` and its line. Its table of the repository loses
  the rows of `.github/workflows/release.yml`, `check-versions.sh` and
  `check-release.sh`, and gains a row for `cliff.toml`, the template of
  millpond's notes (design decision 8). True when
  `devenv shell -- moon run root:prose` passes and
  `git grep -nE 'set-version|check-versions|check-release|release commit|0\.0\.0|release\.yml' -- README.md`
  prints nothing.
- [ ] 5.2 `CLAUDE.md`'s paragraph on main and the bolts says, in place
  of its sentences on `release.yml`, `set-version.sh` and `0.0.0`, that
  no file of the tree carries a version and that git-cliff, in timber's
  publish, names each version, and timber tags the commit main landed,
  with `cliff.toml` the template of the notes (design decision 8). True
  when
  `git grep -nE 'set-version|release commit|0\.0\.0|release\.yml' -- CLAUDE.md`
  prints nothing.
