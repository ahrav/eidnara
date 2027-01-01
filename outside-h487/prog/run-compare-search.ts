// Seat h487 (outside, use, usability). As run-compare.ts, with a scripted model that searches first: where the
// request of a task offers `eidnara_search` and the task's turn holds no call of it yet, the model asks the search
// for the task's subject, and answers behind the result as the repository's scripted model does.
//
// usage: H487_TRUTH=<truth.json> bun run-compare-search.ts <checkout> <the arguments of eval:compare>
import { readFileSync } from "node:fs";
import { join } from "node:path";

const [checkout = "", ...argv] = process.argv.slice(2);
const e2e = join(checkout, "packages/e2e-tests");
const { main } = await import(join(e2e, "scripts/eval-compare.ts"));
const { scriptedModel } = await import(join(e2e, "src/ab-eval/scripted-model.ts"));
const { classify, promptAt, turnExchanges, toolUseEvents } = await import(join(e2e, "src/ab-eval/gateway.ts"));
const truth = JSON.parse(readFileSync(process.env.H487_TRUTH ?? "", "utf8"));
const answering = scriptedModel(truth);
const SEARCH = "eidnara_search";

async function* asking(query: string, id: string) {
    for (const [type, member] of toolUseEvents(id, SEARCH, { query })) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}

const upstream = (command: any, sent: any) => {
    const body = { ...command.input };
    const messages = body.messages ?? [];
    if (classify(body) !== "main") return answering(command, sent);
    // The task that was typed last, and where its turn begins.
    const typed = truth.tasks
        .map((task: any) => ({ task, at: promptAt(messages, task.prompt) }))
        .filter(({ at }: any) => at >= 0)
        .sort((a: any, b: any) => b.at - a.at)[0];
    const offers = (body.toolConfig?.tools ?? []).some(({ toolSpec }: any) => toolSpec?.name === SEARCH);
    const used = typed && turnExchanges(messages, typed.at).some(({ name }: any) => name === SEARCH);
    if (!typed || !offers || used) return answering(command, sent);
    return Promise.resolve({ stream: asking(typed.task.query, `tooluse_h487_${messages.length}`) });
};
process.exit(await main(argv, { upstream }));
