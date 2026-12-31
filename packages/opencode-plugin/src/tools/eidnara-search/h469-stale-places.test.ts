// Outside seat h469 (explore, fields): a measurement and no test of the tree. The search tool on a standard
// installation, where it reads the stored rows: ten live labeled memories that hold the query's word, and beside them a
// growing number of labeled memories that hold it too and are marked stale. The stale ones are the newer, so each has
// the better rank until its mark is read. Prints, for each count of stale memories and each limit, how many of the
// answer's places hold a live memory and how many a stale one.
//
// Run by name, with the Node of line 24 first on the path:
// `bun test src/tools/eidnara-search/h469-stale-places.test.ts`.
import { expect, test } from "bun:test";
import { KernelClient } from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { executeEidnaraSearch } from "./execute";

const LIVE = 10;
const id = (index: number) => `mem_${String(index).padStart(32, "0")}`;

async function cell(stale: number, limit: number, pageRows = 64): Promise<string> {
    const kernel = new FakeKernel();
    // The newer a memory is, the better its rank: the live ones are the oldest.
    for (let index = 0; index < LIVE + stale; index += 1)
        kernel.seedDecision({
            object_id: id(index),
            decision_kind: "PROJECT_RULES",
            summary: `Backup rule ${index}.`,
            disposition: index < LIVE ? "active" : "stale",
        });
    kernel.readRowCap = pageRows;
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: "ses-h469",
        projectRoot: "/tmp/h469",
    });
    const execution = await executeEidnaraSearch(
        { kernelClient: () => client, resolveProjectPath: () => "git:h469" },
        { query: "backup", limit },
        { sessionID: "ses-h469", directory: "/tmp/h469" },
    );
    if (execution.status !== "complete")
        return `stale=${stale} limit=${limit} status=${execution.status}`;
    const places = execution.prePack.map(({ objectId }) => Number(objectId.slice(4)));
    const live = places.filter((index) => index < LIVE).length;
    const marks = transport.calls.filter(({ method }) => method === "kernel.chain").length;
    const reads = transport.calls.filter(({ method }) => method === "kernel.read").length;
    const said = execution.text
        .split("\n")
        .filter((line) => /truncat|not asked|more|left out|unread/i.test(line));
    // The answer's own lines for one cell, word for word.
    if (stale === 64 && limit === 3)
        console.log(`h469-legacy answer at stale=64 limit=3:\n${execution.text}`);
    return `h469-legacy stale=${stale} limit=${limit} places=${places.length} live=${live} of ${Math.min(LIVE, limit)} stale_in_answer=${places.length - live} chain_calls=${marks} read_calls=${reads} said=${JSON.stringify(said)}`;
}

test("h469: the places of a search by words as stale marks grow", async () => {
    const lines: string[] = [];
    for (const limit of [3, 10, 32])
        for (const stale of [0, 10, 54, 55, 60, 63, 64, 100, 640])
            lines.push(await cell(stale, limit));
    console.log(lines.join("\n"));
    // One page of every row, with more stale memories ahead of the live ones than a scan's questions name.
    lines.push(await cell(2000, 10, 4096));
    console.log(lines.at(-1));
    expect(lines.length).toBe(28);
});

// The ranked route's answer as `crates/daemon/tests/h469_route_lag.rs` printed it where the retired rows numbered the
// lexical lane's scan bound: no entry, degraded, the lexical lane incomplete at `scan_bound`. The store holds two live
// memories of the query's word, which a read of the stored rows would find. Prints what the tool answers.
test("h469: the tool's words where the ranking is empty and its lexical lane stopped at its scan bound", async () => {
    const kernel = new FakeKernel();
    for (const index of [0, 1])
        kernel.seedDecision({
            object_id: id(index),
            decision_kind: "PROJECT_RULES",
            summary: `The zeta rule holds for module ${index}.`,
        });
    kernel.routeReply = () => ({
        kind: "fused",
        degraded: true,
        truncated: false,
        lanes: {
            exact: { status: "undeclared" },
            lexical: { status: "incomplete", reason: "scan_bound" },
            dense: { status: "undeclared" },
        },
        entries: [],
    });
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: "ses-h469",
        projectRoot: "/tmp/h469",
    });
    const execution = await executeEidnaraSearch(
        { kernelClient: () => client, resolveProjectPath: () => "git:h469" },
        { query: "zeta" },
        { sessionID: "ses-h469", directory: "/tmp/h469" },
    );
    const methods = transport.calls.map(({ method }) => method);
    console.log(
        `h469-route-tool status=${execution.status} memories=${execution.status === "complete" ? execution.prePack.length : "none"} calls=${JSON.stringify(methods)}\n${execution.text}`,
    );
    expect(execution.status).toBe("complete");
});
