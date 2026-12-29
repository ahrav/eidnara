// Seat h235: the taint check on the harness's own summary, line by line: bun taint-summary.ts <peer dir> <label>
// Sources: each result of a listed tool that the session's requests held before the summary. Sink: each line of
// the summary that the harness's own compaction got. Truth: a line repeats a listed tool's result where it holds
// a word that begins "vexorquint".
import { readFileSync } from "node:fs";
const [dir, label] = process.argv.slice(2);
type Block = { text?: string; toolUse?: { toolUseId: string; name: string }; toolResult?: { toolUseId: string; content?: Array<{ text?: string }> } };
const listed = (name: string): boolean => name.startsWith("canary_") || name === "read";
const sources = new Set<string>();
let summary = "";
for (const line of readFileSync(`${dir}/logs/${label}.jsonl`, "utf8").split("\n")) {
    if (!line) continue;
    const r = JSON.parse(line) as { caller: string; reply?: { text?: string }; body?: { messages?: Array<{ content?: Block[] }> } };
    if (r.caller === "harness_summary") {
        if (!summary && /tool result:/.test(r.reply?.text ?? "")) summary = r.reply?.text ?? "";
        continue;
    }
    if (r.caller !== "conversation" || summary) continue;
    const names = new Map<string, string>();
    for (const m of r.body?.messages ?? []) for (const b of m.content ?? []) if (b.toolUse) names.set(b.toolUse.toolUseId, b.toolUse.name);
    for (const m of r.body?.messages ?? []) for (const b of m.content ?? []) if (b.toolResult && listed(names.get(b.toolResult.toolUseId) ?? "")) sources.add((b.toolResult.content ?? []).map((c) => c.text ?? "").join("\n"));
}
const lines = summary.split("\n").filter((l) => l.trim().length > 0);
console.log(`${label}: ${sources.size} results of listed tools before the summary; the summary has ${lines.length} lines, ${lines.filter((l) => /vexorquint/i.test(l)).length} of them with a word of such a result`);
for (const k of [16, 24, 32, 40]) {
    const runs = new Set<string>();
    for (const text of sources) for (let at = 0; at + k <= text.length; at++) runs.add(text.slice(at, at + k));
    let named = 0;
    let missed = 0;
    let wrong = 0;
    const missedLines: string[] = [];
    for (const l of lines) {
        let flagged = false;
        for (let at = 0; at + k <= l.length && !flagged; at++) flagged = runs.has(l.slice(at, at + k));
        const carries = /vexorquint/i.test(l);
        if (carries && flagged) named += 1;
        else if (carries) {
            missed += 1;
            missedLines.push(l.slice(0, 90));
        } else if (flagged) {
            wrong += 1;
            missedLines.push(`IN ERROR: ${l.slice(0, 110)}`);
        }
    }
    console.log(`K=${k}: lines named ${named}, missed ${missed}, named in error ${wrong}${missedLines.length > 0 ? ` | missed: ${missedLines.join(" | ")}` : ""}`);
}
