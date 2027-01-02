// The part that waits under the earlier session of a mapped workspace, behind an update to this branch's session: is
// it taken by this branch's `eidnara-host workspace drop-waiting --principal`? H621_TIP names an `eidnara-host` whose
// gateway names a mapped workspace's session by the three names alone (the default branch's tip, or this branch with
// that one arm of `Identity::session_at` switched back).
import { Gateway, scene, stop, host, scan } from "./lib";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const TIP = process.env.H621_TIP ?? "";
if (!TIP) throw new Error("set H621_TIP to an eidnara-host with the session of the three names");
const rows: Record<string, unknown> = {};
const s = scene("sd");
const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));
const words = async () => {
    await pause(1500);
    return Object.values(scan(join(s.root, "data"), ["zqn01"])).reduce((sum, file) => sum + (file.zqn01 ?? 0), 0);
};
try {
    const north = join(s.root, "north", "app");
    mkdirSync(join(north, ".git"), { recursive: true });
    const names = { directory: north, existing_project: true };
    const drop = () => {
        const ran = host(s, ["workspace", "drop-waiting", "--workspace", "ward", "--directory", north, "--principal", "alice"]);
        return `${ran.status}: ${ran.out.trim()}${ran.err.trim()}`;
    };
    const before = new Gateway(s, "old", [], TIP);
    await before.bind("ward", "alice", "s-1", names);
    rows["1_earlier_session_offer"] = (await before.offer([{ id: "p-1", by: "user", text: "Cut every release from the branch zqn01." }])).outcome;
    await before.end();
    rows["2_the_word_under_the_data_root"] = await words();
    const after = new Gateway(s, "branch");
    await after.bind("ward", "alice", "s-1", names);
    rows["3_branch_session_work"] = (await after.work()).outcome;
    await after.end();
    rows["4_drop_waiting_for_alice_at_the_project"] = drop();
    rows["5_the_word_under_the_data_root_behind_it"] = await words();
    const again = new Gateway(s, "old2", [], TIP);
    await again.bind("ward", "alice", "s-1", names);
    rows["6_earlier_session_work_behind_the_drop"] = (await again.work()).outcome;
    await again.end();
    rows["7_the_same_drop_again"] = drop();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
