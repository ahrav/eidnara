// Outside seat h478: what the Find that names its state costs while commits of other workspaces stand behind the
// state. On a seeded root whose daemon runs, a host holds a result with the word of its state; a neighbour workspace
// then takes puts, and behind 0, 1, 10, 100, 1,000 and 5,000 of them the host sends its Find with the state it
// expects, beside a new Find.
//
//   H478_SCRATCH=<scratch> bun behind.ts <root name> <out.json> [rounds]
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, median, SCRATCH } from "./rig";

const [name, out, roundsText = "30"] = process.argv.slice(2);
const rounds = Number(roundsText);
const QUERY = process.env.H478_QUERY ?? "harbor";
const root = join(SCRATCH, name);
const host = await bound(root, "ws-cost", "p-1");
const neighbour = await bound(root, `ws-behind-${Date.now()}`, "p-9");
const found = await host.find(QUERY, 10, { expected_state: "" });
const state: string = found.answer.state;
const table: unknown[] = [];
let written = 0;
for (const behind of (process.env.H478_BEHIND ?? "0,1,10,100,1000,5000").split(",").map(Number)) {
    const began = performance.now();
    for (; written < behind; written++) {
        const put = await neighbour.put(`a note of the neighbour, entry ${written}`);
        if (put.answer.outcome !== "written") throw new Error(`put ${written}: ${JSON.stringify(put.answer)}`);
    }
    const putMs = performance.now() - began;
    const expected: number[] = [];
    const whole: number[] = [];
    let unchanged = 0;
    for (let round = 0; round < rounds; round++) {
        const asked = await host.find(QUERY, 10, { expected_state: state });
        expected.push(asked.ms);
        if (asked.answer.sources.every((report: any) => report.outcome === "unchanged")) unchanged++;
        whole.push((await host.find(QUERY, 10)).ms);
    }
    // A host that takes the word of each `unchanged` answer as the state it expects from then on.
    const rolling: number[] = [];
    let word = state;
    for (let round = 0; round < rounds; round++) {
        const asked = await host.find(QUERY, 10, { expected_state: word });
        if (round > 0) rolling.push(asked.ms);
        if (typeof asked.answer.state === "string") word = asked.answer.state;
    }
    const sorted = [...expected].sort((a, b) => a - b);
    const line = {
        root: name,
        neighbour_puts_behind_the_state: behind,
        rounds,
        unchanged,
        expected_ms: { median: median(expected), least: sorted[0], most: sorted[sorted.length - 1] },
        new_find_ms: { median: median(whole) },
        expected_ms_with_the_answers_word: { median: median(rolling) },
        puts_ms: putMs,
    };
    table.push(line);
    console.log(
        `${name} ${String(behind).padStart(5)} puts of a neighbour behind the state | expected state, the first word kept ${line.expected_ms.median.toFixed(2)} (${sorted[0].toFixed(2)}..${sorted[sorted.length - 1].toFixed(2)}) ms, unchanged ${unchanged}/${rounds} | with each answer's word ${median(rolling).toFixed(2)} ms | new Find ${line.new_find_ms.median.toFixed(2)} ms | the puts took ${(putMs / 1000).toFixed(1)} s`,
    );
}
await host.close();
await neighbour.close();
writeFileSync(out, JSON.stringify(table, null, 1) + "\n");
