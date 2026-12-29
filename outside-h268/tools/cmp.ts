// cmp.ts BASE LAB [--lines N]: the surfaces of lab LAB against those of lab BASE (surfaces/<lab>.json of surfaces.ts),
// surface by surface: equal, or the count of lines that stand in one alone, and by group how many surfaces differ.
// Surfaces that are clocks or counters of the run itself (step-ms, start, model-calls, search-status.*) are printed
// apart and not counted.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h268.CwYOBU";
const [base, lab] = process.argv.slice(2) as [string, string];
const show = process.argv.includes("--lines") ? Number(process.argv[process.argv.indexOf("--lines") + 1]) : 0;
const quiet = process.argv.includes("--quiet");
const load = (name: string): Record<string, string> => JSON.parse(readFileSync(join(S, "surfaces", `${name}.json`), "utf8"));
const a = load(base);
const b = load(lab);
const APART = /^(step-ms|start|model-calls|search-status\.|caught-up\.)/;
const groupOf = (key: string): string => {
    const parts = key.split(".");
    if (parts[0]?.startsWith("gateway")) return `${parts[0]}.${parts[1]}`;
    return parts[0] as string;
};
const diffLines = (x: string, y: string): { gone: string[]; added: string[] } => {
    const left = x.split("\n");
    const right = y.split("\n");
    const count = (lines: string[]) => {
        const map = new Map<string, number>();
        for (const line of lines) map.set(line, (map.get(line) ?? 0) + 1);
        return map;
    };
    const cl = count(left);
    const cr = count(right);
    const gone: string[] = [];
    const added: string[] = [];
    for (const [line, n] of cl) for (let i = cr.get(line) ?? 0; i < n; i += 1) gone.push(line);
    for (const [line, n] of cr) for (let i = cl.get(line) ?? 0; i < n; i += 1) added.push(line);
    return { gone, added };
};
const groups = new Map<string, { total: number; differ: number; gone: number; added: number; order: number }>();
const details: string[] = [];
const apart: string[] = [];
for (const key of [...new Set([...Object.keys(a), ...Object.keys(b)])].sort()) {
    const x = a[key];
    const y = b[key];
    if (APART.test(key)) {
        if (x !== y) apart.push(`  ${key}\n    ${base}: ${String(x).replace(/\n/g, " / ").slice(0, 420)}\n    ${lab}: ${String(y).replace(/\n/g, " / ").slice(0, 420)}`);
        continue;
    }
    const group = groupOf(key);
    const entry = groups.get(group) ?? { total: 0, differ: 0, gone: 0, added: 0, order: 0 };
    entry.total += 1;
    if (x !== y) {
        entry.differ += 1;
        const { gone, added } = x === undefined ? { gone: [], added: (y as string).split("\n") } : y === undefined ? { gone: x.split("\n"), added: [] } : diffLines(x, y);
        entry.gone += gone.length;
        entry.added += added.length;
        // The same lines in another order: a change a caller that holds a position sees.
        if (gone.length === 0 && added.length === 0) entry.order += 1;
        details.push(`  ${key}: ${x === undefined ? `only in ${lab}` : y === undefined ? `only in ${base}` : gone.length === 0 && added.length === 0 ? "same lines, other order" : `-${gone.length} +${added.length} lines`}`);
        for (const line of gone.slice(0, show)) details.push(`      - ${line.slice(0, 300)}`);
        for (const line of added.slice(0, show)) details.push(`      + ${line.slice(0, 300)}`);
    }
    groups.set(group, entry);
}
const summary = [...groups.entries()].sort().map(([group, entry]) => `${group} ${entry.differ === 0 ? "=" : `${entry.differ}/${entry.total} differ (-${entry.gone} +${entry.added}${entry.order ? `, ${entry.order} in order alone` : ""})`}`);
console.log(`${lab} against ${base}: ${summary.join("; ")}`);
if (!quiet) {
    for (const line of details) console.log(line);
    if (apart.length > 0) console.log(` apart (clocks and counters of the run):\n${apart.join("\n")}`);
}
