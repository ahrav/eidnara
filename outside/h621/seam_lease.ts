// Seam "a correction of his in a lease of hers": what a lease of the one who stays (Mirel) is shown of a record that the
// workspace reads and that the one who leaves (Tovik) wrote and corrects, what her result does where his correction, his
// retirement or the operator's erase of it lands while she holds the lease, and what of his words stands afterwards.
import { Gateway, scene, stop, host, extraction, count, scan } from "./lib";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rule = (summary: string) => ({ content: { category: "CONFIG_VALUES", summary, rationale: "" } });
const W1 = "The nightly build writes every log below the directory zqt10.";
const W2 = "The nightly build writes every log below the directory zqt11.";
const rows: Record<string, unknown> = {};
const s = scene("ls");
const data = join(s.root, "data");
const shown = (w: any) => (w.outcome === "work" ? { sources: JSON.parse(w.prompt).messages, existing_memories: JSON.parse(w.prompt).existing_memories } : { outcome: w.outcome });
const readAll = async (g: Gateway, query: string) => {
    const found = await g.find(query);
    const out = [];
    for (const r of found.results ?? []) {
        const read = await g.read(r.key, r.revision);
        out.push({ key: r.key, revision: r.revision, provenance: r.provenance, label: r.label, outcome: read.outcome, summary: read.content?.summary, rationale: read.content?.rationale });
    }
    return { sources: found.sources, results: out };
};
const his = () => {
    const found = scan(data, ["zqt10", "zqt11"]);
    return found;
};
try {
    const mirel = new Gateway(s, "mirel");
    const tovik = new Gateway(s, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1");
    const w = await tovik.write("w-t-1", { put: rule(W1) });
    rows["0_tovik_put_for_the_workspace"] = w;

    // A. Her lease is taken; his correction lands; her result names the listed entry as what her sentence contests.
    await mirel.offer(user("m-a", "The nightly build writes every log below the directory zqm10 now."));
    const la = await mirel.work();
    rows["A1_her_lease_is_shown"] = { ...shown(la), zqt10_in_lease: count(JSON.stringify(la), "zqt10") };
    rows["A2_his_correction_while_she_holds_it"] = await tovik.write("w-t-2", { correct: { key: w.key, revision: 1, ...rule(W2) } });
    if (la.outcome === "work") {
        const prompt = JSON.parse(la.prompt);
        const listed = (prompt.existing_memories as any[]).find((e) => JSON.stringify(e).includes("zqt10"));
        const src = prompt.messages[0];
        const memory: any = { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting" };
        if (listed) memory.contests = [listed.id];
        rows["A3_her_output_names"] = listed ? { contests: listed.id } : "no entry of his was listed";
        rows["A3_her_result"] = (await mirel.result(la.work_id, JSON.stringify({ version: 1, decisions: [{ message_id: src.id, memories: [memory] }] }))).outcome;
    }
    rows["A4_mirel_finds"] = await readAll(mirel, "nightly build log directory zqm10 zqt10 zqt11");
    rows["A4_tovik_finds"] = await readAll(tovik, "nightly build log directory zqm10 zqt10 zqt11");
    rows["A5_mirel_next_work"] = shown(await mirel.work());

    // B. A second lease of hers, which is shown his corrected text; he retires the record while she holds it; her result
    // says that her sentence repeats the listed entry.
    await mirel.offer(user("m-b", W2));
    let lb: any = { outcome: "idle" };
    for (let t = 0; t < 20 && lb.outcome !== "work"; t += 1) {
        lb = await mirel.work();
        if (lb.outcome !== "work") await new Promise((r) => setTimeout(r, 500));
    }
    rows["B1_her_second_lease_is_shown"] = { ...shown(lb), zqt11_in_lease: count(JSON.stringify(lb), "zqt11"), zqt10_in_lease: count(JSON.stringify(lb), "zqt10") };
    rows["B2_his_retire_while_she_holds_it"] = await tovik.write("w-t-3", { retire: { key: w.key, revision: 2 } });
    if (lb.outcome === "work") {
        const prompt = JSON.parse(lb.prompt);
        const listed = (prompt.existing_memories as any[]).find((e) => JSON.stringify(e).includes("zqt11"));
        const src = prompt.messages.find((m: any) => m.text.includes("zqt11")) ?? prompt.messages[0];
        const memory: any = { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting" };
        if (listed) memory.duplicate_of = listed.id;
        const decisions = prompt.messages.map((m: any) => ({ message_id: m.id, memories: m.id === src.id ? [memory] : [] }));
        rows["B3_her_output_names"] = listed ? { duplicate_of: listed.id } : "no entry of his was listed";
        rows["B3_her_result"] = (await mirel.result(lb.work_id, JSON.stringify({ version: 1, decisions }))).outcome;
    }
    rows["B4_mirel_finds"] = await readAll(mirel, "nightly build log directory zqm10 zqt10 zqt11");
    // He leaves; the operator erases the record that he wrote for the workspace.
    await tovik.end();
    rows["C1_his_words_before_the_erase"] = his();
    const erased = host(s, ["workspace", "erase-record", "--workspace", "ward", "--key", w.key, "--operator", "op-1"]);
    rows["C2_operator_erases_his_record"] = `${erased.status}: ${erased.out.trim() || erased.err.trim().split(";")[0]}`;
    await new Promise((r) => setTimeout(r, 1500));
    rows["C3_his_words_behind_the_erase"] = his();
    rows["C4_mirel_finds_behind_the_erase"] = await readAll(mirel, "nightly build log directory zqm10 zqt10 zqt11");
    rows["C5_mirel_next_work"] = shown(await mirel.work());
    rows["show"] = host(s, ["workspace", "show", "--workspace", "ward"]).out.trim();
    await mirel.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
