# Proposal

## New names

- `millpond/curate@2`: the kind that sorts a drive's inbox, as flume names it from the source `millpond`.
- `plugins/boomdrive/`: Millpond's Boomdrive plugin, with the kind at `flume/kinds/curate@2/`.
- `plugin`: the moon project of that folder, and `millpond-boomdrive`, its crate, which holds its tests.

## Why

Every agent that asks a person asks in one way: the same form, and the same few lines on how to ask. The agent that sorts a drive's signals has words of its own on it, and they teach only a part of the form. Its kind runs `millpond curate`, so it lies with Millpond (`a-kind-lies-with-the-tool-whose-program-it-runs-else-in-the-core-plugin@f86ebab399fe`), and this tree has not held it since version 0.6.0.

## What Changes

- Millpond's Boomdrive plugin comes back with one kind, `millpond/curate@2`. One agent sorts the inbox into one file, and the kind's program hands that file to `millpond curate`.
- The agent's instructions hold the shared text on how to ask, word for word: find it out first, one plain sentence, the first question decides, and the way to answer that is the least work for the person (`a-question-has-one-form-in-each-store-and-on-each-page@832a77bd13e6`).
- A sort keeps limits of its own: three questions at most, and no `advice`, no `view` and no `writes`. It asks through its file alone.
- Notes that disagree are one question that offers each side (`two-notes-that-disagree-are-one-question-that-picks-one@de65e7aa3f4d`).
- The agent reads the inbox with `millpond signals --unmoved --take`, so a sort takes the words that still wait.
- Whole files of a sort lie beside the kind's tests, and Millpond's own reader of such a file reads each of them in a test.
- The plugin is a project of moon, with its own format, lint and tests. The site says that Millpond gives the kind.

## Capabilities

### New Capabilities

- `curation-kind`: the kind `millpond/curate` that Millpond's Boomdrive plugin gives: its package, its stages, how its agent reads the inbox and asks, and how its program hands the file over.

### Modified Capabilities

- `versioning`: the component's paths take the plugin's folder too, so a landing that changes the kind makes a version.

`curation` already holds a file's `questions` to the form and to three parts, and none of its requirements changes.

## Impact

- New: `plugins/boomdrive/`, a member of the Cargo workspace, which takes `weir-kinds` at the revision of weir that `Cargo.toml` names.
- Changed: `Cargo.toml`, `Cargo.lock`, `.moon/workspace.yml`, `moon.yml`, `treefmt.nix`, `.config/timber.toml`, `crates/millpond/moon.yml`, one test in `crates/millpond/src/curation.rs`, `CLAUDE.md`, `README.md` and `site/src/content/docs/how-it-works.mdx`.
- No command, no event and no setting of `millpond` changes.

## Out of scope

- Giving the plugin to a computer with Boomdrive's set, and launching the kind from it. Each is planned as a unit of its own, and until both are done a drive sorts as it does today.
- A picture for each choice, what a choice costs, steps, files and asking back. They wait on the publish of the form that holds them.
