// Seat h451: each run's results in a short form, for the branch: one line a Find with its question, limit, order of
// `sources` and the results by name (a memory by its seeding name, a live record by its key), and the reports where
// they are not `complete`, `current`. Run: bun compact.ts <out dir>
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";

const [out] = process.argv.slice(2);
if (!out) throw new Error("usage: bun compact.ts <out dir>");
const root = "/home/tsw/research/outside";
for (const [runs, seededFile] of [["runs", "seeded-d1.json"], ["runs-b", "seeded-b-d1.json"]] as const) {
    const seeded: { name: string; object_id: string }[] = JSON.parse(readFileSync(`${root}/${seededFile}`, "utf8"));
    const nameOf = new Map(seeded.map((row) => [row.object_id, row.name.replace(/^h451-/, "")]));
    mkdirSync(`${out}/${runs}`, { recursive: true });
    for (const file of readdirSync(`${root}/${runs}`).filter((name) => name.endsWith(".jsonl")).sort()) {
        const lines = readFileSync(`${root}/${runs}/${file}`, "utf8").split("\n").filter((line) => line.length > 0);
        const head = JSON.parse(lines[0]);
        const short: string[] = [`# ${head.run}: ${head.program.replace(/^.*\/(tip|proto)-payload\//, "$1 build, ")} ${JSON.stringify(head.env)} bound at version ${head.bound.version}; page ${head.page}`];
        for (const text of lines.slice(1)) {
            const line = JSON.parse(text);
            const results = (line.answer.results as any[]).map((r) => (r.source === "memory" ? `m:${nameOf.get(r.key) ?? r.key}` : `h:${r.key.replace(/^pr\//, "")}`));
            const odd = (line.answer.sources as any[]).filter((r) => r.outcome !== "complete" || r.freshness !== "current");
            short.push(`${line.q} ${line.limit} ${line.order} ${line.sent} | ${results.join(" ")}${odd.length > 0 ? ` | ${JSON.stringify(odd)}` : ""}`);
        }
        writeFileSync(`${out}/${runs}/${file.replace(/\.jsonl$/, ".txt.gz")}`, Bun.gzipSync(Buffer.from(`${short.join("\n")}\n`)));
    }
}
