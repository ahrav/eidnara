// "The day one of them leaves" with the prototype of seat h621: behind the erase of what was kept for him, the operator
// drops what waits under his name with `eidnara-host workspace drop-waiting --principal`, and the rest of the day is
// played as in seam_leave_day.ts. Every count is of a made-up word that Tovik alone typed.
import { Gateway, scene, stop, host, extraction, count, scan } from "./lib";
import { join } from "node:path";

const M_OWN = "Show me every diff in the pager zqm01.";
const T_OWN = "Start every branch name with the prefix zqt01.";
const T_WAIT = "Open every report for me in the viewer zqt04.";
const T_LEASED = "Write every commit title in the present tense zqt05.";
const user = (id: string, text: string) => [{ id, by: "user", text }];
const refs = (g: Gateway, write_id: string, form: Record<string, unknown>) =>
    g.ask("write", { handle: g.handle, deadline_ms: 5000, source: "host_references", write_id, ...form });
const both = { sources: ["memory", "host_references"] };
const s = scene("lp");
const data = join(s.root, "data");
const HIS = ["zqt01", "zqt04", "zqt05", "zqt07"];
const table: Record<string, unknown>[] = [];
const op = (args: string[]) => {
    const ran = host(s, args);
    return `${ran.status}: ${ran.out.trim() || ran.err.trim().split(";")[0]}`;
};
/** How often each of his words stands under the data root, summed over the files. */
const his = () => {
    const found = scan(data, HIS);
    const sum: Record<string, number> = Object.fromEntries(HIS.map((w) => [w, 0]));
    for (const words of Object.values(found)) for (const [w, n] of Object.entries(words)) sum[w] += n;
    return { sum, files: Object.keys(found) };
};
const bare = (x: any) => JSON.stringify({ ...x, request_id: null });
try {
    const mirel = new Gateway(s, "mirel");
    const tovik = new Gateway(s, "tovik");
    await mirel.bind("ward", "mirel", "s-1", both);
    await tovik.bind("ward", "tovik", "s-1", { ...both, operations: ["find", "read", "write", "capture", "infer", "end"] });
    await mirel.offer(user("m-own", M_OWN));
    let w = await mirel.work();
    await mirel.result(w.work_id, extraction(w, ["zqm01"]));
    await tovik.offer(user("t-own", T_OWN));
    w = await tovik.work();
    await tovik.result(w.work_id, extraction(w, ["zqt01"]));
    const tOwn = (await tovik.find("zqt01")).results[0];
    await refs(tovik, "r-t-1", { refer: { key: "docs/quay-2", revision: 1, order: 1, fields: ["quay list zqt07", "team south"] } });
    await tovik.offer(user("t-leased", T_LEASED));
    w = await tovik.work();
    await tovik.offer(user("t-wait", T_WAIT));
    const q = "zqm01 zqt01 zqt04 zqt05 zqt07 diff pager branch prefix report viewer commit";
    const mirelSees = async () => bare(await mirel.find(q)) + bare(await mirel.ask("find", { handle: mirel.handle, deadline_ms: 5000, query: "quay list team zqt07", sources: ["host_references"], limit: 8 })) + bare(await mirel.work());
    const before = await mirelSees();
    // Wait out the store's write-ahead log, so that each count is of the stores' own files.
    const row = async (act: string, said: unknown) => {
        await new Promise((r) => setTimeout(r, 1500));
        table.push({ act, said, his_words_under_the_data_root: his(), show: op(["workspace", "show", "--workspace", "ward"]), mirel_answered_as_before: (await mirelSees()) === before });
    };
    await row("0. the evening before: one record kept for him, one reference, one part leased, one part waiting", null);
    const ended = await tovik.ask("end", { handle: tovik.handle });
    await tovik.end();
    await row("1. the host ends his binding and his gateway (`end`)", ended.outcome);
    await row("2. the operator erases the one record that was kept for him (`workspace erase-record --principal tovik`)", op(["workspace", "erase-record", "--workspace", "ward", "--key", tOwn.key, "--operator", "op-1", "--principal", "tovik"]));
    await row("3. the prototype: the operator drops what waits under his name (`workspace drop-waiting --principal tovik`)", op(["workspace", "drop-waiting", "--workspace", "ward", "--principal", "tovik"]));
    await row("3b. the same command once more, and under the name of the one who stays, who has nothing waiting", [op(["workspace", "drop-waiting", "--workspace", "ward", "--principal", "tovik"]), op(["workspace", "drop-waiting", "--workspace", "ward", "--principal", "mirel"])]);
    // A newcomer is given his name. Her host has a session of its own first, then the session name of his host.
    const fresh = new Gateway(s, "newcomer");
    await fresh.bind("ward", "tovik", "s-9", both);
    const found9 = await fresh.find(q);
    const refs9 = await fresh.ask("find", { handle: fresh.handle, deadline_ms: 5000, query: "quay list team zqt07", sources: ["host_references"], limit: 8 });
    const work9 = await fresh.work();
    await fresh.end();
    await row("4. a newcomer is bound under his name with a host session of her own", { find_memory: found9.results, find_references: refs9.results, work: work9.outcome });
    const same = new Gateway(s, "newcomer2");
    await same.bind("ward", "tovik", "s-1", both);
    const work1 = await same.work();
    const handed = work1.outcome === "work" ? JSON.parse(work1.prompt).messages.map((m: any) => m.text) : [];
    const taken = work1.outcome === "work" ? (await same.result(work1.work_id, extraction(work1, ["zqt04", "zqt05"]))).outcome : "no work";
    const found1 = await same.find(q);
    const read1 = [];
    for (const r of found1.results ?? []) read1.push((await same.read(r.key, r.revision)).content?.summary);
    await same.end();
    await row("5. her host is bound under his name and his host session's name, asks for work, runs it and hands it back", { work: work1.outcome, texts_handed_to_her_host: handed, result: taken, she_now_finds_and_reads: read1 });
    table.push({ act: "6. no delete of the workspace is needed: what the one who stays finds", said: (await mirel.find(q)).results });
    await mirel.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(table, null, 1));
