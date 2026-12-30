// Renders out/matrix.jsonl as the table of state by road: what the healthy shelves' rows are against the all-healthy run.
import { readFileSync } from "node:fs";
import { SCR } from "./lib";

const rows = readFileSync(`${SCR}/out/matrix.jsonl`, "utf8").trim().split("\n").map((line) => JSON.parse(line));
const shelfOf = (name: string) => name.replace(/-[^-]*$/, "");
const key = (r: any) => `${r.road}|${r.stuck}|${r.state}|${r.position}|${r.limit}|${r.reader}`;
const latest = new Map<string, any>();
for (const row of rows) latest.set(key(row), row);
const get = (road: string, stuck: string, state: string, position: string, limit: number, reader: string) => latest.get(`${road}|${stuck}|${state}|${position}|${limit}|${reader}`);

function compare(base: any, got: any, stuck: string) {
    const healthy = (list: string[]) => list.filter((name) => shelfOf(name) !== stuck);
    const want = healthy(base.results);
    const have = healthy(got.results);
    const kept = want.filter((name) => have.includes(name)).length;
    // The full order of the healthy rows is the all-healthy run's at limit 32.
    const inOrder = (order: string[]) => have.every((name, i) => i === 0 || order.indexOf(have[i - 1]) < order.indexOf(name));
    return { kept, of: want.length, have: have.length, stuckRows: got.results.length - have.length, inOrder };
}

for (const stuck of ["team", "personal", "project"]) {
    const states = [...new Set(rows.filter((r) => r.stuck === stuck).map((r) => r.state))];
    if (states.length === 0) continue;
    const baseStuck = stuck === "team" ? "team" : "team";
    console.log(`\n### Stuck shelf: ${stuck}\n`);
    console.log("| road | state | reader | limit | results | rows of the other shelves kept (of the all-healthy run's) | their order | rows of the stuck shelf | report of the stuck shelf's source | other reports | ms median (min to max), by position of the stuck source |");
    console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const state of states) {
        for (const road of ["line", "tools"]) {
            for (const reader of ["aun", "bex"]) {
                for (const limit of [32, 8]) {
                    const positions = road === "tools" ? ["-"] : reader === "bex" ? ["middle"] : stuck === "team" ? ["first", "middle", "last"] : ["memory_first", "memory_last"];
                    const got = positions.map((position) => get(road, stuck, state, position, limit, reader)).filter(Boolean);
                    if (got.length === 0) continue;
                    const basePos = (position: string) => (stuck === "team" ? position : position === "memory_first" ? "middle" : position === "memory_last" ? "last" : position);
                    const base = get(road, "team", "healthy", basePos(positions[0]), limit, reader);
                    const full = get(road, "team", "healthy", basePos(positions[0]), 32, reader);
                    if (!base) continue;
                    const c = compare(base, got[0], stuck);
                    const same = got.every((g) => JSON.stringify(g.results) === JSON.stringify(got[0].results));
                    const source = stuck === "team" ? "team" : "memory";
                    const reports = got[0].reports;
                    const others = Object.entries(reports).filter(([name]) => name !== source).map(([, word]) => word);
                    const otherWords = [...new Set(others)].join(", ") || "-";
                    const order = compare(full, got[0], stuck).inOrder ? "same" : "moved";
                    const ms = got.map((g) => `${g.position}: ${g.ms[0]} (${g.ms[1]} to ${g.ms[2]})`).join("; ");
                    console.log(`| ${road} | ${state} | ${reader} | ${limit} | ${got[0].results.length}${same ? "" : " (differs by position)"} | ${c.kept} of ${c.of}${c.have > c.kept ? `, and ${c.have - c.kept} more` : ""} | ${order} | ${c.stuckRows} | ${reports[source]} | ${otherWords} | ${ms} |`);
                }
            }
        }
    }
}
