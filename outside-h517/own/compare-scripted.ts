// Seat h517's own starter of a TRIAL: the repository's command `eval:compare`, whole, with the scripted model of
// the end-to-end package in the provider's place (the lead's bound of 07:38 UTC on 1 January: no real model).
// The command itself has no flag for a model: it sends every call to Bedrock (`providerUpstream()`).
import { readFileSync } from "node:fs";
import { main } from "/data/tsw/checkout/packages/e2e-tests/scripts/eval-compare";
import { scriptedModel } from "/data/tsw/checkout/packages/e2e-tests/src/ab-eval/scripted-model";

const [truthFile, ...argv] = process.argv.slice(2);
if (!truthFile) throw new Error("usage: compare-scripted.ts <truth.json> <the arguments of eval:compare>");
const truth = JSON.parse(readFileSync(truthFile, "utf8"));
process.exit(await main(argv, { upstream: scriptedModel(truth) }));
