# adapter-runs Specification

## Purpose
Runs of an inbox's adapters on their host: what a run is handed, when it
is refused, how its lines are taken, and the cursor and status it leaves
on its host; and the tick that runs each due adapter (20 to 30, 86 to 88;
C.1, C.3, C.4).

## Requirements

### Requirement: A run is handed what its settings and host give it

A run SHALL start the command the adapter's declaration names, in the
declaration's folder, with a fresh empty raw place, the cursor its last
complete run kept, its configuration from the inbox's settings in the file
`CAPTURE_CONFIG` names, and as variables the secrets its declaration names
from the host's secrets folder and no others (20, 30; C.1).

#### Scenario: A configured adapter's run

- **WHEN** the adapter `releases`, declared with a command and an empty schema and set to run on this host, is run
- **THEN** its command is started with `--raw-dir` naming an empty folder, and the lines it prints are taken

### Requirement: A trusted adapter's run sees only what it is given

A run of an adapter that the settings trust for advisories as it starts SHALL see
a `PATH` of fixed folders, the home folder that the computer's list of users gives
the account, an empty `TMPDIR` of its own, the host's variables of the locale, of
certificates and of a proxy, as the reference lists them, those that its
declaration names, and what the capture contract gives, and no other. Any other
adapter's run SHALL see millpond's own environment.

#### Scenario: A program of the same name

- **WHEN** millpond is started with a folder first on `PATH` that holds another `gh`, and the trusted adapter `headwater` runs `gh`
- **THEN** the `gh` of the fixed folders answers, and the other is not run

#### Scenario: A variable that nobody named

- **WHEN** millpond is started with `ACME_REGION`, `ACME_SITE` and `HTTPS_PROXY` set, and the declaration of `headwater` names `pass_env = ["ACME_REGION"]`
- **THEN** its run sees `ACME_REGION` and `HTTPS_PROXY`, and no `ACME_SITE`

### Requirement: A declaration names what its adapter needs

A declaration's table MAY name `pass_env`, a list of the host's variables, each by
its whole name, and `programs`, a list of programs, each by its name or an
absolute path. A value of another form, and in `pass_env` `PATH`, `HOME`, `TMPDIR`
and each name beginning `CAPTURE_`, SHALL be refused, naming the key.

#### Scenario: A prefix

- **WHEN** the declaration of `headwater` names `pass_env = ["GH_*"]`
- **THEN** it is refused, naming `adapter.headwater.pass_env` and `GH_*`, and no program is run

### Requirement: A trusted adapter that lacks a program is not run

A trusted adapter whose own program, or one that `programs` names, is not found in
the fixed folders or at its path SHALL NOT be run, and its status SHALL name the
program and say what to do. A trusted adapter that names a secret `PATH`, `HOME`
or `TMPDIR` SHALL NOT be run either. Where a trusted adapter's run is not complete,
one line after its last report SHALL name `pass_env` and `programs`, and claim no
cause.

#### Scenario: A program that is not there

- **WHEN** the declaration of the trusted adapter `headwater` names `programs = ["gh"]`, and no fixed folder holds `gh`
- **THEN** it is not run, and its status names `gh`, the folders, and says to install it in one of them or link it from one

### Requirement: An adapter lacking its configuration or secrets is not run

An adapter whose configuration does not fit its declaration's schema, or
one of whose secrets the host does not hold, SHALL not be run, and its
status SHALL say why (21).

#### Scenario: A missing secret

- **WHEN** an adapter's declaration names a secret the host's secrets folder does not hold
- **THEN** the adapter is not run, and its status says this host holds no such secret

### Requirement: An adapter runs only on its host and never twice at once

`millpond run <adapter>` SHALL refuse an adapter the settings place on
another host, and a run SHALL hold the adapter's lock in the inbox's
per-host state while it lasts, refusing another run while it is held and
breaking a lock older than the settings' staleness, and at once one that a
process of this host left as it was ended (3, 22).

#### Scenario: A run that was killed

- **WHEN** the process of a run of `releases` was killed, and `releases` runs again on that host a minute later
- **THEN** it breaks the lock that the killed run left, and runs

#### Scenario: An adapter of another host

- **WHEN** `millpond run releases` is asked on a host other than the one `[adapters.releases]` names
- **THEN** it is refused, naming the host the adapter runs on and this host

### Requirement: Only a complete run moves the cursor

A run SHALL be complete only where its adapter ends it with a completion
and exits with success, and only a complete run SHALL move the adapter's
cursor, to the last cursor it offered. A run that is not complete keeps
every capture it took (23, 24, 25).

#### Scenario: A run that offers a cursor

- **WHEN** an adapter's run offers a capture, the cursor `2026-11-19` and a completion, and exits with success
- **THEN** the run is complete and the adapter's cursor on this host is `2026-11-19`

### Requirement: Every run leaves its status on its host

Each run SHALL leave, in one file per adapter in the inbox's per-host
state written whole by replacing it, when it ran, whether it was complete,
why it was not run where it was not, its `weir-report/2`, and for a
failed run the last twenty lines its adapter reported, each secret's value
replaced by its name (26, 75, 86 to 88; C.3).

#### Scenario: A failed run's report

- **WHEN** an adapter holding a secret prints that secret's value on its standard error and exits with failure
- **THEN** its status is not complete, and its last report names the secret in place of its value

### Requirement: A tick runs each due adapter of its host

`millpond tick` SHALL run every adapter of the inbox that names the tick's
host and is due: never run there, or a time its schedule names has come
since its last run, missed times caught up once (28, 29; C.4).

#### Scenario: Due, then not due

- **WHEN** an adapter scheduled every five minutes is ticked at 10:03 having never run, and ticked again at 10:04
- **THEN** the first tick runs it and the second does not, and a later run holds the release the first took
