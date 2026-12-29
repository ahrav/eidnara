// Seat h255: bun rows.ts R ARM [OFFARM]: the rows of each table of the two stores and the threads and descriptors of the
// daemon and of the harness at turns 100, 500, 1000, 1500 and 2000 of one arm, as a markdown table.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const [R, arm, off] = process.argv.slice(2) as [string, string, string | undefined];
const AT = [100, 500, 1000, 1500, 2000];
type Proc = { threads: number; fds: number };
type Snap = { turn: number; label: string; tables?: Record<string, Record<string, number>>; daemon?: Proc[]; harness?: Proc[] };
const snaps = (name: string): Map<number, Snap> => {
    const map = new Map<number, Snap>();
    for (const line of readFileSync(join(R, name, "out/snaps.jsonl"), "utf8").split("\n")) {
        if (!line) continue;
        const snap = JSON.parse(line) as Snap;
        if (snap.label === "" && AT.includes(snap.turn)) map.set(snap.turn, snap);
    }
    return map;
};
const on = snaps(arm);
const sum = (list: Proc[] | undefined, key: keyof Proc): string => (list && list.length > 0 ? String(list.reduce((total, proc) => total + proc[key], 0)) : "-");
const shape = (values: number[]): string => {
    const [a, , c, d, e] = values as [number, number, number, number, number];
    if (e === a) return "level";
    const late = (e - d) / 500;
    const mid = (d - c) / 500;
    if (Math.abs(e - d) <= Math.max(1, 0.02 * e)) return "level";
    if (mid > 0 && late / mid > 1.25) return "faster than a line";
    if (mid > 0 && late / mid < 0.75) return "slows";
    return "a line";
};
console.log(`| ${arm} | turn 100 | 500 | 1000 | 1500 | 2000 | shape |`);
console.log("|---|---:|---:|---:|---:|---:|---|");
const last = on.get(2000);
for (const [file, tables] of Object.entries(last?.tables ?? {})) {
    const short = file.endsWith("context/store.db") ? "memory store" : file.endsWith("kernel.sqlite") ? "Kernel store" : file.split("/").slice(-2).join("/");
    const names = Object.keys(tables).filter((name) => !name.startsWith("(") && (tables[name] ?? 0) >= 50).sort((a, b) => (tables[b] ?? 0) - (tables[a] ?? 0));
    for (const name of names) {
        const values = AT.map((turn) => on.get(turn)?.tables?.[file]?.[name] ?? 0);
        console.log(`| ${short}: rows of \`${name}\` | ${values.join(" | ")} | ${shape(values)} |`);
    }
    const pages = AT.map((turn) => on.get(turn)?.tables?.[file]?.["(page_count)"] ?? 0);
    console.log(`| ${short}: pages of 4 KiB | ${pages.join(" | ")} | ${shape(pages)} |`);
}
for (const [who, key] of [["daemon", "daemon"], ["harness", "harness"]] as const) {
    for (const field of ["threads", "fds"] as const) {
        const values = AT.map((turn) => sum(on.get(turn)?.[key], field));
        console.log(`| ${who}: ${field === "fds" ? "open descriptors" : "threads"} | ${values.join(" | ")} | ${shape(values.map(Number))} |`);
    }
}
if (off) {
    const alone = snaps(off);
    for (const field of ["threads", "fds"] as const) {
        const values = AT.map((turn) => sum(alone.get(turn)?.harness, field));
        console.log(`| harness alone: ${field === "fds" ? "open descriptors" : "threads"} | ${values.join(" | ")} | ${shape(values.map(Number))} |`);
    }
}
