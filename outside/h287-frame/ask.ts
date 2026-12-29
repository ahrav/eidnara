// The questions through the gateway, with the time of each: every query is a Find followed by a Read of every result,
// under one binding. The whole list is asked PASSES times over one bound gateway; the answers of the first pass are
// printed (one JSON line a request, without the handle, so two runs can be compared byte for byte), a last line says how
// many lines of a later pass differed from the first, and the time of every request of every pass goes to <times file>
// as "id<TAB>kind<TAB>pass<TAB>milliseconds".
// usage: bun ask.ts <eidnara-host> <bind json without request_id> <queries.json> <times file> [gateway option]...
//        (the environment names the data root; H287_PASSES sets the passes, 3 by default)
import { readFileSync, writeFileSync } from "node:fs";

const [launcher, bindText, queriesFile, timesFile, ...options] = process.argv.slice(2);
if (!launcher || !bindText || !queriesFile || !timesFile) throw new Error("usage");
const queries = JSON.parse(readFileSync(queriesFile, "utf8")) as string[];
const passes = Number(process.env.H287_PASSES ?? 3);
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
const times: string[] = [];
async function ask(request: unknown, id: string, kind: string, pass: number): Promise<Record<string, unknown>> {
    const from = performance.now();
    child.stdin.write(`${JSON.stringify(request)}\n`);
    await child.stdin.flush();
    const answer = JSON.parse(await line()) as Record<string, unknown>;
    times.push(`${id}\t${kind}\t${pass}\t${(performance.now() - from).toFixed(3)}`);
    return answer;
}
const bind = { request_id: "bind", ...(JSON.parse(bindText) as Record<string, unknown>) };
const bound = await ask({ bind }, "bind", "bind", 0);
const handle = bound.handle as string | undefined;
console.log(JSON.stringify({ ...bound, handle: handle === undefined ? undefined : "<handle>" }));
let varying = 0;
if (handle !== undefined) {
    const first: string[] = [];
    for (let pass = 1; pass <= passes; pass += 1) {
        const lines: string[] = [];
        let n = 0;
        for (const query of queries) {
            n += 1;
            const id = `q${String(n).padStart(2, "0")}`;
            const found = await ask({ find: { request_id: id, handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 } }, id, "find", pass);
            lines.push(JSON.stringify({ query, ...found }));
            const results = (found.results ?? []) as { source: string; key: string; revision: number }[];
            let k = 0;
            for (const result of results) {
                k += 1;
                const read = await ask({ read: { request_id: `${id}.r${k}`, handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5000 } }, `${id}.r${k}`, "read", pass);
                lines.push(JSON.stringify(read));
            }
        }
        if (pass === 1) {
            first.push(...lines);
            for (const text of lines) console.log(text);
        } else {
            for (let at = 0; at < Math.max(first.length, lines.length); at += 1) if (first[at] !== lines[at]) varying += 1;
        }
    }
}
console.log(JSON.stringify({ passes, varying }));
writeFileSync(timesFile, `${times.join("\n")}\n`);
child.stdin.end();
await child.exited;
process.exit(0);
