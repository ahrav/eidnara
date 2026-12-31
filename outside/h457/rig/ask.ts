// ask.ts <eidnara-host> <workspace> <query> [directory]: one launch of the gateway's tool mode as the README words it
// (version 1, or versions 1 and 2 where ASK_V2=1), one memory_find for the query and one memory_read for each result.
// Prints one line a step: the Find's sources and results, then each Read's outcome with the summary it returned.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

const [host, workspace, query, directory] = process.argv.slice(2);
const bind: Record<string, unknown> = {
    request_id: "launch",
    versions: process.env.ASK_V2 === "1" ? [1, 2] : [1],
    workspace,
    principal: process.env.ASK_PRINCIPAL ?? "me",
    host_session: "tools-1",
    sources: ["memory"],
    operations: ["find", "read"],
};
if (directory !== undefined) {
    bind.directory = directory;
    bind.existing_project = true;
}
const child = spawn(host, ["gateway", "--tools", JSON.stringify(bind)], { stdio: ["pipe", "pipe", "pipe"] });
let stderr = "";
child.stderr.on("data", (chunk) => (stderr += chunk));
const lines = createInterface({ input: child.stdout });
const waiting = new Map<number, (value: any) => void>();
lines.on("line", (line) => {
    const message = JSON.parse(line);
    const resolve = waiting.get(message.id);
    if (resolve) {
        waiting.delete(message.id);
        resolve(message);
    }
});
let next = 1;
function call(method: string, params: unknown): Promise<any> {
    const id = next++;
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    return new Promise((resolve, reject) => {
        waiting.set(id, resolve);
        setTimeout(() => reject(new Error(`no answer to ${method} within 20 s; stderr: ${stderr}`)), 20_000);
    });
}
child.on("exit", (code) => {
    if (waiting.size > 0) {
        console.log(JSON.stringify({ gateway_exit: code, stderr: stderr.trim() }));
        process.exit(3);
    }
});
await call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "seat-h457", version: "0" } });
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const find = await call("tools/call", { name: "memory_find", arguments: { query, sources: ["memory"], limit: 8 } });
const answer = find.result?.structuredContent ?? find;
console.log(JSON.stringify({ find: { query, workspace, sources: answer.sources, results: answer.results, refusal: answer.refusal } }));
for (const result of answer.results ?? []) {
    const read = await call("tools/call", { name: "memory_read", arguments: { source: result.source, key: result.key, revision: result.revision } });
    const got = read.result?.structuredContent ?? read;
    console.log(JSON.stringify({ read: { key: result.key, revision: result.revision, outcome: got.outcome, summary: got.content?.summary, refusal: got.refusal } }));
}
for (const key of (process.env.ASK_READ ?? "").split(",").filter((k) => k !== "")) {
    const [k, r] = key.split("@");
    const read = await call("tools/call", { name: "memory_read", arguments: { source: "memory", key: k, revision: Number(r ?? 1) } });
    const got = read.result?.structuredContent ?? read;
    console.log(JSON.stringify({ read_by_key: { key: k, revision: Number(r ?? 1), outcome: got.outcome, summary: got.content?.summary, key_now: got.key, revision_now: got.revision, refusal: got.refusal } }));
}
child.stdin.end();
await new Promise((resolve) => child.on("exit", resolve));
process.exit(0);
