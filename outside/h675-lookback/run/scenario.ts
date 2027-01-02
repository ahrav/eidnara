// One sentence, given out and taken back, on the gateway's road. Each step is one start of this program;
// the keys it learns are kept in state.json, and every request and answer in records/<step>.jsonl.
// usage: bun scenario.ts <give|correct|reads|quoteagain> [root]
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { Gateway, sleep } from "./gw.ts";
import { scripted } from "./model.ts";

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const STATE = `${R}/state.json`;
const state: Record<string, any> = existsSync(STATE) ? JSON.parse(readFileSync(STATE, "utf8")) : {};
const save = () => writeFileSync(STATE, `${JSON.stringify(state, null, 1)}\n`);
const say = (label: string, value: unknown) => console.log(`${label}: ${JSON.stringify(value)}`);

export const S1 = "Deploys to the harbor cluster always go through the quexalimb gate before noon.";
export const S2 = "Correction: deploys to the harbor cluster now go through the vandrospel gate before noon.";
const QUOTE = `Release checklist, in the user's words: "${S1}"`;
const RESTATED = "Run the Quexalimb gate ahead of every harbor-cluster deploy, mornings only.";
const OPERATIONS = ["find", "read", "write", "capture", "infer"];

async function captured(gw: Gateway, id: string, text: string): Promise<void> {
    say("offer", await gw.call("capture", { offer: { parts: [{ id, by: "user", text }] } }));
    for (let asked = 0; asked < 120; asked++) {
        const work = await gw.call("capture", { work: {} });
        if (work.outcome === "work") {
            say("work.prompt", work.prompt);
            const output = scripted(work);
            say("scripted output", output);
            say("result", await gw.call("capture", { result: { work_id: work.work_id, output } }));
            return;
        }
        await sleep(500);
    }
    throw new Error("no work was handed out");
}

async function found(gw: Gateway, query: string): Promise<any[]> {
    const answer = await gw.call("find", { query, sources: ["memory"], limit: 32 });
    say(`find ${query}`, answer);
    return answer.results ?? [];
}

const step = process.argv[2];
const root = process.argv[3] ?? "a";
mkdirSync(`${R}/records`, { recursive: true });
mkdirSync(`${R}/host`, { recursive: true });

if (step === "give") {
    const gw = new Gateway(root, `${R}/records/give.jsonl`);
    say("bind", await gw.bind("ws-harbor", "ana", "s1", OPERATIONS));
    await captured(gw, "m1", S1);
    let results: any[] = [];
    for (let i = 0; i < 20 && results.length === 0; i++) { await sleep(500); results = await found(gw, "quexalimb"); }
    const first = results[0];
    const read = await gw.call("read", { source: "memory", key: first.key, revision: first.revision });
    say("read", read);
    state.k1 = { key: first.key, revision: first.revision };
    // The handed-over copy: what a host keeps for a task that will start again (key, revision and the text it used).
    writeFileSync(`${R}/host/saved-context.json`, `${JSON.stringify({ saved_for: "the resumed task", key: first.key, revision: first.revision, content: read.content, provenance: read.provenance }, null, 1)}\n`);
    const quote = await gw.call("write", { source: "memory", write_id: randomBytes(16).toString("hex"), put: { content: { category: "PROJECT_RULES", summary: QUOTE, rationale: "Quoted from the project's memory while drafting the release checklist." } } });
    say("put quote", quote);
    state.k2 = { key: quote.key, revision: quote.revision };
    const restated = await gw.call("write", { source: "memory", write_id: randomBytes(16).toString("hex"), put: { content: { category: "PROJECT_RULES", summary: RESTATED, rationale: "Restated for the on-call runbook." } } });
    say("put restated", restated);
    state.k3 = { key: restated.key, revision: restated.revision };
    save();
    await found(gw, "quexalimb");
    say("exit", await gw.close());
} else if (step === "correct") {
    const gw = new Gateway(root, `${R}/records/correct.jsonl`);
    say("bind", await gw.bind("ws-harbor", "ana", "s2", OPERATIONS));
    await captured(gw, "m2", S2);
    await sleep(1500);
    const results = await found(gw, "vandrospel");
    if (results[0]) { state.k1b = { key: results[0].key, revision: results[0].revision }; save(); }
    await found(gw, "quexalimb");
    say("exit", await gw.close());
} else if (step === "reads") {
    // What each holder of a saved pair is told when it asks again: the resumed task's Read of k1, k2 and k3, and two Finds.
    const label = process.argv[4] ?? "reads";
    const gw = new Gateway(root, `${R}/instrument/${label}.jsonl`);
    const workspace = process.argv[5] ?? "ws-harbor";
    say("bind", await gw.bind(workspace, "ana", "s3", ["find", "read"]));
    for (const name of ["k1", "k1b", "k2", "k3"]) {
        const pair = state[name];
        if (!pair) continue;
        say(`read ${name} ${pair.key}@${pair.revision}`, await gw.call("read", { source: "memory", key: pair.key, revision: pair.revision }));
    }
    for (const result of await found(gw, "quexalimb")) say(`  read ${result.key}`, await gw.call("read", { source: "memory", key: result.key, revision: result.revision }));
    for (const result of await found(gw, "vandrospel")) say(`  read ${result.key}`, await gw.call("read", { source: "memory", key: result.key, revision: result.revision }));
    say("exit", await gw.close());
} else {
    console.error("usage: bun scenario.ts <give|correct|reads> [root] [label] [workspace]");
    process.exit(2);
}
