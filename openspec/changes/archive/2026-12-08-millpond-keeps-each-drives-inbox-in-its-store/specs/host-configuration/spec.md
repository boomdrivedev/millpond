## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: Which inbox a command reaches

**Reason**: A drive has one inbox, millpond's store for the drive, so a command reaches a drive and no inbox of the host's file (`a-drive-copies-one-inbox-whole`).
**Migration**: Name the drive with `--drive <id>` or `MILLPOND_DRIVE`, else the command reaches the drive `local` (drive-store, A command names its drive).

### Requirement: Local and remote inboxes

**Reason**: No inbox is a branch of a repository, local or remote; each drive's inbox is its store, synced through the cloud (`every-tools-records-for-a-drive-are-its-livestore-store`).
**Migration**: Remove `[[inbox]]` from the host's configuration; the store syncs where an account's `host.toml` names its drive (drive-store, The store syncs while an account's host.toml names its drive).
