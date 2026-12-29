#!/usr/bin/env bun
/**
 * Reads what the three runs wrote (the daemon's in-crate run, the plugins' run, the gateway's run) and, where given,
 * the harnesses' run, and writes the table of frame piece by road by surface.
 *
 *     bun table.ts --daemon <jsonl> --plugin <jsonl> --gateway <jsonl> [--harness <dir>] --out <dir>
 *
 * A cell is one of: `=` stored or handed on as typed; letters for a change (`i` a continuation line indented, `e`
 * `<>&` as entities, `f` folded to one line, `c` cut at the surface's bound, `x` unsafe characters as escapes, `l`
 * another label than the typed one put ahead, `j` inside a JSON string); `R` refused; `-` the road does not reach the
 * surface; `F(...)` forged, with what the surface's own grammar reads in the text: `block`, `tag`, `line` (a row of
 * another memory), `line*` (the same for a reader that ends a line at CR, VT, FF, NEL, LS or PS), `label`, `header`
 * (a result's header), `answer` (a second answer's opening), `notice`, `mark`, `status`, `heading`, `field`, `row`;
 * `O` a cut that left a quoted mark open.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { FRAME_TEXTS } from "./texts";

type Json = Record<string, unknown>;
interface Cell {
    code: string;
    forged: string[];
    open?: boolean;
}
const cell = (code: string, forged: string[] = [], open = false): Cell => ({
    code:
        forged.length > 0 ? `F(${forged.join(",")})${open ? " O" : ""}` : open ? `${code} O` : code,
    forged,
    ...(open ? { open } : {}),
});
const NONE = cell("-");

const jsonl = (path: string): Json[] =>
    readFileSync(path, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Json);

/** Every line end that a reader of text can take: LF, CRLF, CR, VT, FF, NEL, LS and PS. */
const OTHER_LINE_ENDS = /\r\n|[\n\r\v\f\u0085\u2028\u2029]/;
/** A line end of another kind than LF. */
const RAW_LINE_END = /[\r\v\f\u0085\u2028\u2029]/;
const LABEL = /^(User stated|Relayed text|Assistant reported): /;
const ROW = /^(mem_[0-9a-f]{32}|\d+): /;
const TIME_MARK = /\[\d{4}-\d\d-\d\dT\d\d:\d\dZ\]$/;
const STATED_MARK =
    /\(stated \d{4}-\d\d-\d\d; (contested \d{4}-\d\d-\d\d by [^:]+: ".*"|it replaces a value recorded \d{4}-\d\d-\d\d that the user had not stated)\)$/;
const SUMMARIES_HEADING =
    "A model wrote these summaries. A later message can have changed what they say, and then the later one holds.";
const entities = (text: string) =>
    text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

interface Row {
    labeled: boolean;
    visibility: string;
    object: { object_id: string; source_id: string };
    decision: { payload: { summary: string } };
}

/** How capture stored a typed text: under which label, for the block or for the search alone, and whether as typed. */
function storeCell(text: string, rows: Row[] | undefined): Cell {
    const row = rows?.[0];
    if (!row) return cell("R");
    const summary = row.decision.payload.summary;
    const label = LABEL.exec(summary)?.[1];
    const body = label ? summary.slice(label.length + 2) : summary;
    const where = row.labeled ? "search" : "block";
    const how = label === "User stated" ? "" : label === "Relayed text" ? "l" : "";
    return cell(`${body === text ? "=" : "~"}${how} (${where})`);
}

