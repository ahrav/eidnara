// Seat h197: names the kind behind each result of the agent's search, in the order the queries were asked.
//   bun analyze-search.ts <kernel.sqlite> <kinds.json> <finds.json> <tool-results.jsonl> [first line, from 0]
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const [kernel, kindsFile, findsFile, toolFile, from = "0"] = process.argv.slice(2) as string[];
const kinds = JSON.parse(readFileSync(kindsFile as string, "utf8")) as { id: string; text: string; quote?: string; correction?: { text: string } }[];
const finds = JSON.parse(readFileSync(findsFile as string, "utf8")) as { label: string; find: { query: string } }[];
const db = new Database(kernel as string, { readonly: true });
const rows = db.query("select object_id, cast(decision_payload as text) as payload from decisions where object_id like 'mem_%'").all() as { object_id: string; payload: string }[];
const strip = (s: string): string => s.replace(/^(User stated|Relayed text)[^:]*: /, "");
const kindOf = new Map<string, string>();
for (const row of rows) {
    let summary = "";
    try {
        summary = strip(JSON.parse(row.payload).summary ?? "");
    } catch {
        continue;
    }
    for (const k of kinds) {
        const texts = [k.quote ?? k.text, (k.quote ?? k.text).replaceAll("\t", "    "), k.text];
        if (texts.includes(summary)) kindOf.set(row.object_id, k.id);
        if (k.correction && summary === k.correction.text) kindOf.set(row.object_id, `${k.id}+corr`);
    }
}
const lines = readFileSync(toolFile as string, "utf8").split("\n").filter(Boolean).slice(Number(from));
finds.forEach((f, i) => {
    const line = lines[i];
    if (line === undefined) return console.log([f.label, JSON.stringify(f.find.query), "NO TOOL RESULT"].join("\t"));
    const text: string = JSON.stringify(JSON.parse(line).results);
    const ids = [...text.matchAll(/\] \[(?:memory|anti_memory)\][^\n]*? id=(mem_[0-9a-f]{32})/g)].map((m) => m[1] as string);
    const found = ids.map((id) => kindOf.get(id) ?? id);
    const own = f.label.split(":")[0] as string;
    const hit = found.some((x) => x === own);
    const head = /(Found \d+ results? for|No results found for|Error[^\\"]{0,80})/.exec(text)?.[1] ?? text.slice(0, 80);
    const route = text.includes("legacy snapshot scan") ? "legacy-scan" : "fused?";
    console.log([f.label, JSON.stringify(f.find.query), route, head, hit ? "FOUND" : "missed", found.join(" ") || "-"].join("\t"));
});
