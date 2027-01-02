// Seam "the day one of them leaves", by the operator's erase: each record that was kept for the one who leaves is erased
// with `workspace erase-record --principal`, and every file under the data root is searched for his words, behind the
// erase, behind 40 seconds (the maintenance passes run every 30 s) and behind a stop of the daemon.
import { Gateway, scene, stop, host, extraction, count, scan } from "./lib";
import { join } from "node:path";

const M_OWN = "Show me every diff in the pager zqm01.";
const T_OWN = "Start every branch name with the prefix zqt01.";
const T_WAIT = "Open every report for me in the viewer zqt04.";
const T_LEASED = "Write every commit title in the present tense zqt05.";
const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("le");
const words = ["zqt01", "zqt04", "zqt05", "zqm01"];
const data = join(s.root, "data");
const op = (args: string[]) => {
    const ran = host(s, args);
    return { status: ran.status, out: ran.out.trim(), err: ran.err.trim() };
};
try {
    const mirel = new Gateway(s, "mirel");
    let tovik = new Gateway(s, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1", { operations: ["find", "read", "write", "capture", "infer", "end"] });
    await mirel.offer(user("m-own", M_OWN));
    let w = await mirel.work();
    await mirel.result(w.work_id, extraction(w, ["zqm01"]));
    const mOwn = (await mirel.find("zqm01")).results[0];
    await tovik.offer(user("t-own", T_OWN));
    w = await tovik.work();
    await tovik.result(w.work_id, extraction(w, ["zqt01"]));
    const tOwn = (await tovik.find("zqt01")).results[0];
    // What still waits of his on the day he leaves: one part leased and never answered, one part handed in behind it.
    await tovik.offer(user("t-leased", T_LEASED));
    w = await tovik.work();
    rows.tovik_lease_taken = w.outcome;
    await tovik.offer(user("t-wait", T_WAIT));
    rows.scan_before = scan(data, words);
    const before = await mirel.find("zqm01 zqt01 zqt04 zqt05 diff pager branch");
    // He leaves: the host ends his binding, and his gateway.
    rows.tovik_end = await tovik.ask("end", { handle: tovik.handle });
    rows.tovik_result_behind_the_end = (await tovik.result(w.work_id, extraction(w, ["zqt05"]))).outcome;
    await tovik.end();
    // The operator erases what was kept for him: without his name, under Mirel's name, under his.
    const key = ["workspace", "erase-record", "--workspace", "ward", "--key", tOwn.key, "--operator", "op-1"];
    rows.erase_without_a_name = op(key);
    rows.erase_under_mirels_name = op([...key, "--principal", "mirel"]);
    rows.erase_of_a_key_never_written = op(["workspace", "erase-record", "--workspace", "ward", "--key", "mem_00000000000000000000000000000000", "--operator", "op-1", "--principal", "tovik"]);
    rows.erase_under_his_name = op([...key, "--principal", "tovik"]);
    rows.show_after_erase = op(["workspace", "show", "--workspace", "ward"]);
    rows.scan_after_erase = scan(data, words);
    const after = await mirel.find("zqm01 zqt01 zqt04 zqt05 diff pager branch");
    const bare = (x: any) => JSON.stringify({ ...x, request_id: null });
    rows.mirel_find_equal_before_and_after = bare(before) === bare(after);
    rows.mirel_find_after = after;
    rows.mirel_work_after = (await mirel.work()).outcome;
    await new Promise((resolve) => setTimeout(resolve, 40_000));
    rows.scan_after_40_s = scan(data, words);
    // A newcomer is given his name, with a host session of her own, then with his.
    const fresh = new Gateway(s, "tovik2");
    await fresh.bind("ward", "tovik", "s-9");
    rows.newcomer_own_session_find = await fresh.find("zqt01 zqt04 zqt05 branch prefix report viewer commit");
    rows.newcomer_own_session_work = (await fresh.work()).outcome;
    await fresh.end();
    const same = new Gateway(s, "tovik3");
    await same.bind("ward", "tovik", "s-1");
    const w2 = await same.work();
    rows.newcomer_his_session_work = w2.outcome === "work" ? { outcome: "work", sources: JSON.parse(w2.prompt).messages, existing_memories: JSON.parse(w2.prompt).existing_memories } : w2;
    await same.end();
    await mirel.end();
    rows.stop = JSON.parse(stop(s)).state;
    rows.scan_after_stop = scan(data, words);
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
