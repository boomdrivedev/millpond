// The packages of this source as flume reads them on a host: each read
// through weir, the reader that flume uses, run from PATH, so these tests
// need weir there. weir check lists each kind and each stage's shape and
// nothing of a kind's other keys, prompts or agents, so the test reads each
// kind.toml beside it with smol-toml for what the file declares. A prompt is
// found by its path, and no test here reads its words
// (no-task-reads-markdown).

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, isAbsolute, join, sep } from "node:path";
import { stringify } from "smol-toml";
import {
  contextOf,
  declaration,
  isTable,
  kindsOf,
  packageDir,
  packages,
  stagesOf,
  type Table,
  tablesHolding,
} from "./declaration";
import { fieldsFlumeLacks } from "./flume-form";

/** One run of `weir check` on a package's kind.toml. */
type WeirRun = { status: number | null; listed: string[]; stages: string[]; stderr: string };

function weirCheck(dir: string): WeirRun {
  const run = spawnSync("weir", ["check", join(dir, "kind.toml")], { encoding: "utf8" });
  if (run.error) throw new Error(`this test needs weir on PATH: ${run.error.message}`);
  // Each kind is a line of its own, `<name>@<version>`, and each line
  // under it, of its stages, is indented.
  const lines = run.stdout.split("\n").filter((line) => line !== "");
  const listed = lines.filter((line) => !/^\s/.test(line));
  const stages = lines.filter((line) => /^\s/.test(line)).map((line) => line.trim());
  return { status: run.status, listed, stages, stderr: run.stderr };
}

/**
 * The check of one package of the source: each reason it is refused,
 * each naming its folder. Its folder names one kind at one version, its
 * kind.toml declares that kind at that version and no other, and weir
 * reads it with no refusal and lists that kind alone.
 */
function refusals(dir: string): string[] {
  const folder = basename(dir);
  const named = /^([a-z][a-z0-9-]*)@([1-9][0-9]*)$/.exec(folder);
  if (!named) return [`${folder}: the folder names no package <name>@<version>`];
  const [, name, version] = named;
  const found: string[] = [];
  const kinds = kindsOf(declaration(dir));
  if (kinds.length !== 1) {
    found.push(
      `${folder}: its kind.toml declares ${kinds.length} kinds, where a package holds one`,
    );
  }
  for (const [declared, kind] of kinds) {
    if (declared !== name || kind.version !== Number(version)) {
      found.push(
        `${folder}: its kind.toml declares the kind ${declared} at version ${String(kind.version)}`,
      );
    }
  }
  const weir = weirCheck(dir);
  if (weir.status !== 0) {
    found.push(`${folder}: weir check refuses it (exit ${weir.status}): ${weir.stderr.trim()}`);
  } else if (weir.listed.join(" ") !== folder) {
    found.push(`${folder}: weir check lists ${weir.listed.join(", ") || "no kind"}`);
  }
  return found;
}

