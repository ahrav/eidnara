// Seat h495: a Find of `host_records` alone under a gateway whose daemon was stopped behind the Bind: the probe of the
// roads `sentinel`, `probe` and `signature`. Then a Find that names `memory` too, for comparison. The daemon is
// started again at the end. Run: bun stopped.ts <gateway program> <daemon program> [NAME=VALUE ...]
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const [program, daemon, ...rest] = process.argv.slice(2);
if (!program || !daemon) throw new Error("usage: bun stopped.ts <gateway program> <daemon program> [NAME=VALUE ...]");
const home = "/home/tsw/research/outside";
const scratch = readFileSync(`${home}/scratch-path`, "utf8").trim();
const extra = Object.fromEntries(rest.map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const base = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: `${scratch}/d1` };
const host = (...args: string[]) => {
    const ran = spawnSync(daemon, args, { env: base, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
    const said = JSON.parse(ran.stdout.trim().split("\n")[0] || "{}");
    return `${args[0]}: exit ${ran.status}, state ${said.state}, reason ${said.reason}`;
};
const child = Bun.spawn([program, "gateway"], { env: { ...base, ...extra }, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const decoder = new TextDecoder();
const reader = child.stdout.getReader();
let pending = "";
async function ask(request: any): Promise<string> {
    child.stdin.write(`${JSON.stringify(request)}\n`);
    await child.stdin.flush();
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const got = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return got;
        }
        const more = await reader.read();
        if (more.done) return "(the gateway's output ended)";
        pending += decoder.decode(more.value, { stream: true });
    }
}
const bound = JSON.parse(await ask({ bind: { request_id: "b1", versions: [2], workspace: "ws-h495", principal: "h495", host_session: "h495-stopped", sources: ["memory", "host_records"], operations: ["find", "read"] } }));
const handle: string = bound.handle;
const shown = (line: string) => line.replaceAll(handle, "(handle)");
console.log(`bound at version ${bound.version}`);
console.log(host("stop"));
console.log(host("status"));
const sentinels = ["the", "scan", "bound", "of", "find"].map((term, at) => ({ source: "host_records", key: `t/${at}`, revision: 0, fields: [term] }));
const finds = [
    { request_id: "f1", handle, query: "the scan bound of a Find", sources: ["host_records"], limit: 1, deadline_ms: 5000, candidates: [] },
    { request_id: "f2", handle, query: "the scan bound of a Find", sources: ["host_records"], limit: 32, deadline_ms: 5000, candidates: sentinels },
    { request_id: "f3", handle, query: "the scan bound of a Find", sources: ["memory", "host_records"], limit: 32, deadline_ms: 5000, candidates: sentinels },
    { request_id: "f4", handle, query: "the scan bound of a Find", sources: ["host_records"], limit: 32, deadline_ms: 5000, candidates: sentinels },
];
for (const find of finds) {
    console.log(`> ${shown(JSON.stringify({ find }))}`);
    console.log(`< ${shown(await ask({ find }))}`);
}
child.stdin.end();
await child.exited;
console.log(host("start"));
console.log(host("status"));
