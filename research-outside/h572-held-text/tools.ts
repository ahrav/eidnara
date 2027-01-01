// Outside seat h572: the tool mode, where the holder is a model and the held text stands in its context. A scripted
// caller (no model) speaks the Model Context Protocol to `eidnara-host gateway --tools '<bind>'`: it reads three
// records with `memory_read`, a second gateway corrects one and retires one, and the caller then calls `memory_find`
// for a word that no record holds. The run keeps every block of that tool result, which is all a model would be given.
//
// usage: bun tools.ts <out.json>
import { spawn } from "node:child_process";
import { writeFileSync } from "node:fs";
import { HOST, bound, buildOf, endDaemon, envOf, startedDaemon } from "./rig";

const [out] = process.argv.slice(2);
if (!out) throw new Error("usage: bun tools.ts <out.json>");
const root = await startedDaemon(`tools-${process.pid}`);
const record: any = { build: buildOf(), at: new Date().toISOString() };
try {
    const writer = await bound(root, "ws-tools", "alice");
    const pairs = [];
    for (const word of ["orchard", "harbor", "granary"]) {
        const put = await writer.put(`The ${word} gate opens at dawn`);
        pairs.push({ key: put.answer.key as string, revision: put.answer.revision as number });
    }
    const bind = JSON.stringify({ request_id: "launch", versions: [1, 2], workspace: "ws-tools", principal: "alice",
        host_session: "tools-h572", sources: ["memory"], operations: ["find", "read", "watch"] });
    const server = spawn(HOST, ["gateway", "--tools", bind], { env: envOf(root), stdio: ["pipe", "pipe", "pipe"] });
    server.stdout.setEncoding("utf8");
    let buffer = "";
    const waiting = new Map<number, (message: any) => void>();
    server.stdout.on("data", (chunk: string) => {
        buffer += chunk;
        let at: number;
        while ((at = buffer.indexOf("\n")) >= 0) {
            const message = JSON.parse(buffer.slice(0, at));
            buffer = buffer.slice(at + 1);
            waiting.get(message.id)?.(message);
            waiting.delete(message.id);
        }
    });
    let ids = 0;
    const rpc = (method: string, params: unknown): Promise<any> => {
        const id = ++ids;
        return new Promise((done) => {
            waiting.set(id, done);
            server.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
        });
    };
    const call = (name: string, args: unknown) => rpc("tools/call", { name, arguments: args });
    const initialized = await rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h572", version: "0" } });
    server.stdin.write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) + "\n");
    record.initialize = initialized.result?.protocolVersion ?? initialized;
    record.reads = [];
    for (const pair of pairs) {
        const read = await call("memory_read", { source: "memory", key: pair.key, revision: pair.revision });
        record.reads.push(read.result?.structuredContent?.outcome ?? read);
    }
    record.corrected = (await writer.correct(pairs[0].key, pairs[0].revision, "The orchard gate opens at dusk")).answer;
    record.retired = (await writer.retire(pairs[1].key, pairs[1].revision)).answer;
    const found = await call("memory_find", { query: "lighthouse", sources: ["memory"], limit: 5 });
    record.findBehindTheChanges = found.result?.content ?? found;
    const second = await call("memory_find", { query: "lighthouse", sources: ["memory"], limit: 5 });
    record.secondFind = second.result?.content ?? second;
    server.stdin.end();
    await writer.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify(record.findBehindTheChanges, null, 1));
