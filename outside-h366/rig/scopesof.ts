// The scopes of the results of one Find on a standing root: which of them are the person's own.
// Usage: H366_BUILD=<build> [H366_OWN_FIRST=1] bun scopesof.ts <data-root-name> <query> <limit>
import { BUILD, Gateway, startDaemon, stopDaemon } from "./lib";

const [root, query, limitText] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const all = ["memory", ...aliases];
await startDaemon(root, false);
const aun = await Gateway.bound(root, "proj", "aun", all, aliases.map((source) => ({ source, workspace: `ws-${source}` })));
for (;;) {
    const { answer } = await aun.find(query, all, Number(limitText));
    if ((answer.sources ?? []).every((report: any) => report.outcome === "complete")) {
        const scopes = (answer.results ?? []).map((result: any) => `${result.source}/${result.provenance?.scope}`);
        const reports = (answer.sources ?? []).map((report: any) => report.outcome).join(",");
        console.log(`build ${BUILD}${process.env.H366_OWN_FIRST ? ", own first" : ""}: ${query} at limit ${limitText}: ${scopes.join(" ")}; ${reports}`);
        break;
    }
    await Bun.sleep(250);
}
await aun.close();
await stopDaemon(root);
