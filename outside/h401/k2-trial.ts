// Outside seat h401 (explore, system). One trial run of `eval:compare` by its own `main`, with the scripted model of the
// repository's tests in the provider's place and the invented harness of those tests as the one harness. The checkout,
// the fixture, the scoring steps and the isolation target are the real ones: nothing here stands in for them.
//
// bun outside/h401/k2-trial.ts <a fresh directory for the invented files> <--out> [further arguments of eval:compare]
import { mkdirSync, realpathSync } from "node:fs";
import { main } from "../../packages/e2e-tests/scripts/eval-compare";
import { inventedArguments, model } from "../../packages/e2e-tests/src/ab-eval/invented-harness";

const [root = "", out = "", ...more] = process.argv.slice(2);
if (!root || !out) throw new Error("usage: k2-trial.ts <root> <out> [arguments]");
mkdirSync(root, { recursive: true });
const given = inventedArguments(realpathSync(root));
// The invented arguments end with `--fixture-bin <a script of the test>`; this run states the release fixture, the
// command's own default, unless `more` names another.
const argv = given.argv.slice(0, -2);
const status = await main([...argv, "--out", out, ...more], { upstream: model });
console.log(`eval:compare ended with ${status}`);
process.exit(status);
