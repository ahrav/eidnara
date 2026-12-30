import { carries as ofTheDocument } from "./accountant";
// The whole-word rule of the on/off evaluation (`eval:ab`), which the keyed log's search takes too.
const { carries: ofTheWorld } = await import("../../packages/e2e-tests/src/ab-eval/world.ts");
const cases: [string, string][] = [
    ["The port is 41877.", "41877"],
    ["We settled on Amber-Otter-31.", "amber-otter-31"],
    ["amber-otter-31-b", "amber-otter-31"],
    ["the topic is x_amber-otter-31", "amber-otter-31"],
    ["port_41877", "41877"],
    ["41877_old", "41877"],
    ["v1.1.1", "1.1"],
    ["UNKNOWN", "unknown"],
    ["it is unknown-to-me", "unknown"],
];
console.log("text\tvalue\tdocs/evaluator.md (compare-score)\tworld.ts (eval:ab, keyed search)");
for (const [text, value] of cases) console.log([JSON.stringify(text), value, ofTheDocument(text, value), ofTheWorld(text, value)].join("\t"));
