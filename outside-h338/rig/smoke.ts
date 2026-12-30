// A first look: six healthy shelves, one Find by the line mode and one by the tool mode.
import { Gateway, Tools, WORDS, put, seed, startDaemon, stopDaemon, host } from "./lib";

const root = "r0";
await startDaemon(root);
const shelves = ["personal", "project", "task", "team", "shared", "org"];
const workspaceOf = (shelf: string) => (shelf === "personal" || shelf === "project" ? "proj" : `ws-${shelf}`);
const label = new Map<string, string>();
for (let i = 1; i <= 3; i++) {
    for (const shelf of shelves) {
        const pair = await seed(root, put(workspaceOf(shelf), `${shelf}-${i}`, `${WORDS} ${shelf} note ${i}`, shelf === "personal" ? "aun" : undefined));
        label.set(pair.object_id, `${shelf}-${i}`);
    }
}
const aliases = ["task", "team", "shared", "org"];
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const sources = ["memory", ...aliases];
const show = (answer: any) => ({
    results: (answer.results ?? []).map((r: any) => `${r.source}:${label.get(r.key) ?? r.key}:${r.provenance?.scope ?? ""}`),
    sources: (answer.sources ?? []).map((s: any) => `${s.source}=${s.outcome}${s.gap ? `/${s.gap}` : ""}${s.freshness ? `/${s.freshness}` : ""}`),
    refusal: answer.refusal,
});
const aun = await Gateway.bound(root, "proj", "aun", sources, reach);
for (let i = 0; i < 3; i++) {
    const { answer, ms } = await aun.find(WORDS, sources, 32, 5000);
    console.log("aun line", ms.toFixed(2), JSON.stringify(show(answer)));
}
const bex = await Gateway.bound(root, "proj", "bex", sources, reach);
const b = await bex.find(WORDS, sources, 32, 5000);
console.log("bex line", b.ms.toFixed(2), JSON.stringify(show(b.answer)));
console.log("exit", await aun.close(), await bex.close());
const tools = await Tools.launched(root, { request_id: "launch", versions: [1, 2], workspace: "proj", principal: "aun", host_session: "tools-1", sources: ["memory", "team"], operations: ["find", "read"] });
const t = await tools.find(WORDS, ["memory"], 32);
console.log("aun tools", t.ms.toFixed(2), JSON.stringify(show(t.answer)));
const t2 = await tools.find(WORDS, ["memory", "team"], 32);
console.log("aun tools memory+team", t2.ms.toFixed(2), JSON.stringify(show(t2.answer)));
console.log("exit", await tools.close());
console.log((await host(root, ["workspace", "show", "--workspace", "proj"])).out.trim());
await stopDaemon(root, true);
