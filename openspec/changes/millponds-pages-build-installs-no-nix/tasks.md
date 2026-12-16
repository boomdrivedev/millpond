# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root, as
written. Each comment that this change writes says its point, and names
a rule only as a claim in Boom, by the claim's name, as design.md names
it (`a-code-comment-says-its-point-or-names-a-claim`).

## 1. The shell's bun

- [x] 1.1 `site/package.json` gains `"packageManager": "bun@1.4.2"`,
  after `"type"`. `devenv.nix` reads that version from it and gives
  `packages` bun through an assert, in place of `pkgs.bun`, as design
  decision 2 lays out: `bunVersion` is `packageManager` with its `bun@`
  taken off, and `lib.assertMsg` fails where `pkgs.bun.version` differs,
  with a message that names nixpkgs' bun and `bun@<version>`. The
  comment above it says that `site/package.json` is the one file that
  names bun's version, that the pages workflow's setup-bun reads it from
  there too, and that a move of `devenv.lock` to another bun moves it,
  naming `tools-at-their-pinned-versions`. True when
  `devenv shell -- bun --version` ends with the line `1.4.2`;
  `devenv shell -- treefmt --ci devenv.nix` passes; and
  `t="$(mktemp)"; cp site/package.json "$t"; sed 's/"bun@1\.4\.2"/"bun@0.0.0"/' "$t" > site/package.json; devenv shell -- true 2>&1 | grep -F 'bun@0.0.0'; cp "$t" site/package.json; rm -f "$t"`
  prints the assert's message, which names nixpkgs' bun `1.4.2` and
  `bun@0.0.0`, and leaves `site/package.json` as the task wrote it.

## 2. The site's build

- [ ] 2.1 The task `build` of `site/moon.yml` runs
  `bun ./node_modules/astro/bin/astro.mjs build` with
  `env: {ASTRO_TELEMETRY_DISABLED: '1'}`, in place of `bun run build`.
  Its inputs, outputs, `deps` and tags stay as they are. The comment
  above it says that bun runs Astro's bin, so the build runs under the
  pinned bun and never under a Node.js, and that the pages workflow runs
  the same command with the same `env` (design decision 3). True when
  `devenv shell -- moon run site:build` passes and writes
  `site/dist/index.html`, and
  `git grep -nF "command: 'bun ./node_modules/astro/bin/astro.mjs build'" -- site/moon.yml`
  prints one line.

## 3. The pages workflow

- [ ] 3.1 `.github/workflows/pages.yml` builds and publishes the site as
  the spec `site-pages` says, and as design decisions 1, 2 and 4 lay it
  out. The job `prose` goes, and the job `build` waits on no job. The
  workflow runs on a push to `main` whose paths are `site/**` or
  `.github/workflows/pages.yml`, and on `workflow_dispatch`. The steps
  of `build` are `actions/checkout@v5`; `oven-sh/setup-bun@v2` with
  `bun-version-file: site/package.json` and no `bun-version`;
  `run: bun install --frozen-lockfile` with `working-directory: site`;
  `run: bun ./node_modules/astro/bin/astro.mjs build` with
  `working-directory: site` and `env: {ASTRO_TELEMETRY_DISABLED: '1'}`;
  and `actions/upload-pages-artifact@v3` with `path: site/dist`. Its
  permissions, its concurrency and the job `deploy` stay as they are.
  Its header comment keeps what it says of the Pages source, and says
  that the site is built with no Nix, from the bun that
  `site/package.json` names, by the command of `site:build`, and that
  nothing reads the pages for their words, naming
  `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`,
  `no-task-reads-markdown`, `tools-at-their-pinned-versions` and
  `millponds-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`.
  True when `devenv shell -- treefmt --ci .github/workflows/pages.yml`
  passes;
  `git grep -n -i -E 'nix|cachix|devenv|vale|prose' -- .github/workflows/pages.yml | grep -v -E '^[^:]+:[0-9]+:[[:space:]]*#'`
  prints nothing; and
  `devenv shell -- bun -e 'const w = Bun.YAML.parse(await Bun.file(".github/workflows/pages.yml").text()); console.log(Bun.deepEquals([Object.keys(w.jobs), w.jobs.build.needs, w.on, w.jobs.build.steps], [["build", "deploy"], undefined, {push: {branches: ["main"], paths: ["site/**", ".github/workflows/pages.yml"]}, workflow_dispatch: null}, [{uses: "actions/checkout@v5"}, {uses: "oven-sh/setup-bun@v2", with: {"bun-version-file": "site/package.json"}}, {run: "bun install --frozen-lockfile", "working-directory": "site"}, {run: "bun ./node_modules/astro/bin/astro.mjs build", "working-directory": "site", env: {ASTRO_TELEMETRY_DISABLED: "1"}}, {uses: "actions/upload-pages-artifact@v3", with: {path: "site/dist"}}]]))'`
  ends with the line `true`.
