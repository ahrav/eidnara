// Seat h298 rig, part 5: the table of window change by sink, from the reports of a batch. bun table.ts <dir> <pi|oc> [scan]
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Scan } from "./lib";
import type { Report } from "./report";

const [dir, harness, phase = "end"] = process.argv.slice(2) as [string, string, string?];
export const SINKS = ["rows", "summaries", "sources", "queue", "memories", "other-tables", "logs", "other-files", "harness"] as const;
type Sink = (typeof SINKS)[number];

/** The sink that a table of a store belongs to, or a file by its place. */
function sinkOfCell(where: string): Sink {
    if (/opencode\.db:/.test(where)) return "harness";
    if (/store\.db:tags\./.test(where)) return "rows";
    if (/store\.db:(history_segments|history_segment_events|chunk_transcripts|history_summarizer_)/.test(where)) return "summaries";
    if (/store\.db:memory_capture_jobs\./.test(where)) return "queue";
    if (/kernel\.sqlite:(evidence_meta|observations|observation_dependencies|capture_pins|capture_pin_refs)\./.test(where)) return "sources";
    if (/kernel\.sqlite:(decisions|decision_events|propositions|candidates|candidate_scores)\./.test(where)) return "memories";
    return "other-tables";
}
function sinkOfFile(place: string): Sink | null {
    if (place === "eidnara-artifacts") return "sources";
    if (place === "eidnara-log") return "logs";
    if (place.startsWith("harness")) return "harness";
    if (place === "eidnara-memory-store" || place === "eidnara-kernel-store") return null; // the cells of the store say where
    return "other-files";
}

interface Seen { text: Record<string, Set<string>>; digest: Record<string, Set<string>>; encoded: Set<string>; places: Set<string> }
const seen = (): Seen => ({ text: {}, digest: {}, encoded: new Set(), places: new Set() });
function take(into: Seen, found: { marks: Record<string, number>; digests: string[]; encoded: string[] }, place: string): void {
    for (const word of Object.keys(found.marks)) (into.text[word[4] as string] ??= new Set()).add(word);
    for (const key of found.digests) (into.digest[key[0] as string] ??= new Set()).add(key.replace("+nl", ""));
    for (const id of found.encoded) into.encoded.add(id);
    if (Object.keys(found.marks).length + found.digests.length + found.encoded.length > 0) into.places.add(place);
}

export function bySink(scan: Scan): Record<Sink, Seen> {
    const out = Object.fromEntries(SINKS.map((sink) => [sink, seen()])) as Record<Sink, Seen>;
    for (const cell of scan.cells) take(out[sinkOfCell(cell.where)], cell, cell.where.replace(/^.*\/(context|opencode)\//, ""));
    const liveStore = seen();
    for (const cell of scan.cells) if (!/opencode\.db:/.test(cell.where)) take(liveStore, cell, "");
    for (const file of scan.files) {
        const sink = sinkOfFile(file.place);
        if (sink) take(out[sink], file, file.place);
        else {
            // Bytes of a store file that no live row holds: its log and its free pages.
            const loose = { marks: {} as Record<string, number>, digests: [] as string[], encoded: file.encoded };
            for (const [word, count] of Object.entries(file.marks)) if (!liveStore.text[word[4] as string]?.has(word)) loose.marks[word] = count;
            for (const key of file.digests) if (!liveStore.digest[key[0] as string]?.has(key.replace("+nl", ""))) loose.digests.push(key);
            take(out["other-files"], loose, `${file.place}: bytes outside a live row`);
        }
    }
    return out;
}

const n = (set: Set<string> | undefined) => set?.size ?? 0;
/** A cell of the table for the letters named: T<n> found as text, D<n> found as digest, a dot for neither. */
function cell(found: Seen, letters: string[]): string {
    const text = letters.reduce((sum, letter) => sum + n(found.text[letter]), 0);
    const digest = letters.reduce((sum, letter) => sum + n(found.digest[letter]), 0);
    const enc = [...found.encoded].filter((id) => letters.includes(id[4] as string) || letters.includes(id[0] as string)).length;
    return [text ? `T${text}` : "", digest ? `D${digest}` : "", enc ? `E${enc}` : ""].filter(Boolean).join(" ") || ".";
}

const files = readdirSync(dir).filter((name) => name.startsWith(`${harness}-`) && name.endsWith(".json")).sort();
const reports = files.map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")) as Report);
const order = (report: Report) => `${report.arm === "U" ? "0" : "1"}${String(report.steps.length)}${report.tag}`;
reports.sort((a, b) => order(a).localeCompare(order(b)));

const lines: string[] = [];
const head = ["window change", ...SINKS.filter((sink) => sink !== "harness"), "identities word/digest", "summarizer shown", "harness's own"];
const tables: Array<{ title: string; letters: string[] }> = [
    { title: "A listed tool's result (w: the fifty results' own word; f: the failed command's line)", letters: ["w", "f"] },
    { title: "An unlisted tool's result made under the readable list (u, ten)", letters: ["u"] },
    { title: "An unlisted tool's result made under a list that cannot be read (v, ten)", letters: ["v"] },
];
const counts: Record<string, number> = {};
for (const table of tables) {
    lines.push(`### ${table.title}`, "", `| ${head.join(" | ")} |`, `|${head.map(() => "---").join("|")}|`);
    for (const report of reports) {
        const scan = report.scans[phase];
        const name = `${report.arm === "U" ? "(no list) " : ""}${report.steps.join(" + ") || "none"}${report.failed ? " (FAILED)" : ""}`;
        if (!scan) { lines.push(`| ${name} | no scan |`); continue; }
        const sinks = bySink(scan);
        const shown = (report.summarizer.shown ?? {}) as Record<string, number>;
        const shownCell = table.letters.map((letter) => (shown[letter] ? `${letter}${shown[letter]}` : "")).filter(Boolean).join(" ") || ".";
        const row = SINKS.filter((sink) => sink !== "harness").map((sink) => cell(sinks[sink], table.letters));
        const identities = scan.identities ? `${scan.identities.word}/${scan.identities.digest}` : "?";
        lines.push(`| ${name} | ${row.join(" | ")} | ${identities} | ${shownCell} | ${cell(sinks.harness, table.letters)} |`);
        if (report.arm === "L") for (const value of row) if (value !== ".") counts[table.letters.join("")] = (counts[table.letters.join("")] ?? 0) + 1;
    }
    lines.push("");
}
lines.push(`Cells (window change by sink, the list's arm) that hold something of the letters: ${JSON.stringify(counts)}; reports: ${reports.length}; failed: ${reports.filter((report) => report.failed).length}.`);
console.log(lines.join("\n"));
