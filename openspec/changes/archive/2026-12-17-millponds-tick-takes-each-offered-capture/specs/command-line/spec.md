## MODIFIED Requirements

### Requirement: Every answer is JSON

Each command SHALL print one JSON value on success, and on failure SHALL
print `millpond: <why>` on standard error and exit 1 (64, 65).

#### Scenario: A tick's answer

- **WHEN** `millpond tick` runs
- **THEN** it prints one JSON object naming the drive, the host, the time, the adapters it ran, the offers it took, the landings it wrote, the sends of Boom's it read, the policy, the items it closed and sent, and its errors

#### Scenario: A tick's sends read

- **WHEN** a tick reads the send of the entry 42, taking one note and leaving one to flume
- **THEN** its answer's `notes` gives the entry 42 with the key taken and the note left, and the position 42

#### Scenario: A tick's offers taken

- **WHEN** a tick takes the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** its answer's `offers` gives the key `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`

## ADDED Requirements

### Requirement: Status gives each offer that waits

`millpond status --json` SHALL give each offer that waits, the oldest
first in the store's order, with its key, its member, its surface,
whether it marks a new intent, and its time. It SHALL take none of them
(`words-the-control-plane-takes-are-offered-to-the-inbox`).

#### Scenario: An offer that waits

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `member-7f3a` at `2026-12-15T09:00:00Z`, not marked as a new intent, and status is asked
- **THEN** status's `offers` gives the key `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, the member `member-7f3a`, the surface `palette`, `new_intent` false and the time `2026-12-15T09:00:00Z`, and the store holds no event that it did not hold before

#### Scenario: No offer waits

- **WHEN** a tick took that offer, and status is asked
- **THEN** status's `offers` is empty
