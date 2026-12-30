// Three edges of a source under the prototype's switches, on the real build: a source whose workspace is archived
// behind the reach, a source that the host ends, and a query with no term. Each Find is over all the sources.
// Usage: H366_BUILD=<build> [H366_OWN_FIRST=1] [H366_TURNS=1] bun edges.ts <data-root-name>
import { BUILD, Gateway, host, put, seed, startDaemon, stopDaemon } from "./lib";

const [root] = process.argv.slice(2);
const aliases = ["task", "team", "shared", "org"];
const sources = ["memory", ...aliases];
await startDaemon(root);
const name = new Map<string, string>();
for (const [workspace, label, own] of [
    ["proj", "own", "aun"],
    ["proj", "project", undefined],
    ["ws-team", "own in team", "aun"],
    ["ws-team", "team", undefined],
    ["ws-org", "org", undefined],
] as const) {
    const pair = await seed(root, put(workspace, `edgeqo-${label.replaceAll(" ", "-")}`, `edgeqo: rule of ${label}`, own));
    name.set(pair.object_id, label);
}
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const aun = await Gateway.bound(root, "proj", "aun", sources, reach);
const show = async (what: string, query = "edgeqo") => {
    const { answer } = await aun.find(query, sources, 8);
    const results = (answer.results ?? []).map((result: any) => `${result.source}: ${name.get(result.key) ?? result.key}`);
    const reports = (answer.sources ?? []).map((report: any) => `${report.source}=${report.outcome}`).join(",");
    console.log(`${what}: ${results.join(" > ") || "no result"}; ${reports}${answer.refusal ? `; refusal ${answer.refusal}` : ""}`);
};
console.log(`build ${BUILD}${process.env.H366_OWN_FIRST ? ", own first" : ""}${process.env.H366_TURNS ? ", by turns" : ""}`);
await show("every source open");
const archived = await host(root, ["workspace", "archive", "--workspace", "ws-team", "--operator", "op-1"]);
console.log(`archive of ws-team: ${archived.out.trim() || archived.err.trim()}`);
await show("behind the archive of the team's workspace");
const restored = await host(root, ["workspace", "restore", "--workspace", "ws-team", "--operator", "op-1"]);
console.log(`restore of ws-team: ${restored.out.trim() || restored.err.trim()}`);
await show("behind its restore");
const ended = await aun.exchange({ end: { request_id: "e1", handle: aun.handle, source: "org" } });
console.log(`end of the source org: ${JSON.stringify(ended.answer)}`);
await show("behind the end of org");
await show("a query with no term", "-");
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root, true);
