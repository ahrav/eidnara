// The thirty questions through the gateway: fifteen queries under two bindings of one workspace, each Find followed by a
// Read of every result. Prints one JSON line a request, without the handle, so two runs can be compared byte for byte.
// usage: bun ask.ts <eidnara-host> <bind json without request_id> <queries.json>   (the environment names the data root)
import { readFileSync } from "node:fs";

const [launcher, bindText, queriesFile] = process.argv.slice(2);
if (!launcher || !bindText || !queriesFile) throw new Error("usage");
const queries = JSON.parse(readFileSync(queriesFile, "utf8")) as string[];
const child = Bun.spawn([launcher, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore", env: process.env });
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
const bind = { request_id: "bind", ...(JSON.parse(bindText) as Record<string, unknown>) };
const bound = await ask({ bind });
const handle = bound.handle as string | undefined;
console.log(JSON.stringify({ ...bound, handle: handle === undefined ? undefined : "<handle>" }));
if (handle !== undefined) {
    let n = 0;
    for (const query of queries) {
        n += 1;
        const id = `q${String(n).padStart(2, "0")}`;
        const found = await ask({ find: { request_id: id, handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 } });
        console.log(JSON.stringify({ query, ...found }));
        const results = (found.results ?? []) as { source: string; key: string; revision: number }[];
        let k = 0;
        for (const result of results) {
            k += 1;
            const read = await ask({ read: { request_id: `${id}.r${k}`, handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5000 } });
            console.log(JSON.stringify(read));
        }
    }
}
child.stdin.end();
await child.exited;
process.exit(0);
