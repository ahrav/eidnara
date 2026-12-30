// Seat h301: the rule's comparison in one table: the person's and Eidnara's mean tokens in the day (the mean of two
// runs) under each set of bounds, and the change of the person's against the tip, for both summarizers.
//   bun outside/h301/rig/rule-digest.ts <records dir>
import { readFileSync } from "node:fs";
import { join } from "node:path";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Rec = Record<string, any>;
const root = process.argv[2] as string;
const load = (name: string): Rec[] => JSON.parse(readFileSync(join(root, `${name}.json`), "utf8")) as Rec[];
const SETS: [string, string][] = [["the fixture's summarizer, which repeats", ""], ["a summarizer that shortens", "short-"]];
const VARIANTS: [string, string][] = [["tip", ""], ["share 20%", "rule20"], ["share 10%", "rule10"], ["line over the room", "room"], ["share 20% and the line", "rule20room"]];
for (const [setName, prefix] of SETS) {
    console.log(`\n### ${setName}\n`);
    console.log("harness, window | bounds | turns answered (two runs) | Eidnara's tokens | person's tokens | against the tip | person's share of the request | typed messages whole | rules in the block");
    console.log("---|---|---|---|---|---|---|---|---");
    for (const harness of ["pi", "opencode"]) {
        for (const window of [16_000, 32_000, 64_000]) {
            let tip = 0;
            for (const [label, name] of VARIANTS) {
                const a = name === "" ? (prefix === "" ? "r1" : "short") : `${prefix}${name}`;
                const b = name === "" ? (prefix === "" ? "r2" : "short-b") : `${prefix}${name}-b`;
                const cell = `${harness}-all-w${window}`;
                const ra = load(a).find((r) => r.cell === cell);
                const rb = load(b).find((r) => r.cell === cell);
                if (!ra || !rb) continue;
                const mean = (f: (r: Rec) => number) => (f(ra) + f(rb)) / 2;
                const person = mean((r) => r.day.person);
                const eidnara = mean((r) => r.day.eidnara);
                const request = mean((r) => r.day.request);
                if (name === "") tip = person;
                const change = name === "" ? "" : `${person >= tip ? "+" : ""}${Math.round((100 * (person - tip)) / tip)}%`;
                console.log([
                    `${harness === "pi" ? "Pi" : "OpenCode"}, ${window}`, label, ra.answered === rb.answered ? ra.answered : `${ra.answered}, ${rb.answered}`,
                    Math.round(eidnara), Math.round(person), change, `${Math.round((100 * person) / request)}%`,
                    mean((r) => r.day.typedWhole).toFixed(1), mean((r) => r.day.rules).toFixed(0),
                ].join(" | "));
            }
        }
    }
}
