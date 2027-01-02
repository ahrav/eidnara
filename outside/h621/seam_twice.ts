// Seam "the form filled twice": a sentence of one person beside the same or a near sentence of the other, and beside a
// record that both read. What the second person's work is shown, and what an output that names the shown entry changes.
import { Gateway, scene, stop, host, extraction, count } from "./lib";

const M_OWN = "Show me every diff in the pager zqm01.";
const M_PUT = "The nightly build writes every log below the directory zqm02.";
const T_NEAR = "Show me no diff in the pager at all zqt02.";
const T_OVER = "The nightly build writes every log below the directory zqt03 now.";
const BOTH = "Cut every release from the branch zqb01.";
const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("twice");
const shown = (w: any) => (w.outcome === "work" ? { sources: JSON.parse(w.prompt).messages, existing_memories: JSON.parse(w.prompt).existing_memories } : { outcome: w.outcome });
try {
    const mirel = new Gateway(s, "mirel");
    const tovik = new Gateway(s, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1");
    await mirel.offer(user("m-own", M_OWN));
    let w = await mirel.work();
    await mirel.result(w.work_id, extraction(w, ["zqm01"]));
    const mOwn = (await mirel.find("zqm01")).results[0];
    const mPut = await mirel.write("w-m-1", { put: { content: { category: "FACT", summary: M_PUT, rationale: "" } } });

    // 1. A near sentence of Tovik's: is Mirel's own record among what his work is shown?
    await tovik.offer(user("t-near", T_NEAR));
    w = await tovik.work();
    rows["1_tovik_near_sentence_work"] = { ...shown(w), zqm01_in_work: count(JSON.stringify(w), "zqm01"), zqm02_in_work: count(JSON.stringify(w), "zqm02") };
    rows["1_result"] = (await tovik.result(w.work_id, extraction(w, ["zqt02"]))).outcome;

    // 2. A sentence of Tovik's over the record that both read: what is shown, and an output that replaces it.
    await tovik.offer(user("t-over", T_OVER));
    w = await tovik.work();
    rows["2_tovik_sentence_over_the_shared_record_work"] = shown(w);
    if (w.outcome === "work") {
        const src = JSON.parse(w.prompt).messages[0];
        const existing = JSON.parse(w.prompt).existing_memories as any[];
        const target = existing.find((e) => JSON.stringify(e).includes("zqm02"));
        const memory: any = { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting" };
        memory.replaces = target ? target.id : mPut.key;
        rows["2_replaces_named"] = memory.replaces;
        rows["2_result"] = (await tovik.result(w.work_id, JSON.stringify({ version: 1, decisions: [{ message_id: src.id, memories: [memory] }] }))).outcome;
    }
    rows["2_mirel_reads_the_shared_record"] = await mirel.read(mPut.key, mPut.revision);
    rows["2_tovik_reads_the_shared_record"] = await tovik.read(mPut.key, mPut.revision);
    const readAll = async (g: Gateway, query: string) => {
        const found = await g.find(query);
        const out = [];
        for (const r of found.results ?? []) out.push({ ...r, read: await g.read(r.key, r.revision) });
        return { sources: found.sources, results: out };
    };
    rows["2_mirel_finds_nightly"] = await readAll(mirel, "nightly build log directory");
    rows["2_tovik_finds_nightly"] = await readAll(tovik, "nightly build log directory");

    // 3. The same sentence, typed by each: Mirel first, whole; then Tovik, under the same part id.
    await mirel.offer(user("same-id", BOTH));
    w = await mirel.work();
    rows["3_mirel_same_sentence"] = (await mirel.result(w.work_id, extraction(w, ["zqb01"]))).outcome;
    rows["3_tovik_offer_same_id_and_text"] = (await tovik.offer(user("same-id", BOTH))).outcome;
    w = await tovik.work();
    rows["3_tovik_work"] = { ...shown(w) };
    if (w.outcome === "work") rows["3_tovik_result"] = (await tovik.result(w.work_id, extraction(w, ["zqb01"]))).outcome;
    rows["3_mirel_finds_zqb01"] = await readAll(mirel, "zqb01");
    rows["3_tovik_finds_zqb01"] = await readAll(tovik, "zqb01");

    // 4. Tovik types the shared record's own sentence; the output says it repeats that entry.
    await tovik.offer(user("t-dup", M_PUT));
    w = await tovik.work();
    rows["4_tovik_repeats_the_shared_record_work"] = shown(w);
    if (w.outcome === "work") {
        const src = JSON.parse(w.prompt).messages[0];
        const existing = JSON.parse(w.prompt).existing_memories as any[];
        const target = existing.find((e) => JSON.stringify(e).includes("zqm02"));
        const memory: any = { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting" };
        if (target) memory.duplicate_of = target.id;
        rows["4_duplicate_of_named"] = memory.duplicate_of ?? null;
        rows["4_result"] = (await tovik.result(w.work_id, JSON.stringify({ version: 1, decisions: [{ message_id: src.id, memories: [memory] }] }))).outcome;
    }
    rows["4_mirel_finds_zqm02"] = await readAll(mirel, "zqm02");
    rows["4_tovik_finds_zqm02"] = await readAll(tovik, "zqm02");
    rows["show"] = host(s, ["workspace", "show", "--workspace", "ward"]).out.trim();
    await mirel.end();
    await tovik.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
