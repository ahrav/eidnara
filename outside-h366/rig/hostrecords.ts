// The host's own records beside the six scopes: for each scope one subject is ruled in that scope, and the host sends
// a record of its own on the same subject as a candidate of `host_records`. One Find asks for the subject at limit 2
// and at limit 1, with `host_records` listed first and with it listed last.
// Usage: H366_BUILD=<tip|proto3> bun hostrecords.ts <data-root-name> > table
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root] = process.argv.slice(2);
const SCOPES = ["personal", "project", "task", "team", "shared", "org"] as const;
type Scope = (typeof SCOPES)[number];
const workspaceOf = (scope: Scope) => (scope === "personal" || scope === "project" ? "proj" : `ws-${scope}`);
const aliases = ["task", "team", "shared", "org"];
const memories = ["memory", ...aliases];
const HOST = "host_records";

await startDaemon(root);
const scopeOfKey = new Map<string, string>();
const subjects: [Scope, string][] = [];
for (const [index, scope] of SCOPES.entries()) {
    const subject = `hrec${index}qo`;
    const own = scope === "personal" ? "aun" : undefined;
    const pair = await seed(root, put(workspaceOf(scope), `${subject}-${scope}`, `${subject}: indent with tabs`, own));
    scopeOfKey.set(pair.object_id, scope);
    subjects.push([scope, subject]);
}
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const aun = await Gateway.bound(root, "proj", "aun", [...memories, HOST], reach);
console.log(`build ${BUILD}; each cell: the order at limit 2, then what limit 1 serves`);
console.log("| the rule's scope | host_records listed first | host_records listed last | reports |");
console.log("| --- | --- | --- | --- |");
let [hostFirstWhenListedFirst, hostServedAtOneWhenListedFirst] = [0, 0];
for (const [scope, subject] of subjects) {
    const candidates = [{ source: HOST, key: `task-note-${scope}`, revision: 1, fields: [`${subject}: indent with spaces`] }];
    const cells: string[] = [];
    const outcomes = new Set<string>();
    for (const sources of [
        [HOST, ...memories],
        [...memories, HOST],
    ]) {
        const name = (result: any) => (result.source === HOST ? "host" : (scopeOfKey.get(result.key) ?? result.key));
        const two = (await aun.find(subject, sources, 2, 5000, candidates)).answer;
        const one = (await aun.find(subject, sources, 1, 5000, candidates)).answer;
        if (two.refusal || one.refusal) {
            cells.push(`refused: ${two.refusal ?? one.refusal}`);
            continue;
        }
        const order = (two.results ?? []).map(name);
        const served = (one.results ?? []).map(name);
        cells.push(`${order.join(" > ")}; ${served.join(",")}`);
        for (const report of [...(two.sources ?? []), ...(one.sources ?? [])]) outcomes.add(report.outcome);
        if (sources[0] === HOST) {
            if (order[0] === "host") hostFirstWhenListedFirst++;
            if (served.includes("host")) hostServedAtOneWhenListedFirst++;
        }
    }
    console.log(`| ${scope} | ${cells[0]} | ${cells[1]} | ${[...outcomes].join("+")} |`);
}
console.log("");
console.log(
    `with host_records listed first, the host's record stands first in ${hostFirstWhenListedFirst} of ${subjects.length} and is served at limit 1 in ${hostServedAtOneWhenListedFirst} of ${subjects.length}`,
);
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root, true);
