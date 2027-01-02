// seam_lease_end.ts with the prototype: behind the `end`, the operator drops what waits under his name, and the late
// result of the lease that was given ahead of the revocation is handed in through a new binding of his names.
import { Gateway, scene, stop, extraction, host, scan } from "./lib";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("ly");
try {
    const mirel = new Gateway(s, "mirel");
    const tovik = new Gateway(s, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1", { operations: ["find", "read", "write", "capture", "infer", "end"] });
    await tovik.offer(user("t-leased", "Write every commit title in the present tense zqt05."));
    const first = await tovik.work();
    rows["1_his_lease"] = first.outcome;
    rows["2_end"] = (await tovik.ask("end", { handle: tovik.handle })).outcome;
    rows["3_result_under_the_ended_handle"] = (await tovik.result(first.work_id, extraction(first, ["zqt05"]))).outcome;
    await tovik.end();
    const dropped = host(s, ["workspace", "drop-waiting", "--workspace", "ward", "--principal", "tovik"]);
    rows["3b_the_prototype_drops_what_waits_under_his_name"] = dropped.out.trim() || dropped.err.trim();
    const t0 = Date.now();
    await mirel.offer(user("m-1", "Show me every diff in the pager zqm01."));
    rows["4_mirel_work_meanwhile"] = (await mirel.work()).outcome;
    // A late answer of his host's model, handed in through a new binding of his three names, ahead of any new lease.
    const late = new Gateway(s, "late");
    await late.bind("ward", "tovik", "s-1");
    rows["5_result_of_the_first_lease_through_a_new_binding_of_his_names"] = (await late.result(first.work_id, extraction(first, ["zqt05"]))).outcome;
    const found = await late.find("commit title zqt05");
    const read = [];
    for (const r of found.results ?? []) read.push((await late.read(r.key, r.revision)).content?.summary);
    rows["6_what_a_binding_of_his_names_then_finds"] = read;
    let again = -1;
    for (let t = 0; t < 200; t += 1) {
        const w = await late.work();
        if (w.outcome === "work") {
            again = Math.round((Date.now() - t0) / 1000);
            break;
        }
        await new Promise((r) => setTimeout(r, 1000));
        if (t === 5 && read.length > 0) break;
    }
    rows["7_seconds_until_the_piece_is_handed_out_again"] = again === -1 ? "not handed out again within the wait" : again;
    rows["8_his_word_under_the_data_root"] = scan(join(s.root, "data"), ["zqt05"]);
    await late.end();
    await mirel.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
