# Spec Delta

## MODIFIED Requirements

### Requirement: The intake

`millpond land` SHALL take capture-contract lines on standard input, with
`--raw-dir` naming the folder their raw files are in, and print weir's
report, `weir-report/2`, of what it took, held and refused, keeping no
cursor and no adapter's status (27, 106; C.1).

#### Scenario: Weir's conformance pack as a host

- **WHEN** every host case of weir's conformance pack is run against the binary, as `millpond land --drive local --limit <bytes>` with each step's flags, each case in a state folder of its own and its starting captures committed to that drive's store first
- **THEN** each printed report, and the inbox as read from the store, are what the pack expects
