// Asks the plugin again, under the runtime that runs this file, for the cases of a file `gen.ts` wrote, and
// compares its answers with the gateway's, which the ignored test `the_generated_root_vectors` of
// `src/identity.rs` writes. The trees stand under <base>, where `gen.ts` built them or `--build` builds them.
// Run: bun run check.ts --build <out.json> <base>
//      bun run check.ts <out.json> <base> <gateway's answers.json>
//      bun build check.ts --target node --outfile check.mjs && node check.mjs <out.json> <base> <answers.json>
import { readFileSync, realpathSync } from "node:fs";
import path from "node:path";
import { type Tree, answer, assertNoGitAbove, buildTree, holdsParent, runtime } from "./trees";

const build = process.argv[2] === "--build";
const [outArg, baseArg, answersArg] = process.argv.slice(build ? 3 : 2);
const trees: Tree[] = JSON.parse(readFileSync(outArg as string, "utf8")).trees;
const base = realpathSync(baseArg as string);
assertNoGitAbove(base);
if (build) {
    for (const tree of trees) buildTree(path.join(base, tree.name), tree.tree);
    console.log(`${trees.length} trees stand under ${base}`);
    process.exit(0);
}
const gateway: Array<string | null> = JSON.parse(readFileSync(answersArg as string, "utf8"));
const counts = {
    cases: 0,
    // The three differences `root-parity.json` names: the gateway binds nothing.
    named_spelling_does_not_resolve: 0,
    named_resolves_to_no_directory: 0,
    named_and_the_gateway_bound: 0,
    // Every other case: the gateway and the plugin answer one root, or both none.
    held_to_one_answer: 0,
    agree: 0,
    differ_under_a_home_with_a_parent_component: 0,
    differ_otherwise: 0,
    plugin_differs_from_the_generating_runtime: 0,
};
const samples: string[] = [];
let index = 0;
for (const tree of trees) {
    for (const vector of tree.cases) {
        const got = gateway[index++] ?? null;
        const here = answer(path.join(base, tree.name), vector.directory, vector.home);
        counts.cases++;
        if (here.plugin !== vector.plugin) counts.plugin_differs_from_the_generating_runtime++;
        if (!here.resolves || !here.is_dir) {
            if (here.resolves) counts.named_resolves_to_no_directory++;
            else counts.named_spelling_does_not_resolve++;
            if (got !== null) counts.named_and_the_gateway_bound++;
            continue;
        }
        counts.held_to_one_answer++;
        if (got === here.plugin) {
            counts.agree++;
            continue;
        }
        if (holdsParent(vector.home)) counts.differ_under_a_home_with_a_parent_component++;
        else counts.differ_otherwise++;
        if (samples.length < 4 || !holdsParent(vector.home)) {
            samples.push(JSON.stringify({ tree: tree.name, ...vector, plugin_here: here.plugin, gateway: got }));
        }
    }
}
console.log(JSON.stringify({ plugin_under: runtime(), ...counts }));
for (const sample of samples.slice(0, 12)) console.log(sample);