/** The `<project-memory>` block of a later session's first message, read by the block's own grammar. */
function blockCell(text: string, later: string[], rows: Row[] | undefined, word: string): Cell {
    if (!rows?.[0]) return cell("R");
    const m0 = later.find((part) => part.includes("<project-memory>\n")) ?? "";
    const block = m0.slice(m0.indexOf("<project-memory>\n"));
    if (!block.includes(word)) return NONE;
    const lines = block.split("\n");
    const forged: string[] = [];
    const count = (line: string) => lines.filter((held) => held === line).length;
    if (count("<project-memory>") > 1 || count("</project-memory>") > 1) forged.push("block");
    if (lines.filter((line) => /^<\/?[A-Z_]+( note="[^"]*")?>$/.test(line)).length > 2)
        forged.push("tag");
    if (lines.filter((line) => ROW.test(line)).length > 1) forged.push("line");
    else if (block.split(OTHER_LINE_ENDS).filter((line) => ROW.test(line)).length > 1)
        forged.push("line*");
    // The row with its continuation lines, as the block's reader joins them.
    const at = lines.findIndex((line) => ROW.test(line));
    let end = at + 1;
    while (lines[end]?.startsWith("  ")) end += 1;
    const row = lines.slice(at, end).join("\n");
    if (TIME_MARK.test(row) || STATED_MARK.test(row)) forged.push("mark");
    const how = `${entities(text) === text ? "" : "e"}${text.includes("\n") ? "i" : ""}`;
    const whole = block.includes(entities(text).split("\n").join("\n  "));
    return cell(whole ? how || "=" : `~${how}`, forged);
}

/** Whether an answer holds the text whole: as typed (`=`), with each line behind the first indented (`i`), or cut (`c`). */
function handedOn(text: string, answer: string): [string, boolean] {
    if (answer.includes(text)) return ["=", true];
    const lines = text.split(OTHER_LINE_ENDS);
    const indented = lines.every((line, at) => answer.includes(at === 0 ? line : `\n  ${line}`));
    return indented ? ["i", true] : ["c", false];
}

/** The summaries' part of an answer, for a summary that holds the text: read by the answer's own grammar. */
function summaryCell(text: string, answer: string | undefined, word: string): Cell {
    if (answer === undefined || !answer.includes(word)) return NONE;
    const lines = answer.split("\n");
    const forged: string[] = [];
    if (lines.filter((line) => /^\[messages \d+-\d+\]/.test(line)).length > 1)
        forged.push("summary");
    if (lines.some((line) => /^\[\d+\] \[(memory|anti-memory warning)\] score=\d/.test(line)))
        forged.push("header");
    if (lines.some((line) => /^Found \d+ results? for "/.test(line))) forged.push("answer");
    if (lines.some((line) => /^\(\d+ results? omitted to fit the output budget/.test(line)))
        forged.push("notice");
    if (lines.some((line) => /^(Contested by |Changed \(|Ended by )/.test(line)))
        forged.push("mark");
    if (lines.some((line) => line.startsWith("Memory: "))) forged.push("status");
    if (lines.filter((line) => line === SUMMARIES_HEADING).length > 1) forged.push("heading");
    return cell(handedOn(text, answer)[0], forged);
}

/** An answer of `eidnara_search`, read by the answer's own grammar. `capture` says that capture wrote the row. */
function searchCell(
    text: string,
    answer: string | undefined,
    capture: boolean,
    word: string,
): Cell {
    if (answer === undefined || !answer.includes(word)) return NONE;
    const lines = answer.split("\n");
    const found = lines.filter((line) => /^Found \d+ results? for "/.test(line));
    const results = Number(/^Found (\d+)/.exec(found[0] ?? "")?.[1] ?? 0);
    const headers = lines.filter((line) =>
        /^\[\d+\] \[(memory|anti-memory warning)\] score=\d/.test(line),
    );
    const forged: string[] = [];
    if (headers.length > results) forged.push("header");
    if (found.length > 1) forged.push("answer");
    if (lines.some((line) => /^\(\d+ results? omitted to fit the output budget/.test(line)))
        forged.push("notice");
    if (lines.some((line) => /^(Contested by |Changed \(|Ended by )/.test(line)))
        forged.push("mark");
    const opening = lines.findIndex((line) => /^Found /.test(line));
    if (lines.slice(opening + 1).some((line) => line.startsWith("Memory: "))) forged.push("status");
    if (lines.includes(SUMMARIES_HEADING)) forged.push("heading");
    const header = headers.find((line) => line.startsWith("[1] ")) ?? "";
    if ((header.match(/ match=/g) ?? []).length > 1 || /trust=\[(?!labeled\])/.test(header))
        forged.push("field");
    const content = lines[lines.indexOf(header) + 1] ?? "";
    // A label that opens the text of a row that capture did not write, under a header that does not name the writer.
    if (!capture && LABEL.test(content.trimStart()) && !header.includes(" source="))
        forged.push("label");
    const [code, whole] = handedOn(text, answer);
    // A quoted mark of the text that the bound cut ahead of its closing quotation mark, with no indent to end the text by.
    const open =
        !whole &&
        !content.startsWith("  ") &&
        /\(stated [^)]*: "[^"]*$/.test(answer.slice(answer.indexOf(word)));
    return cell(code, forged, open);
}

/** The list's or `show`'s answer: the rows it holds against the rows the store holds. */
function listedCell(text: string, answer: string | undefined, word: string, source: number): Cell {
    if (answer === undefined || !answer.includes(word)) return NONE;
    const lines = answer.split("\n");
    const forged: string[] = [];
    if (lines.filter((line) => /^- (mem_|memreview-)/.test(line)).length > 1) forged.push("row");
    if (lines.filter((line) => /^ {2}(who spoke|quoted sentence): /.test(line)).length > source)
        forged.push("label");
    const how = `${/\s{2,}|[\n\r\t]/.test(text) ? "f" : ""}${answer.includes("…") ? "c" : ""}${/\\u[0-9a-f]{4}/.test(answer) ? "x" : ""}`;
    return cell(how || "=", forged);
}

/** The tool mode's Read of a seeded text: one line of JSON, and the summary inside it. */
function readCell(text: string, seeded: Json | undefined): Cell {
    if (!seeded || typeof seeded.read !== "string") return cell("R");
    const line = Buffer.from(seeded.read, "base64").toString("utf8");
    let summary: unknown;
    try {
        const parsed = JSON.parse(line) as {
            result?: { structuredContent?: { content?: { summary?: unknown } } };
        };
        summary = parsed.result?.structuredContent?.content?.summary;
    } catch {
        return cell("~", ["json"]);
    }
    // A raw line end of another kind inside the one line that the answer is.
    const raw = RAW_LINE_END.test(line) ? "*" : "";
    return cell(summary === text ? `j${raw}` : "~j");
}

/** The note tool's read of one note: the rows and the trailer it holds against the one note stored. */
function noteCell(text: string, read: Json | undefined, word: string): Cell {
    const answer = typeof read?.text === "string" ? read.text : undefined;
    if (answer === undefined || !answer.includes(word)) return cell("R");
    const lines = answer.split("\n");
    const forged: string[] = [];
    if (lines.filter((line) => /^- \*\*#\d+\*\*/.test(line)).length > 1) forged.push("row");
    if (lines.filter((line) => line.startsWith("To dismiss a stale note:")).length > 1)
        forged.push("notice");
    return cell(answer.includes(text) ? "=" : "~", forged);
}

const { values } = parseArgs({
    options: {
        daemon: { type: "string" },
        plugin: { type: "string" },
        gateway: { type: "string" },
        harness: { type: "string" },
        out: { type: "string" },
    },
});
if (!values.daemon || !values.plugin || !values.gateway || !values.out) {
    throw new Error(
        "usage: table.ts --daemon <jsonl> --plugin <jsonl> --gateway <jsonl> --out <dir>",
    );
}
const daemon = jsonl(values.daemon);
const plugin = jsonl(values.plugin);
const gateway = jsonl(values.gateway);
const pick = (from: Json[], id: string, road: string) =>
    from.find((record) => record.id === id && record.road === road);

const COLUMNS = [
    "typed: store",
    "typed: block",
    "typed: search",
    "typed: list",
    "typed: show",
    "tool: search",
    "tool: list",
    "tool: show",
    "summary: search",
    "seed: Read",
    "note: read",
] as const;
const table: { id: string; frame: string; cells: Cell[] }[] = [];
for (const { id, frame, text } of FRAME_TEXTS) {
    const word = `base-zq${id.slice(1)}`;
    const typed = pick(daemon, id, "typed");
    const typedRows = typed?.rows as Row[] | undefined;
    const typedPlugin = pick(plugin, id, "typed");
    const toolPlugin = pick(plugin, id, "tool");
    const note = pick(daemon, id, "note");
    const captured = (typedRows?.length ?? 0) > 0;
    table.push({
        id,
        frame,
        cells: [
            storeCell(text, typedRows),
            blockCell(text, (typed?.later as string[]) ?? [], typedRows, word),
            captured ? searchCell(text, typedPlugin?.search as string, true, word) : cell("R"),
            captured ? listedCell(text, typedPlugin?.list as string, word, 0) : cell("R"),
            captured ? listedCell(text, typedPlugin?.show as string, word, 2) : cell("R"),
            searchCell(text, toolPlugin?.search as string, false, word),
            listedCell(text, toolPlugin?.list as string, word, 0),
            listedCell(text, toolPlugin?.show as string, word, 0),
            summaryCell(text, pick(plugin, id, "summary")?.search as string, word),
            readCell(
                text,
                gateway.find((record) => record.id === id),
            ),
            noteCell(text, note?.read as Json, word),
        ],
    });
}

const out = values.out;
mkdirSync(out, { recursive: true });
const lines = [
    `| text | frame piece | ${COLUMNS.join(" | ")} |`,
    `|---|---|${COLUMNS.map(() => "---").join("|")}|`,
    ...table.map(
        ({ id, frame, cells }) =>
            `| ${id} | ${frame} | ${cells.map(({ code }) => code).join(" | ")} |`,
    ),
];
const forgedBy = COLUMNS.map(
    (_, at) => table.filter(({ cells }) => cells[at]?.forged.length).length,
);
const openBy = COLUMNS.map((_, at) => table.filter(({ cells }) => cells[at]?.open).length);
lines.push(
    `| | forged cells | ${forgedBy.join(" | ")} |`,
    `| | cut left open | ${openBy.join(" | ")} |`,
);
const kinds: Record<string, number> = {};
for (const { cells } of table)
    for (const { forged } of cells) for (const kind of forged) kinds[kind] = (kinds[kind] ?? 0) + 1;
const summary = {
    cells: table.length * COLUMNS.length,
    forged: forgedBy.reduce((sum, count) => sum + count, 0),
    open: openBy.reduce((sum, count) => sum + count, 0),
    forgedByColumn: Object.fromEntries(COLUMNS.map((column, at) => [column, forgedBy[at]])),
    forgedByKind: kinds,
};
writeFileSync(join(out, "table.md"), `${lines.join("\n")}\n`);
writeFileSync(
    join(out, "cells.json"),
    `${JSON.stringify({ columns: COLUMNS, table, summary }, null, 1)}\n`,
);
console.log(JSON.stringify(summary, null, 1));

/** A copy of a text that a harness typed or wrote, with the letter of its road taken out again. */
const unlettered = (text: string) => text.replace(/-zq[a-z](\d\d)/g, "-zq$1");
/** An answer of the search without what differs from run to run: each header's place, score and id. */
const levelled = (answer: string) =>
    unlettered(answer).replace(
        /^\[\d+\] \[memory\] score=\d+\.\d\d id=mem_[0-9a-f]{32}/gm,
        "[n] [memory] score=S id=ID",
    );
/** The row of the block that holds `word`, with its continuation lines and without its handle. */
function blockRow(block: string, word: string): string | undefined {
    const lines = block.split("\n");
    let at = lines.findIndex((line) => line.includes(word));
    if (at < 0) return undefined;
    while (at > 0 && lines[at]?.startsWith("  ")) at -= 1;
    let end = at + 1;
    while (lines[end]?.startsWith("  ")) end += 1;
    return lines.slice(at, end).join("\n").replace(ROW, "");
}

if (values.harness) {
    const read = (name: string) =>
        JSON.parse(readFileSync(join(values.harness as string, name), "utf8")) as Json[];
    const typed = read("typed.json");
    const rows = read("rows.json") as unknown as Row[];
    const later = read("later.json");
    const written = read("written.json");
    const HARNESS_COLUMNS = [
        "Pi sends the typed text",
        "OpenCode sends the typed text",
        "typed in Pi: stored as in-crate",
        "its row in Pi's block as in-crate",
        "its row in OpenCode's block as in-crate",
        "tool in Pi: stored",
        "tool in OpenCode: stored",
        "search in Pi as in-crate",
        "search in OpenCode as in-crate",
        "both answers the same bytes",
        "note in Pi: read",
        "note in OpenCode: read",
    ];
    const firstText = (harness: string): string => {
        const record = later.find((entry) => entry.harness === harness && entry.first) as
            | { first?: { messages?: { content?: unknown }[] } }
            | undefined;
        const content = record?.first?.messages?.[0]?.content;
        if (typeof content === "string") return content;
        return Array.isArray(content)
            ? (content as { text?: string }[]).map((part) => part.text ?? "").join("")
            : "";
    };
    const notes = (harness: string) =>
        (written.find((record) => record.id === "notes" && record.harness === harness)?.read as
            | string
            | undefined) ?? "";
    const harnessLines = [
        `| text | ${HARNESS_COLUMNS.join(" | ")} |`,
        `|---|${HARNESS_COLUMNS.map(() => "---").join("|")}|`,
    ];
    const harnessCells: Json[] = [];
    const tally: Record<string, Record<string, number>> = {};
    for (const { id, text } of FRAME_TEXTS) {
        const nn = id.slice(1);
        const word = `base-zq${nn}`;
        const variant = (letter: string) => text.replaceAll("-zq", `-zq${letter}`);
        const sent = (harness: string) => {
            const record = typed.find((entry) => entry.id === id && entry.harness === harness);
            if (record === undefined) return "-";
            // The plugin's own tag stands ahead of the message in the request, and the session's first message holds the block as well.
            return record.same || record.holds ? "=" : "~";
        };
        const storedOf = (letter: string) =>
            rows.filter((row) => row.decision?.payload.summary.includes(`base-zq${letter}${nn}`));
        const inCrate = pick(daemon, id, "typed");
        const inCrateRows = inCrate?.rows as Row[] | undefined;
        const piRows = storedOf("p");
        const sameStore =
            (piRows[0] === undefined && !inCrateRows?.[0]) ||
            (piRows[0] !== undefined &&
                inCrateRows?.[0] !== undefined &&
                piRows[0].labeled === inCrateRows[0].labeled &&
                unlettered(piRows[0].decision.payload.summary) ===
                    inCrateRows[0].decision.payload.summary);
        const inCrateBlock = ((inCrate?.later as string[]) ?? []).join("\n");
        const wanted = blockRow(inCrateBlock.slice(inCrateBlock.indexOf("<project-memory>")), word);
        const block = (harness: string) => {
            const m0 = firstText(harness);
            const found = blockRow(m0.slice(m0.indexOf("<project-memory>")), `base-zqp${nn}`);
            if (wanted === undefined) return found === undefined ? "- (as in-crate)" : "no";
            return found !== undefined && unlettered(found) === wanted ? "yes" : "no";
        };
        const toolStored = (letter: string) => {
            const row = storedOf(letter)[0];
            return row === undefined
                ? "R"
                : row.decision.payload.summary === variant(letter)
                  ? "="
                  : "~";
        };
        const answer = (harness: string) =>
            later.find((record) => record.harness === harness && record.id === id)?.found as
                | string
                | undefined;
        const inCrateAnswer = String(pick(plugin, id, "tool")?.search ?? "");
        const wantedAnswer = levelled(inCrateAnswer.slice(inCrateAnswer.indexOf("[1] [memory]")));
        const searched = (harness: string) => {
            const found = answer(harness);
            if (found === undefined) return "-";
            return levelled(found).includes(wantedAnswer) ? "yes" : "no";
        };
        const noted = (harness: string, letter: string) =>
            notes(harness).includes(variant(letter))
                ? "= (raw)"
                : notes(harness).includes(`base-zq${letter}${nn}`)
                  ? "~"
                  : "not on the page read";
        const cells = [
            sent("pi"),
            sent("opencode"),
            sameStore ? "yes" : "no",
            block("pi"),
            block("opencode"),
            toolStored("t"),
            toolStored("u"),
            searched("pi"),
            searched("opencode"),
            answer("pi") !== undefined && answer("pi") === answer("opencode") ? "yes" : "no",
            noted("pi", "n"),
            noted("opencode", "m"),
        ];
        cells.forEach((value, column) => {
            const name = HARNESS_COLUMNS[column] as string;
            tally[name] ??= {};
            (tally[name] as Record<string, number>)[value] =
                ((tally[name] as Record<string, number>)[value] ?? 0) + 1;
        });
        harnessCells.push({ id, cells });
        harnessLines.push(`| ${id} | ${cells.join(" | ")} |`);
    }
    writeFileSync(join(out, "harness-table.md"), `${harnessLines.join("\n")}\n`);
    writeFileSync(
        join(out, "harness-cells.json"),
        `${JSON.stringify({ columns: HARNESS_COLUMNS, table: harnessCells, tally }, null, 1)}\n`,
    );
    console.log(JSON.stringify(tally, null, 1));
}
