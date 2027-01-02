// 200 Finds and 200 Reads of the reached alias on one gateway of the tip, and nothing else.
import { grantee, findLine, readLine } from "./wire";
const g = await grantee("/data/tsw/tmp/h588.M4aabc/d1", { own: "ws-bob", granted: "ws-arch", principal: "bob", tag: "rows-batch" });
const found = await g.gw.ask(findLine(g.handle, "zorvath", [g.alias]));
const first = found.json.results[0];
let held = 0;
for (let i = 0; i < 200; i++) {
    const f = await g.gw.ask(findLine(g.handle, "zorvath", [g.alias]));
    const r = await g.gw.ask(readLine(g.handle, g.alias, first.key, first.revision));
    if (f.json.results.length === 3 && r.json.outcome === "content") held++;
}
g.gw.closeInput();
await g.gw.exit();
console.log("pairs that held records:", held);
