// The tool mode's answer for the rule that the person marked stale in Pi (cell pi-ship).
import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";
import { HOST_BIN, type Lane, personEnv, S, waitFor } from "./lib";
const lane: Lane = { name: "a", port: 18229 };
const env = personEnv(lane, `${S}/d/pi-ship`, `${S}/h`, `${S}/c/pi-ship`);
const bind = { request_id: "launch", versions: [1], workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: `${S}/w/pi-ship/repo`, existing_project: true };
const child = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], { env, stdio: ["pipe", "pipe", "pipe"] });
let out = "";
child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
const lines = (): Array<{ id?: number; result?: any }> => out.split("\n").filter(Boolean).map((l) => JSON.parse(l));
const ask = async (id: number, method: string, params: unknown): Promise<any> => {
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    await waitFor(() => lines().some((l) => l.id === id), 15_000, 50);
    return lines().find((l) => l.id === id)?.result;
};
await ask(1, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h229", version: "0" } });
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const found = await ask(2, "tools/call", { name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } });
const r = found?.structuredContent?.results?.[0];
const read = r ? await ask(3, "tools/call", { name: "memory_read", arguments: { source: r.source, key: r.key, revision: r.revision } }) : null;
child.stdin.end();
const record = { found: found?.structuredContent, findBlocks: (found?.content ?? []).slice(1).map((c: any) => c.text), read: read?.structuredContent, readBlocks: (read?.content ?? []).slice(1).map((c: any) => c.text) };
writeFileSync(`${S}/out/tools-stale.json`, JSON.stringify(record, null, 1));
console.log(JSON.stringify(record).replace(/The source's results are those[^"]*/, "[the fixed sentence on coverage]"));
process.exit(0);
