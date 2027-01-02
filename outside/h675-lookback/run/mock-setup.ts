// The mock recall, first half: twelve rules are typed and captured, each is read and saved by the host, and an agent
// makes seven records of each (and two that are made of none). usage: bun mock-setup.ts <give|correct>
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { Gateway, sleep } from "./gw.ts";
import { scripted } from "./model.ts";
import { RULES, decoys, made } from "./mock-texts.ts";
import { SETS } from "./sets.ts";

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const set = process.argv[3] ?? "mock";
const numbered = set === "numbered";
const MANIFEST = `${R}/mock/manifest-${set}.json`;
const OPERATIONS = ["find", "read", "write", "capture", "infer"];
const step = process.argv[2];

async function worked(gw: Gateway, parts: { id: string; by: string; text: string }[]): Promise<number> {
    console.log("offer:", JSON.stringify(await gw.call("capture", { offer: { parts } })));
    let pieces = 0;
    for (let idle = 0; idle < 12; ) {
        const work = await gw.call("capture", { work: {} });
        if (work.outcome === "work") {
            idle = 0;
            pieces += 1;
            const messages = JSON.parse(work.prompt).messages.length;
            console.log(`piece ${pieces}: ${messages} messages; result:`, JSON.stringify(await gw.call("capture", { result: { work_id: work.work_id, output: scripted(work) } })));
        } else {
            idle += 1;
            await sleep(500);
        }
    }
    return pieces;
}

if (step === "give") {
    const gw = new Gateway(SETS[set].source, `${R}/records/${set}-give.jsonl`);
    console.log("bind:", JSON.stringify(await gw.bind(`ws-${set}`, "ana", "s1", OPERATIONS)).slice(0, 120));
    await worked(gw, RULES.map((rule, index) => ({ id: `r${index}`, by: "user", text: rule.sentence })));
    const manifest: any = { workspace: `ws-${set}`, principal: "ana", numbered, rules: [] };
    const saved: any[] = [];
    for (const [index, rule] of RULES.entries()) {
        const found = await gw.call("find", { query: rule.word, sources: ["memory"], limit: 8 });
        if (found.results.length !== 1) throw new Error(`rule ${index}: ${JSON.stringify(found)}`);
        const { key, revision } = found.results[0];
        const read = await gw.call("read", { source: "memory", key, revision });
        saved.push({ saved_for: "the resumed task", key, revision, content: read.content });
        manifest.rules.push({ index, word: rule.word, sentence: rule.sentence, correction: rule.correction, key, revision, made: {}, decoys: {} });
    }
    writeFileSync(`${R}/host/${set}-saved-context.json`, `${JSON.stringify(saved, null, 1)}\n`);
    for (const [index, rule] of RULES.entries()) {
        const entry = manifest.rules[index];
        const next = (index + 1) % RULES.length;
        for (const [form, plain] of Object.entries(made(rule, RULES[next]))) {
            // In the numbered set the writer carries the number: the rationale names the pair that the record was made from.
            const from = form === "pool" ? [entry, manifest.rules[next]] : [entry];
            const content = numbered ? { ...plain, rationale: `${plain.rationale} (made from ${from.map((each: any) => `${each.key}@${each.revision}`).join(" and ")})` } : plain;
            const answer = await gw.call("write", { source: "memory", write_id: randomBytes(16).toString("hex"), put: { content: { category: "PROJECT_RULES", ...content } } });
            if (answer.outcome !== "written") throw new Error(`rule ${index} ${form}: ${JSON.stringify(answer)}`);
            entry.made[form] = { key: answer.key, ...content, sources: form === "pool" ? [index, next] : [index] };
        }
        for (const [form, content] of Object.entries(decoys(rule))) {
            const answer = await gw.call("write", { source: "memory", write_id: randomBytes(16).toString("hex"), put: { content: { category: "PROJECT_RULES", ...content } } });
            if (answer.outcome !== "written") throw new Error(`rule ${index} ${form}: ${JSON.stringify(answer)}`);
            entry.decoys[form] = { key: answer.key, ...content };
        }
    }
    writeFileSync(MANIFEST, `${JSON.stringify(manifest, null, 1)}\n`);
    console.log("manifest:", manifest.rules.length, "rules; exit", await gw.close());
} else if (step === "correct") {
    const manifest = JSON.parse(readFileSync(MANIFEST, "utf8"));
    const gw = new Gateway(SETS[set].source, `${R}/records/${set}-correct.jsonl`);
    console.log("bind:", JSON.stringify(await gw.bind(`ws-${set}`, "ana", "s2", OPERATIONS)).slice(0, 120));
    await worked(gw, RULES.map((rule, index) => ({ id: `c${index}`, by: "user", text: rule.correction })));
    await sleep(1000);
    for (const entry of manifest.rules) {
        const read = await gw.call("read", { source: "memory", key: entry.key, revision: entry.revision });
        entry.after_correction = read;
        console.log(`rule ${entry.index} read of the saved pair:`, JSON.stringify(read));
    }
    writeFileSync(MANIFEST, `${JSON.stringify(manifest, null, 1)}\n`);
    console.log("exit", await gw.close());
} else {
    console.error("usage: bun mock-setup.ts <give|correct>");
    process.exit(2);
}
