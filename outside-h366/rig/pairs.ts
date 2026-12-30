// The order of one answer across scopes: for each ordered pair of the six scopes that a host names, one subject is
// ruled first in the one and later in the other, and one version 2 Find over all the sources asks for the subject.
// Usage: H366_BUILD=<tip|proto> bun pairs.ts <data-root-name> <narrow|broad> > table
//   narrow: the Find lists its sources from the narrowest scope on (memory, task, team, shared, org);
//   broad:  the same sources from the broadest on (org, shared, team, task, memory).
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root, listing] = process.argv.slice(2);
/** The six scopes from the narrowest on, as the seat reads a host's order: the person's own records first. */
const SCOPES = ["personal", "project", "task", "team", "shared", "org"] as const;
type Scope = (typeof SCOPES)[number];
const workspaceOf = (scope: Scope) => (scope === "personal" || scope === "project" ? "proj" : `ws-${scope}`);
const sourceOf = (scope: Scope) => (scope === "personal" || scope === "project" ? "memory" : scope);
const aliases = ["task", "team", "shared", "org"];
const narrow = ["memory", ...aliases];
const sources = listing === "broad" ? [...narrow].reverse() : narrow;

await startDaemon(root);
const scopeOfKey = new Map<string, Scope>();
interface Cell {
    subject: string;
    earlier: Scope;
    later: Scope;
}
const cells: Cell[] = [];
let n = 0;
for (const earlier of SCOPES) {
    for (const later of SCOPES) {
        if (earlier === later) continue;
        const subject = `zub${String(++n).padStart(2, "0")}qo`;
        for (const [scope, says] of [
            [earlier, "tabs"],
            [later, "spaces"],
        ] as const) {
            const own = scope === "personal" ? "aun" : undefined;
            const pair = await seed(root, put(workspaceOf(scope), `${subject}-${scope}`, `${subject}: indent with ${says}`, own));
            scopeOfKey.set(pair.object_id, scope);
        }
        cells.push({ subject, earlier, later });
    }
}
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
// The person who asks; with H366_AS another one, who is served none of the own rules of aun.
const aun = await Gateway.bound(root, "proj", process.env.H366_AS ?? "aun", narrow, reach);
const narrowerOf = (a: Scope, b: Scope) => (SCOPES.indexOf(a) < SCOPES.indexOf(b) ? a : b);
let [narrowFirst, narrowServedAtOne, laterFirst, allComplete] = [0, 0, 0, 0];
console.log(`build ${BUILD}, sources listed ${sources.join(",")}`);
console.log("| # | written earlier | written later | narrower | limit 2: order | limit 1: served | limit 1: cut | every source |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const [index, cell] of cells.entries()) {
    const narrower = narrowerOf(cell.earlier, cell.later);
    const two = (await aun.find(cell.subject, sources, 2)).answer;
    const one = (await aun.find(cell.subject, sources, 1)).answer;
    const order = (two.results ?? []).map((r: any) => scopeOfKey.get(r.key) ?? r.key);
    const served = (one.results ?? []).map((r: any) => scopeOfKey.get(r.key) ?? r.key);
    const cut = [cell.earlier, cell.later].filter((scope) => !served.includes(scope));
    const outcomes = new Set([...(two.sources ?? []), ...(one.sources ?? [])].map((s: any) => s.outcome));
    const coverage = [...outcomes].join("+");
    if (order[0] === narrower) narrowFirst++;
    if (served.includes(narrower)) narrowServedAtOne++;
    if (order[0] === cell.later) laterFirst++;
    if (coverage === "complete") allComplete++;
    console.log(
        `| ${index + 1} | ${cell.earlier} | ${cell.later} | ${narrower} | ${order.join(" > ")} | ${served.join(",")} | ${cut.join(",")} | ${coverage} |`,
    );
}
console.log("");
console.log(
    `cells ${cells.length}; the later-written rule first: ${laterFirst}; the narrower scope's rule first: ${narrowFirst}; ` +
        `the narrower scope's rule served at limit 1: ${narrowServedAtOne}; cells whose every source reported complete: ${allComplete}`,
);
// One raw answer for the record: the first cell at limit 2.
const raw = await aun.find(cells[0].subject, sources, 2);
console.log(`raw answer of cell 1 at limit 2: ${JSON.stringify(raw.answer)}`);
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root, true);
