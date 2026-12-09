## MODIFIED Requirements

### Requirement: Every answer is JSON

Each command SHALL print one JSON value on success, and on failure SHALL
print `millpond: <why>` on standard error and exit 1 (64, 65).

#### Scenario: A tick's answer

- **WHEN** `millpond tick` runs
- **THEN** it prints one JSON object naming the drive, the host, the time, the adapters it ran, the landings it wrote, the sends of Boom's it read, the policy, the items it closed and sent, and its errors

#### Scenario: A tick's sends read

- **WHEN** a tick reads the send of the entry 42, taking one note and leaving one to flume
- **THEN** its answer's `notes` gives the entry 42 with the key taken and the note left, and the position 42

### Requirement: Status asks nothing and writes nothing

`millpond status --json` SHALL give, for this host, the drive and its
store; each of the drive's adapters that names this host, with its
cursor and last status; the policy's rules and host, or why it is
refused; the count and oldest event time of unmoved signals by source;
and millpond's position in Boom's sends with the last send read, its
entry, host and time. It SHALL ask no adapter, flume, sluice or boom,
and commit nothing (26, 67).

#### Scenario: An adapter's cursor

- **WHEN** the adapter `releases` completed a run offering the cursor `2026-11-19`
- **THEN** status gives `releases` with the cursor `2026-11-19`

#### Scenario: A drive with no cloud

- **WHEN** status is asked of the drive `local`
- **THEN** it names the drive `local` and the store `millpond_local`, and the store holds no event it did not hold before

#### Scenario: The position in Boom's sends

- **WHEN** a tick on `deneb` read the send of the entry 42, and status is asked with a fake boom that fails if it runs
- **THEN** status gives the position 42 and the send of the entry 42 read by `deneb`, and the fake boom was not run
