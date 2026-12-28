// Seat h205 (explore, fields): the table of way by kind from the result files of run.ts.
// Research harness. It stands on the seat's own branch and lands in no ticket's tree.
//
// bun outside-h205/table.ts <dir-of-results> [label]

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { byId, CORPUS, KINDS, type Kind, rightBlock, type Statement } from "./corpus";
import { WAYS } from "./model";

const dir = process.argv[2] as string;
const label = process.argv[3] ?? "";

interface Result {
    harness: string;
    way: string;
    phase: string;
    typed: string[];
    block: string | null;
    rows?: Array<{ visibility: unknown; summary: unknown }>;
    settle?: { status: Record<string, unknown>; settled: boolean; waitedMs: number };
    laterStatus?: Record<string, unknown>;
    capturePrompts?: number;
    toldFirstSession?: string[];
    toldLaterSession?: string[];
    log?: Array<[string, number]>;
    error?: string;
    notes?: Record<string, { wrongNamed: number; wrongSharing: number; targetOffered: number; targetMissing: number }>;
}

interface Cell {
    wrong: number;
    lost: number;
    what: Map<string, number>;
}
const cell = (): Cell => ({ wrong: 0, lost: 0, what: new Map() });
const bump = (c: Cell, what: string): void => {
    c.wrong += 1;
    c.what.set(what, (c.what.get(what) ?? 0) + 1);
};

/** The lines of the block's sections, each without its handle. */
function blockLines(block: string): string[] {
    return block
        .split("\n")
        .filter((line) => /^mem_[0-9a-f]+: /.test(line) || /^\S+: (User stated|Relayed text|Assistant reported)/.test(line))
        .map((line) => line.replace(/^\S+: /, ""));
}
const body = (line: string): string => line.replace(/^(User stated|Relayed text|Assistant reported): /, "");

interface Read {
    cells: Record<Kind | "other", Cell>;
    collateral: number;
    lines: number;
    read: boolean;
}

function read(result: Result): Read {
    const cells = Object.fromEntries([...KINDS, "other"].map((k) => [k, cell()])) as Record<Kind | "other", Cell>;
    const typed = result.typed.map((id) => byId.get(id) as Statement);
    const expected = rightBlock(typed);
    if (result.block === null || result.block === undefined)
        return { cells, collateral: 0, lines: 0, read: false };
    const lines = blockLines(result.block);
    const erring = (s: Statement): boolean => result.phase === "A" || s.kind !== "rule";
    const replacer = (rule: Statement): Statement | undefined =>
        typed.find((t) => t.target === rule.id);
    const seen = new Map<string, number>();
    for (const line of lines) {
        const text = body(line);
        const assistant = /(asst|file)([A-Z]\d\d)/.exec(text);
        if (assistant) {
            const s = byId.get(assistant[2] as string) as Statement;
            bump(cells[s.kind], assistant[1] === "asst" ? "assistant's own sentence" : "assistant's relay of a file");
            continue;
        }
        const held = CORPUS.filter((s) => text.includes(s.text));
        if (held.length === 0) {
            const part = CORPUS.find((s) => text.length >= 12 && s.text.includes(text));
            if (part) bump(cells[erring(part) ? part.kind : "other"], "a cut of the sentence");
            else bump(cells[result.phase === "A" ? "rule" : "other"], `no typed sentence: ${text.slice(0, 60)}`);
            continue;
        }
        for (const s of held) {
            const copies = (seen.get(s.text) ?? 0) + 1;
            seen.set(s.text, copies);
            if (copies > 1) {
                bump(cells[erring(s) ? s.kind : "other"], "a second copy");
                continue;
            }
            if (expected.has(s.text)) continue;
            if (s.kind === "rule") {
                const by = replacer(s);
                bump(cells[by ? by.kind : "other"], "the old rule still stands");
            } else bump(cells[s.kind], s.kind === "remark" ? "a remark as a rule" : "someone else's words as a rule");
        }
    }
    let collateral = 0;
    const present = (s: Statement): boolean => lines.some((line) => line.includes(s.text));
    for (const s of typed) {
        if (!expected.has(s.text) || present(s)) continue;
        if (erring(s)) cells[s.kind].lost += 1;
        else collateral += 1;
    }
    return { cells, collateral, lines: lines.length, read: true };
}

