// Seat h303: what stands on disk for one person. bun scan.ts <person> <label>
// Walks the person's HOME and TMPDIR, sorts every file into a place, and counts in each file, as `grep -a -c -o` would,
// each made-up word, each typed sentence whole, each memory's object id (out/ids-<person>.json, where it stands) and the
// SHA-256 of each sentence as hex text and as 32 raw bytes. Writes out/scan-<person>-<label>.json; prints one line a place.
import { createHash } from "node:crypto";
import { existsSync, lstatSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { firstOf, marker, sentence } from "./words";

const S = "/data/tsw/tmp/h303.0aRkP9";
const [person, label] = process.argv.slice(2) as [string, string];
const home = `${S}/${person}`;
const tmp = `${S}/t/${person}`;
const share = `${home}/.local/share`;
const numbers = Array.from({ length: 20 }, (_, i) => firstOf(person) + i);

export const PLACES: Array<[string, (p: string) => boolean]> = [
    ["install", (p) => p.startsWith(`${home}/eidnara-install/`)],
    ["memory store (context/store.db*)", (p) => p.startsWith(`${share}/eidnara/context/store.db`)],
    ["kernel store (kernel.sqlite*)", (p) => p.startsWith(`${share}/eidnara/context/kernel/kernel.sqlite`)],
    ["kernel artifact files", (p) => p.startsWith(`${share}/eidnara/context/kernel/artifacts/`)],
    ["eidnara/context other", (p) => p.startsWith(`${share}/eidnara/context/`)],
    ["eidnara/ other", (p) => p.startsWith(`${share}/eidnara/`)],
    ["search files", (p) => p.startsWith(`${share}/search-families/`) || p.startsWith(`${share}/search-lifecycle/`)],
    [".eidnara-coordination (daemon log)", (p) => p.startsWith(`${share}/.eidnara-coordination/`)],
    ["opencode data (opencode.db)", (p) => p.startsWith(`${share}/opencode/`)],
    ["data home other", (p) => p.startsWith(`${share}/`)],
    ["pi session files", (p) => p.startsWith(`${home}/.pi/agent/sessions/`)],
    ["pi other (~/.pi)", (p) => p.startsWith(`${home}/.pi/`)],
    ["opencode config", (p) => p.startsWith(`${home}/.config/opencode/`)],
    ["eidnara config", (p) => p.startsWith(`${home}/.config/eidnara/`)],
    ["npm cache", (p) => p.startsWith(`${home}/.npm/`)],
    ["~/.cache", (p) => p.startsWith(`${home}/.cache/`)],
    ["project", (p) => p.startsWith(`${home}/work/`)],
    ["TMPDIR eidnara-*", (p) => p.startsWith(`${tmp}/eidnara-`)],
    ["TMPDIR other", (p) => p.startsWith(`${tmp}/`)],
    ["home other", (p) => p.startsWith(`${home}/`)],
];

const ids: Record<string, string[]> = existsSync(`${S}/out/ids-${person}.json`) ? (JSON.parse(readFileSync(`${S}/out/ids-${person}.json`, "utf8")) as Record<string, string[]>) : {};
const digestHex = (n: number): string => createHash("sha256").update(sentence(n)).digest("hex");
const digestRaw = (n: number): Buffer => createHash("sha256").update(sentence(n)).digest();

function count(hay: Buffer, needle: Buffer | string): number {
    const n = typeof needle === "string" ? Buffer.from(needle) : needle;
    let c = 0;
    for (let at = hay.indexOf(n); at >= 0; at = hay.indexOf(n, at + n.length)) c++;
    return c;
}
interface Hit { path: string; bytes: number; text: Record<string, number>; whole: Record<string, number>; id: Record<string, number>; digest: Record<string, number>; summary: number }
const hits: Hit[] = [];
const perPlace = new Map<string, { files: number; bytes: number }>();
const skipped: string[] = [];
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
        if (!st.isFile()) continue;
        const place = (PLACES.find(([, test]) => test(path)) ?? PLACES[PLACES.length - 1])?.[0] as string;
        const pp = perPlace.get(place) ?? { files: 0, bytes: 0 };
        pp.files++;
        pp.bytes += st.size;
        perPlace.set(place, pp);
        if (place === "install" || place === "npm cache" || st.size === 0 || st.size > 1_500_000_000) continue;
        let hay: Buffer;
        try {
            hay = readFileSync(path);
        } catch {
            skipped.push(path);
            continue;
        }
        const hit: Hit = { path: path.replace(`${S}/`, ""), bytes: st.size, text: {}, whole: {}, id: {}, digest: {}, summary: count(hay, "SUMMARY-H303") };
        const anyWord = hay.includes("qvx");
        for (const n of numbers) {
            const m = marker(n);
            if (anyWord) {
                const c = count(hay, m);
                if (c > 0) hit.text[m] = c;
                const w = count(hay, sentence(n));
                if (w > 0) hit.whole[m] = w;
            }
            let idc = 0;
            for (const id of ids[m] ?? []) idc += count(hay, id);
            if (idc > 0) hit.id[m] = idc;
            const d = count(hay, digestHex(n)) + count(hay, digestRaw(n));
            if (d > 0) hit.digest[m] = d;
        }
        if (Object.keys(hit.text).length + Object.keys(hit.id).length + Object.keys(hit.digest).length > 0 || hit.summary > 0) hits.push(hit);
    }
}
walk(home);
walk(tmp);

// place -> marker -> { text, whole, id, digest }
const table: Record<string, Record<string, { text: number; whole: number; id: number; digest: number }>> = {};
for (const hit of hits) {
    const place = (PLACES.find(([, test]) => test(`${S}/${hit.path}`)) ?? PLACES[PLACES.length - 1])?.[0] as string;
    table[place] ??= {};
    for (const n of numbers) {
        const m = marker(n);
        const cell = (table[place][m] ??= { text: 0, whole: 0, id: 0, digest: 0 });
        cell.text += hit.text[m] ?? 0;
        cell.whole += hit.whole[m] ?? 0;
        cell.id += hit.id[m] ?? 0;
        cell.digest += hit.digest[m] ?? 0;
    }
}
const out = { person, label, at: new Date().toISOString(), places: Object.fromEntries(perPlace), table, files: hits, skipped };
writeFileSync(`${S}/out/scan-${person}-${label}.json`, JSON.stringify(out, null, 1));
for (const [place, row] of Object.entries(table)) {
    const cells = numbers.map((n) => {
        const c = row[marker(n)] as { text: number; whole: number; id: number; digest: number };
        return c.text > 0 ? String(c.text) : c.id > 0 ? "i" : c.digest > 0 ? "d" : ".";
    });
    console.log(`${place.padEnd(36)} ${cells.join(" ")}`);
}
