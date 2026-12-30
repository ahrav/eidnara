// What the cut leaves of a person's own rule while later records on the same word stand in another place: the own rule
// is written first, then one record after another in the crowd's place, and at each count one Find over all the
// sources asks for the word at each limit.
// Usage: H366_BUILD=<tip|proto1|...> bun crowd.ts <data-root-name> > table
//   crowd in org: the later records stand in the organization's workspace (another source than the own rule's);
//   crowd in project: they stand in the project's workspace (the own rule's source, `memory`).
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const sources = ["memory", ...aliases];
const LIMITS = [1, 8, 32];
const COUNTS = [0, 1, 2, 7, 8, 9, 31, 32, 33];

await startDaemon(root);
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
console.log(`build ${BUILD}, sources listed ${sources.join(",")}; each cell: the place of the person's own rule in the answer, or cut`);
for (const [place, workspace] of [
    ["org", "ws-org"],
    ["project", "proj"],
] as const) {
    const word = `crowd${place}qo`;
    const own = await seed(root, put("proj", `${word}-own`, `${word}: indent with tabs`, "aun"));
    const aun = await Gateway.bound(root, "proj", "aun", sources, reach);
    console.log("");
    console.log(`the later records stand in ${place} (${workspace})`);
    console.log(`| later records | ${LIMITS.map((limit) => `limit ${limit}`).join(" | ")} | results at limit 32 | every source |`);
    console.log(`| --- | ${LIMITS.map(() => "---").join(" | ")} | --- | --- |`);
    let written = 0;
    for (const count of COUNTS) {
        while (written < count) {
            written += 1;
            await seed(root, put(workspace, `${word}-later-${written}`, `${word}: indent with spaces, note ${written}`));
        }
        const cells: string[] = [];
        const outcomes = new Set<string>();
        let most = 0;
        for (const limit of LIMITS) {
            const { answer } = await aun.find(word, sources, limit);
            const at = (answer.results ?? []).findIndex((result: any) => result.key === own.object_id);
            cells.push(at < 0 ? "cut" : String(at + 1));
            for (const report of answer.sources ?? []) outcomes.add(report.outcome);
            most = (answer.results ?? []).length;
        }
        console.log(`| ${count} | ${cells.join(" | ")} | ${most} | ${[...outcomes].join("+")} |`);
    }
    console.log(`gateway exit ${await aun.close()}`);
}
await stopDaemon(root, true);
