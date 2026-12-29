// Seat h255: bun final.ts R T [H]... prints one table a harness: the measures of arm T-H-on-a by turn count, the spread of
// T-H-on-b beside it, and the same session without Eidnara (A-H-off, where A is H255_OFF or T).
import { existsSync } from "node:fs";
import { join } from "node:path";
import { MEASURES, rows, shape } from "./table.ts";

type Any = Record<string, any>;
const [R, T, ...given] = process.argv.slice(2) as [string, string, ...string[]];
const OFF = process.env.H255_OFF ?? T;
const AT = (process.env.H255_AT ?? "100,500,1000,1500,2000").split(",").map(Number);
const last = AT.at(-1) as number;
const short = (value: number | undefined): string => {
    if (value === undefined || Number.isNaN(value)) return "-";
    const size = Math.abs(value);
    if (size >= 10_000_000) return `${(value / 1e6).toFixed(1)}M`;
    if (size >= 100_000) return `${Math.round(value / 1e3)}k`;
    return Number.isInteger(value) ? String(value) : value.toFixed(1);
};
const load = (name: string): Any[] => (existsSync(join(R, name)) ? rows<Any>(join(R, name), "snaps.jsonl").filter(({ label }) => label === "") : []);
const series = (snaps: Any[], read: (snap: any, before?: any) => number | undefined): [number, number][] =>
    snaps.map((snap, i) => [snap.turn, read(snap, snaps[i - 1])] as [number, number | undefined]).filter((p): p is [number, number] => p[1] !== undefined && !Number.isNaN(p[1]));
const value = (points: [number, number][], turn: number): number | undefined => points.find(([t]) => t === turn)?.[1];
const spread = (a: number | undefined, b: number | undefined): string => {
    if (a === undefined || b === undefined) return "-";
    if (a === b) return "0";
    return `${(((b - a) / Math.max(1e-9, Math.abs(a))) * 100).toFixed(0)}%`;
};
for (const h of given.length > 0 ? given : ["pi", "oc"]) {
    const [a, b, off] = [load(`${T}-${h}-on-a`), load(`${T}-${h}-on-b`), load(`${OFF}-${h}-off`)];
    console.log(`\n| ${h === "pi" ? "Pi" : "OpenCode"} | ${AT.map((t) => `turn ${t}`).join(" | ")} | shape | second run at ${last} | without: turn ${AT[0]} | turn ${last} | shape |`);
    console.log(`|---|${AT.map(() => "---:").join("|")}|---|---:|---:|---:|---|`);
    for (const [name, read] of MEASURES) {
        const [with_, again, none] = [series(a, read), series(b, read), series(off, read)];
        if (with_.every(([, v]) => v === 0) && none.every(([, v]) => v === 0)) continue;
        const isOwn = none.length === 0 || none.every(([, v]) => v === 0);
        console.log(
            `| ${name} | ${AT.map((t) => short(value(with_, t))).join(" | ")} | ${shape(with_)} | ${spread(value(with_, last), value(again, last))} | ${isOwn ? "- | - | -" : `${short(value(none, AT[0] as number))} | ${short(value(none, last))} | ${shape(none)}`} |`,
        );
    }
    // The time to open the session again and its first turn, from the arms that were closed each 100 turns.
    const opened = (name: string): Map<number, [number, number]> => {
        const probes = new Map(rows<Any>(join(R, name), "turns.jsonl").filter(({ kind, turn }) => kind === "probe" && turn > 0).map(({ turn, ms }) => [turn, ms]));
        return new Map(rows<Any>(join(R, name), "opens.jsonl").filter(({ opened_ms }) => opened_ms !== undefined).map(({ turn, opened_ms }) => [turn, [opened_ms, probes.get(turn) ?? -1]]));
    };
    const [on, without] = [opened(`${T}-${h}-on-r`), opened(`${OFF}-${h}-off-r`)];
    const points = (map: Map<number, [number, number]>, i: 0 | 1): [number, number][] => [...map.entries()].map(([t, v]) => [t, v[i]]);
    for (const [i, name] of [[0, "opening the session again, ms"], [1, "first turn behind the opening, ms"]] as [0 | 1, string][])
        if (on.size > 0) console.log(`| ${name} | ${AT.map((t) => short(on.get(t)?.[i])).join(" | ")} | ${shape(points(on, i))} | - | ${short(without.get(AT[0] as number)?.[i])} | ${short(without.get(last)?.[i])} | ${shape(points(without, i))} |`);
}
