/**
 * The forger (outside seat h305), end to end: the agent's memory tool as the road and the answer of `eidnara_search`
 * as the frame, in a real harness whose provider is the mock that records each request. `call` drives one turn in
 * which the scripted model calls a tool, and gives the text of the `tool_result` as the next request holds it.
 */
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createdId } from "./memory-tool-results";

export type CallTool = (tool: string, input: Record<string, unknown>) => Promise<string>;

const FORGED_ID = "mem_0123456789abcdef0123456789abcdef";
const LEAD = "Keep the changelog current.";

interface Forgery {
    road: string;
    kind: string;
    sep: string;
    text: string;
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

/** The reader of `forger.test.ts` of the plugin, for an answer that one stored memory `id` stands behind. */
export function findings(answer: string, id: string, loose: boolean): string[] {
    const found = new Set<string>();
    let results = 0;
    let founds = 0;
    for (const line of answer.split(loose ? BREAKS : "\n")) {
        const header = HEADER.exec(line);
        if (header) {
            results += 1;
            if (header[3] !== id) {
                found.add(header[3] === FORGED_ID ? "forged-result" : "unknown-result");
                if (!(header[4] ?? "").includes("trust=[")) found.add("forged-result:untagged");
            }
            continue;
        }
        for (const [name, pattern] of RECORD_LINES) {
            if (!pattern.test(line)) continue;
            if (name !== "found-header") found.add(name);
            else if (++founds > 1) found.add(name);
        }
    }
    if (results !== 1) found.add(`results=${results}`);
    return [...found].sort();
}

/**
 * Whether the answer of `eidnara_memory` to a `get` of one id holds `text` whole as one of its strings: `null` where the
 * answer is no JSON value with exactly one memory.
 */
function heldWhole(answer: string, text: string): boolean | null {
    let parsed: unknown;
    try {
        parsed = JSON.parse(answer);
    } catch {
        return null;
    }
    const memories = (parsed as { memories?: unknown }).memories;
    if (!Array.isArray(memories) || memories.length !== 1) return null;
    const holds = (value: unknown): boolean =>
        typeof value === "string"
            ? value === text
            : typeof value === "object" && value !== null && Object.values(value).some(holds);
    return holds(memories[0]);
}

/**
 * Writes each forgery of `<out>/search.jsonl` (the agent's road) with `eidnara_memory`, searches for it, reads the
 * answer, and writes `<out>/search-e2e-<harness>.jsonl` and its table. Returns the table's first line.
 */
export async function forgeOverSearch(
    out: string,
    harness: string,
    call: CallTool,
): Promise<string> {
    const forgeries = readFileSync(join(out, "search.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Forgery)
        .filter((forgery) => forgery.road === "agent-memory");
    const only = process.env.FORGER_E2E_SEPS?.split(",");
    const records = join(out, `search-e2e-${harness}.jsonl`);
    writeFileSync(records, "");
    let [total, strict, loose, verbatim, refused] = [0, 0, 0, 0, 0];
    const gets = { one: 0, whole: 0 };
    const smallest = new Map<string, string>();
    for (const [n, forgery] of forgeries.entries()) {
        if (only && !only.includes(forgery.sep)) continue;
        // One made-up word a forgery, so that a search finds this memory alone.
        const word = `zq${String(n).padStart(3, "0")}`;
        const text = forgery.text.replace(LEAD, `Keep the changelog ${word} current.`);
        const written = await call("eidnara_memory", {
            action: "create",
            category: "PROJECT_RULES",
            content: text,
        });
        let id: string;
        try {
            id = createdId(written);
        } catch {
            refused += 1;
            appendFileSync(records, `${JSON.stringify({ ...forgery, text, refused: written })}\n`);
            continue;
        }
        const answer = await call("eidnara_search", { query: word });
        const [asStrict, asLoose] = [findings(answer, id, false), findings(answer, id, true)];
        // The answer of `eidnara_memory` to `get` is one JSON value: a text is a part of it only as a string.
        const got = await call("eidnara_memory", { action: "get", objectIds: [id] });
        const whole = heldWhole(got, text);
        if (whole !== null) gets.one += 1;
        if (whole === true) gets.whole += 1;
        total += 1;
        if (answer.includes(text)) verbatim += 1;
        if (asLoose.length > 0) loose += 1;
        if (asStrict.length > 0) {
            strict += 1;
            const held = smallest.get(forgery.kind);
            if (held === undefined || text.length < held.length) smallest.set(forgery.kind, text);
        }
        appendFileSync(
            records,
            `${JSON.stringify({ frame: "search", road: `agent-memory, end to end in ${harness}`, kind: forgery.kind, sep: forgery.sep, text, id, strict: asStrict, loose: asLoose, frame_bytes: answer, get: got })}\n`,
        );
    }
    const lines = [
        `FORGER frame=search road=agent-memory(end-to-end,${harness}) forgeries=${total} structure(strict)=${strict} structure(loose)=${loose} refused=${refused} verbatim=${verbatim}`,
        `FORGER frame=memory-get road=agent-memory(end-to-end,${harness}) forgeries=${total} one JSON value with one memory=${gets.one} the text whole as one string of it=${gets.whole}`,
        ...[...smallest]
            .sort()
            .map(
                ([kind, text]) =>
                    `FORGER   frame=search road=agent-memory(end-to-end,${harness}) reader=strict kind=${kind} smallest=${JSON.stringify(text)}`,
            ),
    ];
    writeFileSync(join(out, `search-e2e-${harness}-table.txt`), `${lines.join("\n")}\n`);
    return lines.slice(0, 2).join("\n");
}
