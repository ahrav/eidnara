// gateway.ts DATA_DIR PROJECT_DIR VERSION QUERY...: one `eidnara-host gateway` of the tip's release build under the
// data root DATA_DIR, bound to the project of PROJECT_DIR (an existing project), then one Find a query and one Read a
// result. Prints each answer as one JSON line. Reads alone.
import { spawn } from "node:child_process";

const [dataDir, projectDir, version, ...queries] = process.argv.slice(2) as string[];
const child = spawn("/data/tsw/checkout/target/release/eidnara-host", ["gateway"], {
    env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataDir as string, HOME: process.env.H268_HOME ?? "/nonexistent-h268-home" },
    stdio: ["pipe", "pipe", "pipe"],
});
let buffer = "";
const lines: string[] = [];
let wake: (() => void) | undefined;
child.stdout.on("data", (chunk: Buffer) => {
    buffer += chunk.toString("utf8");
    let at = buffer.indexOf("\n");
    while (at >= 0) {
        lines.push(buffer.slice(0, at));
        buffer = buffer.slice(at + 1);
        at = buffer.indexOf("\n");
    }
    wake?.();
});
let stderr = "";
child.stderr.on("data", (chunk: Buffer) => {
    stderr += chunk.toString("utf8");
});
async function next(timeoutMs = 20_000): Promise<any> {
    const deadline = Date.now() + timeoutMs;
    while (lines.length === 0) {
        if (Date.now() > deadline) throw new Error(`no answer within ${timeoutMs} ms; stderr: ${stderr.slice(-500)}`);
        await new Promise<void>((resolve) => {
            wake = resolve;
            setTimeout(resolve, 200);
        });
    }
    return JSON.parse(lines.shift() as string);
}
async function exchange(operation: string, body: Record<string, unknown>): Promise<any> {
    child.stdin.write(`${JSON.stringify({ [operation]: body })}\n`);
    return next();
}
let handle: string | undefined;
for (let attempt = 1; attempt <= 8 && handle === undefined; attempt += 1) {
    const bound = await exchange("bind", {
        request_id: `b-${attempt}`,
        versions: [Number(version)],
        workspace: "ws-h268",
        principal: "p-1",
        host_session: "s-1",
        sources: ["memory"],
        operations: ["find", "read"],
        directory: projectDir,
        existing_project: true,
    });
    if (typeof bound.handle === "string") handle = bound.handle;
    else {
        console.log(JSON.stringify({ bind: bound }));
        if (bound.refusal !== "daemon_unreachable" && bound.refusal !== "daemon_busy") break;
        await Bun.sleep(500);
    }
}
if (handle !== undefined) {
    let n = 0;
    for (const query of queries) {
        n += 1;
        const found = await exchange("find", { request_id: `f-${n}`, handle, query, sources: ["memory"], limit: 16, deadline_ms: 5_000 });
        console.log(JSON.stringify({ query, find: found }));
        for (const [index, result] of ((found.results ?? []) as any[]).entries()) {
            const read = await exchange("read", { request_id: `r-${n}-${index + 1}`, handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5_000 });
            console.log(JSON.stringify({ query, read }));
        }
    }
}
child.stdin.end();
await new Promise((resolve) => child.once("exit", resolve));
if (stderr.trim().length > 0) console.log(JSON.stringify({ stderr: stderr.slice(-1500) }));
