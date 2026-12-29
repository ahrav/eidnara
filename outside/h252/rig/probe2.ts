// The requests of a session in order: bun probe2.ts <lane> <label> [max]
import { readFileSync } from "node:fs";
const [lane, label, max = "8"] = process.argv.slice(2);
const recs = readFileSync(`/data/tsw/tmp/h252.y1G6YZ/peer-${lane}/logs/${label}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
for (const r of recs.slice(0, Number(max))) {
    const system = (r.body?.system ?? []).map((b: any) => b.text ?? "").join("\n");
    const msgs = (r.body?.messages ?? []).map((m: any) => `${m.role}:${(m.content ?? []).map((b: any) => (b.text ?? (b.toolUse ? "[toolUse]" : b.toolResult ? "[toolResult]" : ""))).join("|").slice(0, 60)}`);
    console.log(r.at.slice(11, 23), r.caller, r.bytes ?? "", String(r.agent ?? "").slice(0, 28), "| sys", system.length, "eidnara-guidance", /## Eidnara|eidnara_memory/.test(system), "| tools", (r.body?.toolConfig?.tools ?? []).length, "| msgs", JSON.stringify(msgs).slice(0, 260), "| reply", JSON.stringify(r.reply ?? "").slice(0, 80));
}
