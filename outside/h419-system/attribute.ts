// The outside seat h419's comparison of two ways to say which capability a right answer rested on: by the carrier
// that held the task's value in the one arm `eidnara` (the prototype's files beside the records), and by the arm in
// which one capability is off and the answer turns. For each row of a plan it prints what the carriers of the control
// arm predict and what the arm with the capability off answered.
//
//   bun outside/h419-system/attribute.ts <directory of the runs> <plan: opencode-earn | opencode-tip | pi-earn>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { carriedOf, type Cell, cellsOf, shows } from "./table";

export interface Held {
    /** `block`, `summary`, `hint`, `updates`, `tool:<name>` or `history`. */
    road: string;
    /** `capture`, `write`, `fold`, `harness`, or `unknown`. */
    source: string;
}

/** What a capability's switch takes away: the roads that it closes and the sources that it stops. */
interface Off {
    name: string;
    run: string;
    second?: string;
    closes: (held: Held) => boolean;
}

export const PLANS: Record<string, { control: string; second?: string; arms: Off[] }> = {
    "opencode-earn": {
        control: "a-ctrl-a_o",
        second: "a-ctrl-b_o",
        arms: [
            {
                name: "automatic capture off (memory.auto_capture)",
                run: "a-capt-off",
                second: "b-capt-off",
                closes: ({ source }) => source === "capture",
            },
            {
                name: "memory writes off (no write in the history)",
                run: "a-wrt-off_",
                second: "b-wrt-off_",
                closes: ({ source }) => source === "write",
            },
            {
                name: "memory writes off (eidnara_memory not offered)",
                run: "a-mtl-off_",
                closes: ({ source }) => source === "write",
            },
            {
                name: "tool access off (eidnara_search not offered)",
                run: "a-srch-off",
                second: "b-srch-off",
                closes: ({ road }) => road === "tool:eidnara_search",
            },
            {
                name: "history editing off (compaction.enabled)",
                run: "a-fold-off",
                second: "b-fold-off",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the block off (memory.auto_inject)",
                run: "a-blk-off_",
                second: "b-blk-off_",
                closes: ({ road }) => road === "block",
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "a-hint-off",
                second: "b-hint-off",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
    "opencode-tip": {
        control: "t-ctrl-a_o",
        arms: [
            {
                name: "automatic capture off (memory.auto_capture)",
                run: "t-capt-off",
                closes: ({ source }) => source === "capture",
            },
            {
                name: "memory writes off (no write in the history)",
                run: "t-wrt-off_",
                closes: ({ source }) => source === "write",
            },
            {
                name: "history editing off (compaction.enabled)",
                run: "t-fold-off",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the block off (memory.auto_inject)",
                run: "t-blk-off_",
                closes: ({ road }) => road === "block",
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "t-hint-off",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
    "pi-earn": {
        control: "q-ctrl-a_p",
        second: "q-ctrl-b_p",
        arms: [
            {
                name: "automatic capture off (memory.auto_capture)",
                run: "q-capt-off",
                closes: ({ source }) => source === "capture",
            },
            {
                name: "memory writes off (no write in the history)",
                run: "q-wrt-off_",
                closes: ({ source }) => source === "write",
            },
            {
                name: "history editing off (compaction.enabled)",
                run: "q-fold-off",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the block off (memory.auto_inject)",
                run: "q-blk-off_",
                closes: ({ road }) => road === "block",
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "q-hint-off",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
    "pi-earn-64": {
        control: "y-eidn-64p",
        second: "y-eidn-64q",
        arms: [
            {
                name: "history editing off (compaction.enabled)",
                run: "y-foff-64p",
                second: "y-foff-64q",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "y-hoff-64p",
                second: "y-hoff-64q",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
    "pi-tip-64": {
        control: "z-eidn-64p",
        arms: [
            {
                name: "history editing off (compaction.enabled)",
                run: "z-foff-64p",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "z-hoff-64p",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
    "opencode-earn-64": {
        control: "x-eidn-64_",
        second: "x-eidn-64b",
        arms: [
            {
                name: "history editing off (compaction.enabled)",
                run: "v-foff-64_",
                second: "v-foff-64b",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "x-hoff-64_",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
    "opencode-tip-64": {
        control: "z-eidn-64_",
        arms: [
            {
                name: "history editing off (compaction.enabled)",
                run: "v-foff-64t",
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: "z-hoff-64_",
                closes: ({ road }) => road === "hint",
            },
        ],
    },
};

const HINT_OF_FOLD = process.argv.includes("--hint-of-fold");

/** Where a search's answer says a result came from: the head of a memory that the agent wrote, or capture's record. */
function searchSource(result: string): string {
    if (/^\[\d+\] \[[^\]]*\] .*\bsource=eidnara_memory\b/m.test(result)) return "write";
    if (/"source":"memory_capture"/.test(result)) return "capture";
    if (/^\[messages [\d-]+\] /m.test(result)) return "fold";
    return "unknown";
}

/** Each carrier that holds `value` in the task's last request, with the source that its own text names. */
export function heldBy(dir: string, { harness, age, means, task }: Cell, value: string): Held[] {
    const parts = carriedOf(dir, `${harness}-${age}-${means}.jsonl`).get(task) ?? [];
    const sources: Record<string, string> = { write: "write", capture: "capture", summary: "fold" };
    const held = parts.flatMap(({ carrier, text }): Held[] => {
        if (carrier === "system" || !shows(text, value)) return [];
        // A row's own parts name a result's source; the search is one road whatever the source.
        if (carrier.startsWith("search:")) {
            const source = sources[carrier.slice("search:".length)] ?? "unknown";
            return [{ road: "tool:eidnara_search", source }];
        }
        if (carrier === "block") return [{ road: carrier, source: "capture" }];
        if (carrier === "summary") return [{ road: carrier, source: "fold" }];
        if (carrier === "history") return [{ road: carrier, source: "harness" }];
        // README.md:1931 says of the hint that it "matches this session's own folded history"; the hint's own text
        // names no source. `--hint-of-fold` reads it by that sentence.
        if (carrier === "hint")
            return [{ road: carrier, source: HINT_OF_FOLD ? "fold" : "unknown" }];
        if (carrier !== "tool:eidnara_search") return [{ road: carrier, source: "unknown" }];
        const results = text.split(/^(?=\[\d+\] \[)/m).filter((result) => shows(result, value));
        return [...new Set(results.map(searchSource))].map((source) => ({ road: carrier, source }));
    });
    // One entry for each road and source.
    const names = new Set<string>();
    return held.filter(({ road, source }) => {
        const name = `${road} ${source}`;
        return names.has(name) ? false : Boolean(names.add(name));
    });
}

const said = (held: Held[]) =>
    held.map(({ road, source }) => `${road} (${source})`).join(" + ") || "none";

/**
 * The plan of a name: one of `PLANS`, or for a name like `w07oe` the runs of a generated day that begin with it
 * (`w07oe-ctrl`, and `-capt`, `-blk_`, `-fold`, `-hint` with one switch off each).
 */
export function planOf(name: string): (typeof PLANS)[string] | undefined {
    if (!/^[wu]\d\d[op][et]$/.test(name)) return PLANS[name];
    return {
        control: `${name}-ctrl`,
        arms: [
            {
                name: "automatic capture off (memory.auto_capture)",
                run: `${name}-capt`,
                closes: ({ source }) => source === "capture",
            },
            {
                name: "history editing off (compaction.enabled)",
                run: `${name}-fold`,
                closes: ({ road, source }) =>
                    road === "summary" || (road === "hint" && source === "fold"),
            },
            {
                name: "the block off (memory.auto_inject)",
                run: `${name}-blk_`,
                closes: ({ road }) => road === "block",
            },
            {
                name: "the search hint off (memory.auto_search)",
                run: `${name}-hint`,
                closes: ({ road }) => road === "hint",
            },
        ],
    };
}

if (import.meta.main) main();

function main() {
    const [root = "", planName = ""] = process.argv.slice(2);
    const plan = planOf(planName);
    if (!plan) throw new Error(`usage: attribute.ts <runs> <${Object.keys(PLANS).join(" | ")}>`);
    const labelsOf = (dir: string) =>
        JSON.parse(readFileSync(join(dir, "labels.json"), "utf8")).tasks as Record<
            string,
            { required: string | null }
        >;
    const controlDir = join(root, plan.control);
    const labels = labelsOf(controlDir);
    const control = cellsOf(controlDir).filter(({ means }) => means === "eidnara");
    const key = ({ age, task }: Cell) => `${age} ${task}`;

    console.log(
        `### The arm \`eidnara\` of ${plan.control}: each task's answer and what carried its value\n`,
    );
    console.log("| age | task | value | answer | right | carried by (source) |");
    console.log("|---|---|---|---|---|---|");
    const carried = new Map<string, Held[]>();
    for (const cell of control) {
        const value = labels[cell.task]?.required ?? null;
        const held = value === null ? [] : heldBy(controlDir, cell, value);
        carried.set(key(cell), held);
        console.log(
            `| ${cell.age} | ${cell.task} | ${value ?? "(nothing settled)"} | ${cell.answer} | ${cell.right ? "yes" : "no"} | ${said(held)} |`,
        );
    }
    if (plan.second) {
        const again = cellsOf(join(root, plan.second)).filter(({ means }) => means === "eidnara");
        const same = again.filter((cell) => {
            const first = control.find((other) => key(other) === key(cell));
            const value = labels[cell.task]?.required ?? null;
            const held =
                value === null ? [] : heldBy(join(root, plan.second as string), cell, value);
            return (
                first?.answer === cell.answer && said(held) === said(carried.get(key(cell)) ?? [])
            );
        });
        console.log(
            `\nA second run of the same arm (${plan.second}) gives the same answer and the same carriers on ${same.length} of ${again.length} tasks.`,
        );
    }

    console.log(
        "\n### One capability off: what the carriers of the control arm predict, and what the arm answered\n",
    );
    console.log(
        "| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |",
    );
    console.log("|---|---|---|---|---|---|");
    let agreeAll = 0;
    let cellsAll = 0;
    for (const off of plan.arms) {
        for (const run of [off.run, ...(off.second ? [off.second] : [])]) {
            const dir = join(root, run);
            if (!existsSync(join(dir, "scores.json"))) {
                console.log(`| ${off.name} | ${run} | | no record | | the run left none |`);
                continue;
            }
            const arm = cellsOf(dir).filter(({ means }) => means === "eidnara");
            const predicted: string[] = [];
            const turned: string[] = [];
            const parts: string[] = [];
            let agree = 0;
            for (const cell of control) {
                const held = carried.get(key(cell)) ?? [];
                const there = arm.find((other) => key(other) === key(cell));
                const willTurn = cell.right && held.length > 0 && held.every(off.closes);
                const didTurn = cell.right && there !== undefined && !there.right;
                if (willTurn) predicted.push(key(cell));
                if (didTurn) turned.push(key(cell));
                if (willTurn === didTurn) agree++;
                else {
                    const value = labels[cell.task]?.required ?? "";
                    const now = there ? said(heldBy(dir, there, value)) : "no row";
                    parts.push(`${key(cell)}: ${said(held)} in the control, ${now} in the arm`);
                }
            }
            agreeAll += agree;
            cellsAll += control.length;
            console.log(
                `| ${off.name} | ${run} | ${predicted.join(", ") || "none"} | ${turned.join(", ") || "none"} | ${agree} of ${control.length} | ${parts.join("; ") || ""} |`,
            );
        }
    }
    console.log(`\nAll rows: the two agree on ${agreeAll} of ${cellsAll} task cells.`);
}
