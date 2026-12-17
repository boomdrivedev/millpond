## ADDED Requirements

### Requirement: A rule whose match holds later waits in place of its move

Where the first rule whose match holds does so only at a later instant,
as a rule's soak does before its time has passed, the take SHALL make
no move: the capture's event SHALL name the rule's wait, its signal, its
rule and the instant the rule holds at, in the capture's one write
(127, 128; `a-rules-soak-waits-as-a-row-in-millpond`,
`a-capture-its-own-signal-and-a-rules-move-land-in-one-write`).

#### Scenario: A point release before its soak has passed

- **WHEN** the rule `point-releases` matches the level `patch` once the installation `production` has run it for `1d`, and the intake lands `release/npm/zod/3.23.10` at `2026-12-14T09:05:00Z`, whose offer states the soak of `production` since `2026-12-14T09:00:00Z`
- **THEN** its `v5.CaptureTaken` names the wait of `release/npm/zod/3.23.10#1` on `point-releases` until `2026-12-15T09:00:00Z`, the inbox's moves record no move of that signal, and no item of `point-releases` lists it

### Requirement: A capture that answers a wait is read by its rule alone

A capture whose offer names the wait it answers SHALL be read by that
wait's rule alone, which moves the signal that waits, waits on it again
or drops it; the capture SHALL have no signal of its own and SHALL not be
unread, and its event SHALL name the rule and the signal it answers
(127, 128; `a-rules-soak-waits-as-a-row-in-millpond`).

#### Scenario: A point release whose soak has passed

- **WHEN** the store holds that wait, and a run of `releases` lands `release/npm/zod/3.23.10/point-releases/20261214T090000Z` at `2026-12-15T09:01:00Z`, whose offer answers the wait of `point-releases` on `release/npm/zod/3.23.10#1` and states the same soak
- **THEN** its `v5.CaptureTaken` answers `point-releases` and `release/npm/zod/3.23.10#1` and joins that signal into the item `point-releases-20261215T090100Z`, the inbox's moves record the join by `rule:point-releases`, and the capture has no signal of its own and is not unread
