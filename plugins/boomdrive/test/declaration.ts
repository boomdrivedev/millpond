// What each package of this source declares, read from its kind.toml with
// smol-toml. weir reads a package for flume; this gives no default, reads no
// field into a kind and refuses nothing of its own.

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "smol-toml";

/** The source's folder, which a host's source file names as its `kinds_dir`. */
export const source = fileURLToPath(new URL("../kinds/", import.meta.url));

/** A TOML table, as smol-toml reads it. */
export type Table = { [key: string]: unknown };

export function isTable(value: unknown): value is Table {
  return (
    typeof value === "object" && value !== null && !Array.isArray(value) && !(value instanceof Date)
  );
}

/** Each entry of the source's folder, in name order. */
export function packages(): string[] {
  return readdirSync(source).sort();
}

/** The folder of the package `<name>@<version>` of the source. */
export function packageDir(name: string): string {
  return join(source, name);
}

/** The package's kind.toml, as the file declares it. */
export function declaration(dir: string): Table {
  return parse(readFileSync(join(dir, "kind.toml"), "utf8"));
}

/** Each kind that a declaration declares, by its name, in name order. */
export function kindsOf(declared: Table): [string, Table][] {
  const kinds = declared.kinds;
  if (!isTable(kinds)) return [];
  return Object.entries(kinds)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([name, kind]) => [name, isTable(kind) ? kind : {}]);
}

/**
 * A stage of a kind and the table that gives its prompt and its agents:
 * the stage itself in the simple format, and a state's `params` in a
 * statechart, for each state whose machine is `stage`.
 */
export type Stage = { name: string; settings: Table };

/** Each stage of a kind, in its declaration's order. */
export function stagesOf(kind: Table): Stage[] {
  const stages: Stage[] = [];
  if (Array.isArray(kind.stages)) {
    for (const stage of kind.stages) {
      if (isTable(stage)) stages.push({ name: String(stage.name), settings: stage });
    }
  }
  if (isTable(kind.regions)) {
    for (const [region, declared] of Object.entries(kind.regions)) {
      if (!isTable(declared) || !isTable(declared.states)) continue;
      for (const [state, held] of Object.entries(declared.states)) {
        if (isTable(held) && held.machine === "stage" && isTable(held.params)) {
          stages.push({ name: `${region}.${state}`, settings: held.params });
        }
      }
    }
  }
  return stages;
}

/**
 * What a stage lists as its `context`, from where flume reads it: beside the
 * prompt in a statechart, and in the one agent's table in a kind of stages.
 */
export function contextOf(kind: Table, { settings }: Stage): unknown {
  if (isTable(kind.regions)) return settings.context;
  const [agent] = Array.isArray(settings.agents) ? settings.agents : [];
  return isTable(agent) ? agent.context : undefined;
}

/**
 * The dotted path of each table, inline tables and tables in arrays among
 * them, that holds `key`.
 */
export function tablesHolding(value: unknown, key: string, at = ""): string[] {
  if (Array.isArray(value)) {
    return value.flatMap((item, index) => tablesHolding(item, key, `${at}[${index}]`));
  }
  if (!isTable(value)) return [];
  const here = Object.hasOwn(value, key) ? [at || "(top)"] : [];
  return here.concat(
    Object.entries(value).flatMap(([name, held]) =>
      tablesHolding(held, key, at ? `${at}.${name}` : name),
    ),
  );
}
