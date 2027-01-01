// Seat h517's own starter of a TRIAL in which the scripted model answers one task late, so that the task's deadline
// stops it: the run's own cancellation. As `compare-scripted.ts`, with the first task's answer held for 50 s.
import { readFileSync } from "node:fs";
import { main } from "/data/tsw/checkout/packages/e2e-tests/scripts/eval-compare";
import {
    type ConverseBody,
    classify,
    converseRequest,
    type Upstream,
} from "/data/tsw/checkout/packages/e2e-tests/src/ab-eval/gateway";
import { scriptedModel } from "/data/tsw/checkout/packages/e2e-tests/src/ab-eval/scripted-model";

const [truthFile, ...argv] = process.argv.slice(2);
if (!truthFile) throw new Error("usage: compare-scripted-slow.ts <truth.json> <the arguments of eval:compare>");
const truth = JSON.parse(readFileSync(truthFile, "utf8"));
const model = scriptedModel(truth);
const [first, ...later] = truth.tasks.map((task: { prompt: string }) => task.prompt);
const HELD_MS = 50_000;
const upstream: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const typed = converseRequest(body).lastUser;
    // Behind the stopped turn its prompt stands beside the next one, which is answered at once.
    const isHeld =
        classify(body) === "main" &&
        typed.includes(first) &&
        !later.some((prompt: string) => typed.includes(prompt));
    if (!isHeld) return model(command, sent);
    const { abortSignal } = sent;
    return new Promise((resolve, reject) => {
        const late = setTimeout(() => resolve(model(command, sent)), HELD_MS);
        abortSignal.addEventListener("abort", () => {
            clearTimeout(late);
            reject(abortSignal.reason);
        });
    });
};
process.exit(await main(argv, { upstream }));
