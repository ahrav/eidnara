// "The page numbers of the chart": every number and name that an answer to Tovik carries, played twice on a fresh data
// root each: alone, and with N acts of Mirel's laid between his. His own statement is corrected twice through `capture`
// (an output that names it under `replaces`) and once through `write`; the revisions, keys and listed ids that he is
// answered are compared between the two worlds.
import { Gateway, scene, stop, extraction, type Scene } from "./lib";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const content = (summary: string) => ({ content: { category: "CONFIG_VALUES", summary, rationale: "" } });

async function play(s: Scene, hers: number): Promise<Record<string, unknown>> {
    const tovik = new Gateway(s, "tovik");
    const mirel = new Gateway(s, "mirel");
    await tovik.bind("ward", "tovik", "s-1");
    await mirel.bind("ward", "mirel", "s-1");
    let m = 0;
    const herActs = async () => {
        for (let i = 0; i < hers; i += 1) {
            m += 1;
            // Each act of hers is a commit of the store: a statement of her own, then a correction of it through `write`.
            await mirel.offer(user(`m-${m}`, `Keep the harbour rule zqm number ${m} as it stands.`));
            const w = await mirel.work();
            if (w.outcome === "work") await mirel.result(w.work_id, extraction(w, ["zqm"]));
        }
    };
    const out: Record<string, unknown> = {};
    const state = async (id: string, text: string, replacesWord?: string) => {
        await tovik.offer(user(id, text));
        let w: any = { outcome: "idle" };
        for (let t = 0; t < 20 && w.outcome !== "work"; t += 1) {
            w = await tovik.work();
            if (w.outcome !== "work") await new Promise((r) => setTimeout(r, 300));
        }
        const prompt = JSON.parse(w.prompt);
        const src = prompt.messages[0];
        const memory: any = { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting" };
        const target = replacesWord ? (prompt.existing_memories as any[]).find((e) => e.content.includes(replacesWord)) : undefined;
        if (target) memory.replaces = target.id;
        const outcome = (await tovik.result(w.work_id, JSON.stringify({ version: 1, decisions: [{ message_id: src.id, memories: [memory] }] }))).outcome;
        return { listed: prompt.existing_memories, replaces: target?.id ?? null, outcome, max_output_tokens: w.max_output_tokens, lease_ms: w.lease_ms, system_bytes: w.system.length };
    };
    out["1_states"] = await state("t-1", "Start every branch name with the prefix zqt01.");
    out["1_find"] = (await tovik.find("branch prefix")).results;
    await herActs();
    out["2_corrects_by_capture"] = await state("t-2", "Start every branch name with the prefix zqt02 from now on, not zqt01.", "zqt01");
    out["2_find"] = (await tovik.find("branch prefix")).results;
    await herActs();
    out["3_corrects_by_capture_again"] = await state("t-3", "Start every branch name with the prefix zqt03 from now on, not zqt02.", "zqt02");
    const found = (await tovik.find("branch prefix")).results;
    out["3_find"] = found;
    await herActs();
    const head = found[0];
    out["4_corrects_by_write"] = head ? await tovik.write("w-t-1", { correct: { key: head.key, revision: head.revision, ...content("Start every branch name with the prefix zqt04.") } }) : null;
    out["4_find"] = (await tovik.find("branch prefix")).results;
    const put = await tovik.write("w-t-2", { put: content("The ward has nine beds zqt05.") });
    out["5_put"] = put;
    await herActs();
    out["6_correct_of_the_put"] = await tovik.write("w-t-3", { correct: { key: put.key, revision: put.revision, ...content("The ward has ten beds zqt06.") } });
    out["7_read_of_the_put_at_its_first_pair"] = await tovik.read(put.key, put.revision);
    await tovik.end();
    await mirel.end();
    return out;
}
const a = scene("na");
const b = scene("nb");
let alone: Record<string, unknown> = {};
let beside: Record<string, unknown> = {};
try {
    alone = await play(a, 0);
    beside = await play(b, 7);
} finally {
    stop(a);
    stop(b);
}
const strip = (x: unknown) => JSON.stringify(x).replace(/"request_id":"[^"]*",?/g, "");
const differing = Object.keys(alone).filter((k) => strip(alone[k]) !== strip(beside[k])).map((k) => ({ step: k, alone: alone[k], beside: beside[k] }));
console.log(JSON.stringify({ steps: Object.keys(alone).length, differing, alone }, null, 1));
