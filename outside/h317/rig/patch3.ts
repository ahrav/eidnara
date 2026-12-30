// One-time edit of the copied peer: each logged request says where the walk's marker words stand in it.
import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/peer.ts`;
let s = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => { if (!s.includes(a)) throw new Error(`not found: ${a.slice(0, 60)}`); s = s.replace(a, b); };
rep(`let calls = 0;\nfunction stream(`, `// Where the marker words of the granted records stand in a request: in the system text, and in each message by role
// and kind, with the place (the memory block, a summary, a tool's result, the assistant's text, the user's text).
const MARK = /tidemark-(?:osprey|heron|plover)/g;
function marks(body: Body): unknown {
    const count = (t: string): number => [...t.matchAll(MARK)].length;
    const where = (t: string): Record<string, number> => {
        const out: Record<string, number> = {};
        const block = [...t.matchAll(/<project-memory>[\\s\\S]*?<\\/project-memory>/g)].map((x) => x[0]).join("\\n");
        const summaries = [...t.matchAll(/SUMMARY-H317[^<]*/g)].map((x) => x[0]).join("\\n");
        if (count(block)) out.memory_block = count(block);
        if (count(summaries)) out.summary = count(summaries);
        const rest = count(t) - count(block) - count(summaries);
        if (rest) out.other = rest;
        return out;
    };
    const system = textOf(body.system as Block[] | undefined);
    const rows: unknown[] = [];
    let total = count(system);
    (body.messages ?? []).forEach((m, i) => {
        const text = textOf(m.content);
        const results = (m.content ?? []).filter((b) => b.toolResult).map((b) => JSON.stringify(b.toolResult)).join("\\n");
        const uses = (m.content ?? []).filter((b) => b.toolUse).map((b) => JSON.stringify(b.toolUse)).join("\\n");
        const n = count(text) + count(results) + count(uses);
        total += n;
        if (n > 0) rows.push({ i, role: m.role, text: where(text), toolResult: count(results) || undefined, toolUse: count(uses) || undefined, at: (text + results).slice(Math.max(0, (text + results).search(MARK) - 120), (text + results).search(MARK) + 140) });
    });
    return { total, system: where(system), messages: rows };
}

let calls = 0;
function stream(`);
rep(`reply: replyLogged, bytes: raw.length,`, `reply: replyLogged, marks: marks(body), bytes: raw.length,`);
writeFileSync(f, s);
console.log("patched");
