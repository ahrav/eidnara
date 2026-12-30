// One bound gateway and a list of requests: prints the Bind's answer (the handle hidden) and each answer line.
// usage: bun gw.ts <eidnara-host> <bind json without request_id> <requests.jsonl> [gateway option]...
// A request line is one JSON object with one member (find, read, write, reach, end, capture); the handle and, where
// absent, a request_id and a deadline are added here. A line `{"find_read": {"query": ...}}` sends a Find of `memory`
// (or of the listed sources) and a Read of every result. The environment names the data root.
import { readFileSync } from "node:fs";

const [launcher, bindText, requestsFile, ...options] = process.argv.slice(2);
if (!launcher || !bindText || !requestsFile) throw new Error("usage");
const lines = readFileSync(requestsFile, "utf8").split("\n").filter((text) => text.trim() !== "");
const child = Bun.spawn([launcher, "gateway", ...options], { stdin: "pipe", stdout: "pipe", stderr: "ignore", env: process.env });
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
        if (done) throw new Error(`the gateway ended: ${buffered}`);
        buffered += decoder.decode(value, { stream: true });
    }
}
async function ask(request: unknown): Promise<Record<string, unknown>> {
    child.stdin.write(`${JSON.stringify(request)}\n`);
    await child.stdin.flush();
    return JSON.parse(await line()) as Record<string, unknown>;
}
const bound = await ask({ bind: { request_id: "bind", ...(JSON.parse(bindText) as Record<string, unknown>) } });
const handle = bound.handle as string | undefined;
console.log(JSON.stringify({ ...bound, handle: handle === undefined ? undefined : "<handle>" }));
let n = 0;
if (handle !== undefined) {
    for (const text of lines) {
        n += 1;
        const request = JSON.parse(text) as Record<string, Record<string, unknown>>;
        const [kind] = Object.keys(request);
        const body = request[kind];
        if (kind === "find_read") {
            const sources = (body.sources as string[] | undefined) ?? ["memory"];
            const found = await ask({ find: { request_id: `q${n}`, handle, query: body.query, sources, limit: body.limit ?? 32, deadline_ms: 5000 } });
            console.log(JSON.stringify({ query: body.query, ...found }));
            let k = 0;
            for (const result of (found.results ?? []) as { source: string; key: string; revision: number }[]) {
                k += 1;
                console.log(JSON.stringify(await ask({ read: { request_id: `q${n}.r${k}`, handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5000 } })));
            }
            continue;
        }
        const filled: Record<string, unknown> = { request_id: `r${n}`, handle, ...body };
        if (kind !== "reach" && kind !== "end" && filled.deadline_ms === undefined) filled.deadline_ms = 5000;
        console.log(JSON.stringify(await ask({ [kind]: filled })));
    }
}
child.stdin.end();
await child.exited;
process.exit(0);
