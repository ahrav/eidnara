// The mirror of crowd.ts: what the cut leaves of a broader scope's newest rule while earlier records on the same word
// stand in a narrower place. For each count a word of its own: the narrower place's records are written first, the
// broader scope's rule last, and one Find over all the sources asks for the word at each limit.
// Usage: H366_BUILD=<build> [H366_OWN_FIRST=1] bun mirror.ts <data-root-name> > table
//   own, then project: the earlier records are the person's own in the project, the last rule is the project's;
//   project, then org: the earlier records are the project's, the last rule is the organization's.
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const sources = ["memory", ...aliases];
const LIMITS = [1, 8, 32];
const COUNTS = [0, 1, 7, 8, 31, 32];

await startDaemon(root);
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const aun = await Gateway.bound(root, "proj", "aun", sources, reach);
console.log(`build ${BUILD}${process.env.H366_OWN_FIRST ? ", own first" : ""}, sources listed ${sources.join(",")}; each cell: the place of the broader scope's rule, written last, in the answer, or cut`);
for (const [label, own, lastWorkspace] of [
    ["own, then project", true, "proj"],
    ["project, then org", false, "ws-org"],
] as const) {
    console.log("");
    console.log(`the earlier records and the last rule: ${label}`);
    console.log(`| earlier records | ${LIMITS.map((limit) => `limit ${limit}`).join(" | ")} | every source |`);
    console.log(`| --- | ${LIMITS.map(() => "---").join(" | ")} | --- |`);
    for (const count of COUNTS) {
        const word = `mir${own ? "o" : "p"}${count}qo`;
        for (let i = 0; i < count; i++) {
            await seed(root, put("proj", `${word}-earlier-${i}`, `${word}: indent with tabs, note ${i}`, own ? "aun" : undefined));
        }
        const last = await seed(root, put(lastWorkspace, `${word}-last`, `${word}: indent with spaces`));
        const cells: string[] = [];
        const outcomes = new Set<string>();
        for (const limit of LIMITS) {
            const { answer } = await aun.find(word, sources, limit);
            const at = (answer.results ?? []).findIndex((result: any) => result.key === last.object_id);
            cells.push(at < 0 ? "cut" : String(at + 1));
            for (const report of answer.sources ?? []) outcomes.add(report.outcome);
        }
        console.log(`| ${count} | ${cells.join(" | ")} | ${[...outcomes].join("+")} |`);
    }
}
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root, true);
