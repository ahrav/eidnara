// A first look: six shelves, one record each on one word, one Find over all of them.
import { Gateway, host, put, seed, startDaemon, stopDaemon } from "./lib";

const root = "r0";
await startDaemon(root);
const WORD = "quorvane";
const shelves = ["personal", "project", "task", "team", "shared", "org"];
const workspaceOf = (shelf: string) => (shelf === "personal" || shelf === "project" ? "proj" : `ws-${shelf}`);
const label = new Map<string, string>();
for (const shelf of shelves) {
    const statement = put(workspaceOf(shelf), `${shelf}-1`, `${WORD} ${shelf} note`, shelf === "personal" ? "aun" : undefined);
    const pair = await seed(root, statement);
    label.set(pair.object_id, shelf);
    console.log("seeded", shelf, JSON.stringify(pair));
}
const aliases = ["task", "team", "shared", "org"];
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const sources = ["memory", ...aliases];
const aun = await Gateway.bound(root, "proj", "aun", sources, reach);
const { answer, ms } = await aun.find(WORD, sources, 32);
console.log("raw", JSON.stringify(answer));
console.log(
    "aun",
    ms.toFixed(2),
    (answer.results ?? []).map((r: any) => `${r.source}:${label.get(r.key) ?? r.key}:${r.provenance?.scope}`).join(" "),
);
console.log("exit", await aun.close());
console.log((await host(root, ["workspace", "show", "--workspace", "proj"])).out.trim());
await stopDaemon(root, true);
