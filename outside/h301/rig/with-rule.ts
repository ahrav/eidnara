// Seat h301: the table with the rule beside the table without it: every cell with the product, the tip against the
// rule, and the cells in which the two differ by more than two runs of one build do.
//   bun outside/h301/rig/with-rule.ts <records of the tip> <records of the tip's second run> <records under the rule>
import { readFileSync } from "node:fs";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Rec = Record<string, any>;
const load = (path: string): Rec[] => JSON.parse(readFileSync(path, "utf8")) as Rec[];
const tip = load(process.argv[2] as string);
const again = load(process.argv[3] as string);
const rule = load(process.argv[4] as string);
const ARMS = ["none", "T", "W", "C", "H", "all"];
console.log("harness, window | arm | turns answered: tip, rule | Eidnara in request 1 | Eidnara's mean tokens | person's mean tokens | change | typed messages whole | rules in the block | person's text first cut at turn | differs beyond two runs");
console.log("---|---|---|---|---|---|---|---|---|---|---");
let cells = 0;
let differing = 0;
for (const harness of ["pi", "opencode"])
    for (const window of [8_000, 16_000, 32_000, 64_000, 128_000, 200_000])
        for (const arm of ARMS) {
            const cell = `${harness}-${arm}-w${window}`;
            const a = tip.find((r) => r.cell === cell);
            const b = again.find((r) => r.cell === cell);
            const c = rule.find((r) => r.cell === cell);
            if (!a || !b || !c) continue;
            cells += 1;
            const spread = a.day.person > 0 ? Math.abs(a.day.person - b.day.person) / a.day.person : 0;
            const change = a.day.person > 0 ? (c.day.person - a.day.person) / a.day.person : 0;
            const differs = c.answered !== a.answered || Math.abs(change) > Math.max(0.03, 2 * spread) || Math.abs(c.t[1].eidnara - a.t[1].eidnara) > 20;
            if (differs) differing += 1;
            const pair = (x: unknown, y: unknown) => (x === y ? `${x}` : `${x}, ${y}`);
            if (!differs) continue;
            console.log([
                `${harness === "pi" ? "Pi" : "OpenCode"}, ${window}`, arm, pair(a.answered, c.answered), pair(a.t[1].eidnara, c.t[1].eidnara), pair(a.day.eidnara, c.day.eidnara),
                pair(a.day.person, c.day.person), a.day.person > 0 ? `${change >= 0 ? "+" : ""}${Math.round(100 * change)}%` : "-", pair(a.day.typedWhole, c.day.typedWhole),
                arm === "C" || arm === "all" ? pair(a.day.rules, c.day.rules) : "-", pair(a.cuts.personTurn ?? "none", c.cuts.personTurn ?? "none"), "yes",
            ].join(" | "));
        }
console.log(`\n${differing} of ${cells} cells differ from the tip in the turns answered, in Eidnara's part of request 1, or in the person's mean tokens by more than 3 percent and twice the spread of the tip's two runs; the other ${cells - differing} are the tip's cells.`);
