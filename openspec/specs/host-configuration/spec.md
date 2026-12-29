# host-configuration Specification

## Purpose
The host's configuration and directories (C.3): the adapters'
declarations a host can run, where its secrets lie, its name, and where
it keeps each drive's raw bank and per-host state. The file names no
inbox: a command reaches a drive, whose inbox is millpond's store for the
drive.

## Requirements

### Requirement: The host's configuration file

millpond SHALL read the host's configuration from the file `MILLPOND_CONFIG`
names, else `$XDG_CONFIG_HOME/millpond/config.toml`, a missing file being
an empty configuration: its `host` name, else the machine's short
hostname; its `secrets` folder; and its adapters' `declarations`. A file
that names `[[inbox]]` SHALL be refused, naming it and saying that each
drive's inbox is millpond's store for the drive, which `--drive` names
(C.3).

#### Scenario: No configured name

- **WHEN** the configuration names no `host`
- **THEN** the machine's short hostname names the host in pointers, settings and events

#### Scenario: A configuration that names an inbox

- **WHEN** the configuration holds an `[[inbox]]` with a repository and a branch
- **THEN** every command is refused naming `inbox`, and saying that a drive's inbox is its store, named by `--drive`

### Requirement: Only the host's own settings give trust

The host's own settings SHALL be the file `.config/millpond/config.toml` in the
home folder that the computer's list of users gives the account that runs
millpond, read with no `MILLPOND_CONFIG` set. A file at any other place SHALL be
read as before and SHALL give no trust, and no field of a file SHALL say that it
is the host's own (`instant-updates-have-brakes-alerts-and-an-off-switch`).

#### Scenario: A file that a variable names

- **WHEN** `MILLPOND_CONFIG` names a file, or `XDG_CONFIG_HOME` or `HOME` moves the folder that millpond reads
- **THEN** the command runs by that file, and no run by it counts as a trusted adapter's

### Requirement: Each inbox's host directories

Each drive's inbox SHALL have its raw bank under
`$XDG_DATA_HOME/millpond/<drive>` and its per-host state, each adapter's
cursor, status and lock, under `$XDG_STATE_HOME/millpond/adapters/<drive>`,
each defaulting under `$HOME` as XDG does, and neither in the store's
folder (82; C.3).

#### Scenario: The family inbox's bank

- **WHEN** the inbox of the drive `family` banks a capture on a host with `XDG_DATA_HOME` set
- **THEN** its raw files are under `$XDG_DATA_HOME/millpond/family/<key>/`

#### Scenario: An adapter's cursor

- **WHEN** the adapter `releases` of the drive `local` completes a run offering the cursor `2026-11-19`
- **THEN** its cursor is kept under `$XDG_STATE_HOME/millpond/adapters/local/`, and no event of the store holds it
