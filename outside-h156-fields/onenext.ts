// One typed statement's capture and its extraction work, timed, on a build that prints the kernel's phases.
import { now, open } from "./lib";
const s = await open("pi", `h156-onenext-${Date.now()}`);
await s.call({ method: "memory.capture", messages: [{ id: `onenext-${Date.now()}`, role: "user", text: `The glossary of this project always carries the tag zu${Date.now()}.` }] });
const t0 = now();
const work = await s.call({ method: "memory.capture.next" });
console.log("next", work.state, (now() - t0).toFixed(1), "ms");
const sources = JSON.parse(work.prompt);
const output = JSON.stringify({ version: 1, decisions: sources.messages.map((m: any) => ({ message_id: m.id, memories: [{ category: "PROJECT_RULES", content: m.text, quote: m.text, lifetime: "lasting", speaker: "user" }] })) });
const t1 = now();
const done = await s.call({ method: "memory.capture.submit", lease: work.lease, model: work.model, output });
console.log("submit", done.state, (now() - t1).toFixed(1), "ms");
await s.close();
process.exit(0);
