// Seat h487 (outside, use, usability). `eval:ab` as the repository's script runs it, with the repository's scripted
// model in the place of Bedrock. The truth is read off the seeded world that the command itself builds: each probe's
// prompt with its fact's value, and each fact turn's typed text as what the scripted extractor quotes.
// No model call leaves this process and no credential is read.
//
// usage: bun run-ab.ts <checkout> <the arguments of eval:ab>
import { join } from "node:path";

const [checkout = "", ...argv] = process.argv.slice(2);
const e2e = join(checkout, "packages/e2e-tests");
const { main, parseArgs } = await import(join(e2e, "scripts/eval-ab.ts"));
const { buildWorld, PROJECT_SIZES } = await import(join(e2e, "src/ab-eval/world.ts"));
const { scriptedModel } = await import(join(e2e, "src/ab-eval/scripted-model.ts"));

const opts = parseArgs([...argv]);
const world = buildWorld(opts.seed, opts.tier, PROJECT_SIZES[opts.projectSize]);
const facts = new Map(world.facts.map((fact: any) => [fact.id, fact]));
const turns = world.sessions.flatMap((session: any) => session.turns);
const tasks = turns
    .filter((turn: any) => turn.probe)
    .map((turn: any) => {
        const fact: any = facts.get(turn.probe.factId);
        return {
            prompt: turn.user,
            query: turn.user.includes(fact.subject) ? fact.subject : turn.user,
            required: fact.kind === "abstain" ? null : fact.answer,
            replaced: fact.stale ? [fact.stale] : [],
        };
    });
const captures = turns
    .filter((turn: any) => turn.kind === "fact")
    .map((turn: any) => ({ category: "PROJECT_RULES", quote: turn.user }));
console.error(`h487: ${tasks.length} probes and ${captures.length} fact turns told to the scripted model`);
process.exit(await main(argv, { upstream: scriptedModel({ abstain: "UNKNOWN", tasks, captures }) }));
