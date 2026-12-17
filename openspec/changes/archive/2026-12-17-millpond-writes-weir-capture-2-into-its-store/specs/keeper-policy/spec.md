## ADDED Requirements

### Requirement: A rule whose match holds later waits in place of its move

Where the first rule whose match holds does so only at a later instant,
as a rule's soak does before its time has passed, the take SHALL make
no move, and the capture and its own signal SHALL land. millpond SHALL
keep the rule's wait as its own row, which the capture's event names in
the capture's one write: the signal that waits, the rule and the
instant the rule holds at (127, 128;
`a-rules-soak-waits-as-a-row-in-millpond`,
`a-capture-its-own-signal-and-a-rules-move-land-in-one-write`).

#### Scenario: A point release before its soak has passed

- **WHEN** the rule `point-releases` matches the level `patch` once the installation `production` has run it for `1d`, and the intake lands `release/npm/zod/3.23.10` at `2026-12-14T09:05:00Z`, whose offer states the soak of `production` since `2026-12-14T09:00:00Z`
- **THEN** one write commits its `v5.CaptureTaken`, which carries the capture and its own signal `release/npm/zod/3.23.10#1` and names that signal's wait on `point-releases`, holding at `2026-12-15T09:00:00Z`; the inbox holds the capture, its moves record no move of that signal, and no item of `point-releases` lists it
