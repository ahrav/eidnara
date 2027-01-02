/**
 * Outside seat h720: the result table (pair, moment, held or not, the request's words) from the records of the cells.
 *
 * Run from packages/e2e-tests: bun outside-h720/table.ts <research-dir> <arm> <out-dir>
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CELLS } from "./cells";
import type { Step } from "./child-pi";
import { spans } from "./lib";

const ROOT = process.argv[2] as string;
const ARM = process.argv[3] ?? "tip";
const OUT = process.argv[4] ?? join(ROOT, "table");
mkdirSync(OUT, { recursive: true });

interface Row {
    who?: string;
    step: number;
    n?: number;
    how?: string;
    words: string;
    lost: number[];
    twice: number[];
    tookBack: number[];
    stray: number[];
    disorder?: boolean;
    unknownRanges: string[];
    cut?: string;
    mark?: string;
    ok: boolean;
}
const faults = (row: Row): string =>
    [
        row.lost.length ? `lost ${spans(row.lost)}` : "",
        row.twice.length ? `twice ${spans(row.twice)}` : "",
        row.tookBack.length ? `a summary stands for taken-back ${spans(row.tookBack)}` : "",
        row.stray.length ? `holds taken-back ${spans(row.stray)}` : "",
        row.disorder ? "out of her order" : "",
        row.unknownRanges.length ? `ranges with no row ${row.unknownRanges.join(",")}` : "",
        row.cut ?? "",
    ]
        .filter(Boolean)
        .join("; ");
const say = (row: Row | undefined): string =>
    row ? `${row.words.replaceAll("|", "/")}${row.mark ? ` · output ${row.mark}` : ""}${row.ok ? "" : ` (NOT: ${faults(row)})`}` : "no request";

const MOMENTS: Record<string, string> = {
    M1: "before the fold is chosen",
    M2: "while the summary is written",
    M3: "fold applied, not yet confirmed",
    M4: "right behind the confirmation",
    M3a: "inside the turn whose request first shows the fold",
    K1: "Pi killed in the model's answer to the first folded request, then her act",
    K2: "Pi killed at the eviction's row, then her act",
    K3: "Pi killed while the summary is written, then her act",
    K4: "daemon started anew behind the applied fold, then her act",
    K5: "daemon started anew while the summary is written, then her act",
    K6: "Pi killed in her own /compact behind the fold",
    K7: "second terminal killed in its turn, behind the fold",
    K8: "Pi killed as the daemon answers the pass that applies the fold, then her act",
    E1: "Escape while the applying pass is on its way",
    E2: "Escape as the applying pass is answered",
    E3: "Escape while the choosing pass is on its way",
    E4: "Escape as the choosing pass is answered",
    S1: "a second terminal at an earlier point of the session",
    S2: "both terminals prompt in the same moment",
    S3: "two terminals take turns, each on its branch",
    R1: "step back, work there, return (fold applied on both)",
    R2: "step back, work there, return (fold applied on both)",
    R3: "return while the summary of the other branch is written",
    R4: "return while the summary of the other branch is written",
    R5: "long stay on the other branch, return while its summary is written",
    D1: "while Pi writes the eviction's row",
    D2: "while Pi writes the eviction's row",
    D3: "while Pi writes the eviction's row",
    D4: "while Pi writes the eviction's row",
    D5: "while Pi writes the eviction's row",
    D6: "no pause behind the turn that applies the fold",
    D7: "20 ms behind the turn that applies the fold",
    base: "no act of hers",
};
const isAct = (step: Step): boolean =>
    ["tree", "fork", "compact", "model", "second", "kill", "daemon", "during", "abortAt", "killAt"].includes(step.op) ||
    (step.op === "turn" && ((step.answer !== undefined && step.answer !== "say") || step.ms !== undefined));
const arms = (step: Step): boolean => ["during", "abortAt", "killAt"].includes(step.op);

const piRows: string[] = [];
const judged = JSON.parse(readFileSync(join(ROOT, ARM, "judged.json"), "utf8")) as { name: string; rows: Row[]; notes: string[] }[];
const byName = new Map(judged.map((cell) => [cell.name, cell]));
for (const cell of CELLS) {
    const found = byName.get(cell.name);
    if (!found || cell.name.startsWith("Z-")) continue;
    const at = cell.steps.findIndex(isAct);
    const act = at < 0 ? undefined : (cell.steps[at] as Step);
    const from = at < 0 ? 0 : act && arms(act) ? at + 2 : at + 1;
    const behind = found.rows.find((row) => row.step >= from && row.how !== "kill");
    const last = found.rows.at(-1);
    const bad = found.rows.filter((row) => !row.ok);
    const prefix = cell.name.split("-")[0] as string;
    const cutMoment = !cell.name.startsWith("C-")
        ? undefined
        : cell.name.includes("before-the-ask")
          ? "ahead of the agent's request for the cut"
          : cell.name.includes("asked")
            ? "behind the request and its first request without the output"
            : cell.name.includes("applied")
              ? "one turn behind the cut"
              : cell.name.includes("confirmed")
                ? "two turns behind the cut"
                : cell.name.includes("behind-the-ask")
                  ? "in the turn of the request, behind the tool's answer"
                  : "behind the cut";
    const pair = cell.name.replace(/^[A-Z]\d?a?-/, "").replaceAll("-", " ");
    piRows.push(
        `| ${cell.name} | ${cutMoment ? "cut" : "fold"} × ${pair} | ${cutMoment ?? MOMENTS[prefix] ?? ""} | ${bad.length === 0 ? "held" : `NOT in ${bad.length} of ${found.rows.length}`}${found.notes.length ? " (the cell's own condition did not arise)" : ""} | ${say(bad[0] ?? behind)} | ${say(last)} |`,
    );
}

const ocRows: string[] = [];
const ocDir = join(ROOT, "oc");
const OC_MOMENTS: Record<string, [string, number]> = {
    M1: ["before the fold is chosen", 16],
    M2: ["while the summary is written", 19],
    M3: ["fold applied, not yet confirmed", 18],
    M4: ["right behind the confirmation", 20],
};
if (existsSync(ocDir))
    for (const file of readdirSync(ocDir).filter((name) => name.endsWith(".judged.json")).sort()) {
        const cell = JSON.parse(readFileSync(join(ocDir, file), "utf8")) as { name: string; steps: string[]; rows: Row[]; runs?: number };
        const kind = cell.name.split("-")[1] as string;
        const plain = new Set(["turn", "settle", "block", "blocked", "release", "restart"]);
        const at = OC_MOMENTS[kind]?.[1] ?? cell.steps.findIndex((op) => !plain.has(op));
        const behind = cell.rows.find((row) => row.step >= Math.max(0, at));
        const later = cell.rows.filter((row) => row.step > (behind?.step ?? 0))[0];
        const bad = cell.rows.filter((row) => !row.ok);
        ocRows.push(
            `| ${cell.name} | fold × ${cell.name.replace(/^oc-[A-Z]\d?-/, "").replaceAll("-", " ")} | ${OC_MOMENTS[kind]?.[0] ?? (kind === "K" ? "a process killed or started anew between the two" : kind === "X" ? "her own /compact and an undo across each other" : kind === "A" ? "while the model answers" : "no act of hers")} | ${bad.length === 0 ? "held" : `NOT in ${bad.length} of ${cell.rows.length}`} | ${say(bad[0] ?? behind)} | ${say(later ?? behind)} | ${say(cell.rows.at(-1))} |`,
        );
    }

function parts(name: string, head: string[], rows: string[], cap = 11_000): void {
    let part = 1;
    let text = head.join("\n");
    for (const row of rows) {
        if (text.length + row.length + 1 > cap) {
            writeFileSync(join(OUT, `${name}-${part}.md`), `${text}\n`);
            part += 1;
            text = head.join("\n");
        }
        text += `\n${row}`;
    }
    writeFileSync(join(OUT, `${name}-${part}.md`), `${text}\n`);
    console.log(`${name}: ${rows.length} rows in ${part} parts`);
}
parts(
    `pi-${ARM}`,
    ["| cell | pair | moment of her act | held or not | the request behind her act (the first that did not hold, where one did not) | the request at the next start |", "|---|---|---|---|---|---|"],
    piRows,
);
parts(
    "oc",
    ["| cell | pair | moment of her act | held or not | the request behind her act | the request after it | the request at the next start |", "|---|---|---|---|---|---|---|"],
    ocRows,
);
