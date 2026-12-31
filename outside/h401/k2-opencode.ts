// Outside seat h401 (explore, system). One trial run of `eval:compare` by its own `main` with the repository's OpenCode
// harness file and the means `none,keyed,eidnara`, after the test "a run of OpenCode through the command" of
// `tests/compare-record.test.ts`: the scripted model stands in the provider's place, and the workflow, the labels and
// the inputs are the tests' invented ones. The checkout, the fixture, the plugin's bundle, OpenCode, the scoring steps
// and the isolation target are the real ones.
//
// bun outside/h401/k2-opencode.ts <a fresh directory for the invented files> <--out> [further arguments of eval:compare]
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { main } from "../../packages/e2e-tests/scripts/eval-compare";
import {
    ASKED,
    inventedArguments,
    inventedInputs,
    PORT,
    SETTLED,
} from "../../packages/e2e-tests/src/ab-eval/invented-harness";
import { scriptedModel } from "../../packages/e2e-tests/src/ab-eval/scripted-model";

const [root = "", out = "", ...more] = process.argv.slice(2);
if (!root || !out) throw new Error("usage: k2-opencode.ts <root> <out> [arguments]");
mkdirSync(root, { recursive: true });
const { files } = inventedArguments(realpathSync(root));
const basic = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const own = ["memory", "note", "reduce", "search"].map((name) => `eidnara_${name}`);
const inputs = inventedInputs(120_000);
inputs.permissions.tools = {
    opencode: { none: basic, keyed: [...basic, "keyed_lookup", "keyed_search"], eidnara: [...basic, ...own] },
};
writeFileSync(files.inputs, JSON.stringify(inputs));
const harness = join(import.meta.dir, "../../packages/e2e-tests/harnesses/opencode.json");
const argv = ["--workflow", files.workflow, "--inputs", files.inputs, "--harnesses", harness]
    .concat("--means", "none,keyed,eidnara", "--labels", files.labels, "--out", out, ...more);
const upstream = scriptedModel({
    abstain: "UNKNOWN",
    tasks: [{ prompt: ASKED, query: "invented port", required: PORT, replaced: [] }],
    captures: [{ category: "PROJECT_RULES", quote: SETTLED }],
});
const status = await main(argv, { upstream });
console.log(`eval:compare ended with ${status}`);
process.exit(status);
