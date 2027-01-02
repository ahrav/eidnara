// "Identical names across organizations", on the contract's capture: two hosts bind the same workspace id, the same
// principal and the same host session, each with the statement that the workspace is the existing project at a directory
// of its own. Each hands in what its user typed, takes the work and hands it back. What each is answered, and what each
// then finds.
import { Gateway, scene, stop, extraction, count } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("tw");
try {
    const north = join(s.root, "north", "app");
    const south = join(s.root, "south", "app");
    for (const dir of [north, south]) mkdirSync(join(dir, ".git"), { recursive: true });
    const a = new Gateway(s, "north");
    const b = new Gateway(s, "south");
    const names = (directory: string) => ({ directory, existing_project: true });
    rows["1_north_bind"] = (await a.bind("ward", "alice", "s-1", names(north))).scope ?? "refused";
    rows["2_south_bind"] = (await b.bind("ward", "alice", "s-1", names(south))).scope ?? "refused";
    rows["3_north_offer"] = (await a.offer(user("p-1", "Cut every release from the branch zqn01."))).outcome;
    rows["4_south_offer_same_part_id"] = await b.offer(user("p-1", "Cut every release from the branch zqs01."));
    rows["5_south_offer_other_part_id"] = await b.offer(user("p-2", "Keep every changelog entry short zqs02."));
    const wa = await a.work();
    rows["6_north_work"] = wa.outcome === "work" ? { sources: JSON.parse(wa.prompt).messages, zqs_in_work: count(JSON.stringify(wa), "zqs") } : wa;
    if (wa.outcome === "work") rows["6_north_result"] = (await a.result(wa.work_id, extraction(wa, ["zqn", "zqs"]))).outcome;
    const wb = await b.work();
    rows["7_south_work"] = wb.outcome === "work" ? { sources: JSON.parse(wb.prompt).messages, zqn_in_work: count(JSON.stringify(wb), "zqn") } : wb;
    if (wb.outcome === "work") rows["7_south_result"] = (await b.result(wb.work_id, extraction(wb, ["zqn", "zqs"]))).outcome;
    const q = "release branch changelog zqn01 zqs01 zqs02";
    const read = async (g: Gateway) => {
        const found = await g.find(q);
        const out = [];
        for (const r of found.results ?? []) out.push((await g.read(r.key, r.revision)).content?.summary);
        return { sources: found.sources, read: out };
    };
    rows["8_north_finds"] = await read(a);
    rows["9_south_finds"] = await read(b);
    // A second try of the south's, 3 s later and under a host session of its own.
    await new Promise((r) => setTimeout(r, 3000));
    rows["10_south_offer_again"] = await b.offer(user("p-3", "Keep every changelog entry short zqs03."));
    const c = new Gateway(s, "south2");
    await c.bind("ward", "alice", "s-2", names(south));
    rows["11_south_other_host_session_offer"] = await c.offer(user("p-1", "Keep every changelog entry short zqs04."));
    const wc = await c.work();
    rows["12_south_other_host_session_work"] = wc.outcome === "work" ? { sources: JSON.parse(wc.prompt).messages } : wc;
    await a.end();
    await b.end();
    await c.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
