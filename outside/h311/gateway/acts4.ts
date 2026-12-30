import { spawnSync } from "node:child_process";
import { CANDIDATES, type Json, bindReq, call, ex, find, tell } from "./ask.ts";
import { Gw } from "./gw.ts";
import { CFG, HOME, HOST, MARKER, ROOT, SCRATCH, record } from "./lib.ts";

const BOTH = ["memory", "host_records"];
const candidates = CANDIDATES;

export async function act16(v: string): Promise<void> {
    const gw = Gw.start(`g16-${v}`);
    const bound = await ex(gw, "16", v, "Bind: sources memory alone, operations find+read", bindReq("b-16", v, ["memory"], ["find", "read"]), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    await ex(gw, "16a", v, "Find of memory+host_records with the 3 candidates, under a Bind that listed memory alone", find("f-16a", h, BOTH, MARKER, { candidates }));
    await ex(gw, "16b", v, "Find of host_records alone with the 3 candidates, under that Bind", find("f-16b", h, ["host_records"], MARKER, { candidates }));
    await gw.close("16", v);
}

function launchToItsEnd(act: string, v: string, what: string, bind: string): void {
    const env = { XDG_DATA_HOME: ROOT, HOME, XDG_CONFIG_HOME: CFG };
    const run = spawnSync(HOST, ["gateway", "--tools", bind], { cwd: SCRATCH, env, input: "", encoding: "utf8", timeout: 90_000 });
    const lines = (text: string) => text.split("\n").filter((line) => line.length > 0);
    const sent = `eidnara-host gateway --tools '${bind}'`;
    record({ act, version: v, gateway: "tool launch", what, sent, answers: lines(run.stdout), stderr: lines(run.stderr), note: `SENT is the command line, standard input was empty; exit status ${run.status}` });
}

export async function act14more(v: string): Promise<void> {
    const ops = ["find", "read"];
    const plain = (bindReq("launch", v, BOTH, ops) as { bind: Json }).bind;
    launchToItsEnd("14i", v, 'tool-mode launch whose Bind holds a top-level "retention":"durable"', JSON.stringify({ ...plain, retention: "durable" }));
    const asDurable = [{ source: "host_records", retention: "durable" }, "memory"];
    launchToItsEnd("14j", v, 'tool-mode launch whose sources entry is {"source":"host_records","retention":"durable"}', JSON.stringify({ ...plain, sources: asDurable }));

    const bind = JSON.stringify((bindReq("launch", v, ["host_records"], ops) as { bind: Json }).bind);
    const gw = Gw.start(`g14k-${v}`, ["--tools", bind]);
    const launched = await gw.stderrNew(10_000);
    record({ act: "14k-launch", version: v, gateway: gw.name, what: "tool-mode launch whose Bind lists host_records alone", sent: `eidnara-host gateway --tools '${bind}'`, answers: [], stderr: launched, note: "SENT is the command line" });
    const client = { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h311-walk", version: "0" } };
    await ex(gw, "14k-init", v, "initialize", { jsonrpc: "2.0", id: 1, method: "initialize", params: client });
    await tell(gw, "14k-init", v, "notifications/initialized", { jsonrpc: "2.0", method: "notifications/initialized" });
    const hosted = { query: MARKER, sources: ["host_records"], limit: 5 };
    await ex(gw, "14k", v, "memory_find with sources [host_records] on the server bound to host_records alone", call(2, "memory_find", hosted));
    await ex(gw, "14l", v, 'memory_find with sources [host_records] and an argument "retention":"durable"', call(3, "memory_find", { ...hosted, retention: "durable" }));
    await ex(gw, "14m", v, "memory_find with sources [memory] on the server bound to host_records alone", call(4, "memory_find", { ...hosted, sources: ["memory"] }));
    await ex(gw, "14n", v, "memory_read with source host_records on that server", call(5, "memory_read", { source: "host_records", key: "note-1", revision: 7 }));
    await ex(gw, "14o", v, 'memory_read with an argument "retention":"durable"', call(6, "memory_read", { source: "host_records", key: "note-1", revision: 7, retention: "durable" }));
    await gw.close("14k", v);
}
