// What the prototype's session of a mapped workspace does across an update: a gateway of the default branch's tip
// (H621_TIP names its program) writes a record and hands a part in under a binding that maps a project; then a gateway
// of this branch binds the same names and the same project, sends the same `write` again, asks for work, and finds.
import { Gateway, scene, stop, extraction } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const TIP = process.env.H621_TIP ?? "";
if (!TIP) throw new Error("set H621_TIP to an eidnara-host of the default branch's tip");
const rows: Record<string, unknown> = {};
const s = scene("su");
const put = { put: { content: { category: "FACT", summary: "The north app ships on Mondays zqn05.", rationale: "" } } };
try {
    const north = join(s.root, "north", "app");
    mkdirSync(join(north, ".git"), { recursive: true });
    const names = { directory: north, existing_project: true };
    const before = new Gateway(s, "tip", [], TIP);
    await before.bind("ward", "alice", "s-1", names);
    rows["1_tip_gateway_put_w-1"] = await before.write("w-1", put);
    rows["2_tip_gateway_offer"] = (await before.offer([{ id: "p-1", by: "user", text: "Cut every release from the branch zqn01." }])).outcome;
    await before.end();
    const after = new Gateway(s, "branch");
    await after.bind("ward", "alice", "s-1", names);
    rows["3_branch_gateway_same_put_w-1_again"] = await after.write("w-1", put);
    rows["4_branch_gateway_finds"] = (await after.find("north app ships zqn05 zqn01 release")).results;
    const w = await after.work();
    rows["5_branch_gateway_work"] = w.outcome === "work" ? JSON.parse(w.prompt).messages.map((m: any) => m.text) : w.outcome;
    rows["6_branch_gateway_offer_of_the_same_part_again"] = (await after.offer([{ id: "p-1", by: "user", text: "Cut every release from the branch zqn01." }])).outcome;
    const w2 = await after.work();
    rows["7_branch_gateway_work_behind_it"] = w2.outcome === "work" ? JSON.parse(w2.prompt).messages.map((m: any) => m.text) : w2.outcome;
    if (w2.outcome === "work") rows["8_result"] = (await after.result(w2.work_id, extraction(w2, ["zqn01"]))).outcome;
    await after.end();
    // The tip's gateway once more: the part that it handed in still waits for it.
    const again = new Gateway(s, "tip2", [], TIP);
    await again.bind("ward", "alice", "s-1", names);
    const w3 = await again.work();
    rows["9_tip_gateway_work_afterwards"] = w3.outcome === "work" ? JSON.parse(w3.prompt).messages.map((m: any) => m.text) : w3.outcome;
    rows["10_tip_gateway_finds"] = (await again.find("north app ships zqn05 zqn01 release")).results?.length;
    await again.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
