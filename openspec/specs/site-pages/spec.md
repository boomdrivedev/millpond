# site-pages Specification

## Purpose
How millpond's site is built and served: timber's component `site`, whose one archive the gates of main and of each bolt build on sluice's pool with no Nix and with the bun that one file of the tree pins, and whose Worker timber's apply deploys to https://millpond.boomdrive.dev. No workflow of millpond's own builds or deploys it.

## Requirements

### Requirement: The site is a component that timber publishes

`.config/timber.toml` SHALL declare the component `site`, with the one output `millpond-site.tar.gz` in the `file` ecosystem, the paths `site/**` and `.prototools`, and the prefix `site-v`, and SHALL name `site:archive` as the task that builds `millpond-site.tar.gz` (`a-site-is-a-component-that-timber-publishes-and-applies`).

#### Scenario: The component as it lands

- **WHEN** `.config/timber.toml` is read
- **THEN** it declares the component `site` with `outputs = ["millpond-site.tar.gz"]`, `paths = ["site/**", ".prototools"]` and `prefix = "site-v"`, and `[build.outputs."millpond-site.tar.gz"]` names `task = "site:archive"`

#### Scenario: A landing that changes the site alone

- **WHEN** a landing on main changes files under `site/` and no path of the component `millpond`
- **THEN** timber's publish names a version of `site`, tagged `site-v<version>`, and no version of millpond

#### Scenario: No workflow of the site's own

- **WHEN** `.github/workflows/` is read
- **THEN** no file holds `upload-pages-artifact`, `deploy-pages` or `setup-bun`

### Requirement: timber's apply deploys the site to its Worker

The installation `site.live` SHALL follow `beta` and deploy in GitHub Actions, under the setup `proto`, through timber's `cloudflare_workers` from `site/`, with the credential `cloudflare-sites` (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber`). `site/wrangler.jsonc` SHALL name the Worker `millpond-site` and its one custom domain, `millpond.boomdrive.dev`, the site of `site/astro.config.mjs`, at its root (`each-tools-site-is-served-at-its-own-name-under-boomdrive-dev`).

#### Scenario: The installation as it lands

- **WHEN** `.config/timber.toml` and `site/wrangler.jsonc` are read
- **THEN** `[installations.site.live]` follows `beta` with the target `cloudflare_workers`, the folder `site`, `archive = "millpond-site.tar.gz"` and the setup `proto`, and the Worker is `millpond-site` with the route `millpond.boomdrive.dev` as a custom domain

### Requirement: Every gate builds the site's archive on the pool

