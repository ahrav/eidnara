// The times of the fifty questions of one asking (asksnap.sh), road by road.
// usage: bun times.ts <answers dir>...
// A question's time is the median of its Find's times over the passes of one asking. Prints one line an asking and
// road: answers dir, road, Finds, median, 90th percentile and sum of the questions' times in milliseconds, then Reads
// and their median. The Pi road has one time a search (pi-search.times.tsv).
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const median = (values: number[]) => { const s = [...values].sort((a, b) => a - b); return s.length === 0 ? Number.NaN : s.length % 2 === 1 ? (s[(s.length - 1) / 2] as number) : ((s[s.length / 2 - 1] as number) + (s[s.length / 2] as number)) / 2; };
const quantile = (values: number[], q: number) => { const s = [...values].sort((a, b) => a - b); return s.length === 0 ? Number.NaN : (s[Math.min(s.length - 1, Math.ceil(q * s.length) - 1)] as number); };
for (const dir of process.argv.slice(2)) {
    for (const road of ["gateway-v1-sam", "gateway-v2-pat", "gateway-v2-unmapped", "gateway-v2-bound"]) {
        const file = join(dir, `${road}.times.tsv`);
        if (!existsSync(file)) continue;
        const finds = new Map<string, number[]>();
        const reads = new Map<string, number[]>();
        for (const line of readFileSync(file, "utf8").split("\n")) {
            const [id, kind, , ms] = line.split("\t");
            if (id === undefined || ms === undefined || kind === "bind") continue;
            const into = kind === "find" ? finds : reads;
            into.set(id, [...(into.get(id) ?? []), Number(ms)]);
        }
        const f = [...finds.values()].map(median);
        const r = [...reads.values()].map(median);
        console.log([dir, road, f.length, median(f).toFixed(3), quantile(f, 0.9).toFixed(3), f.reduce((a, b) => a + b, 0).toFixed(1), r.length, median(r).toFixed(3)].join("\t"));
    }
    const pi = join(dir, "pi-search.times.tsv");
    if (existsSync(pi)) {
        const t = readFileSync(pi, "utf8").split("\n").filter((text) => text !== "").map((line) => Number(line.split("\t")[2]));
        console.log([dir, "pi-search", t.length, median(t).toFixed(3), quantile(t, 0.9).toFixed(3), t.reduce((a, b) => a + b, 0).toFixed(1), 0, "NaN"].join("\t"));
    }
}
