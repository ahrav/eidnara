// Outside seat h452: the arguments of the generator as an author meets them. For the tier `xs` and three seeds it
// tries every `History` of a small grid through `buildPair` and `splitPair` and counts what each said.
//
//   bun outside-h452/gen-grid.ts
import { splitPair } from "../packages/e2e-tests/src/ab-eval/workflow";
import { buildPair } from "../packages/e2e-tests/src/ab-eval/world";

const said = new Map<string, number>();
const examples = new Map<string, string>();
let tried = 0;
for (const seed of [1, 7, 21]) {
    for (const sessions of [0, 1, 2, 3]) {
        for (const turns of [2, 4, 6, 9, 12]) {
            for (const replaced of [0, 1, 2, 3]) {
                for (const others of [0, 1, 2, 3]) {
                    tried++;
                    const history = { sessions, turns, replaced, others };
                    let line = "a pair, split into two files";
                    try {
                        splitPair(buildPair(seed, "xs", 16, history), { id: "grid", commitDate: "2026-12-31T12:00:00Z" });
                    } catch (error) {
                        line = (error as Error).message;
                    }
                    said.set(line, (said.get(line) ?? 0) + 1);
                    if (!examples.has(line)) examples.set(line, `seed ${seed}, ${JSON.stringify(history)}`);
                }
            }
        }
    }
}
console.log(`tried ${tried} histories of the tier xs (seeds 1, 7, 21; 16 components)`);
for (const [line, count] of [...said].sort((a, b) => b[1] - a[1])) {
    console.log(`${count}\t${line}\t(first: ${examples.get(line)})`);
}
