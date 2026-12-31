// The comparison's own command (`packages/e2e-tests/scripts/eval-compare.ts`) with the repository's scripted model in
// the provider's place: `eval:compare` itself asks Amazon Bedrock, and takes no other model from its command line.
// `H400_TRUTH` names the file of what the scripted model is told of the tasks.
import { readFileSync } from "node:fs";
import { main } from "../packages/e2e-tests/scripts/eval-compare";
import { scriptedModel } from "../packages/e2e-tests/src/ab-eval/scripted-model";

const truth = JSON.parse(readFileSync(process.env.H400_TRUTH ?? "", "utf8"));
process.exit(await main(process.argv.slice(2), { upstream: scriptedModel(truth) }));
