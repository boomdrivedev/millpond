# site-pages Specification

## Purpose
How `.github/workflows/pages.yml` builds millpond's site and publishes it to GitHub Pages from a GitHub-hosted runner: with no Nix, reading no page for its words, with the bun that one file of the tree pins, and with the command that the site's own task builds with.

## Requirements

### Requirement: The pages workflow installs no Nix

`.github/workflows/pages.yml` SHALL build and publish millpond's site with no Nix. No step SHALL install Nix, add devenv, run a command of Nix or enter a devenv shell, and no line of the workflow that is not a comment SHALL hold `nix`, `cachix` or `devenv` (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

#### Scenario: The workflow as it lands

- **WHEN** the lines of `.github/workflows/pages.yml` that are not comments are read
- **THEN** none holds `nix`, `cachix` or `devenv`

### Requirement: The pages workflow reads no page for its words

`.github/workflows/pages.yml` SHALL hold the jobs `build` and `deploy` alone, and no step SHALL run Vale or any other check of what the site's pages or the README say (`no-task-reads-markdown`). The workflow SHALL run on a push to `main` that touches `site/` or the workflow itself, and on `workflow_dispatch`.

#### Scenario: The jobs

- **WHEN** `.github/workflows/pages.yml` is read
- **THEN** its jobs are `build` and `deploy`, and no line that is not a comment holds `vale` or `prose`

#### Scenario: A change to Vale's configuration alone

- **WHEN** a push to `main` touches `.vale.ini` or a file under `styles/`, and no file under `site/` and not the workflow
- **THEN** the workflow does not run

### Requirement: One file names the site's bun

`site/package.json` SHALL name bun's version in its `packageManager`, as `bun@<version>`, and no other file of the tree SHALL name that version of bun. The job `build` SHALL get bun by `oven-sh/setup-bun@v2` with `bun-version-file: site/package.json` and no `bun-version`, and the devenv shell's bun SHALL be the version that `packageManager` names (`tools-at-their-pinned-versions`).

#### Scenario: The pin as it lands

- **WHEN** the devenv shell runs `bun --version`, and `.github/workflows/pages.yml` is read
- **THEN** `bun --version` prints the version that `site/package.json`'s `packageManager` names, and the step of `oven-sh/setup-bun@v2` holds `bun-version-file: site/package.json` and no `bun-version`

#### Scenario: nixpkgs' bun moves

- **WHEN** `devenv.lock` gives a nixpkgs whose bun is a version other than the one that `site/package.json`'s `packageManager` names
- **THEN** the devenv shell does not start, and its error names both versions

### Requirement: The pages job builds the site as site:build does

The job `build` SHALL install `site/bun.lock`'s packages with `bun install --frozen-lockfile` in `site/`, then run in `site/` the command of the task `build` of `site/moon.yml`, `bun ./node_modules/astro/bin/astro.mjs build`, with `ASTRO_TELEMETRY_DISABLED` set to `1` as the task sets it, and upload `site/dist`. No step SHALL run `moon` or `bun run`, so Astro runs under the pinned bun and never under the runner's Node.js.

#### Scenario: The steps as they land

- **WHEN** the job `build` of `.github/workflows/pages.yml` is read
- **THEN** its steps are, in order, `actions/checkout@v5`; `oven-sh/setup-bun@v2`; `run: bun install --frozen-lockfile` in `site`; `run: bun ./node_modules/astro/bin/astro.mjs build` in `site` with `ASTRO_TELEMETRY_DISABLED: '1'`; and `actions/upload-pages-artifact@v3` with `path: site/dist`

#### Scenario: The task in the shell

- **WHEN** `moon run site:build` runs in the devenv shell
- **THEN** it runs `bun ./node_modules/astro/bin/astro.mjs build` in `site/` with `ASTRO_TELEMETRY_DISABLED` set to `1`, and writes `site/dist`
