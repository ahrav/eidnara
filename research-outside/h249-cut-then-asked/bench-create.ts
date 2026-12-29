// bench-create.ts: seat h249's timing of one create, on the tip's execute.ts and behind the change, in one long-lived
// process (the connection and the route stand, as in a harness). A microbenchmark: it stays with the research files.
//
//   bun bench-create.ts <connection.json> <projectRoot> <fill> <rounds> <perRound>
//
// fill: creates made first, unmeasured, with the tip's code, so that the project holds about that many rows.
// Then <rounds> times: <perRound> creates with the tip's code, <perRound> with the changed code (A, B, A, B ...),
// each create of a text of its own. Prints the median, the 10th and the 90th percentile of each run in ms.
const DIR = "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(
    `${DIR}/hooks/context/kernel-transport.ts`
);
const changed = await import(`${DIR}/tools/eidnara-memory/execute.ts`);
const tip = await import(`${DIR}/tools/eidnara-memory/execute.tip.ts`);

const [connectionFile, projectRoot, fill, rounds, perRound] = process.argv.slice(2);
const sessionId = `bench-${process.pid}`;
const client = kernelClientResolver({ host: { connection_file: connectionFile } })({
    sessionId,
    projectRoot,
});
let serial = 0;
async function create(impl: typeof changed): Promise<number> {
    serial += 1;
    const started = performance.now();
    const answer = await impl.executeEidnaraMemory({
        client,
        action: "create",
        args: {
            content: `The bench gate number ${process.pid}-${serial} stays shut on weekdays.`,
            category: "PROJECT_RULES",
        },
        identity: { sessionId, toolCallId: `call-${serial}` },
        actor: impl.EIDNARA_MEMORY_ACTOR,
        disputeAdmitted: false,
    });
    const elapsed = performance.now() - started;
    if (!answer.includes('"outcome":"applied"')) throw new Error(`a create did not apply: ${answer}`);
    return elapsed;
}
function summary(times: number[]): string {
    const sorted = [...times].sort((a, b) => a - b);
    const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))] ?? 0;
    return `median ${at(0.5).toFixed(2)} p10 ${at(0.1).toFixed(2)} p90 ${at(0.9).toFixed(2)} (n=${sorted.length})`;
}
for (let made = 0; made < Number(fill); made += 1) await create(tip);
const read = await client.read({ surface: "explicit_search", gated: false });
const rows = read.state.kind === "available" ? `${read.rows.length} rows, truncated ${read.truncated}` : read.state.kind;
console.log(`project filled; a plain read serves ${rows}`);
for (let round = 1; round <= Number(rounds); round += 1) {
    for (const [label, impl] of [
        ["tip    ", tip],
        ["changed", changed],
    ] as const) {
        const times: number[] = [];
        for (let made = 0; made < Number(perRound); made += 1) times.push(await create(impl));
        console.log(`round ${round} ${label} ${summary(times)}`);
    }
}
disconnectKernelTransports();
process.exit(0);
