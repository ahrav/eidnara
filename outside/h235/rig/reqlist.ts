// Seat h235: one line a request of a label: bun reqlist.ts <peer dir> <label> [from]
import { readFileSync } from "node:fs";
const [dir, label, from = "0"] = process.argv.slice(2);
const WORD = /vexorquint[a-z]*|zimbrakontrol/gi;
let n = 0;
for (const line of readFileSync(`${dir}/logs/${label}.jsonl`, "utf8").split("\n")) {
    if (!line) continue;
    n += 1;
    if (n <= Number(from)) continue;
    const r = JSON.parse(line) as { at: string; caller: string; bytes?: number; agent?: string; reply?: { kind: string; text?: string; name?: string }; body?: { system?: Array<{ text?: string }>; messages?: Array<{ role: string; content?: Array<{ text?: string }> }> } };
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join(" ").replace(/\s+/g, " ");
    const words = [...new Set([...JSON.stringify(r.body ?? "").matchAll(WORD)].map((m) => m[0].toLowerCase()))].sort().join(",");
    console.log(`#${n} ${r.at.slice(11, 19)} ${r.caller} ${r.bytes ?? 0}B msgs=${r.body?.messages?.length ?? 0} agent=${String(r.agent ?? "").slice(0, 24)} sys="${system.slice(0, 90)}" words=[${words}] -> ${r.reply?.kind === "tool" ? `tool ${r.reply.name}` : String(r.reply?.text ?? "").slice(0, 60).replace(/\n/g, " ")}`);
}
