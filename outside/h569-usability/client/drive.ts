// A host of my own over the client's program: sends Bind, then the lines of a small session, each with the handle.
import { spawn } from "node:child_process";
const [filter, ...gateway] = process.argv.slice(2);
const child = spawn("bun", ["run", filter, ...gateway], { stdio: ["pipe", "pipe", "inherit"] });
let buffer = "";
const waiting: ((line: string) => void)[] = [];
child.stdout.on("data", (chunk) => {
    buffer += chunk;
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        waiting.shift()?.(buffer.slice(0, at));
        buffer = buffer.slice(at + 1);
    }
});
const ask = (request: object) => new Promise<any>((settle) => {
    waiting.push((line) => { console.log(`< ${line.slice(0, 600)}`); settle(JSON.parse(line)); });
    console.log(`> ${JSON.stringify(request).slice(0, 300)}`);
    child.stdin.write(`${JSON.stringify(request)}\n`);
});
const bound = await ask({ bind: { request_id: "b-1", versions: [1, 2], workspace: "ws-1", principal: "dev",
    host_session: "acme-agent-1", sources: ["memory"], operations: ["find", "read", "write"] } });
const handle = bound.handle;
const put = await ask({ write: { request_id: "w-1", handle, source: "memory", write_id: "acme-write-1", deadline_ms: 5000,
    put: { content: { category: "DECISION", summary: "acme-agent decided: the ferry leaves at nine", rationale: "" } } } });
const found = await ask({ find: { request_id: "f-1", handle, query: "ferry harbor", sources: ["memory"], limit: 5, deadline_ms: 5000 } });
for (const [n, result] of found.results.entries()) {
    await ask({ read: { request_id: `r-${n}`, handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 } });
}
child.stdin.end();
