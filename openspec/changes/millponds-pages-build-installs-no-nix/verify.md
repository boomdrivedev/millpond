# Verify

The change `millponds-pages-build-installs-no-nix`, verified on
`change/millponds-pages-build-installs-no-nix` at `9f46631`, against
`bolt/millponds-pages-are-built-without-nix`. The work holds: the checks
pass, every task is done, the change is valid, and every requirement and
scenario of `site-pages` is met.

## The checks

`sluice exec bolt/millponds-pages-are-built-without-nix`, once, with no
command: passed, 7 tasks, recorded under their keys for `9f46631`.

| task | outcome |
|---|---|
| `models:typecheck` | passed |
| `root:licenses` | passed |
| `root:format` | passed |
| `millpond:format` | passed |
| `millpond:typecheck` | passed |
| `millpond:lint` | passed |
| `millpond:schema-generated` | passed |

The project `site` has no task tagged `check-static`, so the gate runs
none of its tasks.

## OpenSpec

- `openspec instructions apply --change millponds-pages-build-installs-no-nix --json`:
  state `all_done`, 3 of 3 tasks complete.
- `openspec validate millponds-pages-build-installs-no-nix --strict`:
  `Change 'millponds-pages-build-installs-no-nix' is valid`.

## The tasks' own checks

| task | check | outcome |
|---|---|---|
| 1.1 | `devenv shell -- bun --version` | `1.4.2` |
| 1.1 | `devenv shell -- treefmt --ci devenv.nix` | 0 changed |
| 1.1 | `site/package.json` set to `bun@0.0.0`, then `devenv shell -- true` | fails with `nixpkgs' bun is 1.4.2, and site/package.json's packageManager names bun@0.0.0`; `site/package.json` restored, the tree clean |
| 2.1 | `devenv shell -- moon run site:build` | passed, 6 pages built, `site/dist/index.html` written |
| 2.1 | `git grep -nF "command: 'bun ./node_modules/astro/bin/astro.mjs build'" -- site/moon.yml` | one line, `site/moon.yml:16` |
| 3.1 | `devenv shell -- treefmt --ci .github/workflows/pages.yml` | 0 changed |
| 3.1 | `git grep` of `nix`, `cachix`, `devenv`, `vale`, `prose` in the workflow's lines that are not comments | nothing |
| 3.1 | the workflow parsed by `Bun.YAML` and compared with its jobs, `needs`, `on` and steps | `true` |

The workflow's `permissions`, `concurrency` and job `deploy` are the same
as at `92d83c7`, the commit the change was cut after.

## The spec `site-pages`

### The pages workflow installs no Nix

Met. No step of `.github/workflows/pages.yml` installs Nix, adds
devenv, runs Nix or enters a devenv shell.

- *The workflow as it lands*: no line that is not a comment holds `nix`,
  `cachix` or `devenv`.

### The pages workflow reads no page for its words

Met. The jobs are `build` and `deploy`; `build` has no `needs`.

- *The jobs*: the jobs are `build` and `deploy`, and no line that is not a
  comment holds `vale` or `prose`.
- *A change to Vale's configuration alone*: `on.push.paths` is
  `site/**` and `.github/workflows/pages.yml` alone, so a push that
  touches only `.vale.ini` or `styles/` does not run the workflow.

### One file names the site's bun

Met. `site/package.json` names `bun@1.4.2` in `packageManager`. No other
file of the tree names that version of bun: `git grep` finds it
elsewhere only in this change's own prose (`proposal.md`, `design.md`,
`tasks.md`), which pins nothing. The step of `oven-sh/setup-bun@v2`
holds `bun-version-file: site/package.json` and no `bun-version`.

- *The pin as it lands*: the shell's `bun --version` prints `1.4.2`, the
  version `packageManager` names.
- *nixpkgs' bun moves*: with `packageManager` naming another version,
  the devenv shell does not start, and its error names both versions.

### The pages job builds the site as site:build does

Met. The steps of `build` are, in order, `actions/checkout@v5`;
`oven-sh/setup-bun@v2`; `bun install --frozen-lockfile` in `site`;
`bun ./node_modules/astro/bin/astro.mjs build` in `site` with
`ASTRO_TELEMETRY_DISABLED: '1'`; and `actions/upload-pages-artifact@v3`
with `path: site/dist`. No step runs `moon` or `bun run`.

- *The steps as they land*: the parse above compares them exactly.
- *The task in the shell*: `moon task site:build` resolves to `bun`
  with `./node_modules/astro/bin/astro.mjs build`, run in `site/`, with
  `ASTRO_TELEMETRY_DISABLED` `1`; `moon run site:build` writes
  `site/dist`.

## Not verified here

The workflow's run on a GitHub-hosted runner: it runs at the next push to
`main` that touches `site/` or the workflow, after this change lands.
