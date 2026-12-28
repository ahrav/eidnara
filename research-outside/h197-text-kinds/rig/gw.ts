// Seat h197: one bound gateway, a list of requests, the answers. Run with Bun.
//   bun gw.ts <eidnara-host> <data root (XDG_DATA_HOME)> <version> <project directory | -> <requests.json>
// requests.json: [{label, find:{query, sources?, limit?, candidates?}} | {label, read:{key, revision, source?}}]
// With a directory the Bind states `existing_project: true` there; with "-" the workspace is unmapped.
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline";

const [host, dataRoot, version, directory, file] = process.argv.slice(2) as [string, string, string, string, string];
const requests = JSON.parse(readFileSync(file, "utf8")) as { label: string; find?: Record<string, unknown>; read?: Record<string, unknown> }[];
const child = spawn(host, ["gateway"], {
    env: { XDG_DATA_HOME: dataRoot, HOME: process.env.HOME ?? "/nonexistent", PATH: "/usr/bin:/bin" },
    stdio: ["pipe", "pipe", "inherit"],
});
const lines = createInterface({ input: child.stdout });
const waiting: ((line: string) => void)[] = [];
const queued: string[] = [];
lines.on("line", (line) => {
    const next = waiting.shift();
    if (next) next(line);
    else queued.push(line);
});
const ask = (request: unknown): Promise<any> =>
    new Promise((resolve) => {
        const take = (line: string) => resolve(JSON.parse(line));
        const have = queued.shift();
        child.stdin.write(`${JSON.stringify(request)}\n`);
        if (have !== undefined) take(have);
        else waiting.push(take);
    });
const bound = await ask({
    bind: {
        request_id: "b-1",
        versions: [Number(version)],
        workspace: "h197-ws",
        principal: "h197",
        host_session: `h197-${version}-${process.pid}`,
        sources: ["memory", "host_records"],
        operations: ["find", "read"],
        ...(directory === "-" ? {} : { directory, existing_project: true }),
    },
});
console.log(JSON.stringify({ label: "bind", answer: bound }));
const handle = bound.handle as string;
let n = 0;
for (const r of requests) {
    n += 1;
    const body = r.find
        ? { find: { request_id: `f-${n}`, handle, sources: ["memory"], limit: 32, deadline_ms: 5000, ...r.find } }
        : { read: { request_id: `r-${n}`, handle, source: "memory", deadline_ms: 5000, ...r.read } };
    console.log(JSON.stringify({ label: r.label, request: body, answer: await ask(body) }));
}
child.stdin.end();
await new Promise((resolve) => child.on("close", resolve));
