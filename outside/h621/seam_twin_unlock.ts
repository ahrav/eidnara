// Under equal names at two projects, where the gateway's session is of the three names alone (the default branch's
// tip): which act of an operator at the first project lets the second hand a part in, and what the first is answered
// behind it. Run it with H621_HOST on a build whose gateway has that session; on this branch's own build both projects
// hand in from the start.
import { Gateway, scene, stop, host, extraction } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const rows: Record<string, unknown> = {};
const s = scene("tu");
const part = (id: string, text: string) => [{ id, by: "user", text }];
const said = (ran: { status: number | null; out: string }) => `${ran.status}: ${ran.out.trim().split("\n")[0]}`;
try {
    const north = join(s.root, "north", "app");
    const south = join(s.root, "south", "app");
    mkdirSync(join(north, ".git"), { recursive: true });
    mkdirSync(join(south, ".git"), { recursive: true });
    const n = new Gateway(s, "north");
    await n.bind("ward", "alice", "s-1", { directory: north, existing_project: true });
    rows["1_north_offer"] = (await n.offer(part("p-1", "Cut every release from the branch zqn01."))).outcome;
    const w = await n.work();
    rows["2_north_result"] = w.outcome === "work" ? (await n.result(w.work_id, extraction(w, ["zqn01"]))).outcome : w.outcome;
    rows["3_north_second_offer_that_waits"] = (await n.offer(part("p-2", "Keep every changelog entry short zqn02."))).outcome;
    const so = new Gateway(s, "south");
    await so.bind("ward", "alice", "s-1", { directory: south, existing_project: true });
    rows["4_south_offer"] = (await so.offer(part("p-1", "Cut every release from the branch zqs01."))).outcome;
    rows["5_drop_waiting_at_north"] = said(host(s, ["workspace", "drop-waiting", "--workspace", "ward", "--directory", north, "--principal", "alice"]));
    rows["6_south_offer_behind_the_drop"] = (await so.offer(part("p-1", "Cut every release from the branch zqs01."))).outcome;
    rows["6b_north_finds_ahead_of_the_delete"] = ((await n.find("release branch changelog zqn01 zqn02")).results ?? []).length;
    rows["7_delete_memory_at_north"] = said(host(s, ["workspace", "delete-memory", "--workspace", "ward", "--directory", north, "--operator", "op-1"]));
    rows["8_south_offer_behind_the_delete"] = (await so.offer(part("p-1", "Cut every release from the branch zqs01."))).outcome;
    const sw = await so.work();
    rows["9_south_work"] = sw.outcome === "work" ? JSON.parse(sw.prompt).messages.map((m: any) => m.text) : sw.outcome;
    const control = new Gateway(s, "south2");
    await control.bind("ward", "alice", "s-2", { directory: south, existing_project: true });
    rows["9b_south_under_another_host_session_offer"] = (await control.offer(part("p-1", "Cut every release from the branch zqs01."))).outcome;
    await control.end();
    rows["10_north_finds_behind_the_delete"] = ((await n.find("release branch changelog zqn01 zqn02")).results ?? []).length;
    rows["11_north_offer_behind_the_souths"] = (await n.offer(part("p-3", "Tag every release on a Monday zqn03."))).outcome;
    rows["12_north_work"] = (await n.work()).outcome;
    await n.end();
    await so.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
