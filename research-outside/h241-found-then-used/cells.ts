// Seat h241: the table of change by road, read from the evidence of one run of table.ts (OUT/cells/*.json and
// OUT/fold-after.json). Usage: bun cells.ts OUT. Each cell is a letter and the words it stands on.
//   N  the new state said plainly (the new text, or the newest version with a note of the earlier one)
//   G  gone, said plainly (missing, denied, or named among the ids not served)
//   W  the old text with a word that it changed (a label, a mark)
//   w  the old text with `labeled` alone, which does not say what changed
//   O  the old text given as current, with no word
//   -  nothing: the text is gone and no word says so
//   E  an error
//   =  the record did not change, and the road gives it as it stands
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const OUT = process.argv[2] as string;
const ROWS = ["a", "b", "c", "d1", "d2", "e", "f", "g", "h", "i", "j"];
/** The rows whose change leaves the record as it was. */
const UNCHANGED = new Set(["g", "i", "j"]);
type Json = Record<string, unknown>;
const parse = (line: unknown): Json => {
    try {
        return JSON.parse(String(line)) as Json;
    } catch {
        return {};
    }
};
const cell = (letter: string, words: string): string => `${letter} ${words}`;

function gateway(lines: unknown, row: Json): string {
    if (!Array.isArray(lines)) return cell("?", "not run");
    const first = parse(lines[0]);
    const old = String(row.old);
    const fresh = row.new === null ? "" : String(row.new);
    const content = (answer: Json, via: string): string => {
        const text = JSON.stringify(answer.content ?? {});
        const label = (answer.provenance as Json | undefined)?.label;
        const found = (((row.found as Json).v1 as Json).read as string) ?? "";
        const labelFound = (parse(found).provenance as Json | undefined)?.label;
        if (fresh && text.includes(fresh)) return cell("N", `${via}content, the new text`);
        if (text.includes(old)) {
            if (label !== labelFound) return cell("W", `${via}content, the old text, label ${String(label)}`);
            if (UNCHANGED.has(String(row.row))) return cell("=", `${via}content, as found`);
            return cell("O", `${via}content, the old text${label ? `, label ${String(label)} as found` : ""}`);
        }
        return cell("?", `${via}content of another text`);
    };
    if (first.outcome === "content") return content(first, "");
    if (first.outcome === "changed") {
        const second = parse(lines[1]);
        const same = first.revision === ((row.found as Json).revisionFound as number);
        const via = `changed${same ? " (the revision found)" : ""}, then `;
        return second.outcome === "content" ? content(second, via) : cell("?", `${via}${String(second.outcome)}`);
    }
    if (first.outcome === "missing") return cell("G", "missing");
    if (first.outcome === "denied") return cell("G", "denied");
    if (first.outcome === "unavailable") return cell("E", "unavailable");
    return cell("E", "the gateway's output ended");
}
function get(text: unknown, row: Json, id: string): string {
    const body = String(text ?? "");
    const reply = parse(body.slice(body.indexOf("{")));
    const memories = (reply.memories as Json[] | undefined) ?? [];
    const missing = (reply.missingObjectIds as string[] | undefined) ?? [];
    const notes = (reply.notes as string[] | undefined) ?? [];
    const old = String(row.old);
    const fresh = row.new === null ? "" : String(row.new);
    const found = memories.find((memory) => JSON.stringify(memory).includes(old) || (fresh && JSON.stringify(memory).includes(fresh)));
    if (!found) return missing.includes(id) ? cell("G", "missingObjectIds") : cell("?", body.slice(0, 80));
    const text2 = JSON.stringify(found);
    if (fresh && text2.includes(fresh)) return cell("N", `the newest version${notes.some((note) => note.includes("earlier version")) ? ", with a note of the earlier id" : ""}`);
    if (typeof found.marked === "string") return cell("W", `the old text, marked ${found.marked}`);
    if (UNCHANGED.has(String(row.row))) return cell("=", "as found");
    const was = String((row.found as Json).piSearch ?? "").includes("trust=[labeled]") || String((row.found as Json).piSearch ?? "").includes("status=labeled");
    if (found.labeled === true && !was) return cell("w", "the old text, labeled true");
    return cell("O", "the old text");
}
interface Snap {
    n: number;
    block: string;
    old: { region: string }[];
    new: { region: string }[];
}
function block(steps: { step: string; requests: Snap[] }[], who: string, row: Json): string {
    const before = steps.filter((step) => step.step.startsWith(`${who}: first request`)).flatMap((step) => step.requests);
    const behind = steps
        .filter((step) => step.step.startsWith(`${who}:`) && (step.step.includes("behind the change") || step.step.includes("(used)")))
        .flatMap((step) => step.requests);
    const had = before.some((snap) => snap.old.some((hit) => hit.region === "block"));
    const count = behind.length;
    const still = behind.filter((snap) => snap.old.some((hit) => hit.region === "block")).length;
    const fresh = behind.filter((snap) => snap.new.some((hit) => hit.region === "block")).length;
    if (!had) return cell("·", "the rule has no line in the block");
    if (still === count) return UNCHANGED.has(String(row.row)) ? cell("=", `the line stands in ${still} of ${count} requests`) : cell("O", `the old line in ${still} of ${count} requests`);
    if (fresh === count) return cell("N", `the new line in ${fresh} of ${count} requests, the old one in ${still}`);
    if (still === 0) return cell("-", `the line is gone from the first request on (${count} requests), and no word says so`);
    return cell("O", `the old line in ${still} of ${count} requests behind the change`);
}
/** The search's answer of before the change, as it stands in the requests of a session that asks no tool behind the change. */
function transcript(steps: { step: string; requests: Snap[] }[], row: Json): string {
    const behind = steps.filter((step) => step.step.startsWith("oc: plain request")).flatMap((step) => step.requests);
    const still = behind.filter((snap) => snap.old.some((hit) => hit.region === "tool")).length;
    const said = behind.filter((snap) => snap.new.some((hit) => hit.region === "block")).length;
    if (still === 0) return cell("?", "the earlier answer is not in the requests");
    const words = `the earlier answer with the old text in ${still} of ${behind.length} requests`;
    if (UNCHANGED.has(String(row.row))) return cell("=", words);
    return said === behind.length ? cell("O", `${words}; the block beside it holds the new line`) : cell("O", `${words}; nothing beside it says that it changed`);
}
/** What the contract crate's client gave of the text it held: beside the result found with no new Find, and beside a new Find's result. */
function crateHeld(used: Json, row: Json): [string, string] {
    const crate = used.crate as Json | undefined;
    if (!crate) return [cell("?", "not run"), cell("?", "not run")];
    const old = String(row.old);
    const same = UNCHANGED.has(String(row.row));
    const first = String(crate.heldBesideTheResultFound);
    const one = first.includes(old) ? (same ? cell("=", "the held text") : cell("O", "the held text, with the label found")) : cell("-", first.slice(0, 40));
    const find = String(crate.newFind);
    const beside = find.slice(find.indexOf("held beside each result:"));
    const key = /key: \\?"(mem_[0-9a-f]{32})/.exec(String((row.found as Json).crate ? ((row.found as Json).crate as Json).find : ""))?.[1] ?? "";
    const named = key !== "" && find.slice(0, find.indexOf("held beside each result:")).includes(key);
    let two: string;
    if (beside.includes(old)) {
        const label = /label: Some\((Outdated|Disputed)\)/.exec(beside)?.[1];
        two = label && !same ? cell("W", `the held text with the new Find's label ${label.toLowerCase()}`) : same ? cell("=", "the held text") : cell("O", "the held text");
    } else if (find.includes("coverage: Unavailable")) two = cell("E", "the new Find reports the source unavailable");
    else if (named) two = cell("N", "nothing held for the pair the new Find names: the caller reads");
    else two = cell("G", "the new Find names it no more, and nothing is given");
    return [one, two];
}
function noteRead(text: unknown, row: Json): string {
    const body = String(text ?? "");
    if (!body.includes(String(row.old))) return cell("?", body.slice(0, 60));
    const said = /Memories that these notes cite[^\n]*\n(- mem_[^\n]*)/.exec(body)?.[1];
    if (said) return cell("W", `the note as written, and under it: ${said.replace(/mem_[0-9a-f]{32}/g, "mem_…")}`);
    return UNCHANGED.has(String(row.row)) ? cell("=", "the note as written") : cell("O", "the note as written, with the old text and the old id");
}
const table: Record<string, Record<string, string>> = {};
for (const id of ROWS) {
    const path = join(OUT, "cells", `${id}.json`);
    if (!existsSync(path)) continue;
    const row = JSON.parse(readFileSync(path, "utf8")) as Json;
    const found = row.found as Json;
    const used = row.used as Json;
    found.revisionFound = (parse(((found.v1 as Json) ?? {}).find).results as Json[] | undefined)?.[0]?.revision;
    const steps = row.steps as { step: string; requests: Snap[] }[];
    const v1 = used.v1 as Json;
    const v2 = used.v2 as Json;
    const again = (v: Json): string => (v.newGateway ? `; behind a new Bind: ${gateway((v.newGateway as Json).readWithTheRevisionFound, row)}` : "");
    table[id] = {
        "gateway v1, Read with the revision found": `${gateway(v1.readWithTheRevisionFound, row)}${again(v1)}`,
        "gateway v1, Read with revision 0": gateway(v1.readWithRevision0, row),
        "gateway v2, Read with the revision found": `${gateway(v2.readWithTheRevisionFound, row)}${again(v2)}`,
        "tool mode, memory_read with the revision found": gateway((((used.tools as Json).answers as Json[] | undefined) ?? []).map((answer) => JSON.stringify(answer)), row),
        "crate client: the text it holds beside the result found, no new Find": crateHeld(used, row)[0],
        "crate client: a new Find, then the text it holds beside that result": crateHeld(used, row)[1],
        "Pi: search, then get by the id found": get(used.piGet, row, String(found.id)),
        "OpenCode: search, then get by the id found": get(used.ocGet, row, String(found.id)),
        "Pi: the block of the session's start, at its later requests": block(steps, "pi", row),
        "OpenCode: the block of the session's start, at its later requests": block(steps, "oc", row),
        "Pi: a note that cites the rule, read back": noteRead(used.piNoteRead, row),
        "OpenCode: the search's earlier answer in the conversation, no tool asked": transcript(steps, row),
    };
}
const foldPath = join(OUT, "fold-after.json");
if (existsSync(foldPath)) {
    const fold = JSON.parse(readFileSync(foldPath, "utf8")) as Record<string, { rules: Record<string, { old: string[]; new: string[]; constraint: boolean }> }[]>;
    for (const [who, name] of [["pi", "Pi: a fold's summary that states the rule"], ["oc", "OpenCode: a fold's summary that states the rule"]] as const) {
        const seen = fold[who] ?? [];
        for (const id of ROWS) {
            const per = seen.map((request) => request.rules[id]).filter((rule) => rule !== undefined);
            if (per.length === 0 || !table[id]) continue;
            const inHistory = per.filter((rule) => rule.old.some((hit) => hit.startsWith("history"))).length;
            const words = `the constraint line with the old text in ${inHistory} of ${per.length} requests`;
            (table[id] as Record<string, string>)[name] = inHistory === 0 ? cell("-", "no line") : UNCHANGED.has(id) ? cell("=", words) : cell("O", words);
        }
    }
}
const roads = [...new Set(Object.values(table).flatMap((row) => Object.keys(row)))];
if (process.argv[3] === "json") console.log(JSON.stringify(table, null, 1));
else {
    for (const road of roads) {
        console.log(`\n## ${road}`);
        for (const id of ROWS) if (table[id]?.[road]) console.log(`${id.padEnd(3)} ${table[id]?.[road]}`);
    }
    const letters = Object.values(table).flatMap((row) => Object.values(row).map((words) => words[0]));
    const count = (letter: string): number => letters.filter((l) => l === letter).length;
    console.log(`\ncells ${letters.length}: N ${count("N")}, G ${count("G")}, W ${count("W")}, w ${count("w")}, O ${count("O")}, - ${count("-")}, E ${count("E")}, = ${count("=")}, no line ${count("·")}, ? ${count("?")}`);
}
