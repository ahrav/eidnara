// Seat h505: two statements of one subject handed in by one `offer`, the earlier one as its first part, and the one
// piece of work that the provider makes of them answered with one output. What the two records' places are.
// No model is called.
//
//   bun capture-together.ts <eidnara-host> <root> <workspace> <out-file>
import { writeFileSync } from "node:fs";
import { Gateway } from "./gateway";

const [program, root, workspace, outFile] = process.argv.slice(2);
const gateway = new Gateway(program, root);
await gateway.bind({
    versions: [2],
    workspace,
    principal: "p-1",
    host_session: "h505-together",
    sources: ["memory"],
    operations: ["find", "read", "capture", "infer"],
});
const lines: string[] = [];
const keep = (answered: { sent: string; line: string }, cut = 900) => {
    lines.push(`> ${answered.sent.slice(0, cut)}`, `< ${answered.line.slice(0, cut)}`);
};
const parts = [
    { id: "stated", by: "user", text: "Set the billing service port to 61410." },
    { id: "restated", by: "user", text: "Set the billing service port to 16101." },
];
keep(await gateway.send("capture", { deadline_ms: 5000, offer: { parts } }));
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
    lines.push(`# piece ${pieces} holds ${prompt.messages.length} messages: ${JSON.stringify(prompt.messages)}`);
    const decisions = prompt.messages.map((message) => ({
        message_id: message.id,
        memories: [{ category: "CONFIG_VALUES", content: message.text, quote: message.text, speaker: "user" }],
    }));
    keep(await gateway.send("capture", { deadline_ms: 5000, result: { work_id: work.body.work_id, output: JSON.stringify({ version: 1, decisions }) } }));
}
const found = await gateway.send("find", { query: "billing service port", sources: ["memory"], limit: 4, deadline_ms: 5000 });
keep(found, 1500);
for (const result of found.body.results ?? []) {
    keep(await gateway.send("read", { source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 }));
}
await gateway.close();
writeFileSync(outFile, `${lines.join("\n")}\n`);
console.log(lines.join("\n"));
