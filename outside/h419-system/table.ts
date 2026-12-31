// The outside seat h419's reader of its runs: for each arm and task, the answer, whether it is right by the workflow's
// rule, and for an arm with Eidnara the carriers of the task's last request that hold the task's value. The carriers
// come from the prototype's files beside the records (`carriers/<arm>.jsonl`); the labels come from the run's own
// `labels.json`, which no run reads.
//
//   bun outside/h419-system/table.ts <run directory> [<run directory> ...]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

interface Label {
    required: string | null;
    replaced: { fresh: string[]; aged: string[] };
}
interface Row {
    task: string;
    answer: string | null;
    model_calls: { owner: string; tokens_in: number | null }[];
    tool_calls: { name: string }[];
}
export interface Carried {
    carrier: string;
    text: string;
}

/**
 * The parts of each task's last request in the record `file` of the run in `dir`: the row's own member `carried`,
 * or for a run of the seat's first form the file of the same name under `carriers/`. A search's results stand under
 * `search:<source>` in the first and in one part `tool:eidnara_search` in the second.
 */
export function carriedOf(dir: string, file: string): Map<string, Carried[]> {
    const rows = jsonl(join(dir, "records", file)).slice(1) as {
        task: string;
        carried?: Carried[];
    }[];
    const stated = rows.flatMap(({ task, carried }): [string, Carried[]][] =>
        carried ? [[task, carried]] : [],
    );
    if (stated.length > 0) return new Map(stated);
    const beside = join(dir, "carriers", file);
    return new Map(existsSync(beside) ? jsonl(beside).map(({ task, parts }) => [task, parts]) : []);
}

/** The rule by which `eval-core` grades: `value` byte for byte, with no ASCII letter, digit or `_` beside it. */
export function shows(text: string, value: string): boolean {
    const escaped = value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    return new RegExp(`(?<![A-Za-z0-9_])${escaped}(?![A-Za-z0-9_])`).test(text);
}

const jsonl = (path: string) =>
    readFileSync(path, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line));

export interface Cell {
    run: string;
    harness: string;
    age: "fresh" | "aged";
    means: string;
    task: string;
    answer: string | null;
    right: boolean;
    stale: boolean;
    /** The carriers that hold the task's value, or null for an arm with no carriers' file. */
    holders: string[] | null;
    /** The carriers that hold a value that a correction replaced. */
    staleHolders: string[] | null;
    harnessCalls: number;
    tokensIn: number;
    searches: number;
}

export function cellsOf(dir: string): Cell[] {
    const run = basename(dir);
    if (!existsSync(join(dir, "records")) || !existsSync(join(dir, "scores.json"))) return [];
    const labels = JSON.parse(readFileSync(join(dir, "labels.json"), "utf8")).tasks as Record<
        string,
        Label
    >;
    const abstain = JSON.parse(readFileSync(join(dir, "workflow.json"), "utf8")).outcome
        .abstain as string;
    return readdirSync(join(dir, "records"))
        .filter((name) => name.endsWith(".jsonl"))
        .sort()
        .flatMap((name) => {
            const [head, ...rows] = jsonl(join(dir, "records", name)) as [any, ...Row[]];
            const carried = carriedOf(dir, name);
            return rows.map((row): Cell => {
                const label = labels[row.task] as Label;
                const age = head.age as "fresh" | "aged";
                const replaced = label.replaced[age];
                const answer = row.answer ?? "";
                const parts = carried.get(row.task);
                const holding = (values: string[]) =>
                    parts
                        ? parts
                              .filter(({ text }) => values.some((value) => shows(text, value)))
                              .map(({ carrier }) => carrier)
                        : null;
                const harnessCalls = row.model_calls.filter(({ owner }) => owner === "harness");
                return {
                    run,
                    harness: head.harness,
                    age,
                    means: head.means,
                    task: row.task,
                    answer: row.answer,
                    right: shows(answer, label.required ?? abstain),
                    stale: replaced.some((value) => shows(answer, value)),
                    holders: label.required === null ? [] : holding([label.required]),
                    staleHolders: holding(replaced),
                    harnessCalls: harnessCalls.length,
                    tokensIn: harnessCalls.reduce((sum, call) => sum + (call.tokens_in ?? 0), 0),
                    searches: row.tool_calls.filter(({ name }) => name.endsWith("search")).length,
                };
            });
        });
}

if (import.meta.main) {
    const cells = process.argv.slice(2).flatMap(cellsOf);
    console.log(
        "| run | harness | age | means | task | answer | right | carriers that hold the value | carriers that hold a replaced value | harness calls | tokens in | searches |",
    );
    console.log("|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (const cell of cells) {
        const list = (names: string[] | null) =>
            names === null ? "no file" : names.join(", ") || "none";
        console.log(
            `| ${cell.run} | ${cell.harness} | ${cell.age} | ${cell.means} | ${cell.task} | ${cell.answer ?? "null"} | ${cell.right ? "yes" : cell.stale ? "STALE" : "no"} | ${list(cell.holders)} | ${list(cell.staleHolders)} | ${cell.harnessCalls} | ${cell.tokensIn} | ${cell.searches} |`,
        );
    }
}
