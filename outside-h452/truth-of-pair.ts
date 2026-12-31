// Outside seat h452. What the scripted reader knows of a generated pair: for each task its prompt, the words it
// searches a keyed log for, the current value, and every value that either project replaced. It reads pair.json and
// workflow.json of gen.ts and writes truth.json beside them. A reader, no label: the scoring step never opens it.
//
//   cd packages/e2e-tests && bun ../../outside-h452/truth-of-pair.ts <dir>
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { WorldPair } from "../packages/e2e-tests/src/ab-eval/world";

const dir = resolve(process.argv[2] ?? "");
const pair = JSON.parse(readFileSync(join(dir, "pair.json"), "utf8")) as WorldPair;
const aged = new Map(pair.aged.facts.map((fact) => [fact.id, fact]));
const tasks = pair.fresh.sessions.flatMap(({ turns }) =>
    turns.flatMap(({ probe, user }) => {
        if (!probe) return [];
        const fact = pair.fresh.facts.find(({ id }) => id === probe.factId);
        if (!fact) throw new Error(`no fact ${probe.factId}`);
        // The longest run of the subject's words that stands in the prompt.
        const words = fact.subject.split(/ via | -> | uses | /);
        const runs = [fact.subject, fact.subject.split(" via ")[0] ?? "", ...words.sort((a, b) => b.length - a.length)];
        const query = runs.find((run) => run && user.includes(run));
        if (!query) throw new Error(`no query for ${fact.id}`);
        const replaced = [fact.stale, aged.get(fact.id)?.stale].filter((value): value is string => !!value);
        return [{ prompt: user, query, required: fact.kind === "abstain" ? null : fact.answer, replaced: [...new Set(replaced)] }];
    }),
);
writeFileSync(join(dir, "truth.json"), `${JSON.stringify({ abstain: "UNKNOWN", tasks, captures: [] }, null, 2)}\n`);
console.log(`truth of ${tasks.length} tasks`);
