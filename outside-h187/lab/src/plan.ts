// plan.ts: the made-up texts of seat h187's fill. Every sentence is invented; no real project, key or person.
import type { Capture } from "./lib.ts";

export interface Line {
    readonly typed: string;
    readonly capture: Capture;
}

const A = ["zorv", "brindle", "harlow", "quimby", "velkar", "wexley", "pellam", "marrow", "corvane", "thessaly", "fenwick", "dunmore", "tamsin", "drennic", "ostrin"];
const B = ["ledger", "gateway", "export", "relay", "cache", "module", "client", "pipeline", "index", "worker", "console", "queue", "archive", "scheduler", "mirror"];
const CATEGORIES = ["PROJECT_RULES", "CONFIG_VALUES", "CONSTRAINTS", "NAMING", "ARCHITECTURE"];

/** One invented rule; `tag` and `n` make its words unique in the store, and `n` picks the category. */
export function rule(tag: string, n: number): Line {
    const a = A[n % A.length];
    const b = B[(n * 7 + 3) % B.length];
    const id = `${tag}${String(n).padStart(3, "0")}`;
    const category = CATEGORIES[n % CATEGORIES.length] as string;
    const typed = [
        `Name every scratch file of the ${a} ${b} with the prefix ${id}_.`,
        `The ${a} ${b} listens on port ${7000 + n} under the name ${id}.`,
        `Never run the ${a} ${b} against the canary cluster ${id}.`,
        `Call the import job of the ${a} ${b} the sifter ${id}.`,
        `We chose the ${a} ${b} over the older ${id} design for the session store.`,
    ][n % 5] as string;
    return { typed, capture: { category, quote: typed } };
}

export const rules = (tag: string, count: number, from = 0): Line[] =>
    Array.from({ length: count }, (_, at) => rule(tag, from + at));

/** A typed correction of rule `n` of `tag` where that rule names a port (n % 5 === 1). */
export function correction(tag: string, n: number): Line {
    const old = rule(tag, n);
    const id = `${tag}${String(n).padStart(3, "0")}`;
    const typed = `Correction: ${old.typed.replace(`port ${7000 + n}`, `port ${9000 + n}`).replace(/\.$/, "")}, not on port ${7000 + n}.`;
    return { typed, capture: { category: "CONFIG_VALUES", quote: typed, replacesContaining: `port ${7000 + n} under the name ${id}` } };
}

export const texts = (lines: readonly Line[]): string[] => lines.map((line) => line.typed);
