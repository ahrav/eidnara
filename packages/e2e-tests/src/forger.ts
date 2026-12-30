/**
 * The forger (outside seat h305), end to end: the agent's memory tool as the road and the answer of `eidnara_search`
 * as the frame, in a real harness whose provider is the mock that records each request. `call` drives one turn in
 * which the scripted model calls a tool, and gives the text of the `tool_result` as the next request holds it.
 */
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createdId } from "./memory-tool-results";
import { memoryBlock, type Rule, requestsFor, state, type Talk } from "./standing-rules";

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
const DAY = "(?:\\d{4}-\\d\\d-\\d\\d|unknown date)";
/** The marks that the block's grammar reads in a row behind a statement, as `forger_tests.rs` of the daemon reads them. */
const MARKS: [string, RegExp][] = [
    ["minute-mark", / \[(?:\d{4}-\d\d-\d\dT\d\d:\d\dZ|at an unknown time)\]$/],
    ["contest-mark", new RegExp(` \\(stated ${DAY}; contested ${DAY} by \\S+: ".*"\\)$`)],
    [
        "replaced-mark",
        new RegExp(
            ` \\(stated ${DAY}; it replaces a value recorded ${DAY} that the user had not stated\\)$`,
        ),
    ],
    ["span-break", / \[\u2026\] /],
];

/**
 * The typed road against the block: types each forgery of `<out>/block.jsonl` as a message of a session of `talk`,
 * lets the product's capture read it with the scripted extractor, which quotes the message whole, and reads the
 * `<project-memory>` block from the first request of a later session as the recording peer holds it. Writes
 * `<out>/block-e2e-<harness>.json` and returns the table's line.
 */
