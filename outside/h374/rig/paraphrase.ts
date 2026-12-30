// The repository's own paraphrase set against the hook's selection (seat h374):
//   bun paraphrase.ts seed     hands the set's memories in as typed parts through the contract's `capture` and works
//                              each piece with an output that quotes every source whole as the user's
//   bun paraphrase.ts ask <n>  for each question of the set: one Find whose query is the question, limit <n>, and the
//                              place of the memory that answers it among the results that a Read gives content for
// The set is read out of packages/e2e-tests/tests/fixture-production-search.test.ts (MEMORIES and QUESTIONS), so it is
// the product's own. The project is a directory of its own (proj3), bound as an existing project under versions 1 and
// 2 and the principal `me`. No harness and no model take part: this measures the Find that the hook's selection makes.
import { readFileSync } from "node:fs";
import { Gateway } from "./gw.ts";

const S = "/data/tsw/tmp/h374.zWOxLu";
const hostBin = process.env.HOSTBIN ?? `${S}/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const source = readFileSync("/data/tsw/checkout/packages/e2e-tests/tests/fixture-production-search.test.ts", "utf8");
const literal = (name: string): string => {
    const from = source.indexOf(`const ${name}`);
    const open = source.indexOf("= [", from) + 2;
    const close = source.indexOf("\n];", open) + 2;
    return source.slice(open, close);
};
// The two array literals of the test file, evaluated as they stand.
const MEMORIES = new Function(`return ${literal("MEMORIES")}`)() as string[];
const QUESTIONS = new Function(`return ${literal("QUESTIONS")}`)() as Array<[string, number]>;
const bind = { workspace: "ws-h374-set", principal: "me", hostSession: "paraphrase-set", directory: `${S}/proj3`, versions: [1, 2] };

if (process.argv[2] === "seed") {
    const gw = new Gateway(hostBin, process.env);
    await gw.bind({ ...bind, operations: ["find", "read", "capture", "infer"] });
    let pieces = 0;
    let stored = 0;
    for (let at = 0; at < MEMORIES.length; at += 16) {
        const parts = MEMORIES.slice(at, at + 16).map((text, i) => ({ id: `set-${at + i}`, by: "user", text }));
        const offered = await gw.offer(parts);
        if (offered.outcome !== "accepted") throw new Error(`offer: ${JSON.stringify(offered)}`);
        for (;;) {
            const work = await gw.work();
            if (work.outcome !== "work") break;
            const messages = (JSON.parse(String(work.prompt)) as { messages: Array<{ id: string; role: string; text: string }> }).messages;
            const decisions = messages.map((m) => ({ message_id: m.id, memories: [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] }));
            const result = await gw.result(String(work.work_id), JSON.stringify({ version: 1, decisions }));
            pieces++;
            stored += messages.length;
            if (result.outcome !== "taken") throw new Error(`result: ${JSON.stringify(result)}`);
        }
    }
    console.log(`SEEDED memories=${MEMORIES.length} questions=${QUESTIONS.length} pieces=${pieces} sources_worked=${stored}`);
    await gw.close();
} else {
    const limit = Number(process.argv[3] ?? 8);
    const gw = new Gateway(hostBin, process.env);
    await gw.bind({ ...bind, operations: ["find", "read"] });
    let hits = 0;
    let results = 0;
    for (const [question, target] of QUESTIONS) {
        const found = await gw.find(question, limit);
        const list = (found.results as Array<{ key: string; revision: number }> | undefined) ?? [];
        results += list.length;
        let place = 0;
        for (let i = 0; i < list.length && place === 0; i++) {
            const read = await gw.read((list[i] as { key: string }).key, (list[i] as { revision: number }).revision);
            const text = `${(read.content as { summary?: string } | undefined)?.summary ?? ""}\n${(read.content as { rationale?: string } | undefined)?.rationale ?? ""}`;
            if (text.includes((MEMORIES[target] as string).slice(0, 60))) place = i + 1;
        }
        if (place > 0) hits++;
        console.log(`${place > 0 ? `place ${place}` : "absent "} of ${list.length} results | ${question}`);
    }
    console.log(`ASKED limit=${limit} questions=${QUESTIONS.length} answered_by_the_selection=${hits} mean_results=${(results / QUESTIONS.length).toFixed(1)}`);
    await gw.close();
}
