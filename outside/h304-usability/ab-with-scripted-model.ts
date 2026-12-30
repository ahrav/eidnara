// The seat's wrapper for the standing comparison of the default branch: `eval:ab` with the repository's scripted model
// in the provider's place, to see what a stopped command leaves. Its answers are no answers of a model.
import { join } from "node:path";
const checkout = process.env.H304_CHECKOUT as string;
const { main } = await import(join(checkout, "packages/e2e-tests/scripts/eval-ab.ts"));
const { scriptedModel } = await import(join(checkout, "packages/e2e-tests/src/ab-eval/scripted-model.ts"));
const upstream = scriptedModel({ abstain: "UNKNOWN", tasks: [], captures: [] });
// With the seat's prototype patch 0004 applied to the checkout, the command ends what it started where a signal ends it.
const procs = await import(join(checkout, "packages/e2e-tests/src/ab-eval/procs.ts"));
if (process.env.H304_HANDLER && procs.endStartedOnSignal) procs.endStartedOnSignal("eval:ab");
process.exitCode = await main(process.argv.slice(2), { upstream });