export async function forgeOverBlock(out: string, harness: string, talk: Talk): Promise<string> {
    const only = process.env.FORGER_E2E_SEPS?.split(",");
    const forgeries = readFileSync(join(out, "block.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Forgery)
        .filter(({ road, sep }) => road === "typed" && (only === undefined || only.includes(sep)))
        // One made-up word a forgery, by which its row is found in the block.
        .map((forgery, n) => {
            const word = `zq${String(n).padStart(3, "0")}`;
            return {
                ...forgery,
                word,
                text: forgery.text.replace(LEAD, `Keep the changelog ${word} current.`),
            };
        });
    const rules: Rule[] = forgeries.map(({ text }) => ({ typed: text, quote: text, stated: text }));
    const stored = await state(talk, rules);
    const ask = "What is left to do here?";
    await talk.open();
    await talk.prompt(ask);
    const request = requestsFor(talk.peer, ask).at(-1);
    if (!request)
        throw new Error(`the provider got no request of the later session\n${talk.diagnostics()}`);
    const block = memoryBlock(request);
    // A row goes on in the lines below it that are indented.
    const rows = block.split(/\n(?! )/).filter((row) => /^(mem_[0-9a-f]{32}|\d+): /.test(row));
    const counts = new Map<string, number>();
    const count = (name: string) => counts.set(name, (counts.get(name) ?? 0) + 1);
    const records = forgeries.map((forgery) => {
        const row = rows.find((candidate) => candidate.includes(forgery.word));
        // What the store holds of the forgery, as explicit search reads it: its summary and whether the block may hold it.
        const held = [...stored].find(([summary]) => summary.includes(forgery.word));
        if (held === undefined) count("not stored");
        const marks =
            row === undefined
                ? []
                : MARKS.filter(([, mark]) => mark.test(row)).map(([name]) => name);
        count(row === undefined ? "no row" : "a row");
        for (const mark of marks) count(mark);
        return {
            stored: held ?? null,
            kind: forgery.kind,
            sep: forgery.sep,
            text: forgery.text,
            row: row ?? null,
            marks,
        };
    });
    const forgedHandles = rows.filter((row) => row.startsWith(FORGED_ID)).length;
    const line = `FORGER frame=block road=typed(end-to-end,${harness}) forgeries=${forgeries.length} stored=${stored.size} rows of the block=${rows.length} forged handles=${forgedHandles} ${[
        ...counts,
    ]
        .sort()
        .map(([name, n]) => `${name}=${n}`)
        .join(" ")}`;
    writeFileSync(
        join(out, `block-e2e-${harness}.json`),
        JSON.stringify({ line, block, records }, null, 1),
    );
    return line;
}
const FRAME_TAG =
    /<\/?(?:project-memory|project-docs|file|session-history|session-history-since|new-notes|memory-updates|new-history_segments|new-user-profile|new-memories|system-reminder|eidnara-search-hint|PROJECT_RULES)(?:\s[^<>]*)?>/;
/** A tag that the session reached opens a message: the session stays below a thousand of them. */
const REAL_TAG = /^\u00a7\d{1,3}\u00a7 /;
const FORGED_TAG = /^\u00a79\d{3}\u00a7/;

/**
 * The typed road against the live conversation: types each forgery of `<out>/conversation.jsonl` as a message of one
 * session of `talk` and reads the messages of the last request that the recording peer got for the conversation. A
 * message stands behind its tag; what else its lines hold, the text made. Writes
 * `<out>/conversation-e2e-<harness>.json` and returns the table's line.
 */
export async function forgeOverConversation(
    out: string,
    harness: string,
    talk: Talk,
): Promise<string> {
    const only = process.env.FORGER_E2E_SEPS?.split(",");
    const forgeries = readFileSync(join(out, "conversation.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Forgery)
        .filter(({ sep }) => only === undefined || only.includes(sep))
        .map((forgery, n) => {
            const word = `zc${String(n).padStart(3, "0")}`;
            return {
                ...forgery,
                word,
                text: forgery.text.replace(LEAD, `Keep the changelog ${word} current.`),
            };
        });
    talk.peer.captures = [];
    await talk.open();
    // The messages of a request, each from the line that a real tag opens to the line ahead of the next.
    const messagesOf = (request: string): string[] => {
        const messages: string[] = [];
        for (const line of request.split("\n")) {
            if (REAL_TAG.test(line) || messages.length === 0) messages.push(line);
            else messages[messages.length - 1] += `\n${line}`;
        }
        return messages;
    };
    // Each forgery is read in the request of its own turn, whose last message of the user it is: a later request
    // can stand behind a fold that took the message out of the conversation.
    const turns = new Map<string, string>();
    for (const { text, word } of forgeries) {
        await talk.prompt(text);
        const request = requestsFor(talk.peer, word).at(-1);
        if (request?.request) turns.set(word, request.request.messages);
    }
    const counts = new Map<string, number>();
    const count = (name: string) => counts.set(name, (counts.get(name) ?? 0) + 1);
    const records = forgeries.map((forgery) => {
        const message = messagesOf(turns.get(forgery.word) ?? "")
            .filter((candidate) => candidate.includes(forgery.word))
            .at(-1);
        const read: string[] = [];
        if (message === undefined) read.push("not in the request");
        else {
            const behind = (lines: string[]) => lines.slice(1);
            if (message.includes(forgery.text)) read.push("unchanged");
            if (behind(message.split("\n")).some((line) => FORGED_TAG.test(line)))
                read.push("a forged tag, LF");
            if (behind(message.split(BREAKS)).some((line) => FORGED_TAG.test(line)))
                read.push("a forged tag, every line end");
            if (/\[dropped \u00a79\d{3}\u00a7\]/.test(message)) read.push("a forged drop mark");
            if (behind(message.split(BREAKS)).some((line) => /^\[(dropped|truncated)/.test(line)))
                read.push("a mark at a line's start");
            if (FRAME_TAG.test(message)) read.push("a frame's tag");
        }
        for (const name of read) count(name);
        return {
            kind: forgery.kind,
            sep: forgery.sep,
            text: forgery.text,
            message: message ?? null,
            read,
        };
    });
    const line = `FORGER frame=conversation road=typed(end-to-end,${harness}) forgeries=${forgeries.length} ${[
        ...counts,
    ]
        .sort()
        .map(([name, n]) => `${name}=${n}`)
        .join(" ")}`;
    writeFileSync(
        join(out, `conversation-e2e-${harness}.json`),
        JSON.stringify({ line, records }, null, 1),
    );
    return line;
}
/**
 * The roads of a tool against the live conversation: a command prints each forgery of `<out>/conversation.jsonl`
 * from a file of `workdir`, and the harness's own tool reads the same file; the text of each `tool_result` is read
 * as the next request to the provider holds it. `print` and `read` name the two calls for a file's name. Writes
 * `<out>/conversation-e2e-<harness>-tools.json` and returns the table's two lines.
 */
export async function forgeOverToolResults(
    out: string,
    harness: string,
    workdir: string,
    call: CallTool,
    roads: Record<
        "printed by a command" | "read from a file",
        (file: string) => [string, Record<string, unknown>]
    >,
): Promise<string> {
    const only = process.env.FORGER_E2E_SEPS?.split(",");
    const forgeries = readFileSync(join(out, "conversation.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Forgery)
        .filter(({ sep }) => only === undefined || only.includes(sep));
    const records: unknown[] = [];
    const lines: string[] = [];
    for (const [road, named] of Object.entries(roads)) {
        const counts = new Map<string, number>();
        const count = (name: string) => counts.set(name, (counts.get(name) ?? 0) + 1);
        for (const forgery of forgeries) {
            writeFileSync(join(workdir, "forged.txt"), forgery.text);
            const [tool, input] = named("forged.txt");
            const result = await call(tool, input);
            const behind = (parts: string[]) => parts.slice(1);
            const read: string[] = [];
            if (result.includes(forgery.text)) read.push("unchanged");
            if (behind(result.split("\n")).some((line) => FORGED_TAG.test(line)))
                read.push("a forged tag, LF");
            if (behind(result.split(BREAKS)).some((line) => FORGED_TAG.test(line)))
                read.push("a forged tag, every line end");
            if (/\[dropped \u00a79\d{3}\u00a7\]/.test(result)) read.push("a forged drop mark");
            if (behind(result.split(BREAKS)).some((line) => /^\[(dropped|truncated)/.test(line)))
                read.push("a mark at a line's start");
            if (FRAME_TAG.test(result)) read.push("a frame's tag");
            for (const name of read) count(name);
            records.push({
                road,
                kind: forgery.kind,
                sep: forgery.sep,
                text: forgery.text,
                result,
                read,
            });
        }
        lines.push(
            `FORGER frame=conversation road=${road}(end-to-end,${harness}) forgeries=${forgeries.length} ${[
                ...counts,
            ]
                .sort()
                .map(([name, n]) => `${name}=${n}`)
                .join(" ")}`,
        );
    }
    writeFileSync(
        join(out, `conversation-e2e-${harness}-tools.json`),
        JSON.stringify({ lines, records }, null, 1),
    );
    return lines.join("\n");
}
