// Reads what stands in one project's memory through the tool mode, as a plain client (seat h509):
//   bun state.ts <project dir> <workspace> <seeded key>...
// Prints one JSON object: for each seeded key the Read's outcome at revision 1, and every record that four Finds reach.
import { spawn } from "node:child_process";
const S = "/data/tsw/tmp/h509.sBC2w0";
const [dir, workspace, ...seeded] = process.argv.slice(2) as [string, string, ...string[]];
const bind = JSON.stringify({ request_id: "launch", versions: [1, 2], workspace, principal: "me", host_session: "check-1", sources: ["memory"], operations: ["find", "read"], directory: dir, existing_project: true });
const child = spawn(`${S}/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`, ["gateway", "--tools", bind], { env: { PATH: "/usr/bin:/bin", HOME: `${S}/h`, XDG_DATA_HOME: process.env.H509_DATA_ROOT ?? `${S}/d/real` }, stdio: ["pipe", "pipe", "ignore"] });
let buffer = "";
const waiting = new Map<number, (v: any) => void>();
child.stdout.on("data", (c: Buffer) => {
    buffer += c.toString();
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        try {
            const m = JSON.parse(line);
            waiting.get(m.id)?.(m);
        } catch {}
    }
});
let next = 1;
const ask = (method: string, params?: unknown): Promise<any> => new Promise((resolve) => { const id = next++; waiting.set(id, resolve); child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`); });
const call = async (name: string, args: unknown): Promise<any> => (await ask("tools/call", { name, arguments: args })).result?.structuredContent;
await ask("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h509-state", version: "0" } });
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const seededOut: Record<string, unknown> = {};
for (const key of seeded) {
    let a = await call("memory_read", { source: "memory", key, revision: 1 });
    const first = a?.outcome;
    if (a?.outcome === "changed") a = await call("memory_read", { source: "memory", key: a.key, revision: a.revision });
    seededOut[key] = { at1: first, now: a?.outcome, revision: a?.revision, summary: a?.content?.summary, label: a?.provenance?.label, kind: a?.provenance?.source_kind };
}
const found = new Map<string, any>();
for (const query of ["Tuesdays Tuesday deploy", "egret heron bird number release tag", "lagoon harbor ship branch", "quillfish linter kelp ledger"]) {
    const a = await call("memory_find", { query, sources: ["memory"], limit: 32 });
    for (const r of a?.results ?? []) found.set(r.key, r);
}
const records: unknown[] = [];
for (const r of found.values()) {
    const a = await call("memory_read", { source: "memory", key: r.key, revision: r.revision });
    records.push({ key: r.key, revision: r.revision, label: r.label ?? null, kind: a?.provenance?.source_kind, lineage: a?.provenance?.lineage, author: a?.provenance?.author ?? null, category: a?.content?.category, summary: a?.content?.summary, rationale: a?.content?.rationale });
}
console.log(JSON.stringify({ seeded: seededOut, records }));
child.stdin.end();
setTimeout(() => process.exit(0), 300);
