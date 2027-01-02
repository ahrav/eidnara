// run-m.ts: two typed sentences that a host hands in under one part id in one host session, against the contract's
// sentence on a part handed in again: "where any of the three members differs, also under an equal `id`, it is a part
// of its own". (host.sh)
import { Gateway, sleep } from "./gw";
const OPS = ["find", "read", "write", "capture", "infer"];
const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: process.argv[2] ?? "ws-h699-m", principal: "alice", host_session: "m-a", operations: OPS });
async function hand(id: string, text: string): Promise<void> {
    await alice.capture({ offer: { parts: [{ id, by: "user", text }] } });
    for (let idle = 0; idle < 8; ) {
        const work = await alice.capture({ work: {} }, true);
        if (work.outcome !== "work") { idle += 1; await sleep(300); continue; }
        idle = 0;
        console.log(`work: prompt ${work.prompt}`);
        const { messages } = JSON.parse(work.prompt) as { messages: { id: string; text: string }[] };
        const decisions = messages.map((message) => ({ message_id: message.id, memories: [{ category: "PROJECT_RULES", content: message.text, quote: message.text, speaker: "user", lifetime: "lasting" }] }));
        await alice.capture({ result: { work_id: work.work_id, output: JSON.stringify({ version: 1, decisions }) } });
    }
}
await hand("p1", "Keep the build green on main zw01.");
await alice.find("zw01");
await hand("p1", "Tag every release by hand zw02.");
await hand("p1", "Keep the build green on main zw01.");
await hand("p2", "Write the notes in plain words zw03.");
for (const token of ["zw01", "zw02", "zw03"]) {
    const found = await alice.find(token);
    for (const result of found.results ?? []) await alice.read(result.key, result.revision);
}
await alice.close();
