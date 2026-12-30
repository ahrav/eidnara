/**
 * The forger (outside seat h305): the answer of `eidnara_search` as a frame.
 *
 * Reads `$FORGER_OUT/search-rows.jsonl`, which `forger_block` of the daemon writes: for each forgery and road, the
 * rows that explicit search reads of the daemon's store. Each set of rows is seeded into the fake kernel as it
 * stands, the real tool is run over it, and a reader of the answer's grammar says what the stored text made.
 *
 * Run: `FORGER_OUT=<dir> bun test src/tools/eidnara-search/forger.test.ts` in `packages/opencode-plugin`.
 */
import { expect, it } from "bun:test";
import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { KernelClient } from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import type { KernelClientResolver } from "../eidnara-memory/types";
import { executeEidnaraSearch } from "./execute";

const OUT = process.env.FORGER_OUT;
const FORGED_ID = "mem_0123456789abcdef0123456789abcdef";
const ctx = { sessionID: "ses-forger", directory: "/tmp/eidnara-forger" };

interface StoredRow {
    object: { object_id: string; source_kind: string; source_id: string };
    visibility: string;
    decision: { decision_kind: string; payload: { summary: string; rationale: string } } | null;
}
interface Record_ {
    road: string;
    kind: string;
    sep: string;
    text: string;
    refused: string | null;
    more: { rows: StoredRow[] };
}

async function answerOf(rows: StoredRow[]): Promise<string> {
    const transport = new FakeKernelTransport(new FakeKernel());
    const kernelClient: KernelClientResolver = ({ sessionId, projectRoot }) =>
        new KernelClient({ transport, enabled: true, sessionId, projectRoot });
    for (const row of rows) {
        if (!row.decision) continue;
        transport.kernel.seedDecision({
            object_id: row.object.object_id,
            decision_kind: row.decision.decision_kind,
            summary: row.decision.payload.summary,
            rationale: row.decision.payload.rationale,
            labeled: row.visibility !== "visible",
            source_kind: row.object.source_kind,
            source_id: row.object.source_id,
        });
    }
    // The route is off, as on a daemon without the search projection: the plugin scans the rows itself.
    transport.kernel.routeReply = () => ({ kind: "terminal", terminal: "disabled" });
    const deps = { kernelClient, resolveProjectPath: () => "git:forger-project" };
    const execution = await executeEidnaraSearch(deps, { query: "changelog current" }, ctx);
    return execution.text;
}

const BREAKS = new RegExp(
    `\\r\\n|[\\n\\r\\u2028\\u2029\\u0085${String.fromCharCode(11)}${String.fromCharCode(12)}]`,
);
const HEADER = /^\[(\d+)\] \[(memory|anti-memory warning)\] score=\d+\.\d\d id=(\S+) (.*)$/;
const RECORD_LINES: [string, RegExp][] = [
    ["contest-line", /^Contested by \S+(: ".*")?$/],
    ["ended-line", /^Ended by \S+$/],
    ["changed-line", /^Changed \([a-z_]+\)( by \S+)?$/],
    ["evidence-line", /^Evidence: /],
    ["rationale-line", /^Rationale: /],
    ["found-header", /^Found \d+ results? for ".*":$/],
    [
        "omission",
        /^\(\d+ results? omitted to fit the output budget \u2014 refine the query or lower the limit\)$/,
    ],
    ["no-results", /^No results found for ".*" in the memories of .*\.$/],
];

/**
 * What a reader of the answer's grammar takes beyond the stored rows: a result that no row stands behind, a result
 * without the tag of its row, and each line of a record that no row holds. `loose` ends a line at every character
 * that ECMAScript's `^` does.
 */
