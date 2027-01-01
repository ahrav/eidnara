// Seat h495: one question through the prototype's gateway, word for word: the probe (a Find of `host_records` alone
// with an empty list), then the spanning Find with the service's best `limit` by the answer's terms, once with the
// records' texts and once with the terms each holds in the text's place. The handle is left out of what is printed.
// Run: bun show.ts <program> <limit> <question>
import { readFileSync } from "node:fs";
import { count } from "./terms";

const [program, limitText, query] = process.argv.slice(2);
if (!program || !limitText || !query) throw new Error("usage: bun show.ts <program> <limit> <question>");
const limit = Number(limitText);
const home = "/home/tsw/research/outside";
const scratch = readFileSync(`${home}/scratch-path`, "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: `${scratch}/d1`, EIDNARA_PROTOTYPE_TERMS: "1" };
const records: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/corpus/records.json`, "utf8"));
const child = Bun.spawn([program, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const decoder = new TextDecoder();
const reader = child.stdout.getReader();
let pending = "";
let handle = "";
async function ask(request: any, print = true): Promise<any> {
    const line = JSON.stringify(request);
    child.stdin.write(`${line}\n`);
    await child.stdin.flush();
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const got = pending.slice(0, at);
            pending = pending.slice(at + 1);
            if (print) {
                const shown = line.length > 700 ? `${line.slice(0, 500)} ... (${line.length} bytes) ... ${line.slice(-120)}` : line;
                console.log(`> ${shown.replaceAll(handle, "(handle)")}`);
                console.log(`< ${got.replaceAll(handle, "(handle)")}`);
            }
            return JSON.parse(got);
        }
        const more = await reader.read();
        if (more.done) throw new Error("the gateway's output ended");
        pending += decoder.decode(more.value, { stream: true });
    }
}
const bound = await ask({ bind: { request_id: "b1", versions: [2], workspace: "ws-h495", principal: "h495", host_session: "h495-show", sources: ["memory", "host_records"], operations: ["find", "read"] } }, false);
handle = bound.handle;
const probed = await ask({ find: { request_id: "f1", handle, query, sources: ["host_records"], limit: 1, deadline_ms: 5000, candidates: [] } });
const terms: string[] = probed.terms;
const best = records
    .map((record) => ({ record, held: count(record.text.toLowerCase(), terms) }))
    .filter((entry) => entry.held > 0)
    .sort((a, b) => b.held - a.held || (a.record.key < b.record.key ? -1 : 1))
    .slice(0, limit);
const withText = best.map(({ record }) => ({ source: "host_records", key: record.key, revision: 1, fields: [record.text] }));
const withTerms = best.map(({ record }) => ({ source: "host_records", key: record.key, revision: 1, fields: [terms.filter((term) => record.text.toLowerCase().includes(term)).join(" ")] }));
await ask({ find: { request_id: "f2", handle, query, sources: ["memory", "host_records"], limit, deadline_ms: 5000, candidates: withText } });
await ask({ find: { request_id: "f3", handle, query, sources: ["memory", "host_records"], limit, deadline_ms: 5000, candidates: withTerms } });
child.stdin.end();
await child.exited;
