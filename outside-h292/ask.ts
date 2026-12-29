// h292: one person asks the ten questions, one Find each, through a gateway the host binds for that person.
// usage: bun run ask.ts <person> <run name> <limit> <source order: narrow|wide> [versions, as 1 or 12] [root override]
import { readFileSync, writeFileSync } from "node:fs";
import { Gateway, S } from "./gw";
import { PEOPLE, QUESTIONS, STATEMENTS } from "./world";

const [who, run, limitText, order, versionsText = "12", rootOverride] = process.argv.slice(2);
const person = PEOPLE[who];
const limit = Number(limitText);
const versions = versionsText === "1" ? [1] : [1, 2];
const root = (rootOverride as "A" | "Z" | "B" | "C" | "D" | undefined) ?? person.root;
const keys: Record<string, { object_id: string }> = JSON.parse(readFileSync(`${S}/keys-${root}.json`, "utf8"));
const idOf = new Map(Object.entries(keys).map(([id, k]) => [k.object_id, id]));
const shelfOf = new Map(STATEMENTS.map((s) => [s.id, s.shelf]));

const aliases = Object.keys(person.aliases);
const narrow = ["memory", ...aliases]; // the binding's own workspace first, then the wider shelves as the host listed them
const sources = order === "wide" ? [...narrow].reverse() : narrow;
const transcript = `${S}/runs/${run}.transcript`;
const gw = new Gateway(root, transcript);
const operations = versions.includes(2) ? ["find", "read", "reach", "end"] : ["find", "read"];
const bound = await gw.send("bind", {
    versions,
    workspace: person.workspace,
    principal: person.name,
    host_session: `h292-${run}`,
    sources: versions.includes(2) ? narrow : ["memory"],
    operations,
});
if (!bound.handle) throw new Error(`bind: ${JSON.stringify(bound)}`);
let reached: unknown = null;
if (versions.includes(2) && aliases.length > 0) {
    reached = await gw.send("reach", { sources: aliases.map((source) => ({ source, workspace: person.aliases[source] })) });
}
const rows = [];
for (const q of QUESTIONS) {
    const answer = await gw.send("find", { query: q.query, sources: versions.includes(2) ? sources : ["memory"], limit, deadline_ms: 5000 });
    const results = [];
    for (const r of answer.results ?? []) {
        const read = await gw.send("read", { source: r.source, key: r.key, revision: r.revision, deadline_ms: 5000 });
        const id = idOf.get(r.key) ?? `?${r.key}`;
        results.push({
            id,
            shelf: shelfOf.get(id) ?? "?",
            source: r.source,
            label: r.label ?? null,
            find_provenance: r.provenance ?? null,
            read_outcome: read.outcome ?? read.refusal,
            read_provenance: read.provenance ?? null,
            summary: read.content?.summary ?? null,
        });
    }
    rows.push({ question: q.id, query: q.query, reports: answer.sources, results });
}
const status = await gw.close();
writeFileSync(`${S}/runs/${run}.json`, JSON.stringify({ who, run, limit, order, versions, root, bound: { ...bound, handle: "<handle>" }, reached, sources, rows, exit: status }, null, 1));
for (const row of rows) {
    console.log(`${row.question} [${row.reports.map((r: any) => `${r.source}:${r.outcome}`).join(" ")}] ${row.results.map((r) => `${r.id}@${r.source}`).join(" ")}`);
}
