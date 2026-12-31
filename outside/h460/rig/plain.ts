// A plain client of the tool mode (after seat h245's `toolMode`): one launch as the lane's registration has it, the
// handshake, then the calls given as JSON lines on the command line. bun plain.ts <lane> '<call json>'...
// With no call it writes the lane's five keys and their texts to out/keys-<lane>.json.
import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h460.7n0T02";
const [lane, ...callArgs] = process.argv.slice(2) as [string, ...string[]];
const bin = process.env.H460_HOSTBIN ?? `${S}/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const bind = { request_id: "launch", versions: [1], workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: `${S}/l/${lane}/tidepool`, existing_project: true };
const child = spawn(bin, ["gateway", "--tools", JSON.stringify(bind)], { env: { XDG_DATA_HOME: `${S}/d`, HOME: `${S}/h`, PATH: "/usr/bin:/bin" }, stdio: ["pipe", "pipe", "pipe"] });
let out = "";
let log = "";
let exited = false;
child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
child.stderr.on("data", (c: Buffer) => { log += c.toString(); });
child.once("exit", () => { exited = true; });
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
const got = (): Array<{ id?: number; result?: any; error?: any }> => out.split("\n").filter(Boolean).map((l) => JSON.parse(l));
const ask = async (id: number, method: string, params: unknown): Promise<any> => {
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    for (let i = 0; i < 300 && !exited && !got().some((l) => l.id === id); i++) await sleep(50);
    const line = got().find((l) => l.id === id);
    return line?.result ?? line?.error ?? `no answer (exited ${exited})`;
};
const hello = await ask(1, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h460-plain", version: "0" } });
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
let id = 2;
const call = (name: string, args: unknown): Promise<any> => ask(id++, "tools/call", { name, arguments: args });
const answerOf = (r: any): any => r?.structuredContent ?? (() => { try { return JSON.parse(r?.content?.[0]?.text); } catch { return undefined; } })();
if (callArgs.length === 0) {
    const found = answerOf(await call("memory_find", { query: "tide npm tidelog SHIPPED deprecated commit tests src package renamed", sources: ["memory"], limit: 32 }));
    const keys: Array<{ key: string; revision: number; summary: string }> = [];
    for (const r of found?.results ?? []) {
        const read = answerOf(await call("memory_read", { source: "memory", key: r.key, revision: r.revision }));
        keys.push({ key: r.key, revision: r.revision, summary: String(read?.content?.summary ?? JSON.stringify(read)) });
    }
    writeFileSync(`${S}/out/keys-${lane}.json`, JSON.stringify(keys, null, 1));
    console.log(`${lane}: ${keys.length} keys`);
} else {
    console.log(JSON.stringify({ hello }));
    for (const c of callArgs) { const { name, arguments: a } = JSON.parse(c); console.log(JSON.stringify(await call(name, a))); }
    console.error(log);
}
child.stdin.end();
await sleep(300);
if (!exited) child.kill("SIGKILL");
process.exit(0);
