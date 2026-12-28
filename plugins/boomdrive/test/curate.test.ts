// The kind that sorts a drive's inbox, millpond/curate: what its
// kind.toml declares, and its program, bin/hand-over.sh, run over a scratch
// folder as flume lays a place's own folder out, with a stand-in for
// millpond first on its PATH. What a file must hold is millpond's to check,
// and its own tests hold it. No test reads the kind's prompt
// (no-task-reads-markdown).

import { spawnSync } from "node:child_process";
import {
  accessSync,
  chmodSync,
  constants,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { addressMissing, drive, place, quoted, sorted } from "./curate-examples";
import { declaration, isTable, kindsOf, packageDir, stagesOf, type Table } from "./declaration";

const dir = packageDir("curate@1");

function curate(): Table {
  const kinds = Object.fromEntries(kindsOf(declaration(dir)));
  expect(Object.keys(kinds)).toEqual(["curate"]);
  return kinds.curate;
}

/** The region `main`, and each of its states by its name. */
function main(): { initial: unknown; states: Record<string, Table> } {
  const regions = curate().regions;
  if (!isTable(regions)) throw new Error("curate declares no regions");
  expect(Object.keys(regions)).toEqual(["main"]);
  const region = regions.main;
  if (!isTable(region) || !isTable(region.states)) throw new Error("main declares no states");
  const states: Record<string, Table> = {};
  for (const [name, state] of Object.entries(region.states)) {
    states[name] = isTable(state) ? state : {};
  }
  return { initial: region.initial, states };
}

describe("curate@1", () => {
  it("gives no key beside those that weir's form of a statechart names", () => {
    expect(Object.keys(curate()).sort()).toEqual([
      "branch",
      "label",
      "lands",
      "regions",
      "starts_unready",
      "title",
      "version",
    ]);
  });

  it("lands and starts unready, so that its place ends by itself with nothing to land", () => {
    const kind = curate();
    expect(kind.lands).toBe(true);
    expect(kind.starts_unready).toBe(true);
    expect(kind.branch).toBe("curate");
  });

  it("begins at sort, whose agent delivers one report, and hands it over by a program of the package", () => {
    const { initial, states } = main();
    expect(initial).toBe("sort");
    expect(Object.keys(states).sort()).toEqual(["hand", "over", "sort"]);
    expect(states.sort.machine).toBe("stage");
    expect(stagesOf(curate()).map((stage) => stage.settings.deliverables)).toEqual([
      ["report:{{state}}/sorted.json"],
    ]);
    expect(states.sort.transitions).toEqual([{ when: { final: "passed" }, to: "hand" }]);
    expect(states.hand.machine).toBe("command");
    const { command } = states.hand.params as { command: string[] };
    expect(command).toEqual(["bin/hand-over.sh", "{{params}}"]);
    expect(() => accessSync(join(dir, command[0]), constants.X_OK)).not.toThrow();
    expect(states.over).toEqual({ final: true });
  });

  it("delivers no commit and no claim", () => {
    const delivered = Object.values(main().states).flatMap((state) =>
      isTable(state.params) && Array.isArray(state.params.deliverables)
        ? state.params.deliverables
        : [],
    );
    expect(delivered).not.toContain("commits");
    expect(delivered).not.toContain("claims");
  });

  it("ends at each exit of the hand-over but exit 3, which goes back to sort once", () => {
    const { hand } = main().states;
    expect(hand.transitions).toEqual([
      { when: { ev: "stage.exit", is: 4 }, to: "over" },
      { when: { ev: "stage.exit", is: 5 }, to: "over" },
      { when: { ev: "stage.exit", is: 3 }, to: "sort" },
      { when: { final: "failed" }, to: "over" },
    ]);
    expect((hand.params as Table).max_send_backs).toBe(1);
  });
});

describe("the hand-over of curate@1", () => {
  let scratch = "";
  /** The place's own folder, which holds its parameters and the report. */
  let own = "";
  let bin = "";

  beforeEach(() => {
    scratch = mkdtempSync(join(process.env.SLUICE_TMP || tmpdir(), "millpond-curate-"));
    own = join(scratch, "own");
    bin = join(scratch, "bin");
    mkdirSync(own);
    mkdirSync(bin);
    writeFileSync(join(own, "params"), drive);
  });

  afterEach(() => {
    rmSync(scratch, { recursive: true, force: true });
  });

  /** A millpond that writes each of its words down on a line and exits so. */
  const standIn = (exit: number) => {
    const program = join(bin, "millpond");
    writeFileSync(
      program,
      `#!/bin/sh\nprintf '%s\\n' "$@" >>"${join(scratch, "asked")}"\necho 'the file is refused whole' >&2\nexit ${exit}\n`,
    );
    chmodSync(program, 0o755);
  };
  const asked = () =>
    existsSync(join(scratch, "asked"))
      ? readFileSync(join(scratch, "asked"), "utf8").trimEnd().split("\n")
      : [];
  const write = (text: string) => writeFileSync(join(own, "sorted.json"), text);
  const run = (path = `${bin}:${process.env.PATH}`) => {
    const ran = spawnSync(join(dir, "bin/hand-over.sh"), [join(own, "params")], {
      encoding: "utf8",
      env: { PATH: path, FLUME_PLACE_ID: place },
    });
    if (ran.error) throw ran.error;
    return { exit: ran.status, said: ran.stderr };
  };

  it("gives millpond the file, the drive and the place, once, and exits 4 where it takes the file", () => {
    standIn(0);
    write(JSON.stringify(sorted(quoted)));
    expect(run().exit).toBe(4);
    expect(asked()).toEqual(["curate", join(own, "sorted.json"), "--drive", drive, "--run", place]);
  });

  it("sets a refused file aside and sends it back once, and ends the sort at the second refusal", () => {
    standIn(1);
    write(JSON.stringify(sorted(quoted)));
    const first = run();
    expect(first.exit).toBe(3);
    expect(first.said).toContain("the file is refused whole");
    expect(existsSync(join(own, "refused.json"))).toBe(true);
    expect(existsSync(join(own, "sorted.json"))).toBe(false);
    write(JSON.stringify(sorted(quoted)));
    expect(run().exit).toBe(5);
  });

  it("says that the computer has no millpond, and exits 5", () => {
    // The folder holds each program that the script needs and no other.
    for (const program of ["cat", "dirname", "mv"]) {
      const found = spawnSync("/bin/sh", ["-c", `command -v ${program}`], { encoding: "utf8" });
      symlinkSync(found.stdout.trim(), join(bin, program));
    }
    write(JSON.stringify(sorted(quoted)));
    const ran = run(bin);
    expect(ran.exit).toBe(5);
    expect(ran.said).toContain("no millpond");
  });

  it("hands over a ruling with its question, as the agent wrote it: visitors reach the shop by email, and the address is missing", () => {
    standIn(0);
    const file = JSON.stringify(addressMissing);
    write(file);
    expect(run().exit).toBe(4);
    expect(asked().slice(0, 2)).toEqual(["curate", join(own, "sorted.json")]);
    expect(readFileSync(join(own, "sorted.json"), "utf8")).toBe(file);
  });
});
