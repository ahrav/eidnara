import { CANDIDATES, type Json, bindReq, call, ex, find, tell } from "./ask.ts";
import { Gw } from "./gw.ts";
import { CONTROL, type Fixture, MARKER, record, sleep } from "./lib.ts";

const BOTH = ["memory", "host_records"];
const candidates = CANDIDATES;

export async function act14(v: string): Promise<void> {
    const bind = JSON.stringify((bindReq("launch", v, BOTH, ["find", "read"]) as { bind: Json }).bind);
    const gw = Gw.start(`g14-${v}`, ["--tools", bind]);
    const launched = await gw.stderrNew(10_000);
    const command = `eidnara-host gateway --tools '${bind}'`;
    record({ act: "14-launch", version: v, gateway: gw.name, what: "the launch of the tool mode", sent: command, answers: [], stderr: launched, note: "SENT is the command line; the launch reads no line of standard input" });
    const client = { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h311-walk", version: "0" } };
    await ex(gw, "14-init", v, "initialize", { jsonrpc: "2.0", id: 1, method: "initialize", params: client });
    await tell(gw, "14-init", v, "notifications/initialized", { jsonrpc: "2.0", method: "notifications/initialized" });
    await ex(gw, "14a", v, "tools/list", { jsonrpc: "2.0", id: 2, method: "tools/list" });
    const hosted = { query: MARKER, sources: ["host_records"], limit: 5 };
    await ex(gw, "14b", v, "memory_find with sources [host_records]", call(3, "memory_find", hosted));
    await ex(gw, "14c", v, "memory_find with sources [host_records] and an extra candidates argument (3 candidates)", call(4, "memory_find", { ...hosted, candidates }));
    await ex(gw, "14c2", v, "memory_find with sources [memory, host_records] and the candidates argument", call(5, "memory_find", { ...hosted, sources: BOTH, candidates }));
    await ex(gw, "14c3", v, "memory_find with sources [host_records] and candidates: []", call(6, "memory_find", { ...hosted, candidates: [] }));
    await ex(gw, "14d", v, "memory_read with source host_records, key note-1, revision 7", call(7, "memory_read", { source: "host_records", key: "note-1", revision: 7 }));
    await ex(gw, "14e", v, "memory_find with sources [memory, host_records], no candidates", call(8, "memory_find", { ...hosted, sources: BOTH }));
    await ex(gw, "14f", v, "memory_find with sources [memory] for the marker word", call(9, "memory_find", { ...hosted, sources: ["memory"] }));
    await ex(gw, "14g", v, "control: memory_find with sources [memory] for the word of the seeded memory", call(10, "memory_find", { query: CONTROL, sources: ["memory"], limit: 5 }));
    await ex(gw, "14h", v, "memory_read naming source memory with the candidate's key note-1 and revision 7", call(11, "memory_read", { source: "memory", key: "note-1", revision: 7 }));
    await gw.close("14", v);
}

async function bindAgain(gw: Gw, act: string, v: string): Promise<string> {
    for (let attempt = 1; attempt <= 5; attempt += 1) {
        const what = `Bind: sources memory+host_records, operations find+read (attempt ${attempt})`;
        const bound = await ex(gw, act, v, what, bindReq(`b-13-${attempt}`, v, BOTH, ["find", "read"]), 60_000);
        if (typeof bound?.handle === "string") return bound.handle;
        await sleep(1_000);
    }
    return "no-handle";
}

async function restart(fixture: Fixture, gw: Gw, act: string, v: string, startAgain: boolean): Promise<void> {
    const stopped = await fixture.stop();
    let note = stopped;
    if (startAgain) {
        const ready = JSON.parse(await fixture.start());
        note += `; the fixture was started again under the same data root, readiness status ${JSON.stringify(ready.status)}`;
        await sleep(1_000);
    }
    const stderr = await gw.stderrNew(300);
    const what = startAgain ? "the fixture daemon restarted while the gateway is bound" : "the fixture daemon stopped while the gateway is bound";
    record({ act, version: v, gateway: gw.name, what, sent: null, answers: [], stderr, note: `${note}; gateway process ${gw.exit ?? "still runs"}` });
}

export async function act13(v: string, fixture: Fixture): Promise<void> {
    const hosted = ["host_records"];
    const a = Gw.start(`g13a-${v}`);
    const ha = await bindAgain(a, "13a", v);
    await ex(a, "13a-0", v, "baseline: Find of host_records alone with the 3 candidates", find("f-13a-0", ha, hosted, MARKER, { candidates }));
    await restart(fixture, a, "13a-restart", v, true);
    await ex(a, "13a-1", v, "Find of host_records alone with the 3 candidates behind the daemon's restart", find("f-13a-1", ha, hosted, MARKER, { candidates }));
    await ex(a, "13a-2", v, "Find of memory+host_records with the 3 candidates behind the restart", find("f-13a-2", ha, BOTH, MARKER, { candidates }));
    await ex(a, "13a-3", v, "Find of host_records alone with the 3 candidates, once more", find("f-13a-3", ha, hosted, MARKER, { candidates }));
    await a.close("13a", v);

    const b = Gw.start(`g13b-${v}`);
    const hb = await bindAgain(b, "13b", v);
    await restart(fixture, b, "13b-stop", v, false);
    await ex(b, "13b-1", v, "Find of host_records alone with the 3 candidates while no daemon runs", find("f-13b-1", hb, hosted, MARKER, { candidates }));
    await ex(b, "13b-2", v, "Find of memory alone for the seeded word while no daemon runs", find("f-13b-2", hb, ["memory"], CONTROL));
    const ready = JSON.parse(await fixture.start());
    await sleep(1_000);
    record({ act: "13b-start", version: v, gateway: b.name, what: "the fixture daemon started again", sent: null, answers: [], stderr: await b.stderrNew(300), note: `readiness status ${JSON.stringify(ready.status)}; gateway process ${b.exit ?? "still runs"}` });
    await ex(b, "13b-3", v, "Find of host_records alone with the 3 candidates behind the daemon's new start", find("f-13b-3", hb, hosted, MARKER, { candidates }));
    await b.close("13b", v);
}
