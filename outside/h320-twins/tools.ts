// The questions through the gateway's tool mode (`eidnara-host gateway --tools '<bind>'`, the Model Context
// Protocol on standard input and output): every query is a `memory_find` followed by a `memory_read` of every
// result. Prints one JSON line a call, the contract's answer as the tool gave it in `structuredContent` (or the
// call's error), and writes the time of every call to <times file> as "id<TAB>kind<TAB>1<TAB>milliseconds".
// usage: bun asktools.ts <eidnara-host> <bind json with request_id> <queries.json> <times file>
//        (the environment names the data root)
import { readFileSync, writeFileSync } from "node:fs";

const [launcher, bindText, queriesFile, timesFile] = process.argv.slice(2);
if (!launcher || !bindText || !queriesFile || !timesFile) throw new Error("usage");
const queries = JSON.parse(readFileSync(queriesFile, "utf8")) as string[];
const child = Bun.spawn([launcher, "gateway", "--tools", bindText], { stdin: "pipe", stdout: "pipe", stderr: "ignore", env: process.env });
const reader = child.stdout.getReader();
const decoder = new TextDecoder();
let buffered = "";
async function line(): Promise<string> {
    for (;;) {
        const at = buffered.indexOf("\n");
        if (at >= 0) {
            const text = buffered.slice(0, at);
            buffered = buffered.slice(at + 1);
            return text;
        }
        const { value, done } = await reader.read();
        if (done) throw new Error(`the tool server ended: ${buffered}`);
        buffered += decoder.decode(value, { stream: true });
    }
}
let next = 0;
const times: string[] = [];
async function call(method: string, params: unknown, label: string, kind: string): Promise<Record<string, unknown>> {
    next += 1;
    const id = next;
    const from = performance.now();
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    await child.stdin.flush();
    for (;;) {
        const answer = JSON.parse(await line()) as Record<string, unknown>;
        if (answer.id !== id) continue;
        times.push(`${label}\t${kind}\t1\t${(performance.now() - from).toFixed(3)}`);
        return answer;
    }
}
const started = await call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h310-born-again", version: "0" } }, "initialize", "initialize");
console.log(JSON.stringify({ initialize: (started.result as { protocolVersion?: string } | undefined)?.protocolVersion ?? started.error }));
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
await child.stdin.flush();
const answerOf = (reply: Record<string, unknown>) => (reply.result as { structuredContent?: unknown } | undefined)?.structuredContent ?? { error: reply.error ?? reply.result };
let n = 0;
for (const query of queries) {
    n += 1;
    const id = `q${String(n).padStart(2, "0")}`;
    const found = answerOf(await call("tools/call", { name: "memory_find", arguments: { query, sources: ["memory"], limit: 32 } }, id, "find")) as { results?: { source: string; key: string; revision: number }[] };
    console.log(JSON.stringify({ query, ...found }));
    let k = 0;
    for (const result of found.results ?? []) {
        k += 1;
        const read = answerOf(await call("tools/call", { name: "memory_read", arguments: { source: result.source, key: result.key, revision: result.revision } }, `${id}.r${k}`, "read"));
        console.log(JSON.stringify(read));
    }
}
writeFileSync(timesFile, `${times.join("\n")}\n`);
child.stdin.end();
await child.exited;
process.exit(0);
