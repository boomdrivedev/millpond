# millpond

The inbox for events that should change a repository's work: it runs
adapters, lands each capture once by key, banks raw material off git,
serves the tools a curation session works through, and sends an item to
one worktree. Its first working version is built: the intake, runs and
ticks, the keeper's policy and a rule's send to flume, in one Rust crate,
`crates/millpond`, on weir's crates at one revision of weir's main.

The design is in boomdrivedev/blueprints: the capture design,
`design/capture/design.md`, and its plan, `plan.md` beside it, from
which millpond's statement, `design/millpond/requirements.md`, is
written. This repository cites the statement's clauses by number and
never restates them. Where this repository and the design disagree, the
design wins.

## The family

**The family.** This tool works with the others of the Boomdrive
family: sluice (the merge queue), Flume (places and their agents),
Boomdrive (the runner), timber, weir and boom. Each tool's statement is
in boomdrivedev/blueprints, `design/<tool>/requirements.md`. Before
designing or fixing a behavior here, look at how the related tools do
the same thing, in their code and their statements: readiness,
configuration, credentials, retries, what a place is. Where two tools do
one thing, reconcile them into one design with one owner the others call
or cite, and say so in the design. Never fix one tool alone when the
cause is that the tools differ.

## Specs

**Specs.** `openspec/specs/` holds millpond's capabilities as built. A
change, new behaviour designed as one, alters the specs through an
OpenSpec change: a proposal, a delta spec, and tasks, validated with
`sluice exec main -- check-openspec`, a check that goes
through sluice (`every-build-and-test-of-an-agent-counts-in-its-hosts-room`),
and archived with `openspec archive`, so
the spec reconciles. A fix or a chore that changes what a spec states
edits that spec's text in the same commit as the fix. It writes no
OpenSpec change: no proposal, no design, no tasks and no archive. The
person, 2026-12-18: "It just seems ridiculous to write an OpenSpec
change for what amounts to one tiny config version fix". OpenSpec's skills
and commands under `.claude/` are tracked as the family's pinned
OpenSpec writes them (`openspec init --tools claude --profile custom`),
as timber's are.

## Rules

The rules are in `docs/architecture/`: `core.md` binds wherever a change
is made, and an area page, when one exists, binds the paths its
frontmatter names. The decisions behind them are `docs/adr/`, one MADR
record each, proposed until the operator's yes. The founding records and
`core.md` are written from the statement (plan step P2), and the import
below brings `core.md` in once it is written. A design or a commit that
relies on a rule cites its id; one that departs from a rule says which
and why. Where `docs/architecture/` and the narrative docs disagree,
`docs/architecture/` wins. A rule is sent to `core.md` or its area page
with an id, the next free number in its area, amended in the same commit
as the decision that changes it.

@docs/architecture/core.md

## Structure

The drawing of what runs in millpond and what it keeps, in C4, is `structure/millpond.c4`.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names a
  file that it does not read is a fault to mend, not a fact to live
  with. Here `millpond:lint` and `millpond:test` name the whole of the
  one crate, so each edit of it runs both.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run.
- See what an edit costs: `sluice exec main -- moon run <project>:<task>
  --summary`. A check of more than 30 seconds that ran though your edit
  can't change its answer goes into your report, with its input that is
  too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Before you commit the piece: `sluice exec main -- moon run :test :lint
  --affected`. It runs only what your uncommitted edits touch. After a
  commit it finds nothing, so then add `--base origin/main`.
- After a failure, run the failed test alone until it passes.
- Then submit. The merge runs no tests here while the tool is being
  shaped.
