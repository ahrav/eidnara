// Seat h330 rig, part 4: the tables over the reports of the wire cells. bun table.ts <outDir> [arm,...]
// One row a door of an arm: the answer, the write calls of the daemon that carried the door's word (file, count, and the
// first one's time against the send and the answer), and the places that held the word at each search.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Door { code: string; what: string; sentMs: number; answeredMs: number; answer: string; answerHoldsWord: boolean }
interface Hit { lifetime: number; time: string; call: string; path: string; words: string[]; bytes: number }
interface Found { marks: Record<string, number>; digests: string[]; encoded: string[] }
interface Scan { at: string; files: Array<Found & { path: string; place: string; size: number }>; cells: Array<Found & { where: string; rows: number }>; scanned: number; bytes: number }
interface Report { rig: string; tag: string; arm: string; fault: string; commit: string; t0: string; doors: Door[]; scans: Scan[]; writes: Hit[]; notes: string[]; failed: boolean }

const [outDir, armsArg] = process.argv.slice(2) as [string, string?];
const arms = armsArg?.split(",");
const reports = readdirSync(outDir).filter((name) => /^wire-.*\.json$/.test(name)).map((name) => JSON.parse(readFileSync(join(outDir, name), "utf8")) as Report)
    .filter((report) => (!arms || arms.includes(report.arm)) && (process.argv[4] === "all" || report.fault === "none")).sort((a, b) => (arms ? arms.indexOf(a.arm) - arms.indexOf(b.arm) : a.arm.localeCompare(b.arm)) || a.fault.localeCompare(b.fault) || a.tag.localeCompare(b.tag));

const short = (path: string) => path.replace(/^(.*\/)?c\//, "").replace(/\.inspect-[0-9a-f-]+/, ".inspect-*").replace(/^host\/eidnara\//, "");
/** The time of day of a strace line as milliseconds of the report's own day. */
const dayMs = (time: string, t0: string) => { const [h, m, s] = time.split(":"); const day = new Date(t0); day.setUTCHours(Number(h), Number(m), 0, 0); return day.getTime() + Number(s) * 1000; };
const answerWord = (answer: string) => {
    if (answer.startsWith("THROWN")) return `error ${/"code":"([^"]+)"/.exec(answer)?.[1] ?? "?"}`;
    if (answer.startsWith("NO ANSWER")) return "no answer";
    const state = /"state":"([^"]+)"/.exec(answer)?.[1];
    if (state) return `${state}${/"jobs":\[\]/.test(answer) ? ", no job" : /"jobs":\[/.test(answer) ? ", 1 job" : ""}${/"unread":true/.test(answer) ? ", unread" : ""}`;
    if (/"lease":/.test(answer)) return "work leased";
    if (/"isError":true/.test(answer) || /Error: /.test(answer)) return `tool error: ${(/"text":"([^"]{0,60})/.exec(answer)?.[1] ?? "").replace(/\|/g, "/")}`;
    if (/Saved session note/.test(answer)) return "note saved";
    if (/"ok":true/.test(answer)) return "ok";
    return answer.slice(0, 40).replace(/\|/g, "/");
};

const lines: string[] = [];
for (const report of reports) {
    lines.push(`\n### arm \`${report.arm}\`, fault \`${report.fault}\`, cell \`${report.tag}\` (commit ${report.commit}, ${report.t0})${report.failed ? " FAILED" : ""}\n`);
    lines.push("| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |");
    lines.push("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const door of report.doors) {
        const word = `h330${door.code}${report.tag}01q`;
        const hits = report.writes.filter((hit) => hit.words.includes(word));
        const byPath = new Map<string, Hit[]>();
        for (const hit of hits) byPath.set(short(hit.path), [...(byPath.get(short(hit.path)) ?? []), hit]);
        const first = hits[0];
        const timing = first ? `; first ${Math.round(dayMs(first.time, report.t0) - door.sentMs)} ms behind the send, ${Math.round(dayMs(first.time, report.t0) - door.answeredMs)} ms against the answer` : "";
        const writes = hits.length === 0 ? "0" : `${[...byPath.entries()].map(([path, list]) => `${path}: ${list.length}`).join(", ")}${timing}`;
        const at = (name: string) => {
            const scans = report.scans.filter((scan) => scan.at === name || scan.at.startsWith(`${name}:`));
            if (scans.length === 0) return "not searched";
            const places = new Set<string>();
            for (const scan of scans) {
                for (const file of scan.files) if (file.marks[word] || file.digests.some((id) => id.startsWith(door.code)) || file.encoded.some((id) => id.startsWith(word))) places.add(`${short(file.path)}${file.marks[word] ? "" : " (digest or other form)"}`);
                for (const cell of scan.cells) if (cell.marks[word] || cell.digests.some((id) => id.startsWith(door.code))) places.add(`${short(cell.where).replace(/^context\/store\.db:/, "row ")}${cell.marks[word] ? "" : " (digest)"}`);
            }
            return places.size === 0 ? "0" : [...places].join("; ");
        };
        lines.push(`| \`${door.code}\` ${door.what} | ${answerWord(door.answer)}${door.answerHoldsWord ? " (the answer holds the word)" : ""} | ${door.answeredMs - door.sentMs} | ${writes} | ${at("at-rest")} | ${at("killed")} | ${at("restarted")} | ${at("stopped")} |`);
    }
    const scanned = report.scans.map((scan) => `${scan.at}: ${scan.scanned} files, ${scan.bytes} bytes`).join("; ");
    lines.push(`\nSearched: ${scanned}. Write calls of the daemon that carried a word of the cell: ${report.writes.length}.${report.notes.length > 0 ? ` Notes: ${report.notes.map((note) => note.slice(0, 200)).join(" / ")}` : ""}`);
    const races = report.scans.filter((scan) => scan.at.startsWith("race-kill:"));
    if (races.length > 0) lines.push(`\nAt the kills of the race: ${races.map((scan) => `${scan.at.slice(10)}: ${scan.files.length === 0 ? "0 files" : scan.files.map((file) => `${short(file.path)} ${Object.keys(file.marks).map((mark) => mark.slice(4, 6)).join(",")}`).join("; ")}`).join(" / ")}`);
}
console.log(lines.join("\n"));
