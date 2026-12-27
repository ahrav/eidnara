// Does the kernel's tip move in an ordinary turn? known_as_of of the pass's memory read, across two passes of a
// session, a capture of a message whose extraction holds no memory, and a third pass.
import { firstPass, open } from "./lib";
const s = await open("pi", `h156-tip-${Date.now()}`);
const tip = async (tag: string) => {
    const r = await s.call(firstPass(s, "Please list the open tasks of this week.", tag));
    return `${r.action} known_as_of=${r.project_memory?.known_as_of} revision=${r.project_memory?.revision}`;
};
console.log("pass 1:", await tip("a"));
console.log("pass 2:", await tip("b"));
const accepted = await s.call({ method: "memory.capture", messages: [
    { id: `tip-${Date.now()}`, role: "user", text: "Please list the open tasks of this week." },
    { id: `tip-a-${Date.now()}`, role: "assistant", text: "There are three open tasks this week." },
] });
console.log("capture:", JSON.stringify(accepted).slice(0, 200));
for (;;) {
    const next = await s.call({ method: "memory.capture.next" });
    if (next.state !== "work") { console.log("next:", next.state); break; }
    const sources = JSON.parse(next.prompt).messages;
    const output = JSON.stringify({ version: 1, decisions: sources.map((m: any) => ({ message_id: m.id, memories: [] })) });
    const done = await s.call({ method: "memory.capture.submit", lease: next.lease, model: next.model, output });
    console.log("submit with no memory:", JSON.stringify(done));
}
console.log("pass 3:", await tip("c"));
await s.close();
process.exit(0);
