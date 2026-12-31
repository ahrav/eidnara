// h415 rig: every kind of request the scripted model received: caller, tool count, start of the system prompt, count.
import { readFileSync } from "node:fs";
const counts = new Map<string, number>();
for (const line of readFileSync(process.argv[2] as string, "utf8").split("\n")) {
    if (!line.trim()) continue;
    let rec: { caller?: string; isTitle?: boolean; tools?: string[]; body?: string };
    try { rec = JSON.parse(line); } catch { continue; }
    let system = "";
    try {
        const body = JSON.parse(rec.body ?? "{}") as { system?: Array<{ text?: string }> };
        system = (body.system ?? []).map((s) => s.text ?? "").join(" ").replace(/\s+/g, " ").slice(0, 90);
    } catch {}
    const key = `${rec.caller}${rec.isTitle ? "(title)" : ""} tools=${(rec.tools ?? []).length} | ${system}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
}
for (const [key, n] of [...counts.entries()].sort()) console.log(`${n} x ${key}`);
