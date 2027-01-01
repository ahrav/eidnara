// Seat h487 (outside, use, usability). `eval:compare` as the repository's script runs it, with one thing in the place
// of the provider: the repository's scripted model (src/ab-eval/scripted-model.ts), told the truth of an invented
// project from a file. No model call leaves this process and no credential is read.
//
// usage: H487_TRUTH=<truth.json> bun run-compare.ts <checkout> <the arguments of eval:compare>
import { readFileSync } from "node:fs";
import { join } from "node:path";

const [checkout = "", ...argv] = process.argv.slice(2);
const e2e = join(checkout, "packages/e2e-tests");
const { main } = await import(join(e2e, "scripts/eval-compare.ts"));
const { scriptedModel } = await import(join(e2e, "src/ab-eval/scripted-model.ts"));
const truth = JSON.parse(readFileSync(process.env.H487_TRUTH ?? "", "utf8"));
process.exit(await main(argv, { upstream: scriptedModel(truth) }));
