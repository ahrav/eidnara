// "Identical names across organizations", second part: what one refused hand-in of the second does to the first. Two
// hosts bind the same workspace id, principal and host session, each with the statement that the workspace is the
// existing project at a directory of its own. The first hands in and works a part; the second hands one in and is
// answered `unavailable`; then the first hands in again. Beside it: `write` and Find for each, and the log.
import { Gateway, scene, stop, extraction, count, scan } from "./lib";
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const content = (summary: string) => ({ content: { category: "FACT", summary, rationale: "" } });
const rows: Record<string, unknown> = {};
const s = scene("tl");
try {
    const north = join(s.root, "north", "app");
    const south = join(s.root, "south", "app");
    for (const dir of [north, south]) mkdirSync(join(dir, ".git"), { recursive: true });
    const a = new Gateway(s, "north");
    const b = new Gateway(s, "south");
    const names = (directory: string) => ({ directory, existing_project: true });
    await a.bind("ward", "alice", "s-1", names(north));
    await b.bind("ward", "alice", "s-1", names(south));
    rows["1_north_offer"] = (await a.offer(user("p-1", "Cut every release from the branch zqn01."))).outcome;
    const wa = await a.work();
    rows["2_north_work_and_result"] = wa.outcome === "work" ? (await a.result(wa.work_id, extraction(wa, ["zqn"]))).outcome : wa.outcome;
    rows["3_north_second_offer_ahead_of_the_souths"] = (await a.offer(user("p-2", "Tag every release on a Monday zqn02."))).outcome;
    rows["4_south_offer"] = (await b.offer(user("p-9", "Keep every changelog entry short zqs01."))).outcome;
    rows["5_north_third_offer_behind_the_souths"] = (await a.offer(user("p-3", "Sign every release tag zqn03."))).outcome;
    const wa2 = await a.work();
    rows["6_north_work"] = wa2.outcome === "work" ? JSON.parse(wa2.prompt).messages.map((m: any) => m.text) : wa2.outcome;
    rows["7_south_write_put"] = await b.write("w-1", { put: content("The south app ships on Fridays zqs05.") });
    rows["8_north_write_put"] = await a.write("w-1", { put: content("The north app ships on Mondays zqn05.") });
    const read = async (g: Gateway) => {
        const found = await g.find("release branch changelog ships zqn01 zqn02 zqn03 zqn05 zqs01 zqs05");
        const out = [];
        for (const r of found.results ?? []) out.push((await g.read(r.key, r.revision)).content?.summary);
        return out;
    };
    rows["9_north_finds"] = await read(a);
    rows["10_south_finds"] = await read(b);
    const southLog = (await b.end()).stderr;
    rows["11_south_gateway_log_of_the_refused_offer"] = southLog.split("\n").filter((l) => l.includes("unavailable"));
    await a.end();
    const log = readFileSync(join(s.root, "data", ".eidnara-coordination", "eidnara.log"), "utf8");
    rows["12_daemon_log_lines_behind_the_start"] = log.split("\n").filter(Boolean).slice(3);
    rows["13_souths_word_under_the_data_root"] = scan(join(s.root, "data"), ["zqs01"]);
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
