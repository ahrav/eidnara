// h415 rig: the harness's own requests of one person from a line of the peer's log on, in order:
// the time, the start of the last user text, and for each text whether the request's body holds it.
// usage: bun reqtrace.ts PEER.jsonl FROMLINE PERSONDIR TEXT...
import { readFileSync } from "node:fs";
const [file, from, dir, ...texts] = process.argv.slice(2) as string[];
const lines = readFileSync(file as string, "utf8").split("\n").slice(Number(from));
let i = 0;
for (const line of lines) {
    if (!line.includes(dir as string)) continue;
    let rec: { at?: string; caller?: string; isTitle?: boolean; body?: string };
    try { rec = JSON.parse(line); } catch { continue; }
    if (rec.caller !== "conversation" || rec.isTitle) continue;
    const body = rec.body ?? "";
    let last = "";
    try {
        const parsed = JSON.parse(body) as { messages?: Array<{ role?: string; content?: Array<{ text?: string; toolResult?: unknown }> }> };
        const m = (parsed.messages ?? []).at(-1);
        last = (m?.content ?? []).map((c) => c.text ?? (c.toolResult ? "<tool result>" : "")).join(" ").replace(/\s+/g, " ").slice(0, 70);
    } catch {}
    const marks = texts.map((t) => `${t}:${body.split(t).length - 1}`).join(" ");
    console.log(`${String(++i).padStart(3)} ${rec.at?.slice(11, 19)} ${marks} | ${last}`);
}
