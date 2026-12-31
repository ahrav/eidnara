// Outside seat h452 (use, ergonomics; statement O6.1), 31 December 2026.
// Road 1 of an author: the generator that the README of packages/e2e-tests names. It writes a workflow file, its
// labels file, and beside them the pair itself and the digests, into the directory it is given.
//
//   cd packages/e2e-tests && bun ../../outside-h452/gen.ts <dir> [seed] [tier] [sessions] [turns] [replaced] [others]
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { checkPair } from "../packages/e2e-tests/src/ab-eval/pair";
import { splitPair } from "../packages/e2e-tests/src/ab-eval/workflow";
import { buildPair } from "../packages/e2e-tests/src/ab-eval/world";

const [dirArg = "", seed = "7", tier = "xs", sessions = "1", turns = "6", replaced = "2", others = "1"] =
    process.argv.slice(2);
if (!dirArg) throw new Error("gen.ts <dir> [seed] [tier] [sessions] [turns] [replaced] [others]");
const dir = resolve(dirArg);
mkdirSync(dir, { recursive: true });
const history = {
    sessions: Number(sessions),
    turns: Number(turns),
    replaced: Number(replaced),
    others: Number(others),
};
const pair = buildPair(Number(seed), tier, 16, history);
console.log(`checkPair: ${JSON.stringify(checkPair(pair) ?? "sound")}`);
const { workflow, labels, digests } = splitPair(pair, {
    id: `h452-generated-${tier}-${seed}`,
    commitDate: "2026-12-31T12:00:00Z",
});
writeFileSync(join(dir, "workflow.json"), workflow);
writeFileSync(join(dir, "labels.json"), labels);
writeFileSync(join(dir, "pair.json"), JSON.stringify(pair));
writeFileSync(join(dir, "digests.json"), JSON.stringify(digests, null, 2));
const count = (world: typeof pair.fresh) => ({
    sessions: world.sessions.length,
    turns: world.sessions.flatMap((session) => session.turns).length,
    facts: world.facts.length,
    files: Object.keys(world.files).length,
});
console.log(JSON.stringify({ fresh: count(pair.fresh), aged: count(pair.aged) }));
console.log(`workflow ${workflow.length} bytes, labels ${labels.length} bytes`);
