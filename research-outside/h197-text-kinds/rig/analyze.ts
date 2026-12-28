// Seat h197: names the kind behind each key of a Find log. Run with Bun.
//   bun analyze.ts <kernel.sqlite> <kinds.json> <finds.jsonl>
// Prints one line a query: label, the query, whether its own kind is among the results, and every kind found.
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const [kernel, kindsFile, findsFile] = process.argv.slice(2) as [string, string, string];
const kinds = JSON.parse(readFileSync(kindsFile, "utf8")) as { id: string; text: string; quote?: string; correction?: { text: string } }[];
const db = new Database(kernel, { readonly: true });
const rows = db.query("select object_id, cast(decision_payload as text) as payload from decisions where object_id like 'mem_%'").all() as { object_id: string; payload: string }[];
const strip = (s: string): string => s.replace(/^(User stated|Relayed text|Agent note|Model inferred)[^:]*: /, "");
const kindOf = new Map<string, string>();
for (const row of rows) {
    let summary = "";
    try {
        summary = strip(JSON.parse(row.payload).summary ?? "");
    } catch {
        continue;
    }
    for (const k of kinds) {
        const texts = [k.quote ?? k.text, (k.quote ?? k.text).replaceAll("\t", "    ")];
        if (texts.includes(summary)) kindOf.set(row.object_id, k.id);
        if (k.correction && summary === k.correction.text) kindOf.set(row.object_id, `${k.id}+corr`);
    }
    if (!kindOf.has(row.object_id)) kindOf.set(row.object_id, `?(${summary.slice(0, 24)})`);
}
for (const line of readFileSync(findsFile, "utf8").split("\n").filter(Boolean)) {
    const row = JSON.parse(line);
    if (row.label === "bind") continue;
    const own = String(row.label).split(":")[0];
    const results = (row.answer.results ?? []) as { key: string }[];
    const found = results.map((r) => kindOf.get(r.key) ?? r.key);
    const outcome = (row.answer.sources ?? []).map((s: { outcome: string }) => s.outcome).join(",") || row.answer.refusal || row.answer.outcome;
    const hit = found.some((f) => f === own || f.startsWith(own.replace(/a-.*/, "")));
    console.log([row.label, JSON.stringify(row.request.find?.query ?? ""), outcome, hit ? "FOUND" : "missed", found.join(" ") || "-"].join("\t"));
}
