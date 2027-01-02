// Across an update to the prototype's session of a mapped workspace, for a part that is done: a gateway of the default
// branch's tip (H621_TIP) hands a part in, works it and the statement is stored; a gateway of this branch then hands the
// same part in again, as a host does that resends behind `unavailable` or a restart. The contract: "A part handed in
// again in the same store and under the same workspace, principal and host session with equal `id`, `by` and `text`
// takes no further effect ... for as long as the provider knows the part again".
import { Gateway, scene, stop, extraction } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const TIP = process.env.H621_TIP ?? "";
if (!TIP) throw new Error("set H621_TIP to an eidnara-host of the default branch's tip");
const rows: Record<string, unknown> = {};
const s = scene("sd");
const part = [{ id: "p-1", by: "user", text: "Cut every release from the branch zqn01." }];
const finds = async (g: Gateway) => {
    const found = await g.find("release branch zqn01");
    const out = [];
    for (const r of found.results ?? []) out.push({ key: r.key, revision: r.revision, summary: (await g.read(r.key, r.revision)).content?.summary });
    return out;
};
try {
    const north = join(s.root, "north", "app");
    mkdirSync(join(north, ".git"), { recursive: true });
    const names = { directory: north, existing_project: true };
    const before = new Gateway(s, "tip", [], TIP);
    await before.bind("ward", "alice", "s-1", names);
    await before.offer(part);
    let w = await before.work();
    rows["1_tip_gateway_states"] = (await before.result(w.work_id, extraction(w, ["zqn01"]))).outcome;
    rows["2_tip_gateway_same_part_again"] = (await before.offer(part)).outcome;
    rows["2_tip_gateway_work"] = (await before.work()).outcome;
    rows["2_tip_gateway_finds"] = await finds(before);
    await before.end();
    const after = new Gateway(s, "branch");
    await after.bind("ward", "alice", "s-1", names);
    rows["3_branch_gateway_same_part_again"] = (await after.offer(part)).outcome;
    w = await after.work();
    rows["4_branch_gateway_work"] = w.outcome === "work" ? { sources: JSON.parse(w.prompt).messages.map((m: any) => m.text), existing_memories: JSON.parse(w.prompt).existing_memories } : w.outcome;
    if (w.outcome === "work") rows["5_branch_gateway_result"] = (await after.result(w.work_id, extraction(w, ["zqn01"]))).outcome;
    rows["6_branch_gateway_finds"] = await finds(after);
    await after.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