describe("the source millpond", () => {
  it("holds curate at version 1 and no other entry", () => {
    expect(packages()).toEqual(["curate@1"]);
  });

  it.each(packages())("reads %s through weir, which lists the kind its folder names", (folder) => {
    const weir = weirCheck(packageDir(folder));
    expect(weir.status).toBe(0);
    expect(weir.listed).toEqual([folder]);
    expect(refusals(packageDir(folder))).toEqual([]);
  });

  it("has weir read curate as a statechart: its title, and its region main from sort, with the states sort and hand and the final state over", () => {
    expect(weirCheck(packageDir("curate@1")).stages).toEqual([
      "title A sort of the inbox",
      "region main from sort: hand, over (final), sort",
    ]);
  });

  describe("a package whose folder names another version", () => {
    let scratch = "";

    beforeAll(() => {
      // A folder of its own under sluice's temporary folder, where a
      // sluice run gives one, else the system's.
      scratch = mkdtempSync(join(process.env.SLUICE_TMP || tmpdir(), "millpond-kinds-"));
      const copy = join(scratch, "curate@1");
      cpSync(packageDir("curate@1"), copy, { recursive: true });
      const declared = declaration(copy);
      const kinds = declared.kinds;
      if (!isTable(kinds) || !isTable(kinds.curate)) throw new Error("curate@1 declares no curate");
      kinds.curate.version = 2;
      writeFileSync(join(copy, "kind.toml"), stringify(declared));
    });

    afterAll(() => {
      if (scratch) rmSync(scratch, { recursive: true, force: true });
    });

    it("is refused, naming the folder curate@1 and the version 2 that its kind.toml declares", () => {
      const found = refusals(join(scratch, "curate@1"));
      expect(found).not.toEqual([]);
      expect(found).toContainEqual(expect.stringMatching(/^curate@1: .*\bversion 2\b/));
    });
  });

  // weir's form of a kind of stages has neither key, and its form of a
  // statechart has both, by which the kind reads (a-kind-reads-by-its-label).
  it.each(packages())(
    "gives a kind of stages of %s no title and no label, and a statechart kind both",
    (folder) => {
      const declared = declaration(packageDir(folder));
      expect(kindsOf(declared)).not.toEqual([]);
      const statecharts = kindsOf(declared)
        .filter(([, kind]) => isTable(kind.regions))
        .map(([name]) => `kinds.${name}`);
      expect(tablesHolding(declared, "title")).toEqual(statecharts);
      expect(tablesHolding(declared, "label")).toEqual(statecharts);
    },
  );

  it.each(packages())("keeps each prompt of %s inside the package", (folder) => {
    const dir = packageDir(folder);
    const inside = realpathSync(dir) + sep;
    for (const [, kind] of kindsOf(declaration(dir))) {
      for (const stage of stagesOf(kind)) {
        const prompt = stage.settings.prompt;
        expect(typeof prompt, `${stage.name}'s prompt`).toBe("string");
        const path = String(prompt);
        expect(isAbsolute(path), `${path} is relative`).toBe(false);
        for (const part of path.split("/")) {
          expect(["", ".", ".."], `${path} names plain folders`).not.toContain(part);
          expect(part, `${path} names plain folders`).not.toContain("\\");
        }
        // Found by its path, and never read.
        const file = join(dir, path);
        expect(statSync(file).isFile(), `${path} is a file`).toBe(true);
        expect(realpathSync(file).startsWith(inside), `${path} lies inside ${folder}`).toBe(true);
      }
    }
  });

  it.each(packages())("gives each stage of %s its agents in full", (folder) => {
    for (const [, kind] of kindsOf(declaration(packageDir(folder)))) {
      for (const stage of stagesOf(kind)) {
        const agents = stage.settings.agents;
        expect(Array.isArray(agents), `${stage.name} gives its agents`).toBe(true);
        const each = Array.isArray(agents) ? agents : [];
        expect(each.length, `${stage.name} gives at least one agent`).toBeGreaterThan(0);
        for (const agent of each) {
          expect(isTable(agent) ? agent.mode : undefined, `${stage.name}'s agent`).toBe("full");
        }
      }
    }
  });

  // A field that flume's form lacks is ignored with no word, so it is held
  // here.
  it.each(packages())("gives in %s no field that flume's form of a kind lacks", (folder) => {
    expect(fieldsFlumeLacks(declaration(packageDir(folder)))).toEqual([]);
  });

  describe("a field that flume's form of a kind lacks", () => {
    /** The settings of the one stage of a package that runs an agent, for a test to change. */
    const changed = (folder: string, change: (settings: Table) => void) => {
      const declared = declaration(packageDir(folder));
      const [stage] = kindsOf(declared).flatMap(([, kind]) => stagesOf(kind));
      change(stage.settings);
      return fieldsFlumeLacks(declared);
    };

    it("is named by its path, beside a stage's prompt and in an agent's table", () => {
      expect(
        changed("curate@1", (settings) => {
          settings.repository_rules = true;
        }),
      ).toEqual(["kinds.curate.regions.main.states.sort.params.repository_rules"]);
      expect(
        changed("curate@1", (settings) => {
          settings.agents = [{ mode: "full", contexts: ["goals"] }];
        }),
      ).toEqual(["kinds.curate.regions.main.states.sort.params.agents[0].contexts"]);
    });
  });

  // The order is a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan's.
  it("lists what the sort starts with: the goals, the intent and the brief", () => {
    const listed = kindsOf(declaration(packageDir("curate@1"))).flatMap(([, kind]) =>
      stagesOf(kind).map((stage) => contextOf(kind, stage)),
    );
    expect(listed).toEqual([["goals", "intent", "brief"]]);
  });

  // The sort judges and builds nothing, so it sets the wider window.
  it("sets the sort's own autoCompactWindow to 600000, and none above a stage", () => {
    const [[, kind]] = kindsOf(declaration(packageDir("curate@1")));
    expect(Object.hasOwn(kind, "agents")).toBe(false);
    const programs = stagesOf(kind).map(({ settings }) =>
      Array.isArray(settings.agents)
        ? settings.agents.map((agent) => (isTable(agent) ? agent.programs : undefined))
        : [],
    );
    expect(programs).toEqual([[{ claude: { settings: { autoCompactWindow: 600000 } } }]]);
  });
});
