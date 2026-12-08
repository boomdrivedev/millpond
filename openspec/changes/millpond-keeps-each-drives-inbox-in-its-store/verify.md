# Verify: millpond-keeps-each-drives-inbox-in-its-store

Verified on `change/millpond-keeps-each-drives-inbox-in-its-store` at
`b0b5471`, 2026-12-08. The change is **not archived**: the whole checks
fail, and one requirement is not met.

## The whole checks

Each was run once, through sluice, as `CLAUDE.md` names them.

| run | outcome |
|---|---|
| `devenv shell -- sluice exec main` (the gate, `#check-static`) | passed: 6 tasks (`root:format`, `millpond:format`, `millpond:lint`, `millpond:typecheck`, `millpond:schema-generated`, `models:typecheck`), recorded for `b0b5471` |
| `devenv shell -- sluice exec main -- moon run :#check-fast` | **failed**: `millpond:test` exited 101; every other task passed (`root:format`, `root:prose`, `root:hooks`, `millpond:format`, `millpond:lint`, `millpond:typecheck`, `millpond:schema-generated`, `models:typecheck`, `site:install`, `site:prose`, `site:build`) |

`millpond:test` ran the library's unit tests, 38 passed and 1 failed:

```
---- store::write::tests::a_sends_event_carries_only_the_record_it_adds stdout ----
thread 'store::write::tests::a_sends_event_carries_only_the_record_it_adds' panicked at crates/millpond/src/store/write.rs:319:13:
assertion `left == right` failed: [SendRecord { item: "family-20261119T101000Z", target: "place:update:first:~/a", brief: Some("## sluice v0.97.0\n\n- what changed\n"), sent_at: "2026-11-19T10:11:00Z", outcome: Open }]
  left: 1
 right: 2
test result: FAILED. 38 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
error: test failed, to rerun pass `-p millpond --lib`
```

The test commits two `ItemSent` of one item and expects the read to hold
both sends. The read passes over the second, "the item holds a send"
(`crates/millpond/src/store/read.rs`), as drive-store's *An event the
inbox before it settles is passed over* and rule-sends' *One send per
item, recorded after the launch* require. The test contradicts the spec
that the read keeps.

Since cargo stops at the first test program that fails, the binary
tier, `crates/millpond/tests/end_to_end/` (`flow` and `pack`), did not
run, and no scenario proven only there is proven by this run.

## OpenSpec

| command | outcome |
|---|---|
| `openspec instructions apply --change millpond-keeps-each-drives-inbox-in-its-store --json` | `state: all_done`, 21 of 21 tasks done |
| `openspec validate millpond-keeps-each-drives-inbox-in-its-store --strict` | `Change 'millpond-keeps-each-drives-inbox-in-its-store' is valid` |

The five claims tasks 2.6 and 3.10 propose each answer `boom show` as
proposed, no version accepted: `millponds-inbox-is-weirs-records-laid-in-its-stores-order`,
`a-millpond-command-opens-its-store-only-to-read-or-write-it`,
`millpond-takes-its-drive-from-drive-millpond-drive-or-local`,
`millponds-settings-are-the-newest-settingsset-of-its-store` and
`millponds-raw-bank-and-each-adapters-state-stay-on-their-host`.

## The requirements against the work

### Not met

- **command-line, Every command takes its drive.** The requirement says
  `tick`, `status`, `items` and `settings` SHALL name the drive in their
  answer. `millpond items` answers `items::listing(&read.inbox)`
  (`crates/millpond/src/main.rs`), a bare array of items that names no
  drive; `tick`, `status` and `settings` each name it.

### Proven only in part

- **drive-store, Two landings at once.** `store::hold`'s
  `a_second_opening_waits_and_opens_once_the_first_shuts` proves the
  second opening waits and opens once the first shuts. No test has the
  second command take its release and the inbox hold both captures, as
  the scenario's THEN says.

### Unproven in this run

These scenarios have their tests in `end_to_end`, which did not run:
intake's *Fourteen offers in one run*, *The notes banked*, *Weir's
conformance pack as a host* and *An import written, and again* (its
unit half, `take::an_import_of_held_keys_commits_nothing`, passed);
keeper-policy's *The family's rule gathers a release*; rule-sends'
*A window not yet closed*, *The first tick after the window*, *A second
tick* and *The place's work lands*; command-line's *A tick's answer*,
*An adapter's cursor* and *A branch named*; host-configuration's *An
adapter's cursor*; drive-store's *Read back as written*; and
inbox-settings' *The newest settings stand* as the binary takes them.

### Met, by tests that passed

- drive-store: *The local drive's store* (`store::open`, `status`);
  *The drive from the environment* and *A drive of no drive's form*
  (`store::drive`'s table, `crates/millpond/src/store/wrong/drive/`);
  *No account names the drive* and *An account names the drive and the
  cloud does not answer* (`store::open`, `status`); *A schema changed
  and its Rust not* (`millpond:schema-generated`,
  `store::the_generated_events_are_what_weir_writes`); *A capture's
  event* (`store::write`); *One key taken on two hosts*
  (`store::read`, `status::a_capture_passed_over_is_listed`); *A store
  held past the wait* (`store::hold`); *A landing while the cloud does
  not answer* (`store::write`, `status`).
- keeper-policy: *A join brought after the close* and *One item made on
  two hosts* (`store::read`), and the property test
  `any_interleaving_of_two_hosts_reads`.
- host-configuration: *No configured name* and *A configuration that
  names an inbox* (`host`'s table, `crates/millpond/src/host/wrong/`);
  *The family inbox's bank* (`host::a_drives_inbox_has_its_folders_under_xdgs`).
- inbox-settings: *An unknown field*, *No settings recorded*, *Settings
  that do not read*, *The newest settings stand* and *Asking a drive
  with no settings* (`settings`'s table and unit tests).
- command-line: *A drive with no cloud*, *The sync of a drive with no
  cloud* and *A capture passed over* (`status`).

## What goes back to the code stage

1. `store::write::tests::a_sends_event_carries_only_the_record_it_adds`
   fails: it expects the read to hold two sends of one item, which the
   read passes over by the spec.
2. `millpond items` names no drive in its answer, which command-line's
   *Every command takes its drive* requires.
3. The binary tier, `end_to_end`, has not run green on this branch.
4. *Two landings at once* has no test of its THEN: the second take
   landing its release and the inbox holding both captures.
