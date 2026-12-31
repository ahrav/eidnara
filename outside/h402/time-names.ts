// Outside seat h402: what the session client adds to a served pass whose window was cut at the cap, timed alone: the
// read of the names on the results behind the window (`noteRequestShown`). A microbenchmark; it stays here.
//
// Run: bun time-names.ts   (from ~/research/outside, the checkout at /data/tsw/checkout)

import { noteRequestShown, requestShownOf } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/request-shown";

function openCodeRows(count: number) {
    return Array.from({ length: count }, (_, index) => ({
        info: { id: `msg_${index}`, role: "assistant" },
        parts: [
            { type: "step-start" },
            { type: "text", text: "said" },
            { type: "tool", tool: index % 2 ? "read" : "bash", state: { status: "completed", output: "made" } },
            { type: "step-finish" },
        ],
    }));
}

function piRows(count: number) {
    return Array.from({ length: count }, (_, index) => ({
        id: `e${index}`,
        message: index % 2 ? { role: "toolResult", toolName: "read" } : { role: "assistant", content: [] },
    }));
}

function time(label: string, rows: unknown[], rounds: number) {
    const last = rows[0];
    const took: number[] = [];
    for (let round = 0; round < rounds; round += 1) {
        const from = performance.now();
        noteRequestShown("timed", "last", last, rows);
        took.push(performance.now() - from);
    }
    took.sort((a, b) => a - b);
    const names = requestShownOf("timed")?.results_behind.length;
    const at = (share: number) => took[Math.floor(share * (took.length - 1))]?.toFixed(4);
    console.log(`${label}: ${rows.length} rows, ${names} names; ms min ${at(0)} median ${at(0.5)} p95 ${at(0.95)} max ${at(1)} (${rounds} rounds)`);
}

for (const pass of ["first", "again"]) {
    console.log(`-- ${pass}`);
    for (const count of [100, 1_000, 2_000, 10_000]) {
        time("OpenCode", openCodeRows(count), 200);
        time("Pi", piRows(count), 200);
    }
}
