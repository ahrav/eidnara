// The time of one Find over the first 1 to 5 of its sources, on a data root that seedstore.ts left, for five queries.
// Usage: H366_BUILD=<tip|proto1|proto2> bun timing.ts <data-root-name> <label> > table
// The daemon of the build is started on the standing root and stopped behind the run; the root is kept.
import { BUILD, Gateway, median, startDaemon, stopDaemon } from "./lib";

const [root, label] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const all = ["memory", ...aliases];
const QUERIES: [string, string][] = [
    ["quorvane", "a word of every record of every source"],
    ["projword", "a word of every record of the project and of no other"],
    ["quorvane projword", "two words: the project's records hold both, every other record one"],
    ["zyxrare", "a word of one record, the oldest, of each source"],
    ["orgword", "a word of every record of the last source and of no other"],
];
const LIMIT = 8;
const RUNS = 15;

await startDaemon(root, false);
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const aun = await Gateway.bound(root, "proj", "aun", all, reach);
// A first Find over everything, so that no measured one opens a file or a statement for the first time.
for (const [query] of QUERIES) await aun.find(query, all, LIMIT);
console.log(`build ${BUILD}, run ${label}: ${RUNS} Finds a cell at limit ${LIMIT}; median (least to most) in ms, the results, and the sources' reports`);
console.log("| query | sources | median ms | least | most | results | results by source | reports |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const [query] of QUERIES) {
    for (let k = 1; k <= all.length; k++) {
        const sources = all.slice(0, k);
        const times: number[] = [];
        let last: any;
        for (let run = 0; run < RUNS; run++) {
            const { answer, ms } = await aun.find(query, sources, LIMIT);
            times.push(ms);
            last = answer;
        }
        const by = new Map<string, number>();
        for (const result of last.results ?? []) by.set(result.source, (by.get(result.source) ?? 0) + 1);
        const split = [...by].map(([source, count]) => `${source} ${count}`).join(", ") || "none";
        const reports = (last.sources ?? [])
            .map((report: any) => `${report.outcome}${report.gap ? `/${report.gap}` : ""}`)
            .join(",");
        const [least, most] = [Math.min(...times), Math.max(...times)];
        console.log(
            `| ${query} | ${k} | ${median(times).toFixed(2)} | ${least.toFixed(2)} | ${most.toFixed(2)} | ${(last.results ?? []).length} | ${split} | ${reports} |`,
        );
    }
}
console.log("");
for (const [query, says] of QUERIES) console.log(`${query}: ${says}`);
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root);
