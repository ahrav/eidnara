// Seat h431: one row for each different answer of each recorded case: what the answer says of each source, how many
// results of each source it holds, and what the gateway's log line says. Requests of one case with equal rows share a row.
import { readdirSync, readFileSync } from "node:fs";
type Row = { name: string; ids: string[]; cells: string };
const rows: Row[] = [];
const freshness: Record<string, number> = {};
const byLog: Record<string, Set<string>> = {};
let finds = 0;
let refused = 0;
const order = (a: string, b: string) => a.localeCompare(b, "en", { numeric: true });
for (const file of readdirSync("cases").filter((f) => f.endsWith(".answers.json") && !f.startsWith("p-") && !f.startsWith("r-")).sort(order)) {
    const name = file.replace(".answers.json", "");
    const answers = JSON.parse(readFileSync(`cases/${file}`, "utf8"));
    const log: Record<string, any> = {};
    let version = "?";
    for (const line of readFileSync(`cases/${name}.txt`, "utf8").split("\n")) {
        if (!line.startsWith("! {")) continue;
        try {
            const entry = JSON.parse(line.slice(2));
            if (entry.request_id) log[entry.request_id] = entry;
            else if (entry.fault) log["(none)"] = entry;
            if (entry.version) version = String(entry.version);
        } catch {}
    }
    for (const raw of answers) {
        const answer = raw?.result?.structuredContent ?? raw;
        if (!answer) continue;
        if (typeof answer.version === "number") version = String(answer.version);
        if (answer.handle || answer.outcome !== undefined) continue; // a Bind, a Read or a write
        if (!Array.isArray(answer.sources) && answer.refusal === undefined) continue;
        const id = answer.request_id ?? "(none)";
        if (/^[we]\d/.test(id)) continue; // a write or an end that was refused
        const entry = log[id] ?? {};
        let cells: string;
        if (answer.refusal) {
            if (answer.refusal === "malformed_request") refused += 1;
            cells = `${version} | refused: \`${answer.refusal}\` | | \`${entry.outcome ?? ""}\`${entry.fault ? ` \`${JSON.stringify(entry.fault)}\`` : ""}${entry.cause ? ` cause \`${entry.cause}\`` : ""}`;
        } else {
            finds += 1;
            const counts: Record<string, number> = {};
            for (const result of answer.results ?? []) counts[result.source] = (counts[result.source] ?? 0) + 1;
            const reports = answer.sources.map((s: any) => {
                if (s.freshness) freshness[s.freshness] = (freshness[s.freshness] ?? 0) + 1;
                return `${s.source}: ${[s.outcome, s.gap, s.freshness].filter(Boolean).join(" ")}`;
            });
            const shape = answer.sources.map((s: any) => `${s.source}=${[s.outcome, s.gap, s.freshness].filter(Boolean).join("/")}`).sort().join("; ");
            (byLog[entry.outcome ?? "?"] ??= new Set()).add(shape);
            cells = `${version} | ${reports.join("; ")} | ${answer.sources.map((s: any) => `${counts[s.source] ?? 0} ${s.source}`).join(", ")} | \`${entry.outcome ?? "?"}\``;
        }
        const last = rows[rows.length - 1];
        if (last && last.name === name && last.cells === cells) last.ids.push(id);
        else rows.push({ name, ids: [id], cells });
    }
}
console.log("| case | request | version | the answer's reports | results | the log line |\n| --- | --- | --- | --- | --- | --- |");
for (const row of rows) {
    const ids = row.ids.length > 3 ? `${row.ids[0]} … ${row.ids[row.ids.length - 1]} (${row.ids.length})` : row.ids.join(", ");
    console.log(`| ${row.name} | ${ids} | ${row.cells} |`);
}
console.log(`\nFinds answered with reports: ${finds}. Finds refused with \`malformed_request\`: ${refused}. Freshness words in the reports: ${JSON.stringify(freshness)}.`);
console.log("\nThe log's one word, and the different answers it stood for:");
for (const [word, shapes] of Object.entries(byLog)) {
    console.log(`- \`${word}\` (${shapes.size}):`);
    for (const shape of [...shapes].sort()) console.log(`  - ${shape}`);
}
