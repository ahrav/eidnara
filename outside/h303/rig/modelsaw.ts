// Seat h303: what Eidnara's own model calls were sent of the marked sentences, by cell. bun modelsaw.ts <person>
// For the reading for memory: the made-up words in `existing_memories` and in `messages`; for every other caller: in the whole body.
import { readdirSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h303.0aRkP9";
const person = process.argv[2] as string;
const dir = `${S}/peer-${person}/logs`;
const short = (set: Set<string>): string => [...set].map((m) => m.slice(3, 5)).sort().join(",") || "-";
const marks = (t: string): string[] => t.match(/qvx\d\dzed/g) ?? [];
const files = readdirSync(dir).filter((f) => f.endsWith(".jsonl")).map((f) => ({ f, first: (JSON.parse(readFileSync(`${dir}/${f}`, "utf8").split("\n")[0] as string) as { at: string }).at })).sort((a, b) => a.first.localeCompare(b.first));
for (const { f, first } of files) {
    const by = new Map<string, { calls: number; existing: Set<string>; messages: Set<string>; body: Set<string> }>();
    for (const line of readFileSync(`${dir}/${f}`, "utf8").split("\n").filter(Boolean)) {
        const r = JSON.parse(line) as { caller: string; body?: { messages?: Array<{ role: string; content?: Array<{ text?: string }> }> }; cut?: { lastUser?: string } };
        if (r.caller === "conversation" || r.caller === "title" || r.caller === "late-answer") continue;
        const row = by.get(r.caller) ?? { calls: 0, existing: new Set<string>(), messages: new Set<string>(), body: new Set<string>() };
        row.calls++;
        const whole = JSON.stringify(r.body ?? r.cut ?? {});
        for (const m of marks(whole)) row.body.add(m);
        if (r.caller.startsWith("memory_capture")) {
            const lastUser = r.body ? [...(r.body.messages ?? [])].reverse().find((m) => m.role === "user")?.content?.map((c) => c.text ?? "").join("\n") ?? "" : r.cut?.lastUser ?? "";
            try {
                const parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{"))) as { messages?: unknown; existing_memories?: unknown };
                for (const m of marks(JSON.stringify(parsed.existing_memories ?? []))) row.existing.add(m);
                for (const m of marks(JSON.stringify(parsed.messages ?? []))) row.messages.add(m);
            } catch {
                /* a cut prompt: the whole body's count stands */
            }
        }
        by.set(r.caller, row);
    }
    for (const [caller, row] of by) console.log(`${first.slice(11, 19)} ${f.replace(".jsonl", "").padEnd(20)} ${caller.padEnd(22)} calls ${String(row.calls).padStart(3)} | ${caller.startsWith("memory_capture") ? `existing: ${short(row.existing)} | messages: ${short(row.messages)}` : `body: ${short(row.body)}`}`);
}
