# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root, as
written. Each comment that this change writes says its point, and names
a rule only as a claim in Boom, by the claim's name, as design.md names
it (`a-code-comment-says-its-point-or-names-a-claim`). No task reads a
Markdown file for its words (`no-task-reads-markdown`), so each page
that a task changes is read by hand too.

## 1. timber's policy for millpond

- [x] 1.1 Write `.config/timber.toml` as design decisions 1 to 4 give
  it: one `[[component]]` with `name = "millpond"`, `outputs = []`, the
  six paths of decision 2 in that order and `prefix = "v"`, with no
  `projections`, no `[build.outputs]` and no top-level `outputs`; and
  `[version]` with `features_always_bump_minor = true` and
  `breaking_always_bump_major = false` and no other key. Its opening
  comment says that this is timber's policy for millpond, which timber
  reads at a landed revision of main; that timber's publish names, tags
  and records each version of millpond from it, and nothing of the tree
  or its workflows does; and that main's job publishes each landing and
  then follows it, naming `the-policy-is-read-from-a-landed-revision`,
  `no-file-of-a-tree-carries-a-version`,
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
  and `mains-ci-job-runs-timber-follow-after-its-publish`. The comment
  above `[[component]]` says why it packs no output, why its paths are
  what millpond's package is built from, and why its prefix is `v`,
  naming `the-flakes-set-is-each-tool-at-a-release-tag` and
  `millpond-is-released-as-boom-is`; the comment above `[version]` says
  what the bump is and that `cliff.toml`'s `[bump]` gave it up to
  `v0.2.2`; and a last comment says that the signer, the acceptance and
  the installations come with main's job. The comments follow the form
  of crew's `.config/timber.toml`. True when
  `devenv shell -- treefmt --ci .config/timber.toml` passes;
  `devenv shell -- nix eval --impure --expr 'builtins.fromTOML (builtins.readFile ./.config/timber.toml) == { component = [ { name = "millpond"; outputs = [ ]; paths = [ ".prototools" "Cargo.lock" "Cargo.toml" "crates/**" "flake.lock" "flake.nix" ]; prefix = "v"; } ]; version = { features_always_bump_minor = true; breaking_always_bump_major = false; }; }'`
  prints `true`; and
  `git ls-files -- .prototools Cargo.lock Cargo.toml 'crates/**' flake.lock flake.nix | grep -v '^crates/millpond/'`
  prints `.prototools`, `Cargo.lock`, `Cargo.toml`, `flake.lock` and
  `flake.nix` alone.

## 2. The words of the tree

- [ ] 2.1 `cliff.toml`'s opening comment says, in place of its words
  that timber's version rule gives the bump, the initial version and the
  prefix, that timber's policy, `.config/timber.toml`, gives the bump
  and the prefix of the tag, so this file names neither; it keeps the
  rest of what it says (design decision 7). True when
  `devenv shell -- treefmt --ci cliff.toml` passes,
  `git grep -nF '.config/timber.toml' -- cliff.toml` prints a line, and
  `git grep -nF 'initial version' -- cliff.toml` prints nothing.
- [ ] 2.2 The README's "Releases" section says that
  `.config/timber.toml` declares millpond to timber as one component of
  no output, so a landing makes a version of millpond where it changes
  what millpond's flake builds its package from, under the prefix `v`
  and the bump that the file gives. It says that main's job that runs
  timber's publish comes later, so `v0.2.2` stays the newest release,
  and its example installs `github:boomdrivedev/millpond/v0.2.2`. Its
  table of the repository gains a row for `.config/timber.toml`, after
  the row of `cliff.toml`: timber's policy for millpond, one component
  of no output, its paths, its prefix `v` and its bump (design decision
  7). True when `devenv shell -- moon run root:prose` passes,
  `git grep -nF '.config/timber.toml' -- README.md` prints a line of the
  section and the table's row, and
  `git grep -nF 'v0.2.0' -- README.md` prints nothing.
- [ ] 2.3 `CLAUDE.md`'s sentence on millpond's versions, in the
  paragraph on main and the bolts, adds that `.config/timber.toml`
  declares millpond to timber as one component of no output, with the
  paths that version it, the prefix `v` and its bump (design decision
  7). True when `git grep -nF '.config/timber.toml' -- CLAUDE.md` prints
  the sentence's line.
