// Seat h235: where the made-up words stand in the requests that the scripted model received.
// bun reqscan.ts <peer dir> <label>... ; one line a caller and place, with the words and the count of requests.
import { existsSync, readFileSync } from "node:fs";
const [dir, ...labels] = process.argv.slice(2);
const WORD = /vexorquint[a-z]*|zimbrakontrol/gi;
type Block = { text?: string; toolUse?: { name: string; input: unknown }; toolResult?: { content?: Array<{ text?: string; json?: unknown }> } };
const words = (text: string): string[] => [...new Set([...text.matchAll(WORD)].map((m) => m[0].toLowerCase()))];
for (const label of labels) {
    const file = `${dir}/logs/${label}.jsonl`;
    if (!existsSync(file)) {
        console.log(`# ${label}: no log`);
        continue;
    }
    const seen = new Map<string, { requests: Set<number>; words: Set<string>; first: string }>();
    const callers = new Map<string, number>();
    let n = 0;
    for (const line of readFileSync(file, "utf8").split("\n")) {
        if (!line) continue;
        n += 1;
        const r = JSON.parse(line) as { at: string; caller: string; body?: { system?: Array<{ text?: string }>; messages?: Array<{ role: string; content?: Block[] }> } };
        callers.set(r.caller, (callers.get(r.caller) ?? 0) + 1);
        const put = (place: string, text: string): void => {
            const found = words(text);
            if (found.length === 0) return;
            const key = `${r.caller} | ${place}`;
            const at = seen.get(key) ?? { requests: new Set<number>(), words: new Set<string>(), first: `${r.at.slice(11, 19)} #${n}` };
            at.requests.add(n);
            for (const w of found) at.words.add(w);
            seen.set(key, at);
        };
        put("system", (r.body?.system ?? []).map((b) => b.text ?? "").join("\n"));
        for (const m of r.body?.messages ?? [])
            for (const b of m.content ?? []) {
                if (typeof b.text === "string") {
                    const marks = [...new Set([...b.text.matchAll(/<\/?(project-memory|session-history|history_segment|compacted-history|summary|new_messages|existing_memories|eidnara-search-hint|system-reminder|pool)\b|SUMMARY-H235|"existing_memories"/g)].map((x) => x[0].replace(/[<>/"]/g, "")))].join("+");
                    put(`${m.role} text${marks ? ` [${marks}]` : ""}`, b.text);
                }
                if (b.toolUse) put(`${m.role} toolUse ${b.toolUse.name} (arguments)`, JSON.stringify(b.toolUse.input));
                if (b.toolResult) put(`${m.role} toolResult`, (b.toolResult.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n"));
            }
    }
    console.log(`# ${label}: ${n} requests; ${[...callers.entries()].map(([c, k]) => `${c}=${k}`).join(" ")}`);
    for (const [key, at] of [...seen.entries()].sort(([a], [b]) => a.localeCompare(b))) console.log(`${key}\trequests=${at.requests.size} first=${at.first}\t${[...at.words].sort().join(",")}`);
}
