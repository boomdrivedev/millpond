# Design

## Context

See proposal.md for why. `.github/workflows/pages.yml` has three jobs on
`ubuntu-latest`:

- `prose` installs Nix by `cachix/install-nix-action`, adds devenv's
  cache and devenv, and runs `devenv shell -- prose`, Vale over
  `site/src/content/docs` and `README.md`.
- `build` waits on `prose`. It gets bun by `oven-sh/setup-bun@v2` with
  `bun-version: 1.4.2`, runs `bun install --frozen-lockfile` and
  `bun run build` in `site/`, and uploads `site/dist`.
- `deploy` publishes the upload by `actions/deploy-pages`.

The devenv shell gives bun as `pkgs.bun`, nixpkgs' build at `devenv.lock`,
whose version is 1.4.2. No file of the tree says that the shell's bun and
the workflow's are one version, and no check fails when they differ. The
shell has no Node.js. So `bun run build` in the shell runs Astro's bin,
whose first line asks for `node`, under bun, which stands in for a
missing `node`. On the runner, `node` is the image's Node.js, so the same
command runs Astro under it.

`devenv.nix` already reads a version from one file of the tree: Rust's
toolchain is the one that `.prototools` names, and the shell reads it
from there. It asserts nixpkgs' cargo-deny to be the version that it
names.

The family's other sites do the same work in three ways. flume's
`pages.yml` has no prose job, and builds with `oven-sh/setup-bun` at a
version in the workflow. timber's `site:toolchain` compares the shell's
bun with the workflow's `bun-version`
(`timbers-shell-carries-buns-own-release-build`). boom's and boomdrive's
changes that take their pages jobs off Nix keep a `bun-version` in the
workflow and add a test that holds it to `devenv.nix`'s version
(`booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`,
`boomdrives-pages-job-takes-the-shells-bun-and-node-by-their-setup-actions-and-installs-no-nix`,
each proposed).

The claims that bind this change:

- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`
- `no-task-reads-markdown@a25dda6425d7`
- `tools-at-their-pinned-versions@274efe1244ff`
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@12e7e66d6bbd`,
  which a job that runs no family tool, such as a build of a site with
  `oven-sh/setup-bun`, does not break
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`

## Goals / Non-Goals

**Goals:**

- No job of `pages.yml` installs Nix, enters a devenv shell or reads a
  page for its words.
- The job builds with the bun that the shell has, and one file of the
  tree names that bun's version.
- The job and `site:build` run one command, so Astro runs under the
  pinned bun on the runner and on a host.

**Non-Goals:**

- The moon tasks `site:prose` and `root:prose`, and the devenv script
  `prose` (see proposal.md, Impact).
- A pin of the actions by their commits. Each action stays at its major
  tag, as `release.yml`'s does.
- Where the site's packages come from. The job installs `site/bun.lock`
  from npm's registry and GitHub, as it does now.

## Decisions

### 1. The job `prose` goes, and Vale stays in the shell

`pages.yml` holds the jobs `build` and `deploy` alone. `build` waits on
no job. The workflow runs on a push to `main` that touches `site/**` or
`.github/workflows/pages.yml`, and on `workflow_dispatch`: `.vale.ini`
and `styles/**` leave its paths, because no job reads them. The devenv
script `prose` stays, for a writer to run on their own pages.

Options:

1. The job goes (chosen). flume's pages workflow did the same
   (`flumes-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says`).
2. The job stays, and installs Vale by its own action or from its
   release. It installs no Nix, but a workflow that runs Vale over the
   pages breaks `no-task-reads-markdown`, which names such a job.
3. The job stays as it is. It breaks both claims.

### 2. `site/package.json` names bun's version, and devenv.nix asserts it

`site/package.json` gains `"packageManager": "bun@1.4.2"`. It is the one
file that names bun's version:

- The job's `oven-sh/setup-bun@v2` step reads it by
  `bun-version-file: site/package.json`, and holds no `bun-version`.
  setup-bun takes the version after `bun@` in `packageManager`.
- `devenv.nix` reads it with `builtins.fromJSON` and `lib.removePrefix`,
  and gives `packages` bun through an assert, in place of `pkgs.bun`:

  ```nix
  bunVersion = lib.removePrefix "bun@" (builtins.fromJSON (builtins.readFile ./site/package.json)).packageManager;
  bun =
    assert lib.assertMsg (pkgs.bun.version == bunVersion)
      "nixpkgs' bun is ${pkgs.bun.version}, and site/package.json's packageManager names bun@${bunVersion}";
    pkgs.bun;
  ```

So the shell does not start where nixpkgs' bun and `packageManager`
differ, and its error names both. The commit that moves `devenv.lock` to
another bun moves `packageManager` with it, and the job then installs
the same bun. bun does not read `packageManager`, so `bun install
--frozen-lockfile` and `bun.lock` do not change: an install with the
field, at bun 1.4.2, left `bun.lock` byte for byte as it was.

Options:

1. One pin in `packageManager`, read by setup-bun and asserted by
   `devenv.nix` (chosen). No two files pin bun, so no check of two pins
   is needed (`tools-at-their-pinned-versions`). It is how the shell
   takes Rust from `.prototools`.
2. boom's and boomdrive's: a `bun-version` in the workflow, and a test
   that fails where it differs from `devenv.nix`'s version. millpond has
   no project whose test reads its workflows, so this adds one, and the
   check holds only where someone runs it, since no gate runs a test.
3. timber's: a task that compares the shell's `bun --version` with the
   workflow's `bun-version`. It reads the tool from outside the tree, so
   moon never replays it, and it is a test no gate runs too.
4. A `.bun-version` file. setup-bun reads it, but it is a new file type,
   which treefmt must own or exclude with its reason, for one line that
   `package.json` holds as well.
5. `engines.bun` in `package.json`. setup-bun reads it after
   `packageManager`, but `engines` holds a range by its convention, and
   the pin is one version.

The family's pages jobs take the shell's bun by option 1 here and by
option 2 in boom and boomdrive. Both give a job the shell's bun. The
proposed decision of this change binds millpond alone, and boom's and
boomdrive's bind their own trees.

### 3. `site:build` and the job run Astro's bin under bun

The task `build` of `site/moon.yml` runs
`bun ./node_modules/astro/bin/astro.mjs build`, with
`env: {ASTRO_TELEMETRY_DISABLED: '1'}`. The job's build step runs the
same command in `site/`, with the same `env`. No step runs `moon` or
`bun run`. The task's inputs, outputs and `deps` do not change.

Options:

1. Astro's bin run by bun, by its path, in both (chosen). It is boom's
   `site:build`, so the family's sites that build under bun run Astro
   one way. The build runs under the pinned bun wherever it runs.
2. `bun run build`, as now. On the runner it runs Astro under the
   image's Node.js, which no file of the tree pins and no check runs.
3. `bun --bun run build`. It runs under bun too, but the family would
   have two ways to say one thing.
4. `actions/setup-node` at a pinned Node.js, as boomdrive's job takes
   its shell's. millpond's shell has no Node.js, so this adds a tool
   that the shell does not have.

`ASTRO_TELEMETRY_DISABLED` keeps the build from sending Astro's
telemetry, on a host and on the runner alike.

### 4. The workflow says how it gets its tools

`pages.yml`'s header comment says that the site is built with no Nix,
from the bun that `site/package.json` names, by the command of
`site:build`, and that nothing reads the pages for their words. It names
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`,
`no-task-reads-markdown`, `tools-at-their-pinned-versions` and
`millponds-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`.
The comments of `devenv.nix`'s bun and of `site:build` say their point
and name the same claims where they rest on one
(`a-code-comment-says-its-point-or-names-a-claim`).

### 5. Boom holds the decision

This change proposes one decision to Boom,
`millponds-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`,
binding millpond, whose cause is
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`
and whose body is decisions 1 to 3. millpond keeps no `docs/adr/` yet,
and Boom holds the family's decisions.

## Risks / Trade-offs

- [The job runs Astro under bun for the first time] → The shell's build
  already runs Astro under bun, since the shell has no Node.js. The
  first push to `main` that touches `site/` runs the job, and a failed
  build deploys nothing, so the published site stays as it was.
- [setup-bun installs its newest bun where it reads no version] → The
  shell reads the same field, and does not start without it, so a tree
  whose shell starts names the version.
- [Vale no longer runs before a publish] → A writer runs `prose` on the
  pages that they change, and `site:prose` stays in the `check-fast`
  layer, which no gate requires.
- [A move of nixpkgs' bun stops the shell] → The error names both
  versions, and one line of `site/package.json` moves with
  `devenv.lock`.

## Migration Plan

The change lands on the bolt through sluice's queue, and on `main` with
the bolt. The next push to `main` that touches `site/` builds and
deploys with no Nix. A revert of the change's commits restores the
workflow, the task and the shell as they were.