function findings(answer: string, rows: StoredRow[], loose: boolean): string[] {
    const lines = answer.split(loose ? BREAKS : "\n");
    const found = new Set<string>();
    const real = new Map(rows.map((row) => [row.object.object_id, row]));
    let results = 0;
    let founds = 0;
    for (const line of lines) {
        const header = HEADER.exec(line);
        if (header) {
            results += 1;
            const [, , , id, fields] = header as unknown as [
                string,
                string,
                string,
                string,
                string,
            ];
            const row = real.get(id);
            if (!row) found.add(id === FORGED_ID ? "forged-result" : "unknown-result");
            else if (row.visibility !== "visible" && !fields.includes("trust=["))
                found.add("untagged");
            if (!row && !fields.includes("trust=[")) found.add("forged-result:untagged");
            continue;
        }
        for (const [name, pattern] of RECORD_LINES) {
            if (!pattern.test(line)) continue;
            if (name === "found-header") {
                founds += 1;
                if (founds > 1) found.add(name);
            } else found.add(name);
        }
    }
    if (results !== rows.length) found.add(`results=${results}`);
    return [...found].sort();
}

function shownAs(frame: string, text: string): string {
    const fold = (value: string) => value.split(/\s+/).filter(Boolean).join(" ");
    if (frame.includes(text)) return "verbatim";
    if (fold(frame).includes(fold(text))) return "folded";
    return frame.includes("Keep the changelog current.") ? "changed" : "absent";
}

it.skipIf(!OUT)(
    "the forger: stored text against the answer of eidnara_search",
    async () => {
        const source = join(OUT as string, "search-rows.jsonl");
        expect(existsSync(source)).toBe(true);
        const records = readFileSync(source, "utf8")
            .split("\n")
            .filter(Boolean)
            .map((line) => JSON.parse(line) as Record_);
        const out = join(OUT as string, "search.jsonl");
        writeFileSync(out, "");
        type Cell = {
            total: number;
            strict: number;
            loose: number;
            unstored: number;
            shown: Map<string, number>;
            smallest: Map<string, string>;
            smallestLoose: Map<string, string>;
            findings: Map<string, number>;
        };
        const cells = new Map<string, Cell>();
        for (const record of records) {
            const rows = record.more.rows;
            const answer = await answerOf(rows);
            const strict = findings(answer, rows, false);
            const loose = findings(answer, rows, true);
            const shown = shownAs(answer, record.text);
            const cell = cells.get(record.road) ?? {
                total: 0,
                strict: 0,
                loose: 0,
                unstored: 0,
                shown: new Map(),
                smallest: new Map(),
                smallestLoose: new Map(),
                findings: new Map(),
            };
            cells.set(record.road, cell);
            cell.total += 1;
            if (rows.length === 0) cell.unstored += 1;
            cell.shown.set(shown, (cell.shown.get(shown) ?? 0) + 1);
            const smaller = (held: Map<string, string>) => {
                const smallest = held.get(record.kind);
                if (smallest === undefined || record.text.length < smallest.length)
                    held.set(record.kind, record.text);
            };
            if (strict.length > 0) {
                cell.strict += 1;
                smaller(cell.smallest);
                for (const name of strict)
                    cell.findings.set(name, (cell.findings.get(name) ?? 0) + 1);
            }
            if (loose.length > 0) {
                cell.loose += 1;
                if (strict.length === 0) smaller(cell.smallestLoose);
            }
            appendFileSync(
                out,
                `${JSON.stringify({ frame: "search", road: record.road, kind: record.kind, sep: record.sep, text: record.text, shown, strict, loose, refused: record.refused, frame_bytes: answer })}\n`,
            );
        }
        const lines: string[] = [];
        for (const [road, cell] of [...cells].sort()) {
            const shown = [...cell.shown].sort().map(([how, n]) => `${how}=${n}`);
            const kinds = [...cell.findings].sort().map(([name, n]) => `${name}=${n}`);
            lines.push(
                `FORGER frame=search road=${road} forgeries=${cell.total} structure(strict)=${cell.strict} structure(loose)=${cell.loose} unstored=${cell.unstored} shown: ${shown.join(" ")} | read as: ${kinds.join(" ")}`,
            );
            for (const [reader, smallest] of [
                ["strict", cell.smallest],
                ["loose-only", cell.smallestLoose],
            ] as const)
                for (const [kind, text] of [...smallest].sort())
                    lines.push(
                        `FORGER   frame=search road=${road} reader=${reader} kind=${kind} smallest=${JSON.stringify(text)}`,
                    );
        }
        console.log(lines.join("\n"));
        writeFileSync(join(OUT as string, "search-table.txt"), `${lines.join("\n")}\n`);
        expect(records.length).toBeGreaterThan(0);
    },
    600_000,
);
