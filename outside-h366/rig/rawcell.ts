// One cell, word for word: the person's own rule is written first, another scope's rule on the same subject later,
// and one Find over all the sources asks for the subject at limit 1 and at limit 2. The answers are printed as they came.
// Usage: H366_BUILD=<tip|proto3|proto4> bun rawcell.ts <data-root-name> [workspace of the later rule, by default ws-org]
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root, later = "ws-org"] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const sources = ["memory", ...aliases];
await startDaemon(root);
const own = await seed(root, put("proj", "rawqo-own", "rawqo: indent with tabs", "aun"));
const org = await seed(root, put(later, "rawqo-later", "rawqo: indent with spaces"));
console.log(`build ${BUILD}; the person's own rule ${own.object_id} (written first), the rule of ${later} ${org.object_id} (written later)`);
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const aun = await Gateway.bound(root, "proj", "aun", sources, reach);
for (const [index, limit] of [1, 2].entries()) {
    const request = { find: { request_id: `f${index + 1}`, handle: "<the handle>", query: "rawqo", sources, limit, deadline_ms: 5000 } };
    console.log(`request: ${JSON.stringify(request)}`);
    console.log(`answer:  ${JSON.stringify((await aun.find("rawqo", sources, limit)).answer)}`);
}
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root, true);
