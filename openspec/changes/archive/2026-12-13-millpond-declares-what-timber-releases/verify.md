# Verify

The work on `change/millpond-declares-what-timber-releases` at `f9b34bd`,
checked against this change and against
`bolt/millpond-publishes-through-timbers-action` at `ce90bc6`. The checks
pass, every task is done, the change validates strictly, and the work
meets every requirement and scenario of its spec.

## The checks

`sluice exec bolt/millpond-publishes-through-timbers-action`, run once
with no command after it, ran the one task that the branch's changes
affect, `root:format`:

```text
running the checks the worktree's own changes affect since ce90bc6 on bolt/millpond-publishes-through-timbers-action
▮▮▮▮ root:format (b10e352f)
formatted 88 files (0 changed) in 1.203s
passed: 1 task
recorded 1 result under its key for f9b34bd
```

## OpenSpec

- `openspec instructions apply --change millpond-declares-what-timber-releases --json`
  reads 4 tasks, 4 complete, 0 remaining, state `all_done`.
- `openspec validate millpond-declares-what-timber-releases --strict`
  prints `Change 'millpond-declares-what-timber-releases' is valid`.

## The tasks

Each task's done-when commands, run from the place's root:

| task | command | outcome |
|---|---|---|
| 1.1 | `treefmt --ci .config/timber.toml` | 0 changed |
| 1.1 | `nix eval --impure --expr 'builtins.fromTOML … == { … }'` | `true` |
| 1.1 | `git ls-files -- <paths> \| grep -v '^crates/millpond/'` | `.prototools`, `Cargo.lock`, `Cargo.toml`, `flake.lock`, `flake.nix` |
| 2.1 | `treefmt --ci cliff.toml` | 0 changed |
| 2.1 | `git grep -nF '.config/timber.toml' -- cliff.toml` | line 4 |
| 2.1 | `git grep -nF 'initial version' -- cliff.toml` | nothing |
| 2.2 | `moon run root:prose` | 0 errors, 0 warnings, 0 suggestions |
| 2.2 | `git grep -nF '.config/timber.toml' -- README.md` | line 78, the section; line 101, the table's row after `cliff.toml`'s |
| 2.2 | `git grep -nF 'v0.2.0' -- README.md` | nothing |
| 2.3 | `git grep -nF '.config/timber.toml' -- CLAUDE.md` | line 77, the sentence on millpond's versions |

The pages read by hand say what the tasks ask. `.config/timber.toml`'s
opening comment names `the-policy-is-read-from-a-landed-revision`,
`no-file-of-a-tree-carries-a-version`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
and `mains-ci-job-runs-timber-follow-after-its-publish`; the comment
above `[[component]]` says why it packs no output, why its paths, and why
the prefix `v`, naming `the-flakes-set-is-each-tool-at-a-release-tag`
and `millpond-is-released-as-boom-is`; the comment above `[version]`
says the bump and that `cliff.toml`'s `[bump]` gave it up to `v0.2.2`;
the last comment says that the signer, the acceptance and the
installations come with main's job. `cliff.toml` keeps the rest of its
opening comment. The README's "Releases" section names `v0.2.2` as the
newest release, in its words and its example.

## The spec

`specs/versioning/spec.md` adds three requirements to `versioning`.

**timber's policy declares millpond as one component of no output.**
Met. The `nix eval` above compares the whole of the parsed policy for
equality, so it holds one `component`, named `millpond`, with
`outputs = []` and `prefix = "v"`, no `projections` and no `build`
table. *The component as it lands*: met.

**The component's paths are what millpond's package is built from.**
Met.

- *The paths as they land*: the same `nix eval` gives the six paths in
  the spec's order.
- *The files that a version is made from*: `git ls-files` under the
  paths lists 92 files: the five at the root above, and the 87 tracked
  files under `crates/millpond/`, among them `build.rs`,
  `build/revision.rs` and `src/events/{mod,v1,v2}.rs`. `crates/` holds
  `millpond` alone.
- *The files that no host takes*: none of the 92 lies under `site/`,
  `openspec/`, `models/`, `schema/`, `docs/`, `.claude/`, `.github/`,
  `.config/` or `.moon/`, and none is `README.md`, `CLAUDE.md`,
  `cliff.toml`, `deny.toml`, `devenv.nix`, `devenv.lock`, `treefmt.nix`
  or `moon.yml`.

**timber's policy gives millpond's bump.** Met. The `nix eval` gives
`version` exactly `features_always_bump_minor = true` and
`breaking_always_bump_major = false`. *The bump as it lands*: met.

The change adds to `versioning` and contradicts none of its
requirements: `cliff.toml` still holds no `[bump]` table and no
`tag_pattern`, as *cliff.toml is the template of millpond's notes*
requires.

## Outcome

The change is ready to archive.
