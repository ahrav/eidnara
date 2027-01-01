// Seat h495: a quick count of one run: each road's last answer against the tournament's of the same run.
import { readFileSync } from "node:fs";
const [name] = process.argv.slice(2);
const lines = readFileSync(`/home/tsw/research/outside/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
const lastOf = new Map<string, any>();
for (const step of lines) if (step.step !== "road") lastOf.set(`${step.q}|${step.limit}|${step.road}`, step);
const tally = new Map<string, [number, number]>();
for (const [at, step] of lastOf) {
    const [q, limit, road] = at.split("|");
    if (road === "tournament") continue;
    const oracle = lastOf.get(`${q}|${limit}|tournament`);
    const cell = `${road} ${limit}`;
    const [asked, equal] = tally.get(cell) ?? [0, 0];
    tally.set(cell, [asked + 1, equal + (oracle.res.join(" ") === step.res.join(" ") && oracle.cov.join(" ") === step.cov.join(" ") ? 1 : 0)]);
}
for (const [cell, [asked, equal]] of tally) console.log(`${cell}: equal ${equal} of ${asked}`);
