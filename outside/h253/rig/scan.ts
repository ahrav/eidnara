// Seat h253: what stands on disk for one person. bun scan.ts <person> <label>
// Walks the person's HOME, TMPDIR and /dev/shm entries of the person's daemon, sorts every file into a place, and counts
// in each file the made-up words of the scripted week and the typed rule sentences found whole.
// Writes out/scan-<person>-<label>.json and prints one line a place.
import { lstatSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RULES, WAITING } from "./words";

const S = "/data/tsw/tmp/h253.cpI0yr";
const [person, label] = process.argv.slice(2) as [string, string];
const home = `${S}/${person}`;
const tmp = `${S}/t/${person}`;
const share = `${home}/.local/share`;

// A place is the first rule that matches the path.
const PLACES: Array<[string, (p: string) => boolean]> = [
    ["install directory", (p) => p.startsWith(`${home}/eidnara-install/`)],
    ["data root: eidnara", (p) => p.startsWith(`${share}/eidnara/`)],
    ["data root: search files", (p) => p.startsWith(`${share}/search-families/`) || p.startsWith(`${share}/search-lifecycle/`)],
    ["data root: .eidnara-coordination", (p) => p.startsWith(`${share}/.eidnara-coordination/`)],
    ["harness sessions: OpenCode data (opencode.db and beside)", (p) => p.startsWith(`${share}/opencode/`)],
    ["data home: other", (p) => p.startsWith(`${share}/`)],
    ["harness sessions: Pi session files", (p) => p.startsWith(`${home}/.pi/agent/sessions/`)],
    ["harness configuration: Pi (~/.pi/agent)", (p) => p.startsWith(`${home}/.pi/`)],
    ["harness configuration: OpenCode (~/.config/opencode)", (p) => p.startsWith(`${home}/.config/opencode/`)],
    ["product settings: ~/.config/eidnara", (p) => p.startsWith(`${home}/.config/eidnara/`)],
    ["cache: npm (~/.npm)", (p) => p.startsWith(`${home}/.npm/`)],
    ["cache: ~/.cache", (p) => p.startsWith(`${home}/.cache/`)],
    ["project: .eidnara, .pi, .opencode", (p) => /^\/work\/shop\/\.(eidnara|pi|opencode)\//.test(p.slice(home.length))],
    ["project: other files", (p) => p.startsWith(`${home}/work/`)],
    ["temporary directory: eidnara-*", (p) => p.startsWith(`${tmp}/eidnara-`)],
    ["temporary directory: other", (p) => p.startsWith(`${tmp}/`)],
    ["home: other", (p) => p.startsWith(`${home}/`)],
];
const NEEDLES = ["zarquon", "waitword", "quibblenote", "quartz77", "NATIVE-SUMMARY-H253", "SUMMARY-H253", "eidnara"];
const SENTENCES = [...RULES, WAITING];

interface FileRow { path: string; bytes: number; counts: Record<string, number>; whole: number; wholeBytes: number }
const rows: FileRow[] = [];
const skipped: string[] = [];
function count(hay: Buffer, needle: string): number {
    const n = Buffer.from(needle);
    let c = 0;
    for (let at = hay.indexOf(n); at >= 0; at = hay.indexOf(n, at + n.length)) c++;
    return c;
}
function walk(dir: string): void {
    let names: string[];
    try {
        names = readdirSync(dir);
    } catch {
        return;
    }
    for (const name of names) {
        const path = join(dir, name);
        let st: ReturnType<typeof lstatSync>;
        try {
            st = lstatSync(path);
        } catch {
            continue;
        }
        if (st.isSymbolicLink()) continue;
        if (st.isDirectory()) {
            walk(path);
            continue;
        }
        if (!st.isFile()) {
            rows.push({ path: `${path} [${st.isSocket() ? "socket" : st.isFIFO() ? "fifo" : "special"}]`, bytes: 0, counts: {}, whole: 0, wholeBytes: 0 });
            continue;
        }
        const row: FileRow = { path, bytes: st.size, counts: {}, whole: 0, wholeBytes: 0 };
        // The install directory and npm's cache hold no text of the person: they are counted, not read.
        const read = !(path.startsWith(`${home}/eidnara-install/`) || path.startsWith(`${home}/.npm/`) || st.size > 1_500_000_000);
        if (read && st.size > 0) {
            let hay: Buffer;
            try {
                hay = readFileSync(path);
            } catch {
                skipped.push(path);
                rows.push(row);
                continue;
            }
            if (hay.includes("zarquon") || hay.includes("waitword") || hay.includes("quibblenote") || hay.includes("quartz77") || hay.includes("SUMMARY-H253") || hay.includes("eidnara")) {
                for (const needle of NEEDLES) {
                    const c = count(hay, needle);
                    if (c > 0) row.counts[needle] = c;
                }
                if (row.counts["NATIVE-SUMMARY-H253"]) row.counts["SUMMARY-H253"] = (row.counts["SUMMARY-H253"] ?? 0) - row.counts["NATIVE-SUMMARY-H253"];
                for (const sentence of SENTENCES) {
                    const c = count(hay, sentence);
                    row.whole += c;
                    row.wholeBytes += c * Buffer.byteLength(sentence);
                }
            }
        }
        rows.push(row);
    }
}
walk(home);
walk(tmp);

const places = PLACES.map(([name]) => ({ place: name, files: 0, bytes: 0, productNamed: 0, withPersonText: 0, sentencesWhole: 0, personBytes: 0, words: {} as Record<string, number> }));
const hits: Array<Record<string, unknown>> = [];
for (const row of rows) {
    const at = PLACES.findIndex(([, test]) => test(row.path));
    const place = places[at >= 0 ? at : places.length - 1] as (typeof places)[number];
    place.files++;
    place.bytes += row.bytes;
    if (/eidnara/i.test(row.path)) place.productNamed++;
    const personWords = (row.counts.zarquon ?? 0) + (row.counts.waitword ?? 0) + (row.counts.quibblenote ?? 0) + (row.counts.quartz77 ?? 0);
    if (personWords > 0 || row.whole > 0) place.withPersonText++;
    place.sentencesWhole += row.whole;
    place.personBytes += row.wholeBytes;
    for (const [k, v] of Object.entries(row.counts)) place.words[k] = (place.words[k] ?? 0) + v;
    if (personWords > 0 || (row.counts["SUMMARY-H253"] ?? 0) > 0) hits.push({ path: row.path.replace(`${S}/`, ""), bytes: row.bytes, ...row.counts, sentencesWhole: row.whole, personBytes: row.wholeBytes });
}
const out = { person, label, at: new Date().toISOString(), places: places.filter((p) => p.files > 0), filesWithPersonText: hits, skipped };
writeFileSync(`${S}/out/scan-${person}-${label}.json`, JSON.stringify(out, null, 1));
for (const p of out.places) console.log(`${p.place}: ${p.files} files, ${p.bytes} bytes; ${p.withPersonText} hold the person's words (${p.sentencesWhole} typed sentences whole, ${p.personBytes} bytes); words ${JSON.stringify(p.words)}`);
