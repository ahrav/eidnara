// run-l.ts: two more parts through the gateway's `capture` for mirel in the mapped project (host2.sh): a sentence that
// passes on another's words, and a part of the assistant. Their keys are printed for `show` in Pi.
import { Gateway, sleep } from "./gw";
const OPS = ["find", "read", "write", "capture", "infer"];
const mapped = { workspace: "ws-roads", directory: "/data/tsw/tmp/h699.wuYfzp/proj2", existing_project: true };
const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-m", operations: OPS, ...mapped });
await mirel.capture({ offer: { parts: [
    { id: "p7", by: "user", text: "Tovik wrote in the chat: never rebase a shared branch cq10." },
    { id: "p8", by: "assistant", text: "The CI of this project runs on every push cq11." },
] } });
for (let idle = 0; idle < 6; ) {
    const work = await mirel.capture({ work: {} }, true);
    if (work.outcome !== "work") { idle += 1; await sleep(300); continue; }
    idle = 0;
    const { messages } = JSON.parse(work.prompt) as { messages: { id: string; role: string; text: string }[] };
    const decisions = messages.map(({ id, role, text }) => ({ message_id: id, memories: [{ category: "PROJECT_RULES", content: text, quote: text, ...(role === "user" ? { speaker: "other", lifetime: "lasting" } : {}) }] }));
    await mirel.capture({ result: { work_id: work.work_id, output: JSON.stringify({ version: 1, decisions }) } });
}
for (const token of ["cq10", "cq11"]) {
    const found = await mirel.find(token);
    console.log(`KEY ${token} ${found.results?.[0]?.key}`);
}
await mirel.close();
