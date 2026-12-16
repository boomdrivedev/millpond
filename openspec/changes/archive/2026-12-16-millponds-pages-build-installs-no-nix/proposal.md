# Proposal

## Why

`.github/workflows/pages.yml` installs Nix on a GitHub-hosted runner. Its
job `prose` installs Nix, adds devenv and runs Vale over the site's pages
and the README in the devenv shell. The site is no Nix package, and a
GitHub-hosted runner gets Nix only in a job that builds Nix packages
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).
A workflow that runs Vale over the pages reads Markdown for its words,
which no workflow does (`no-task-reads-markdown@a25dda6425d7`), so the job
cannot stay with Vale installed some other way.

The job `build` already installs no Nix, but two of its tools come from
outside the tree's pins. Its `bun-version` is a second pin of bun beside
the shell's, and no check fails when the two differ
(`tools-at-their-pinned-versions@274efe1244ff`). Its `bun run build` runs
Astro under the runner's Node.js, which the shell does not have and no
file of the tree pins.

## What Changes

- **The job `prose` goes.** No job of `pages.yml` installs Nix, adds
  devenv, enters a devenv shell or runs Vale. The job `build` no longer
  waits on `prose`, and the workflow no longer runs on a change to
  `.vale.ini` or `styles/` alone. Vale stays in the shell as `prose`, for
  a writer to run on their own pages.
- **One file names bun's version.** `site/package.json` names it in
  `packageManager`, as `bun@1.4.2`. `oven-sh/setup-bun` reads it from
  there by `bun-version-file`, and `devenv.nix` reads it from there and
  asserts that nixpkgs' bun is that version. The workflow holds no
  `bun-version`.
- **The job builds the site with the command of `site:build`.** The task
  `site:build` and the job each run `bun ./node_modules/astro/bin/astro.mjs build`
  in `site/`, with `ASTRO_TELEMETRY_DISABLED` set to `1`. So Astro runs
  under the pinned bun on the runner and in the shell, and never under the
  runner's Node.js. The job installs `site/bun.lock`'s packages with
  `bun install --frozen-lockfile`, uploads `site/dist`, and the job
  `deploy` does not change.

## Capabilities

### New Capabilities

- `site-pages`: how `.github/workflows/pages.yml` builds millpond's site
  for GitHub Pages: the tools it installs and the ones it does not, what
  it does not read, the bun it takes and the one file that pins it, and
  the command it builds with.

### Modified Capabilities

None.

## Impact

- Files: `.github/workflows/pages.yml`, `site/package.json`,
  `site/moon.yml`'s task `build`, and `devenv.nix`, where bun is given
  through the assert in place of `pkgs.bun`.
- GitHub: the next push to `main` that touches `site/` builds and deploys
  the site with no Nix and no prose job. The job reaches npm's registry
  and GitHub, as it does now.
- Boom: the decision
  `millponds-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`,
  which this change proposes, binding millpond.
- Other repositories: none. boom's and boomdrive's own changes take their
  pages jobs off Nix, each by its own design.
- Out of scope: the moon tasks `site:prose` and `root:prose`, which run
  Vale over the pages and the README as tasks of the `check-fast` layer.
  `no-task-reads-markdown@a25dda6425d7` forbids them too, but they are no
  part of the pages build. They wait on a later change of millpond's that
  takes Vale out of its tasks, as flume's
  `flumes-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says`
  did. None is planned yet.
