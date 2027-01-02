// Seams "the night shift" (a work leased to whoever asks; a lease taken by one and answered by the other) and "the key
// that two sign for" (an output that names the other's record). Two people of one workspace, each with words of her own.
import { Gateway, scene, stop, host, extraction, count } from "./lib";

const M_OWN = "Show me every diff in the pager zqm01.";
const M_PUT = "The nightly build writes every log below the directory zqm02.";
const M_WAIT = "Open every report for me in the viewer zqm03.";
const M_LEASED = "Write every commit title in the present tense zqm04.";
const T_OWN = "Start every branch name with the prefix zqt01.";
const T_FORGE = "Show me no diff in the pager at all zqt02.";
const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("shift");
try {
    const mirel = new Gateway(s, "mirel");
    const tovik = new Gateway(s, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1");

    // Mirel: one statement of her own, captured; one put for the workspace.
    await mirel.offer(user("m-own", M_OWN));
    let w = await mirel.work();
    rows.mirel_capture = (await mirel.result(w.work_id, extraction(w, ["zqm01"]))).outcome;
    const mOwn = (await mirel.find("zqm01")).results[0];
    const mPut = await mirel.write("w-m-1", { put: { content: { category: "FACT", summary: M_PUT, rationale: "" } } });
    rows.mirel_own = mOwn;
    rows.mirel_put = mPut;

    // 1. Mirel hands a part in and asks for no work. Tovik asks.
    await mirel.offer(user("m-wait", M_WAIT));
    const t1 = await tovik.work();
    rows["1_tovik_work_while_mirels_part_waits"] = { outcome: t1.outcome, zqm_in_answer: count(JSON.stringify(t1), "zqm") };

    // 2. Tovik's own part: what his work holds beside it.
    await tovik.offer(user("t-own", T_OWN));
    const t2 = await tovik.work();
    const existing = t2.outcome === "work" ? JSON.parse(t2.prompt).existing_memories : null;
    rows["2_tovik_work_of_his_own_part"] = {
        outcome: t2.outcome,
        sources: t2.outcome === "work" ? JSON.parse(t2.prompt).messages : null,
        existing_memories: existing,
        zqm01_own_of_mirel: count(JSON.stringify(t2), "zqm01"),
        zqm02_put_of_mirel: count(JSON.stringify(t2), "zqm02"),
        zqm03_waiting_of_mirel: count(JSON.stringify(t2), "zqm03"),
    };

    // 3. Mirel takes her lease while Tovik holds his: one lease at a time for a workspace and principal.
    const m3 = await mirel.work();
    rows["3_mirel_work_while_tovik_holds_a_lease"] = { outcome: m3.outcome, zqt_in_answer: count(JSON.stringify(m3), "zqt") };

    // 4. Tovik answers Mirel's lease: with an output, then with an outcome.
    if (m3.outcome === "work") {
        const forged = JSON.stringify({ version: 1, decisions: JSON.parse(m3.prompt).messages.map((m: any) => ({ message_id: m.id, memories: [{ category: "CONFIG_VALUES", content: T_FORGE, quote: m.text, speaker: "user" }] })) });
        rows["4a_tovik_result_under_mirels_lease"] = (await tovik.result(m3.work_id, forged)).outcome;
        rows["4b_tovik_refused_under_mirels_lease"] = (await tovik.outcome(m3.work_id, "refused")).outcome;
        rows["4c_mirel_result_under_her_lease_after"] = (await mirel.result(m3.work_id, extraction(m3, ["zqm03"]))).outcome;
    }
    // 5. Mirel answers Tovik's lease; then Tovik, with an output that names Mirel's own record in every way the prompt's
    // grammar has: replaces, duplicate_of, contests.
    if (t2.outcome === "work") {
        rows["5a_mirel_result_under_toviks_lease"] = (await mirel.result(t2.work_id, extraction(t2, ["zqt01"]))).outcome;
        const src = JSON.parse(t2.prompt).messages[0];
        const naming = JSON.stringify({ version: 1, decisions: [{ message_id: src.id, memories: [
            { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting", replaces: mOwn.key },
        ] }] });
        rows["5b_tovik_result_that_replaces_mirels_own_key"] = (await tovik.result(t2.work_id, naming)).outcome;
    }
    // What stands now, to each.
    const mAfter = await mirel.read(mOwn.key, mOwn.revision);
    rows["6_mirel_reads_her_own_after"] = mAfter;
    rows["6_tovik_reads_mirels_own_key"] = await tovik.read(mOwn.key, mOwn.revision);
    rows["6_tovik_reads_a_key_never_written"] = await tovik.read("mem_00000000000000000000000000000000", 1);
    const tFound = await tovik.find("zqt01 zqt02 zqm01 zqm02 zqm03 zqm04 pager diff");
    rows["7_tovik_find"] = tFound;
    const tRead = [];
    for (const r of tFound.results ?? []) tRead.push(await tovik.read(r.key, r.revision));
    rows["7_tovik_reads"] = tRead;
    const mFound = await mirel.find("zqt01 zqt02 zqm01 zqm02 zqm03 zqm04 pager diff");
    rows["8_mirel_find"] = mFound;
    const mRead = [];
    for (const r of mFound.results ?? []) mRead.push(await mirel.read(r.key, r.revision));
    rows["8_mirel_reads"] = mRead;
    // Tovik's next work, if the piece came back.
    const t9 = await tovik.work();
    rows["9_tovik_next_work"] = { outcome: t9.outcome, existing_memories: t9.outcome === "work" ? JSON.parse(t9.prompt).existing_memories : null, sources: t9.outcome === "work" ? JSON.parse(t9.prompt).messages : null };
    rows["show"] = host(s, ["workspace", "show", "--workspace", "ward"]).out.trim();
    rows["mirel_gateway_log_zqt"] = count((await mirel.end()).stderr, "zqt");
    rows["tovik_gateway_log_zqm"] = count((await tovik.end()).stderr, "zqm");
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
