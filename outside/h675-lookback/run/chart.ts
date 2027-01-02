// A side run: does a later export carry a correction, or an erase, to a data root that read an earlier one?
// usage: bun chart.ts <give|correct|read> [root]
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway, sleep } from "./gw.ts";
const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const S = "Charts of the northern approach are corrected from the ospreywick bulletin every Friday.";
const C = "Correction: charts of the northern approach now follow the weekly tidewrack notice instead.";
const STATE = `${R}/chart-state.json`;
const state: any = existsSync(STATE) ? JSON.parse(readFileSync(STATE, "utf8")) : {};
const step = process.argv[2];
const root = process.argv[3] ?? "a";
const gw = new Gateway(root, `${R}/records/chart-${step}-${root}.jsonl`);
await gw.bind("ws-chart", "ana", step === "correct" ? "s2" : "s1", ["find", "read", "write", "capture", "infer"]);
const memory = (text: string) => ({ category: "PROJECT_RULES", content: text, quote: text, lifetime: "lasting", speaker: "user" });
async function piece(id: string, text: string, output: (prompt: any) => any): Promise<void> {
    await gw.call("capture", { offer: { parts: [{ id, by: "user", text }] } });
    for (let asked = 0; asked < 60; asked++) {
        const work = await gw.call("capture", { work: {} });
        if (work.outcome === "work") { console.log("result:", JSON.stringify(await gw.call("capture", { result: { work_id: work.work_id, output: JSON.stringify(output(JSON.parse(work.prompt))) } }))); return; }
        await sleep(500);
    }
}
if (step === "give") {
    await piece("n1", S, (prompt) => ({ version: 1, decisions: [{ message_id: prompt.messages[0].id, memories: [memory(S)] }] }));
    await sleep(1000);
    const found = await gw.call("find", { query: "ospreywick", sources: ["memory"], limit: 8 });
    state.key = found.results[0].key; state.revision = found.results[0].revision;
    writeFileSync(STATE, JSON.stringify(state));
    console.log("stored:", JSON.stringify(found.results));
} else if (step === "correct") {
    await piece("n2", C, (prompt) => ({ version: 1, decisions: [{ message_id: prompt.messages[0].id, memories: [{ ...memory(C), replaces: prompt.existing_memories.find((entry: any) => entry.can_replace)?.id }] }] }));
    await sleep(1000);
    console.log("read of the saved pair:", JSON.stringify(await gw.call("read", { source: "memory", key: state.key, revision: state.revision })));
} else {
    for (const revision of [1, 2]) console.log(`root ${root}: read ${state.key}@${revision}:`, JSON.stringify(await gw.call("read", { source: "memory", key: state.key, revision })).slice(0, 330));
    for (const query of ["ospreywick", "tidewrack"]) console.log(`root ${root}: find ${query}:`, JSON.stringify((await gw.call("find", { query, sources: ["memory"], limit: 8 })).results));
}
await gw.close();
