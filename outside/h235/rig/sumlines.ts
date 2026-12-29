// Seat h235: what the History Summarizer was shown of each tool result: bun sumlines.ts <peer dir> <label>...
import { existsSync, readFileSync } from "node:fs";
const [dir, ...labels] = process.argv.slice(2);
const seen = new Set<string>();
for (const label of labels) {
    const file = `${dir}/logs/${label}.jsonl`;
    if (!existsSync(file)) continue;
    let n = 0;
    for (const line of readFileSync(file, "utf8").split("\n")) {
        if (!line) continue;
        n += 1;
        const r = JSON.parse(line) as { caller: string; body?: { messages?: Array<{ content?: Array<{ text?: string }> }> } };
        if (r.caller !== "history_summarizer") continue;
        const text = (r.body?.messages ?? []).flatMap((m) => (m.content ?? []).map((b) => b.text ?? "")).join("\n");
        const open = text.indexOf("<new_messages>");
        const close = text.indexOf("</new_messages>", open);
        for (const l of text.slice(open, close).split("\n")) {
            if (!/TC: |bytes=/.test(l)) continue;
            const short = l.length > 330 ? `${l.slice(0, 330)} [cut of ${l.length}]` : l;
            if (seen.has(short)) continue;
            seen.add(short);
            console.log(`${label} #${n}: ${short}`);
        }
    }
}
