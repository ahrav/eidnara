// Seat h298 rig, part 6: the short table of one batch, one line a cell. bun compact.ts <dir> <pi|oc> [scan]
// Columns: the listed tools' own bytes in the stored rows, the summaries and the captured sources (T<n> as text, D<n>
// as SHA-256, of 51); the tool results in block_identities under the word and under a digest; an unlisted tool's ten
// results made under the readable list (u) and ten made under the unreadable one (v), as text in rows/summaries/sources.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Scan } from "./lib";
import type { Report } from "./report";

const [dir, harness, phase = "end"] = process.argv.slice(2) as [string, string, string?];

interface Counts { text: Record<string, Set<string>>; digest: Record<string, Set<string>> }
const none = (): Counts => ({ text: {}, digest: {} });
function add(into: Counts, found: { marks: Record<string, number>; digests: string[] }): void {
    for (const word of Object.keys(found.marks)) (into.text[word[4] as string] ??= new Set()).add(word);
    for (const key of found.digests) (into.digest[key[0] as string] ??= new Set()).add(key.replace("+nl", ""));
}

type Sink = "rows" | "summaries" | "sources" | "else";
function sinkOf(where: string): Sink | null {
    if (/opencode\.db:/.test(where)) return null;
    if (/store\.db:tags\./.test(where)) return "rows";
    if (/store\.db:(history_segments|history_segment_events|chunk_transcripts|history_summarizer_)/.test(where)) return "summaries";
    if (/kernel\.sqlite:(evidence_meta|observations|observation_dependencies|capture_pins|capture_pin_refs)\./.test(where)) return "sources";
    return "else";
}

export function sinksOf(scan: Scan): Record<Sink, Counts> {
    const out: Record<Sink, Counts> = { rows: none(), summaries: none(), sources: none(), else: none() };
    for (const cell of scan.cells) {
        const sink = sinkOf(cell.where);
        if (sink) add(out[sink], cell);
    }
    for (const file of scan.files) {
        if (file.place === "eidnara-artifacts") add(out.sources, file);
        else if (file.place === "eidnara-log" || file.place === "eidnara-data-other" || file.place === "eidnara-other-store" || file.place === "config-or-cache" || file.place === "tmp-or-other" || file.place === "workdir") add(out.else, file);
    }
    return out;
}

const size = (set: Set<string> | undefined) => set?.size ?? 0;
const listed = (counts: Counts) => {
    const text = size(counts.text.w) + size(counts.text.f);
    const digest = size(counts.digest.w) + size(counts.digest.f);
    return [text ? `T${text}` : "", digest ? `D${digest}` : ""].filter(Boolean).join(" ") || ".";
};

const files = readdirSync(dir).filter((name) => name.startsWith(`${harness}-`) && name.endsWith(".json")).sort();
const reports = files.map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")) as Report);
const order = (report: Report) => `${report.arm === "U" ? "0" : "1"}${String(report.steps.length)}${report.tag}`;
reports.sort((a, b) => order(a).localeCompare(order(b)));

const lines = ["| window change | rows | summaries | sources | identities word/digest | summarizer shown | u rows/sum/src | v rows/sum/src |", "|---|---|---|---|---|---|---|---|"];
let listedCells = 0;
let elseCells = 0;
const withListed: string[] = [];
for (const report of reports) {
    const scan = report.scans[phase];
    const name = `${report.arm === "U" ? "(no list) " : ""}${report.steps.join(" + ") || "none"}${report.failed ? " (FAILED)" : ""}`;
    if (!scan) { lines.push(`| ${name} | no scan | | | | | | |`); continue; }
    const sinks = sinksOf(scan);
    const shown = (report.summarizer.shown ?? {}) as Record<string, number>;
    const shownCell = ["w", "f"].map((letter) => (shown[letter] ? `${letter}${shown[letter]}` : "")).filter(Boolean).join(" ") || ".";
    const cells = [listed(sinks.rows), listed(sinks.summaries), listed(sinks.sources)];
    const three = (letter: string) => [sinks.rows, sinks.summaries, sinks.sources].map((sink) => size(sink.text[letter])).join("/");
    lines.push(`| ${name} | ${cells.join(" | ")} | ${scan.identities ? `${scan.identities.word}/${scan.identities.digest}` : "?"} | ${shownCell} | ${three("u")} | ${three("v")} |`);
    if (report.arm === "L") {
        const held = cells.filter((value) => value !== ".").length;
        listedCells += held;
        if (held > 0) withListed.push(name);
        if (listed(sinks.else) !== ".") elseCells += 1;
    }
}
console.log(lines.join("\n"));
console.log(`\nReports: ${reports.length}, failed: ${reports.filter((report) => report.failed).length}. In the list's arm, cells of window change by sink (rows, summaries, sources) that hold a listed tool's own bytes: ${listedCells}, in ${withListed.length} window changes. Window changes with a listed tool's bytes in any other table or file of Eidnara's (the capture queue, memories, notes, logs, any other file): ${elseCells}.`);
