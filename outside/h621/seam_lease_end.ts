// What a lease that was given ahead of a revocation does behind it. Tovik's host takes a lease, the host sends `end`
// and ends his gateway. Then a binding of the same three names asks for work once a second (how soon is the piece
// handed out again?), and the result of the first lease is handed in through it (does a late answer of his model still
// store a record that is kept for him?). Beside it: Mirel of the same workspace asks for her own work meanwhile.
import { Gateway, scene, stop, extraction } from "./lib";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("lx");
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
    await late.end();
    await mirel.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
