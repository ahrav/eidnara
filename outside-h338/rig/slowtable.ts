// Renders out/slow.jsonl: for each rule, position and deadline, how many of 20 Finds answered how many rows of the healthy shelves.
// usage: bun slowtable.ts <tag>... (cells without candidates; the candidates' cells with `--candidates`)
import { readFileSync } from "node:fs";
import { SCR } from "./lib";

const args = process.argv.slice(2);
const withCandidates = args.includes("--candidates");
const tags = args.filter((arg) => arg !== "--candidates");
const rows = readFileSync(`${SCR}/out/slow.jsonl`, "utf8").trim().split("\n").map((line) => JSON.parse(line));
const latest = new Map<string, any>();
for (const row of rows) latest.set(`${row.tag}|${row.position}|${row.candidates}|${row.deadline}`, row);
const deadlines = [...new Set(rows.filter((r) => tags.includes(r.tag)).map((r) => r.deadline))].sort((a, b) => b - a);
function cell(row: any): string {
    if (!row) return "-";
    // healthy rows answered -> count of Finds; whether the team's row is among the results; the team's report.
    const parts: string[] = [];
    const byHealthy = new Map<string, number>();
    for (const [signature, count] of Object.entries(row.outcomes) as [string, number][]) {
        const healthy = Number(/healthy=(\d+)/.exec(signature)![1]);
        const team = Number(/team=(\d+)/.exec(signature)![1]);
        const host = Number(/host=(\d+)/.exec(signature)![1]);
        const report = /"team":"([^"]+)"/.exec(signature)![1].replace("/current", "").replace("partial/deadline", "partial").replace("complete", "whole").replace("unavailable", "unavail.");
        const key = `${healthy}+${team}${withCandidates ? `+${host}h` : ""} (${report})`;
        byHealthy.set(key, (byHealthy.get(key) ?? 0) + count);
    }
    for (const [key, count] of [...byHealthy].sort((a, b) => b[1] - a[1])) parts.push(`${count}x ${key}`);
    return `${parts.join(", ")}; ${row.ms[0]} ms`;
}
for (const position of ["first", "middle", "last"]) {
    console.log(`\n**The slow source ${position} in \`sources\`.**\n`);
    console.log(`| deadline, ms | ${tags.join(" | ")} |`);
    console.log(`| --- | ${tags.map(() => "---").join(" | ")} |`);
    for (const deadline of deadlines) {
        console.log(`| ${deadline} | ${tags.map((tag) => cell(latest.get(`${tag}|${position}|${withCandidates}|${deadline}`))).join(" | ")} |`);
    }
}
