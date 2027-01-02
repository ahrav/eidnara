// What the tip's own means name for the same question, "where does this sentence still stand?": a Find with the
// sentence as its query, one with its made-up word alone, and one with the record's key, on each workspace that the
// prototype is given too (the source's on its root; the import under the same id and the import under another id on
// the receiving root), as ana. usage: bun baseline.ts <set> <moment>
import { readFileSync, writeFileSync } from "node:fs";
import { Gateway } from "./gw.ts";
import { R, SETS, setName } from "./sets.ts";

const set = setName(process.argv[2]);
const moment = process.argv[3];
const manifest = JSON.parse(readFileSync(`${R}/mock/manifest-${set}.json`, "utf8"));
const bindings: [string, string, string][] = [["A", SETS[set].source, `ws-${set}`], ["B", SETS[set].receiver, `ws-${set}`], ["B", SETS[set].receiver, `ws-${set}2`]];
const out: any = { set, moment, finds: [] };
for (const [label, root, workspace] of bindings) {
    const gw = new Gateway(root, `${R}/instrument/baseline-${set}-${moment}.jsonl`);
    await gw.bind(workspace, "ana", "lookback", ["find", "read"]);
    for (const rule of manifest.rules) {
        for (const [kind, query] of [["sentence", rule.sentence], ["word", rule.word], ["key", rule.key]] as [string, string][]) {
            const answer = await gw.call("find", { query, sources: ["memory"], limit: 32 });
            out.finds.push({ rule: rule.index, kind, label, workspace, report: answer.sources, named: (answer.results ?? []).map((result: any) => `${label}:row:${result.key}`) });
        }
    }
    await gw.close();
}
writeFileSync(`${R}/mock/baseline-${set}-${moment}.json`, `${JSON.stringify(out, null, 1)}\n`);
const count = (kind: string) => out.finds.filter((find: any) => find.kind === kind).reduce((sum: number, find: any) => sum + find.named.length, 0);
console.log(`baseline ${set} ${moment}: ${out.finds.length} Finds; results named: sentence ${count("sentence")}, word ${count("word")}, key ${count("key")}; reports: ${JSON.stringify([...new Set(out.finds.map((find: any) => JSON.stringify(find.report)))])}`);
