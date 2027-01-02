// A side run: can the correction itself take the agent's quote along? The extractor's `also_replaces` is the one
// member by which a correction names "an assistant's restatement" of the old value. Here the scripted model names
// the quote's entry under it, whatever `can_replace` says of it. usage: bun also.ts
import { randomBytes } from "node:crypto";
import { Gateway, sleep } from "./gw.ts";

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const S = "Staging deploys of the atlas service always wait for the wimblefrod check.";
const C = "Correction: staging deploys of the atlas service now wait for the second-stage yarrowmill check.";
const gw = new Gateway("a", `${R}/records/also.jsonl`);
await gw.bind("ws-also", "ana", "s1", ["find", "read", "write", "capture", "infer"]);
async function piece(id: string, text: string, output: (prompt: any) => any): Promise<void> {
    console.log("offer:", JSON.stringify(await gw.call("capture", { offer: { parts: [{ id, by: "user", text }] } })));
    for (let asked = 0; asked < 60; asked++) {
        const work = await gw.call("capture", { work: {} });
        if (work.outcome === "work") {
            const prompt = JSON.parse(work.prompt);
            console.log("existing_memories:", JSON.stringify(prompt.existing_memories));
            const answer = output(prompt);
            console.log("scripted output:", JSON.stringify(answer));
            console.log("result:", JSON.stringify(await gw.call("capture", { result: { work_id: work.work_id, output: JSON.stringify(answer) } })));
            return;
        }
        await sleep(500);
    }
}
const memory = (text: string) => ({ category: "PROJECT_RULES", content: text, quote: text, lifetime: "lasting", speaker: "user" });
await piece("a1", S, (prompt) => ({ version: 1, decisions: [{ message_id: prompt.messages[0].id, memories: [memory(S)] }] }));
await sleep(1000);
const quote = await gw.call("write", { source: "memory", write_id: randomBytes(16).toString("hex"), put: { content: { category: "PROJECT_RULES", summary: `Release checklist, in the user's words: "${S}"`, rationale: "Quoted from the project's memory." } } });
console.log("put quote:", JSON.stringify(quote));
await piece("a2", C, (prompt) => {
    const old = prompt.existing_memories.find((entry: any) => entry.can_replace === true);
    const others = prompt.existing_memories.filter((entry: any) => entry !== old).map((entry: any) => entry.id);
    return { version: 1, decisions: [{ message_id: prompt.messages[0].id, memories: [{ ...memory(C), replaces: old?.id, also_replaces: others }] }] };
});
await sleep(1500);
for (const query of ["wimblefrod", "yarrowmill"]) {
    const found = await gw.call("find", { query, sources: ["memory"], limit: 8 });
    console.log(`find ${query}:`, JSON.stringify(found.results));
}
console.log("read of the quote:", JSON.stringify(await gw.call("read", { source: "memory", key: quote.key, revision: quote.revision })).slice(0, 300));
console.log("exit", await gw.close());
