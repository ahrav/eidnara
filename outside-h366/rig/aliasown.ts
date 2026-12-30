// A person's own record inside a workspace that her binding reaches by an alias: the own rule is written first in the
// team's workspace, the team's shared rule on the same subject later. One Find over all the sources at limit 1 and 2,
// as the person and as another person, who is served the shared rule alone.
// Usage: H366_BUILD=<tip|proto4f> [H366_OWN_FIRST=1] bun aliasown.ts <data-root-name>
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const sources = ["memory", ...aliases];
await startDaemon(root);
const own = await seed(root, put("ws-team", "aliasqo-own", "aliasqo: indent with tabs", "aun"));
const shared = await seed(root, put("ws-team", "aliasqo-team", "aliasqo: indent with spaces"));
const name = new Map([
    [own.object_id, "aun's own in team"],
    [shared.object_id, "team"],
]);
console.log(`build ${BUILD}${process.env.H366_OWN_FIRST ? ", own first" : ""}: the own rule of aun in the team's workspace (written first), the team's rule (written later)`);
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
for (const principal of ["aun", "bex"]) {
    const bound = await Gateway.bound(root, "proj", principal, sources, reach);
    for (const limit of [1, 2]) {
        const { answer } = await bound.find("aliasqo", sources, limit);
        const results = (answer.results ?? []).map((result: any) => `${result.source}: ${name.get(result.key) ?? result.key} (${result.provenance?.scope})`);
        const reports = (answer.sources ?? []).map((report: any) => report.outcome).join(",");
        console.log(`${principal}, limit ${limit}: ${results.join(" > ") || "no result"}; ${reports}`);
    }
    await bound.close();
}
await stopDaemon(root, true);
