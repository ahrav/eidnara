// A check that fails on the build of 5636505c33 and is meant to pass once what was made from a memory is told of
// its correction and named at its erase, and once an exported file carries the erase to its receiver. It walks
// one sentence on the gateway's road, in a workspace of its own name, and prints one line a check.
//   1. behind a correction, a Read of an agent's quote of the old sentence has the label `outdated`;
//   2. the erase's line on standard output names the quote's key;
//   3. a file exported behind the erase names the erased key;
//   4. the import of that file, on a root that read an earlier file, names the erased key in what it prints.
// The shapes are the page's to choose; each check looks only for the key, or for the word `outdated`.
// usage: H675_ROOM=<room whose daemons a (source) and b (receiver) run> bun check-made-from.ts
import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { Gateway, sleep } from "./gw.ts";

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const tag = randomBytes(4).toString("hex");
const workspace = `ws-check-${tag}`;
const word = `yorrinthe${tag}`;
const S = `Releases of the tide tables are signed by the ${word} desk before they are printed.`;
const C = "Correction: releases of the tide tables are now signed by the duty officer before they are printed.";
const host = (root: string, ...args: string[]): string => {
    try { return execFileSync(`${R}/tools/host.sh`, [root, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }); } catch (error: any) { return `${error.stdout ?? ""}${error.stderr ?? ""}`; }
};
const exported = (name: string): string => {
    const file = `${R}/export/${workspace}-${name}.jsonl`;
    host("a", "workspace", "archive", "--workspace", workspace, "--operator", "check");
    const line = host("a", "workspace", "export", "--workspace", workspace, "--operator", "check", "--to", file);
    host("a", "workspace", "restore", "--workspace", workspace, "--operator", "check");
    return existsSync(file) ? `${line}\n${readFileSync(file, "utf8")}` : line;
};
const imported = (name: string) => host("b", "workspace", "import", "--workspace", workspace, "--operator", "check", "--from", `${R}/export/${workspace}-${name}.jsonl`, "--principal", "ana=ana");

mkdirSync(`${R}/export`, { recursive: true });
const gw = new Gateway("a", `${R}/instrument/check-${tag}.jsonl`);
await gw.bind(workspace, "ana", "s1", ["find", "read", "write", "capture", "infer"]);
const memory = (text: string) => ({ category: "PROJECT_RULES", content: text, quote: text, lifetime: "lasting", speaker: "user" });
async function piece(id: string, text: string, output: (prompt: any) => any): Promise<void> {
    await gw.call("capture", { offer: { parts: [{ id, by: "user", text }] } });
    for (let asked = 0; asked < 60; asked++) {
        const work = await gw.call("capture", { work: {} });
        if (work.outcome === "work") { await gw.call("capture", { result: { work_id: work.work_id, output: JSON.stringify(output(JSON.parse(work.prompt))) } }); return; }
        await sleep(500);
    }
    throw new Error("no work was handed out");
}
await piece("t1", S, (prompt) => ({ version: 1, decisions: [{ message_id: prompt.messages[0].id, memories: [memory(S)] }] }));
let found: any[] = [];
for (let tries = 0; tries < 20 && found.length === 0; tries++) { await sleep(500); found = (await gw.call("find", { query: word, sources: ["memory"], limit: 8 })).results ?? []; }
const record = found[0];
const quote = await gw.call("write", { source: "memory", write_id: randomBytes(16).toString("hex"), put: { content: { category: "PROJECT_RULES", summary: `Release checklist, in the user's words: "${S}"`, rationale: "Quoted from the project's memory." } } });
exported("1");
imported("1");
await piece("t2", C, (prompt) => ({ version: 1, decisions: [{ message_id: prompt.messages[0].id, memories: [{ ...memory(C), replaces: prompt.existing_memories.find((entry: any) => entry.can_replace)?.id }] }] }));
await sleep(1500);

const checks: [string, boolean, string][] = [];
const read = await gw.call("read", { source: "memory", key: quote.key, revision: quote.revision });
checks.push(["behind the correction, a Read of the quote has the label `outdated`", read.provenance?.label === "outdated", `outcome ${read.outcome}, label ${JSON.stringify(read.provenance?.label)}`]);
await gw.close();
let erase = "";
for (let round = 0; round < 10 && !erase.includes('"state":"done"'); round++) erase = host("a", "workspace", "erase-record", "--workspace", workspace, "--key", record.key, "--operator", "check", "--principal", "ana");
const line = erase.split("\n")[0];
checks.push(["the erase's line names the quote's key", line.includes(quote.key), line]);
const second = exported("2");
checks.push(["a file exported behind the erase names the erased key", second.split("\n").slice(1).join("\n").includes(record.key), second.split("\n")[0]]);
const told = imported("2");
checks.push(["the import of that file names the erased key", told.includes(record.key), told.split("\n")[0]]);

let failed = 0;
for (const [index, [name, passed, saw]] of checks.entries()) {
    if (!passed) failed += 1;
    console.log(`CHECK ${index + 1}: ${passed ? "PASS" : "FAIL"}: ${name}; saw: ${saw}`);
}
console.log(`record ${record.key}, quote ${quote.key}, workspace ${workspace}: ${checks.length - failed} of ${checks.length} checks pass`);
process.exit(failed === 0 ? 0 : 1);
