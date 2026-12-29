// What a request still carries of memory while memory is off: bun probe3.ts <lane> <label>...   (seat h252)
import { readFileSync } from "node:fs";
const [lane, ...labels] = process.argv.slice(2);
for (const label of labels) {
    const recs = readFileSync(`/data/tsw/tmp/h252.y1G6YZ/peer-${lane}/logs/${label}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
    const conv = recs.filter((x) => x.caller === "conversation");
    const whole = conv.filter((x) => x.body);
    const r = whole.at(-1);
    if (!r) { console.log(label, "no whole request"); continue; }
    const system = (r.body?.system ?? []).map((b: any) => b.text ?? "").join("\n");
    const tools = (r.body?.toolConfig?.tools ?? []) as Array<{ toolSpec?: { name?: string; description?: string } }>;
    const size = (n: string) => { const t = tools.find((x) => x.toolSpec?.name === n); return t ? JSON.stringify(t).length : 0; };
    const at = system.indexOf("## Eidnara");
    const section = at >= 0 ? system.slice(at) : "";
    const memoryLines = section.split("\n").filter((l) => /eidnara_memory|eidnara_search|memory that persists|project-memory/.test(l));
    console.log(`${label}: conversation requests ${conv.length} (whole in the log: ${whole.length}); in the last whole one (${r.bytes} bytes): tool eidnara_memory ${size("eidnara_memory")} bytes, eidnara_search ${size("eidnara_search")} bytes, eidnara_note ${size("eidnara_note")}, eidnara_reduce ${size("eidnara_reduce")}; system ${system.length} chars, of which the section "## Eidnara" ${section.length} chars with ${memoryLines.length} lines that name memory; requests with the tool eidnara_memory listed: ${conv.filter((x) => (x.body?.toolConfig?.tools ?? x.cut?.tools ?? []).some((t: any) => (t.toolSpec?.name ?? t) === "eidnara_memory")).length}; with guidance naming eidnara_memory: ${whole.filter((x) => (x.body?.system ?? []).some((b: any) => String(b.text).includes("eidnara_memory"))).length} of ${whole.length} whole`);
    if (process.env.SHOW) for (const l of memoryLines.slice(0, 8)) console.log("    |", l.slice(0, 420));
    if (process.env.SHOW) console.log("    tool description:", JSON.stringify(tools.find((x) => x.toolSpec?.name === "eidnara_memory")?.toolSpec?.description ?? "").slice(0, 700));
}