- Don't write tests to hold a shape that may still change.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`, and each build, check or test through
sluice, `sluice exec main -- <command>`, which runs it in the devenv's
environment (`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).
moon runs the checks, tagged by layer
(`.moon/workspace.yml`). `.config/sluice.toml` requires `#check-static`
and `#check-openspec` of every branch, for the projects a candidate affects.
`site:archive`, the one task placed on GitHub alone, is required of every
bolt. It is off on main since 28 December 2026, until a job with a Sluice that
gives the new address of moon's plugins has passed on GitHub.
While nobody uses millpond, a merge checks format, lint, types and specs,
and the tests run by hand. No slow tier is in any gate: the user,
2026-12-03, "we do not want the slow tests running anywhere".

| tag | what | who requires it |
|---|---|---|
| `check-static` | each project's format, lint and typecheck: the root's format (treefmt), the license of each crate the build resolves (cargo-deny, `deny.toml`) and each commit's message since the last `v*` tag (git-cliff, `cliff.toml`); the crate's rustfmt and its Clippy, which is its type check too; the plugin's rustfmt and its Clippy; the models' allium check | every bolt and main |
| `check-fast` | the root's format (treefmt), its license check (cargo-deny), its check of the commits' messages (git-cliff) and the README's prose (Vale); the crate's format, lint (Clippy, its type check too) and tests, weir's conformance pack among them; the plugin's format, lint (Clippy) and tests; the models' allium check; the site's prose (Vale) and its build | no branch: run by hand |
| `check-openspec` | the root's `openspec`: plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, over the specs and each open change, validated as it would archive | every bolt and main |
| none: `millpond:schema-stable` | the pinned set of `boomdrivedev/schemas` marks each version of millpond's store stable (`each-tool-offers-only-schema-versions-the-cloud-speaks`) | no branch, while no account outside our own holds data, so main may pin a beta set (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`); main alone from the first such account, and a bolt may still pin a beta set |

main and every bolt take changes only through sluice's merge queue,
which lands a submission once the tasks its branch requires pass on
the combination; nothing is pushed to either by hand. No file of the
tree carries a version: git-cliff, in timber's publish, names each
version, and timber tags the commit main landed, with `cliff.toml` the
template of the notes and `.config/timber.toml` declaring millpond to
timber as a component of no output, with the paths that version it,
the prefix `v` and its bump, and the site as a component of one
archive, `millpond-site.tar.gz`, with the prefix `site-v`, whose Worker,
`millpond-site` at https://millpond.boomdrive.dev, follows beta. No tag
is made or pushed by hand.

`.github/workflows/` holds three files and no other: sluice's pool,
`sluice.yml` and `sluice-pr.yml`, which `sluice init actions --force`
writes from `.config/sluice.toml`, with timber's push step kept: a
checks job, by one step of sluice's action, which builds the site's
archive that main's gate requires on the pool's `linux-x64`, and in
`sluice.yml` a sign job, by one step of `boomdrivedev/sluice-action/sign`,
for a run and a pull request's head alike; and timber's one workflow,
`timber.yml`, which `timber init actions` writes from the policy and
nothing edits but its `registry` line and its action's hash. Its one
step, timber's action, publishes and follows each push to main, and
applies each installation the cloud dispatches. A job of any other kind goes to its owner: a check to a
moon task in the gate, a release or a site to a component of
`.config/timber.toml` and its installation.

Run the gate's layers through sluice, so the agents on this host take
turns under its bound: once your work is committed, `sluice exec main`
for the gate's checks, no test among them, and `sluice exec main -- moon run
<project>:<task>` for one task. The projects are those `.moon/workspace.yml` lists:
`millpond` (`crates/millpond`), `plugin` (`plugins/boomdrive`, Millpond's
Boomdrive plugin: the package of the kind `millpond/curate`), `site`
(`site/`, timber's component `site`), `models` (`models/`) and `root`.
`sluice exec main -- moon run :#check-static` runs the static layer,
`sluice exec main -- check-fast` the fast layer, with the tests
(`moon run :#check-fast`), and `sluice exec main -- check-openspec` the
check of the specs, each under sluice's bound, as every build,
check and test an agent runs, a quick narrow one among them
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).
A project's `test` always runs its whole suite and takes no argument after `--`. One test file runs by its
project's `test-files`, which is never cached, as
`sluice exec main -- moon run millpond:test-files -- --test end_to_end flow::`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). The site's
own notes are `site/README.md`.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched; the
gate's `root:commits` refuses any other.
