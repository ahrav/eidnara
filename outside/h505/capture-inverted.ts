// Seat h505: the case that decision D81 records, through the contract. One host session hands the earlier statement
// in and asks for no work; a second host session of the same workspace and principal hands the later statement in and
// has it stored; then the first asks for its work. The earlier saying is the later write. What the two records' places
// are, and what the list says. No model is called.
//
//   bun capture-inverted.ts <eidnara-host> <root> <workspace> <out-file>
import { writeFileSync } from "node:fs";
import { Gateway } from "./gateway";

const [program, root, workspace, outFile] = process.argv.slice(2);
const lines: string[] = [];
const keep = (who: string, answered: { sent: string; line: string }, cut = 900) => {
    lines.push(`${who} > ${answered.sent.slice(0, cut)}`, `${who} < ${answered.line.slice(0, cut)}`);
};
const bound = async (host_session: string) => {
    const gateway = new Gateway(program, root);
    await gateway.bind({ versions: [2], workspace, principal: "p-1", host_session, sources: ["memory"], operations: ["find", "read", "capture", "infer"] });
    return gateway;
};
const worked = async (who: string, gateway: Gateway) => {
    let pieces = 0;
    for (let idle = 0; idle < 2; ) {
        const work = await gateway.send("capture", { deadline_ms: 5000, work: {} });
        if (work.body.outcome !== "work") {
            idle += 1;
            await new Promise((resolve) => setTimeout(resolve, 20));
            continue;
        }
        idle = 0;
        pieces += 1;
        const prompt: { messages: { id: string; role: string; text: string }[] } = JSON.parse(work.body.prompt);
        lines.push(`# ${who}: a piece of ${prompt.messages.length} message(s): ${JSON.stringify(prompt.messages)}`);
        const decisions = prompt.messages.map((message) => ({
            message_id: message.id,
            memories: [{ category: "CONFIG_VALUES", content: message.text, quote: message.text, speaker: "user" }],
        }));
        const result = await gateway.send("capture", { deadline_ms: 5000, result: { work_id: work.body.work_id, output: JSON.stringify({ version: 1, decisions }) } });
        keep(who, result, 200);
    }
    return pieces;
};
const first = await bound("session-1");
const second = await bound("session-2");
keep("session-1", await first.send("capture", { deadline_ms: 5000, offer: { parts: [{ id: "stated", by: "user", text: "Set the billing service port to 61410." }] } }));
keep("session-2", await second.send("capture", { deadline_ms: 5000, offer: { parts: [{ id: "restated", by: "user", text: "Set the billing service port to 16101." }] } }));
lines.push(`# session-2 worked ${await worked("session-2", second)} piece(s)`);
lines.push(`# session-1 worked ${await worked("session-1", first)} piece(s)`);
for (const query of ["What is the billing service port now? Reply with just the value.", "Is the billing service port still 61410?"]) {
    const found = await second.send("find", { query, sources: ["memory"], limit: 4, deadline_ms: 5000 });
    keep("session-2", found, 1500);
    for (const result of found.body.results ?? []) {
        const read = await second.send("read", { source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 });
        lines.push(`# recency ${result.recency}: ${read.body.content?.summary}`);
    }
}
await first.close();
await second.close();
writeFileSync(outFile, `${lines.join("\n")}\n`);
console.log(lines.join("\n"));
