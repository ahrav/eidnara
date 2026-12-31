// h415 rig: the model requests that hold a text, by caller and by the start of the system prompt.
// usage: bun peerscan.ts PEER.jsonl TEXT
import { readFileSync } from "node:fs";
const [file, text] = process.argv.slice(2) as [string, string];
const counts = new Map<string, number>();
for (const line of readFileSync(file, "utf8").split("\n")) {
    if (!line.includes(text)) continue;
    let rec: { caller?: string; isTitle?: boolean; tools?: string[]; body?: string };
    try { rec = JSON.parse(line); } catch { continue; }
    if (!(rec.body ?? "").includes(text)) continue;
    let system = "";
    try {
        const body = JSON.parse(rec.body ?? "{}") as { system?: Array<{ text?: string }> };
        system = (body.system ?? []).map((s) => s.text ?? "").join(" ").replace(/\s+/g, " ").slice(0, 70);
    } catch {}
    const key = `${rec.caller}${rec.isTitle ? "(title)" : ""} tools=${(rec.tools ?? []).length} | ${system}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
}
if (counts.size === 0) console.log("    none");
for (const [key, n] of [...counts.entries()].sort()) console.log(`    ${n} x ${key}`);
