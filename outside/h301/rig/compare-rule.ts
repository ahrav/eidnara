// Seat h301: the arm `all` under the tip's bounds and under the rule, two runs each, side by side.
//   bun outside/h301/rig/compare-rule.ts <records dir> [short|r300]
// `short`: the same five with a summarizer that shortens. `r300`: a memory of 300 rules, one run.
import { readFileSync } from "node:fs";
import { join } from "node:path";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Rec = Record<string, any>;
const root = process.argv[2] as string;
const load = (name: string): Rec[] => JSON.parse(readFileSync(join(root, `${name}.json`), "utf8")) as Rec[];
const set = process.argv[3] ?? "";
const VARIANTS: [string, string, string][] =
    set === "short"
        ? [
              ["tip", "short", "short-b"],
              ["one share, 20 percent", "short-rule20", "short-rule20-b"],
              ["one share, 10 percent", "short-rule10", "short-rule10-b"],
              ["the fold's line over the room", "short-room", "short-room-b"],
              ["one share of 20 percent and the line over the room", "short-rule20room", "short-rule20room-b"],
          ]
        : set === "r300"
          ? [
                ["tip", "r300-tip", "r300-tip"],
                ["one share, 20 percent", "r300-rule20", "r300-rule20"],
                ["one share of 20 percent and the line over the room", "r300-rule20room", "r300-rule20room"],
            ]
          : [
                ["tip", "r1", "r2"],
                ["one share, 20 percent", "rule20", "rule20-b"],
                ["one share, 10 percent", "rule10", "rule10-b"],
                ["the fold's line over the room", "room", "room-b"],
                ["one share of 20 percent and the line over the room", "rule20room", "rule20room-b"],
            ];
const sets = VARIANTS.map(([label, a, b]) => ({ label, a: load(a), b: load(b) }));
const both = (x: number | string | undefined, y: number | string | undefined) => (x === y ? `${x}` : `${x} / ${y}`);
for (const harness of ["pi", "opencode"]) {
    console.log(`\n### ${harness === "pi" ? "Pi" : "OpenCode"}, the four together: the day's means in two runs (one figure where the runs agree)\n`);
    console.log("window | bounds | turns answered | Eidnara, tokens | person, tokens | person, % of the request | typed messages whole | rules in the block | summaries begun | harness's own compactions | turns with a cut answer | largest request");
    console.log("---|---|---|---|---|---|---|---|---|---|---|---");
    for (const window of [8_000, 16_000, 32_000, 64_000, 128_000, 200_000]) {
        for (const set of sets) {
            const cell = `${harness}-all-w${window}`;
            const a = set.a.find((r) => r.cell === cell);
            const b = set.b.find((r) => r.cell === cell);
            if (!a || !b) continue;
            const pct = (r: Rec) => (r.day.request > 0 ? Math.round((100 * r.day.person) / r.day.request) : 0);
            console.log([
                window, set.label, both(a.answered, b.answered), both(a.day.eidnara, b.day.eidnara), both(a.day.person, b.day.person), both(pct(a), pct(b)),
                both(a.day.typedWhole, b.day.typedWhole), both(a.day.rules, b.day.rules), both(a.day.summariesBegun, b.day.summariesBegun),
                both(a.day.harnessCompactions, b.day.harnessCompactions), both(a.cutTurns, b.cutTurns), both(a.day.largest, b.day.largest),
            ].join(" | "));
        }
    }
}
