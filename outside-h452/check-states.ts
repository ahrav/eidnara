// Outside seat h452: the prototype's check (`checkFiles`, packages/e2e-tests/src/ab-eval/file-pair.ts on this branch)
// over each state of kit.ts and over pairs of the generator. Prints one line a state: its refusals.
//
//   bun outside-h452/check-states.ts <work that kit.ts filled>
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { checkFiles } from "../packages/e2e-tests/src/ab-eval/file-pair";
import { readWorkflow, splitPair } from "../packages/e2e-tests/src/ab-eval/workflow";
import { buildPair } from "../packages/e2e-tests/src/ab-eval/world";

const work = resolve(process.argv[2] ?? "");
const line = (refusals: ReturnType<typeof checkFiles>) =>
    refusals.length === 0
        ? "sound"
        : refusals.map(({ kind, ...at }) => `${kind}${Object.keys(at).length > 0 ? ` (${Object.values(at).join(", ")})` : ""}`).join("; ");
for (const name of readdirSync(work).sort()) {
    const read = (file: string) => readFileSync(join(work, name, file), "utf8");
    console.log(`${name}\t${line(checkFiles(readWorkflow(read("workflow.json")), JSON.parse(read("labels.json"))))}`);
}
let refused = 0;
let pairs = 0;
for (const tier of ["xs", "s"]) {
    for (let seed = 1; seed <= 20; seed++) {
        for (const history of [
            { sessions: 1, turns: 6, replaced: 2, others: 1 },
            { sessions: 2, turns: 9, replaced: 3, others: 2 },
        ]) {
            const { workflow, labels } = splitPair(buildPair(seed, tier, 16, history), { id: "generated", commitDate: "2026-12-31T12:00:00Z" });
            const refusals = checkFiles(readWorkflow(workflow), JSON.parse(labels));
            pairs++;
            if (refusals.length > 0) {
                refused++;
                console.log(`generated ${tier} seed ${seed} history ${JSON.stringify(history)}\t${line(refusals)}`);
            }
        }
    }
}
console.log(`generated pairs: ${pairs}, refused: ${refused}`);
