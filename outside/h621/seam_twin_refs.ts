// Identical names at two projects, on the references: two hosts bind one workspace id, principal and host session,
// each with the statement that the workspace is the existing project at a directory of its own, and each hands in a
// reference under the same key with an order of its own count.
import { Gateway, scene, stop } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const rows: Record<string, unknown> = {};
const s = scene("tr");
const refs = (g: Gateway, write_id: string, form: Record<string, unknown>) =>
    g.ask("write", { handle: g.handle, deadline_ms: 5000, source: "host_references", write_id, ...form });
const findRefs = (g: Gateway) => g.ask("find", { handle: g.handle, deadline_ms: 5000, query: "harbor plan quay list zqn07 zqs07", sources: ["host_references"], limit: 8 });
try {
    const north = join(s.root, "north", "app");
    const south = join(s.root, "south", "app");
    for (const dir of [north, south]) mkdirSync(join(dir, ".git"), { recursive: true });
    const a = new Gateway(s, "north");
    const b = new Gateway(s, "south");
    const names = (directory: string) => ({ directory, existing_project: true, sources: ["memory", "host_references"] });
    await a.bind("ward", "alice", "s-1", names(north));
    await b.bind("ward", "alice", "s-1", names(south));
    rows["1_north_refer_order_12"] = await refs(a, "r-1", { refer: { key: "docs/plan-7", revision: 4, order: 12, fields: ["harbor plan zqn07"] } });
    rows["2_south_refer_order_3"] = await refs(b, "r-1", { refer: { key: "docs/plan-7", revision: 7, order: 3, fields: ["quay list zqs07"] } });
    rows["3_north_finds"] = (await findRefs(a)).results;
    rows["4_south_finds"] = (await findRefs(b)).results;
    rows["5_south_retire_order_99"] = await refs(b, "r-2", { retire: { key: "docs/plan-7", revision: 7, order: 99 } });
    rows["6_north_finds_after"] = (await findRefs(a)).results;
    rows["7_south_finds_after"] = (await findRefs(b)).results;
    await a.end();
    await b.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows));
