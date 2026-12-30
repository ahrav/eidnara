// The table of state by road by position. usage: bun matrix.ts <stuck shelf> <state>...
import { ALIASES, Gateway, ORDERS, REACH, Tools, WORDS, asked, build, record, shown, stopDaemon } from "./shelves";

const [stuck, ...states] = process.argv.slice(2);
for (const state of states) {
    const root = `m-${stuck.slice(0, 4)}-${state.slice(0, 8)}`;
    const store = await build(root, stuck, state === "ended" ? "healthy" : state);
    const orders = stuck === "team" ? ORDERS : { memory_first: ORDERS.middle, memory_last: ["task", "team", "shared", "org", "memory"] };
    for (const [position, sources] of Object.entries(orders)) {
        const aun = await Gateway.bound(root, "proj", "aun", ["memory", ...ALIASES], REACH);
        if (state === "ended") {
            const ended = await aun.end(stuck === "team" ? "team" : "task");
            console.error(`end: ${JSON.stringify(ended.answer)} ${ended.ms.toFixed(2)} ms`);
        }
        for (const limit of [32, 8]) {
            const got = await asked(aun, sources, limit, 5000);
            const row = { road: "line", stuck, state, position, limit, reader: "aun", ...shown(store, got.answer), ms: [got.median, got.min, got.max].map((v) => +v.toFixed(2)) };
            record("matrix.jsonl", row);
            console.log(compact(row));
        }
        await aun.close();
    }
    // Another person at the same project, with the same grants: no row of aun's own may reach her.
    const bex = await Gateway.bound(root, "proj", "bex", ["memory", ...ALIASES], REACH);
    const other = await asked(bex, ORDERS.middle, 32, 5000);
    const otherRow = { road: "line", stuck, state, position: "middle", limit: 32, reader: "bex", ...shown(store, other.answer), ms: [other.median, other.min, other.max].map((v) => +v.toFixed(2)) };
    record("matrix.jsonl", otherRow);
    console.log(compact(otherRow));
    await bex.close();
    // The tool mode: one binding from the launch, the source `memory` alone (the person's own rows and the project's).
    for (const reader of ["aun", "bex"]) {
        const tools = await Tools.launched(root, { request_id: "launch", versions: [1, 2], workspace: "proj", principal: reader, host_session: `tools-${reader}`, sources: ["memory"], operations: ["find", "read"] });
        for (const limit of [32, 8]) {
            await tools.find(WORDS, ["memory"], limit);
            const ms: number[] = [];
            let last: any;
            for (let i = 0; i < 9; i++) {
                last = await tools.find(WORDS, ["memory"], limit);
                ms.push(last.ms);
            }
            ms.sort((a, b) => a - b);
            const advice = (last.raw.result?.content ?? []).slice(1).map((block: any) => block.text);
            const row = { road: "tools", stuck, state, position: "-", limit, reader, ...shown(store, last.answer), ms: [ms[4], ms[0], ms[8]].map((v) => +v.toFixed(2)), advice };
            record("matrix.jsonl", row);
            console.log(compact(row));
        }
        await tools.close();
    }
    await stopDaemon(root, true);
}
function compact(row: any): string {
    const counts: Record<string, number> = {};
    for (const name of row.results) counts[name.replace(/-[^-]*$/, "")] = (counts[name.replace(/-[^-]*$/, "")] ?? 0) + 1;
    return `${row.road} ${row.stuck}/${row.state} ${row.position} L${row.limit} ${row.reader} n=${row.results.length} ${JSON.stringify(counts)} first=${row.results.slice(0, 4).join(",")} ${JSON.stringify(row.reports)} ms=${row.ms.join("/")}${row.refusal ? ` refusal=${row.refusal}` : ""}`;
}
