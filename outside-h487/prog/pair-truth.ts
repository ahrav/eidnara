// Seat h487. The truth that the scripted model answers from, read off the pair that `pair-files.ts` splits:
// each probe's prompt with its fact's value, and each fact turn's typed text of either project as what the
// scripted extractor quotes. A task's query is its fact's subject where the prompt holds it, else its longest word.
// usage: bun pair-truth.ts <checkout> <out directory>
import { writeFileSync } from "node:fs";
import { join } from "node:path";

const [checkout = "", out = ""] = process.argv.slice(2);
const e2e = join(checkout, "packages/e2e-tests");
const { buildPair } = await import(join(e2e, "src/ab-eval/world.ts"));
const pair = buildPair(7, "xs", 16, { sessions: 1, turns: 6, replaced: 1, others: 2 });
const turnsOf = (world: any) => world.sessions.flatMap((session: any) => session.turns);
const facts = new Map(pair.fresh.facts.map((fact: any) => [fact.id, fact]));
const aged = new Map(pair.aged.facts.map((fact: any) => [fact.id, fact]));
const tasks = turnsOf(pair.fresh)
    .filter((turn: any) => turn.probe)
    .map((turn: any) => {
        const fact: any = facts.get(turn.probe.factId);
        const words = turn.user.split(/[^A-Za-z0-9_-]+/).sort((a: string, b: string) => b.length - a.length);
        const replaced = [fact.stale, (aged.get(fact.id) as any)?.stale].filter((value) => value !== undefined);
        return {
            prompt: turn.user,
            query: turn.user.includes(fact.subject) ? fact.subject : words[0],
            required: fact.kind === "abstain" ? null : fact.answer,
            replaced: [...new Set(replaced)],
        };
    });
const typed = [...turnsOf(pair.fresh), ...turnsOf(pair.aged)].filter((turn: any) => turn.kind === "fact");
const captures = [...new Set(typed.map((turn: any) => turn.user))].map((quote) => ({ category: "PROJECT_RULES", quote }));
writeFileSync(join(out, "truth.json"), JSON.stringify({ abstain: "UNKNOWN", tasks, captures }));
console.log(JSON.stringify({ tasks: tasks.length, captures: captures.length, queries: tasks.map((task: any) => task.query) }));
