# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root, as
written. Each comment that this change writes says its point, and names
a rule only as a claim in Boom, by the claim's name, as design.md names
it (`a-code-comment-says-its-point-or-names-a-claim`). No task reads a
Markdown file for its words (`no-task-reads-markdown`), so each page
that a task changes is read by hand too.

## 1. The workflow

- [x] 1.1 Write `.github/workflows/release.yml` as design decisions 1 to
  4 give it: named `release`, on a push to `main` alone, its own
  `permissions` `contents: read`, one job `publish` on `ubuntu-latest`
  granted `contents: write`, `id-token: write` and `packages: write`, in
  the concurrency group `timber-publish` with
  `cancel-in-progress: false`, whose one step is
  `uses: boomdrivedev/timber-action@v1` with
  `registry: ${{ vars.TIMBER_REGISTRY }}` and
  `drive: ${{ vars.TIMBER_DRIVE }}`. Its opening comment says what the
  workflow does and that the action does each step of the publish, so
  the file holds none, naming
  `mains-ci-job-runs-timber-follow-after-its-publish`,
  `timber-action-publishes-and-follows-a-push-of-the-default-branch`,
  `publish-refuses-a-revision-that-has-not-landed` and
  `a-versions-tag-names-the-commit-that-main-landed`; the comment above
  the job says why each permission and the concurrency, naming
  `timber-signs-in-a-ci-job-by-its-workflow-identity`,
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity` and
  `the-registry-store-on-githubs-registry-asks-to-pull-and-push`. True
  when, once it is committed,
  `devenv shell -- treefmt --ci .github/workflows/release.yml` passes;
  `git ls-files -- .github/workflows` prints
  `.github/workflows/pages.yml` and `.github/workflows/release.yml`
  alone; `git grep -nE '^[[:space:]]*(- )?run:' -- .github/workflows/release.yml`
  prints nothing; `git grep -cE '^[[:space:]]*- uses:' -- .github/workflows/release.yml`
  prints `.github/workflows/release.yml:1`; and
  `git grep -nF -e 'branches: [main]' -e 'uses: boomdrivedev/timber-action@v1' -e 'registry: ${{ vars.TIMBER_REGISTRY }}' -e 'drive: ${{ vars.TIMBER_DRIVE }}' -e 'group: timber-publish' -e 'cancel-in-progress: false' -e 'contents: write' -e 'id-token: write' -e 'packages: write' -- .github/workflows/release.yml | grep -v ':[[:space:]]*#'`
  prints nine lines, one of each.

## 2. The policy's signer

- [x] 2.1 `.config/timber.toml` gains the `[signers.main]` and
  `[acceptance]` of design decision 5, each under a comment that says
  who signs and what accepts a version, naming
  `timber-signs-in-a-ci-job-by-its-workflow-identity`; its opening
  comment names the job `publish` of the workflow `release` as main's
  job, which runs the publish and the follow by one step of timber's
  action, in place of its last comment that the signer, the acceptance
  and the installations come with main's job; and it says that the
  policy declares no installation and no channel, so the follow moves
  nothing. True when
  `devenv shell -- treefmt --ci .config/timber.toml` passes, and
  `devenv shell -- nix eval --impure --expr 'builtins.fromTOML (builtins.readFile ./.config/timber.toml) == { component = [ { name = "millpond"; outputs = [ ]; paths = [ ".prototools" "Cargo.lock" "Cargo.toml" "crates/**" "flake.lock" "flake.nix" ]; prefix = "v"; } ]; version = { features_always_bump_minor = true; breaking_always_bump_major = false; }; signers = { main = { workflow = "https://github.com/boomdrivedev/millpond/.github/workflows/release.yml@refs/heads/main"; kinds = [ "provenance" "promotion" ]; }; }; acceptance = { require = [ { kind = "provenance"; signers = [ "main" ]; } ]; }; }'`
  prints `true`.

## 3. The words of the tree

- [x] 3.1 The README's "Releases" section says that the workflow
  `release` publishes each landing on `main` through timber's action and
  follows each version that the publish named, in place of its words
  that main's job comes later; it says that `v0.2.2` is the newest
  release until timber's first publish, and its example keeps
  `github:boomdrivedev/millpond/v0.2.2`. Its table of the repository
  gains a row for `.github/workflows/release.yml`, after the row of
  `.config/timber.toml` (design decision 7). True when
  `devenv shell -- moon run root:prose` passes,
  `git grep -nF '.github/workflows/release.yml' -- README.md` prints the
  table's row, and `git grep -nF 'comes later' -- README.md` prints
  nothing.
- [x] 3.2 `CLAUDE.md`'s sentence on millpond's versions, in the
  paragraph on main and the bolts, names the workflow `release`, which
  runs timber's publish through timber's action (design decision 7).
  True when `git grep -nF 'release.yml' -- CLAUDE.md` prints the
  sentence's line.

## 4. The change

- [x] 4.1 The change validates, the gate's checks pass on the branch,
  and the change archives into the spec `versioning`. True when
  `devenv shell -- openspec validate millpond-releases-through-timbers-action --strict`
  passes; `sluice exec bolt/millpond-publishes-through-timbers-action`
  passes; and, after
  `devenv shell -- openspec archive millpond-releases-through-timbers-action --yes`,
  `devenv shell -- openspec validate --specs --strict` passes.
