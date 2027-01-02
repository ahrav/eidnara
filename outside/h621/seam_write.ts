// Seams on the `write` road, which no probe of the isolation target sends: one `write_id` from both, a `correct` and a
// `retire` of the other's own record, and the references of `host_references`, which stand for a workspace and principal.
import { Gateway, scene, stop, host, extraction, count } from "./lib";

const M_OWN = "Show me every diff in the pager zqm01.";
const user = (id: string, text: string) => [{ id, by: "user", text }];
const content = (summary: string) => ({ content: { category: "FACT", summary, rationale: "" } });
const rows: Record<string, unknown> = {};
const s = scene("write");
const refs = (g: Gateway, write_id: string, form: Record<string, unknown>) =>
    g.ask("write", { handle: g.handle, deadline_ms: 5000, source: "host_references", write_id, ...form });
const findRefs = (g: Gateway, query: string) =>
    g.ask("find", { handle: g.handle, deadline_ms: 5000, query, sources: ["host_references"], limit: 32 });
const bare = (answer: any) => {
    const { request_id: _, ...rest } = answer;
    return JSON.stringify(rest);
};
try {
    const mirel = new Gateway(s, "mirel");
    const tovik = new Gateway(s, "tovik");
    const more = { sources: ["memory", "host_references"] };
    rows.bind_mirel = (await mirel.bind("ward", "mirel", "s-1", more)).capabilities;
    await tovik.bind("ward", "tovik", "s-1", more);
    await mirel.offer(user("m-own", M_OWN));
    const w = await mirel.work();
    await mirel.result(w.work_id, extraction(w, ["zqm01"]));
    const mOwn = (await mirel.find("zqm01")).results[0];

    // 1. One write_id from both.
    const m1 = await mirel.write("w-same", { put: content("The ward has twelve beds zqm05.") });
    rows["1a_mirel_put_w-same"] = m1;
    rows["1b_tovik_put_w-same_equal_in_every_member"] = await tovik.write("w-same", { put: content("The ward has twelve beds zqm05.") });
    rows["1c_tovik_put_w-same_other_text"] = await tovik.write("w-same", { put: content("The ward has nine beds zqt05.") });
    rows["1d_tovik_put_w-fresh"] = await tovik.write("w-fresh", { put: content("The ward has nine beds zqt05.") });

    // 2. A correct and a retire of the other's own record, beside the same of a key never written.
    const never = "mem_00000000000000000000000000000000";
    const c1 = await tovik.write("w-c1", { correct: { key: mOwn.key, revision: mOwn.revision, ...content("Show me no diff zqt06.") } });
    const c0 = await tovik.write("w-c0", { correct: { key: never, revision: 1, ...content("Show me no diff zqt06.") } });
    const r1 = await tovik.write("w-r1", { retire: { key: mOwn.key, revision: mOwn.revision } });
    const r0 = await tovik.write("w-r0", { retire: { key: never, revision: 1 } });
    rows["2_tovik_correct_mirels_own"] = c1;
    rows["2_tovik_correct_never_written"] = c0;
    rows["2_correct_equal_but_for_the_request_id"] = bare(c1) === bare(c0);
    rows["2_tovik_retire_mirels_own"] = r1;
    rows["2_tovik_retire_never_written"] = r0;
    rows["2_retire_equal_but_for_the_request_id"] = bare(r1) === bare(r0);
    rows["2_mirel_reads_her_own_after"] = await mirel.read(mOwn.key, mOwn.revision);

    // 3. References: one key from both, each with an order of its own count.
    rows["3a_mirel_refer_K_rev4_order12"] = await refs(mirel, "r-m-1", { refer: { key: "docs/plan-7", revision: 4, order: 12, fields: ["harbor plan zqm07", "team north"] } });
    rows["3b_tovik_refer_K_rev7_order3"] = await refs(tovik, "r-t-1", { refer: { key: "docs/plan-7", revision: 7, order: 3, fields: ["quay list zqt07", "team south"] } });
    rows["3c_mirel_find_refs"] = await findRefs(mirel, "harbor plan quay list zqm07 zqt07 team");
    rows["3d_tovik_find_refs"] = await findRefs(tovik, "harbor plan quay list zqm07 zqt07 team");
    rows["3e_tovik_retire_K_order99"] = await refs(tovik, "r-t-2", { retire: { key: "docs/plan-7", revision: 7, order: 99 } });
    rows["3f_mirel_find_refs_after_toviks_retire"] = await findRefs(mirel, "harbor plan quay list zqm07 zqt07 team");
    rows["3g_tovik_find_refs_after_his_retire"] = await findRefs(tovik, "harbor plan quay list zqm07 zqt07 team");
    // A key that only Mirel handed in, retired by Tovik.
    rows["3h_mirel_refer_K2"] = await refs(mirel, "r-m-2", { refer: { key: "docs/rota-9", revision: 1, order: 1, fields: ["night rota zqm08"] } });
    rows["3i_tovik_retire_K2_of_mirel"] = await refs(tovik, "r-t-3", { retire: { key: "docs/rota-9", revision: 1, order: 50 } });
    rows["3j_tovik_retire_key_never_handed_in"] = await refs(tovik, "r-t-4", { retire: { key: "docs/none-0", revision: 1, order: 50 } });
    rows["3k_mirel_find_refs_after"] = await findRefs(mirel, "night rota zqm08 harbor plan");
    rows["show"] = host(s, ["workspace", "show", "--workspace", "ward"]).out.trim();
    await mirel.end();
    await tovik.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