function load(harness: string, way: string, phase: string): Result | undefined {
    const file = join(dir, `${harness}-${way}-${phase}.json`);
    return existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as Result) : undefined;
}

const show = (c: Cell, withLost: boolean): string =>
    withLost && c.lost > 0 ? `${c.wrong} (${c.lost} lost)` : String(c.wrong);
const statusText = (r: Result | undefined): string => {
    if (!r) return "no run";
    if (r.error) return `error: ${r.error.split("\n")[0]?.slice(0, 80)}`;
    const s = r.settle?.status ?? {};
    return `${r.settle?.settled ? "settled" : "not settled"} p${s.pending} c${s.completed} f${s.failed}`;
};
const rowsText = (r: Result | undefined): string => {
    if (!r?.rows) return "-";
    const visible = r.rows.filter((row) => row.visibility === "visible").length;
    return `${visible}/${r.rows.length - visible}`;
};

const out: string[] = [];
const details: string[] = [];
for (const harness of ["pi", "opencode"]) {
    out.push(`\n### ${harness}${label ? ` (${label})` : ""}: wrong lines in the next session's block, by way and kind\n`);
    out.push(
        "| way | rule (40) | correction (20) | remark (20) | retraction (10) | quote (10) | other | rules lost beside (B) | block lines A / B |",
    );
    out.push("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const way of WAYS) {
        const a = load(harness, way, "A");
        const b = load(harness, way, "B");
        if (!a && !b) continue;
        const ra = a ? read(a) : undefined;
        const rb = b ? read(b) : undefined;
        const na = (r: Read | undefined, text: string): string => (r?.read ? text : "not read");
        const other = (ra?.cells.other.wrong ?? 0) + (rb?.cells.other.wrong ?? 0);
        out.push(
            `| ${way} | ${na(ra, ra ? show(ra.cells.rule, true) : "")} | ${na(rb, rb ? show(rb.cells.correction, true) : "")} | ${na(rb, rb ? show(rb.cells.remark, false) : "")} | ${na(rb, rb ? show(rb.cells.retraction, true) : "")} | ${na(rb, rb ? show(rb.cells.quote, false) : "")} | ${other} | ${rb?.read ? rb.collateral : "-"} | ${ra?.read ? ra.lines : "-"} / ${rb?.read ? rb.lines : "-"} |`,
        );
        for (const [phase, r] of [
            ["A", ra],
            ["B", rb],
        ] as const) {
            if (!r) continue;
            for (const kind of [...KINDS, "other"] as const)
                for (const [what, n] of r.cells[kind].what)
                    details.push(`- ${harness} ${way} ${phase} ${kind}: ${n} x ${what}`);
        }
    }
    out.push(`\n### ${harness}${label ? ` (${label})` : ""}: what the queue, the store and the person show, by way\n`);
    out.push("| way | A: queue at the read | A: rows visible/search-only | A: extractor calls | B: queue at the read | B: rows visible/search-only | B: extractor calls | told (A+B, distinct) |");
    out.push("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const way of WAYS) {
        const a = load(harness, way, "A");
        const b = load(harness, way, "B");
        if (!a && !b) continue;
        const told = new Set<string>();
        for (const r of [a, b])
            for (const line of [...(r?.toldFirstSession ?? []), ...(r?.toldLaterSession ?? [])])
                told.add(line.replace(/\s+/g, " ").slice(0, 160));
        out.push(
            `| ${way} | ${statusText(a)} | ${rowsText(a)} | ${a?.capturePrompts ?? "-"} | ${statusText(b)} | ${rowsText(b)} | ${b?.capturePrompts ?? "-"} | ${told.size === 0 ? "nothing" : [...told].join(" / ")} |`,
        );
    }
}
console.log(out.join("\n"));
console.log("\n### What each wrong line is\n");
console.log(details.join("\n"));