`.config/sluice.toml` SHALL require `site:archive` of main and of every bolt, so each version, a bolt's or main's, carries the archive its own merge built (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`). Each SHALL run it on the system `linux-x64` in the pool `forge` alone, and SHALL trust the signer `forge`.

#### Scenario: The gate as it lands

- **WHEN** `.config/sluice.toml` is read
- **THEN** `[branches.main]` and `[branches."bolt/*"]` each require `site:archive` beside `#check-static` and `#check-openspec` and no other check, so no gate runs a test while nobody uses millpond, trust `sessions` and `forge`, and give `site:archive` the system `linux-x64` in their `systems_for`, and `[place]` gives `site:archive` the pool `forge`

#### Scenario: main waits for a green job on GitHub

- **WHEN** `.config/sluice.toml` is read before a job with a Sluice that gives the new address of moon's plugins has passed on GitHub
- **THEN** `[branches."bolt/*"]` requires `site:archive`, the `require` list of `[branches.main]` holds it as a comment that says why, and its place, pool and system stay set for both

### Requirement: The pool takes its tools from .prototools and the hosts run the cheap checks

`[pools.forge]` SHALL name the setup `proto`, so its machines take their tools from `.prototools` (`a-pool-names-the-setup-of-its-machines`). `[place]` SHALL keep `#check-static`, `#check-fast` and `#check-openspec` on the hosts (`a-policy-lists-where-a-check-may-run`).

#### Scenario: The pool and the places as they land

- **WHEN** `.config/sluice.toml` is read
- **THEN** `[pools.forge]` names `setup = "proto"`, and `[place]` gives `#check-static`, `#check-fast` and `#check-openspec` the list `["hosts"]`

### Requirement: timber's publish takes the pool's build of the archive

`.config/timber.toml` SHALL list the signer `forge`, `.github/workflows/sluice.yml` on main, of the kind `verdict` for `site:archive` alone, and accept a version of the site only with its verdict of `site:archive`. The checks job of that workflow SHALL push each build its checks passed to timber's store by `boomdrivedev/timber-action/push`, so the publish takes the archive's cache entry and builds nothing (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`).

#### Scenario: The signer and the push as they land

- **WHEN** `.config/timber.toml` and `.github/workflows/sluice.yml` are read
- **THEN** the signer `forge` claims `verdict` of `site:archive` alone, `acceptance.require` asks forge's verdict of `site:archive`, and the checks job's step after sluice's action uses `boomdrivedev/timber-action/push`, named by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit

### Requirement: The pool's push step names timber's action by its major version or a fix build's commit

The push step of `.github/workflows/sluice.yml`'s checks job SHALL be `boomdrivedev/timber-action/push`, named by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).

#### Scenario: The push step's name while v1 is stuck

- **WHEN** `.github/workflows/sluice.yml` is read while timber-action's `v1` is stuck
- **THEN** its push step names `boomdrivedev/timber-action/push` by the full hash of its fix build's commit, under a comment that cites the claim and says why

### Requirement: The site's archive installs no Nix and reads no page for its words

The task `site:archive` of `site/moon.yml` SHALL read the bun that `.prototools` pins and no file of the devenv shell, so a runner set up by proto alone builds it, and no step of the pool's workflow SHALL install Nix (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`). It SHALL run no Vale and no other check of what the site's pages say (`no-task-reads-markdown`).

#### Scenario: The archive's inputs

- **WHEN** the task `archive` of `site/moon.yml` is read
- **THEN** its inputs name `/.prototools` and none of `/devenv.nix` or `/devenv.lock`, and its script holds no `vale`

### Requirement: One file names the site's bun

`.prototools` SHALL name bun's version, and no other file of the tree SHALL name that version of bun. The devenv shell's bun SHALL be the version that `.prototools` names, and a pool set up by proto installs bun from it (`tools-at-their-pinned-versions`).

#### Scenario: The pin as it lands

- **WHEN** the devenv shell runs `bun --version`
- **THEN** it prints the version that `.prototools`' `bun` names

#### Scenario: nixpkgs' bun moves

- **WHEN** `devenv.lock` gives a nixpkgs whose bun is a version other than the one that `.prototools` names
- **THEN** the devenv shell does not start, and its error names both versions

### Requirement: The site's archive builds the site as site:build does

The task `site:archive` SHALL install `site/bun.lock`'s packages for the build alone with `bun install --frozen-lockfile --production`, run the command of the task `site:build`, `bun ./node_modules/astro/bin/astro.mjs build`, with `ASTRO_TELEMETRY_DISABLED` set to `1`, and pack `site/dist` as `site/archive/millpond-site.tar.gz`, whose root is the site's root. Astro runs under the pinned bun, never a Node.js, and the lockfile's dev dependencies are not installed for it.

#### Scenario: The archive in the shell

- **WHEN** `moon run site:archive` runs in the devenv shell
- **THEN** it writes `site/archive/millpond-site.tar.gz`, whose entries hold `./index.html` at the root

#### Scenario: The task in the shell

- **WHEN** `moon run site:build` runs in the devenv shell
- **THEN** it runs `bun ./node_modules/astro/bin/astro.mjs build` in `site/` with `ASTRO_TELEMETRY_DISABLED` set to `1`, and writes `site/dist`
