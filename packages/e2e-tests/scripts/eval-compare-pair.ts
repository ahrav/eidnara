/**
 * `eval:compare:pair`: writes a workflow file and its labels file of a pair that the generator makes and `checkPair`
 * accepts, and prints one line with the arguments and the digests of the two projects, which a run's manifest states
 * under `evidence`. It starts nothing. A pair that is made here is held to the same current facts by its making.
 */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { splitPair } from "../src/ab-eval/workflow";
import { buildPair, TIERS } from "../src/ab-eval/world";

export const PAIR_USAGE = [
    "eval:compare:pair writes workflow.json and labels.json of a generated fresh and aged pair into --out and prints one line with its arguments and the digests of the two projects.",
    "",
    "Flags:",
    "  --seed <an integer below 2^32>, default: 7",
    `  --tier <${Object.keys(TIERS).join("|")}>, default: xs`,
    "  --components <a count of components>, default: 16",
    "  --history <sessions,turns,replaced,others of the aged project's history ahead of each fresh session>, default: 1,6,2,1",
    "  --id <the workflow's id>, and it has to be given",
    "  --commit-date <a date like 2026-01-02T03:04:05Z>, and it has to be given",
    "  --out <a directory that holds neither file>, and it has to be given",
].join("\n");

const fail = (cause: string): never => {
    throw new Error(cause);
};

/** A whole number of `text` at or above `least`, which a refusal names by its flag. */
function count(flag: string, text: string, least: number): number {
    const value = Number(text);
    return /^\d+$/.test(text) && value >= least
        ? value
        : fail(`--${flag} ${JSON.stringify(text)} is no whole number from ${least} on`);
}

/** Runs the command for `argv` and returns its exit status. What ends it is one line. */
export function main(argv: readonly string[]): number {
    if (argv.includes("--help")) {
        console.log(PAIR_USAGE);
        return 0;
    }
    try {
        const options = {
            seed: { type: "string", default: "7" },
            tier: { type: "string", default: "xs" },
            components: { type: "string", default: "16" },
            history: { type: "string", default: "1,6,2,1" },
            id: { type: "string" },
            "commit-date": { type: "string" },
            out: { type: "string" },
        } as const;
        const { values } = parseArgs({ args: [...argv], options, strict: true });
        const { tier, id, out } = values;
        const commitDate = values["commit-date"];
        for (const [flag, value] of Object.entries({ id, "commit-date": commitDate, out }))
            if (!value) fail(`--${flag} has to be given`);
        if (!Object.hasOwn(TIERS, tier))
            fail(`--tier ${JSON.stringify(tier)}; accepted: ${Object.keys(TIERS).join(", ")}`);
        const parts = values.history.split(",");
        if (parts.length !== 4) fail("--history takes four counts: sessions,turns,replaced,others");
        const [sessions, turns, replaced, others] = parts.map((part) => count("history", part, 0));
        const history = { sessions, turns, replaced, others } as Parameters<typeof buildPair>[3];
        const seed = count("seed", values.seed, 0);
        const components = count("components", values.components, 1);
        const dir = resolve(out as string);
        const files = { workflow: join(dir, "workflow.json"), labels: join(dir, "labels.json") };
        for (const path of Object.values(files)) if (existsSync(path)) fail(`${path} stands`);
        const split = splitPair(buildPair(seed, tier, components, history), {
            id: id as string,
            commitDate: commitDate as string,
        });
        mkdirSync(dir, { recursive: true });
        writeFileSync(files.workflow, split.workflow, { flag: "wx" });
        writeFileSync(files.labels, split.labels, { flag: "wx" });
        const made = { seed, tier, components, history, id, commit_date: commitDate };
        console.log(
            JSON.stringify({ ...files, projects: split.digests.projects, arguments: made }),
        );
        return 0;
    } catch (error) {
        let cause = String((error as Error).message).replace(/\s+/g, " ");
        // The ground's word says `longer`, and its third count is of competing statements.
        if (cause.includes('"aged_not_longer"'))
            cause +=
                ": the aged project would hold no more sessions, turns or competing statements than the fresh one; give --history one session or more, and a replaced or an others count above 0";
        console.error(`eval:compare:pair: ${cause}`);
        return 1;
    }
}

if (import.meta.main) process.exit(main(process.argv.slice(2)));
