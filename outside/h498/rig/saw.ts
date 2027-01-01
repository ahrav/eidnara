// Seat h498: what the scripted model was sent under one label: bun saw.ts <label> [person]
// One line a request: caller, the marks (qvxNNzed) anywhere in the request, those inside a <project-memory> block,
// and for a capture request the marks of the messages offered and of the existing memories, with the reply's memories.
import { peerRecords } from "./lib";
const [label, person = "p1"] = process.argv.slice(2) as [string, string?];
const marks = (t: string): string => [...new Set([...t.matchAll(/qvx\d\dzed/g)].map((m) => m[0]))].sort().join(",");
for (const r of peerRecords(person, label)) {
    const raw = JSON.stringify(r.body ?? r.cut ?? {});
    const blocks = [...raw.matchAll(/<project-memory>[\s\S]*?<\/project-memory>/g)].map((m) => m[0]).join("\n");
    const line: Record<string, unknown> = { at: r.at, caller: r.caller, bytes: r.bytes, anywhere: marks(raw), inBlock: marks(blocks), blocks: blocks ? 1 : 0 };
    if (r.caller === "memory_capture") {
        const lastUser = (r.body?.messages ?? []).filter((m) => m.role === "user").at(-1);
        const text = (lastUser?.content ?? []).map((b) => String((b as { text?: string }).text ?? "")).join("\n");
        try {
            const parsed = JSON.parse(text.slice(text.indexOf("{"))) as { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: unknown[] };
            line.offered = (parsed.messages ?? []).map((m) => `${m.role}:${marks(m.text) || m.text.slice(0, 30)}`);
            line.existing = marks(JSON.stringify(parsed.existing_memories ?? []));
        } catch {
            line.offered = "unparsed";
        }
        line.replyMarks = marks(r.reply?.text ?? "");
    }
    if (r.caller === "late-answer" || r.caller.startsWith("memory_capture-")) Object.assign(line, r);
    console.log(JSON.stringify(line));
}
