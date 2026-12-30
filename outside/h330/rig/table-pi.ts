// Seat h330 rig, part 6: the table over the reports of the Pi cells. bun table-pi.ts <outDir> [arm,...]
// One row a door of an arm: Eidnara's own places that held the door's word (or the SHA-256 of its text) at each search,
// the harness's own places beside them, and the daemon's write calls that carried the word, by file.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Hit { lifetime: number; time: string; call: string; path: string; words: string[]; bytes: number }
interface Found { marks: Record<string, number>; digests: string[]; encoded: string[] }
interface Scan { at: string; files: Array<Found & { path: string; place: string; size: number }>; cells: Array<Found & { where: string; place: string; rows: number }>; scanned: number; bytes: number }
interface Report { rig: string; tag: string; arm: string; commit: string; t0: string; words: Record<string, string>; scans: Scan[]; writes: Hit[]; notes: string[]; acts: Array<{ act: string; ok: boolean }>; queue: Array<{ at: string; rows: Array<{ text?: string; role?: string; attempts?: number }> }>; requests: { doorsInAll?: Record<string, number> }; failed: boolean }

const [outDir, armsArg] = process.argv.slice(2) as [string, string?];
const arms = armsArg?.split(",");
const reports = readdirSync(outDir).filter((name) => /^pi-.*\.json$/.test(name)).map((name) => JSON.parse(readFileSync(join(outDir, name), "utf8")) as Report)
    .filter((report) => !arms || arms.includes(report.arm)).sort((a, b) => (arms ? arms.indexOf(a.arm) - arms.indexOf(b.arm) : a.arm.localeCompare(b.arm)) || a.tag.localeCompare(b.tag));

const DOORS: Array<[string, string]> = [
    ["ty", "a typed line"], ["an", "the assistant's answer"], ["pa", "a typed line with a pasted block"], ["tl", "an unlisted tool's result"], ["tt", "a listed (transient) tool's result"],
    ["fr", "a file that the agent read (`read`)"], ["pd", "a project document (`ARCHITECTURE.md`)"], ["mt", "the memory tool's write (`eidnara_memory` create)"], ["nt", "the note tool's write (`eidnara_note`)"], ["sq", "a search's question (`eidnara_search`)"],
    ["nf", "a file's path that a typed line named and the agent read"], ["cn", "a conditional note's content (`eidnara_note` with `surface_condition`)"], ["cw", "that note's condition, which names a watched file"], ["up", "a profile line by `state_sync`, ahead of the session (no plugin sends it)"],
];
const short = (path: string) => path.replace(/^(.*\/)?pi-e2e-[0-9a-z-]+\//, "").replace(/^host\/eidnara\//, "").replace(/^context\//, "").replace(/kernel\/artifacts\/objects\/[0-9a-f]{2}\/[0-9a-f]{62}/, "kernel/artifacts/objects/*").replace(/\.inspect-[0-9a-f-]+/, ".inspect-*").replace(/\.pi\/agent\/sessions\/.*\.jsonl$/, "Pi's session file");
const OWN = /^eidnara-|^daemon-log|^plugin-log|^tmp-or-other|^project-eidnara-dir|^user-config|^config-or-cache/;

function placesAt(report: Report, at: string, code: string): { own: string[]; harness: string[] } {
    const word = report.words[code] as string;
    const scan = report.scans.find((entry) => entry.at === at);
    const own = new Set<string>();
    const harness = new Set<string>();
    if (!scan) return { own: ["not searched"], harness: [] };
    const cellFiles = new Set<string>();
    for (const cell of scan.cells) {
        const text = Boolean(cell.marks[word]);
        const digest = cell.digests.some((id) => id.startsWith(code));
        if (!text && !digest) continue;
        const [file, column] = short(cell.where).split(":");
        cellFiles.add(file as string);
        (OWN.test(cell.place) ? own : harness).add(`${file === "store.db" ? "" : `${file}:`}${column}${text ? "" : " (digest)"}`);
    }
    for (const file of scan.files) {
        const text = Boolean(file.marks[word]);
        const other = file.digests.some((id) => id.startsWith(code)) || file.encoded.some((id) => id.startsWith(word));
        if (!text && !other) continue;
        const name = short(file.path);
        if (cellFiles.has(name)) continue;
        if (file.place === "workdir" || file.place === "rig-record") continue;
        (OWN.test(file.place) ? own : harness).add(`${name}${text ? "" : " (digest or other form)"}`);
    }
    return { own: [...own].sort(), harness: [...harness].sort() };
}

const lines: string[] = [];
for (const report of reports) {
    lines.push(`\n### Pi, arm \`${report.arm}\`, cell \`${report.tag}\` (commit ${report.commit}, ${report.t0})${report.failed ? " FAILED" : ""}\n`);
    const failed = report.acts.filter((act) => !act.ok).map((act) => act.act);
    lines.push("| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |");
    lines.push("| --- | --- | --- | --- | --- |");
    for (const [code, what] of DOORS) {
        const word = report.words[code] as string;
        const rest = placesAt(report, "at-rest", code);
        const differs: string[] = [];
        for (const at of ["killed", "restarted", "stopped"]) {
            const then = placesAt(report, at, code).own;
            const added = then.filter((place) => !rest.own.includes(place));
            const gone = rest.own.filter((place) => !then.includes(place));
            if (added.length > 0 || gone.length > 0) differs.push(`${at}: ${[...added.map((place) => `+${place}`), ...gone.map((place) => `-${place}`)].join(", ")}`);
        }
        const hits = report.writes.filter((hit) => hit.words.includes(word));
        const byPath = new Map<string, number>();
        for (const hit of hits) byPath.set(short(hit.path), (byPath.get(short(hit.path)) ?? 0) + 1);
        const writes = hits.length === 0 ? "0" : [...byPath.entries()].map(([path, count]) => `${path}: ${count}`).join(", ");
        const sent = report.requests.doorsInAll?.[code] ? "" : " (the word reached no request of the model)";
        lines.push(`| \`${code}\` ${what}${sent} | ${rest.own.join("; ") || "0"} | ${differs.join("; ") || "nothing"} | ${rest.harness.join("; ") || "0"} | ${writes} |`);
    }
    const queue = report.queue.find((entry) => entry.at === "at rest");
    const waiting = (queue?.rows ?? []).filter((row) => typeof row === "object" && (row.text ?? "").length > 0).length;
    lines.push(`\nSearched: ${report.scans.map((scan) => `${scan.at}: ${scan.scanned} files, ${scan.bytes} bytes`).join("; ")}. Rows of the capture queue that hold text at rest: ${waiting} of ${queue?.rows.length ?? 0}. Write calls that carried a word: ${report.writes.length}.${failed.length > 0 ? ` Acts that failed: ${failed.join(", ")}.` : ""}`);
    const said = report.notes.filter((entry) => /act .* failed|never published|source capture:|fold:/.test(entry)).map((entry) => entry.replace(/\{"active".*$/, (all) => `${all.slice(0, 160)}…`).slice(0, 330));
    if (said.length > 0) lines.push(`\nNotes: ${said.join(" / ")}`);
}
console.log(lines.join("\n"));
