// bench.ts: what the look-up of a receipt costs a call, timed in one plugin process against a running daemon.
// A timing of one operation: it stays with the seat's research files.
//
//   bun bench.ts <connection.json> <plugin source dir> <label> <n>
//
// For each of n memories:
//   first        a revise of a served memory (tip: read, commit; prototype: the same)
//   retry        the same call again, same tool-call id (tip: read, probe commit; prototype: read, look-up)
//   repeat       the same arguments under a new tool-call id behind another hand's revise
//                (tip: read, chain, read; prototype: read, look-up, chain, read)
//   retry-moved  the first call again, same tool-call id, behind that other revise
//                (tip: read, chain, read; prototype: read, look-up)
// It prints one JSON line: the median, the 10th and the 90th percentile of each in milliseconds, and the count of
// daemon calls by method that each kind of call made.
const [connectionFile, src, label, count] = process.argv.slice(2);
const { kernelClientResolver, disconnectKernelTransports } = await import(
    `${src}/hooks/context/kernel-transport.ts`
);
const { executeEidnaraMemory } = await import(`${src}/tools/eidnara-memory/execute.ts`);
const { setHarness } = await import(`${src}/shared/harness.ts`);
setHarness("opencode");
const HOME = process.env.HOME_OF_SEAT as string;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const project = `${S}/proj/bench-${label}`;
await Bun.$`mkdir -p ${project}`.quiet();
const resolver = kernelClientResolver({ host: { connection_file: connectionFile } });
const client = resolver({ sessionId: "ses-bench", projectRoot: project });
const call = async (toolCallId: string, action: string, args: Record<string, unknown>) => {
    try {
        return (await executeEidnaraMemory({
            client,
            action,
            args: { ...args, action },
            identity: { sessionId: "ses-bench", toolCallId },
            actor: "agent:opencode",
            disputeAdmitted: false,
        })) as string;
    } catch (error) {
        return `Error: ${String(error)}`;
    }
};
const timed = async (into: number[], run: () => Promise<string>) => {
    const from = performance.now();
    const answer = await run();
    into.push(performance.now() - from);
    return answer;
};
const n = Number(count);
const times: Record<string, number[]> = { first: [], retry: [], repeat: [], "retry-moved": [] };
const said: Record<string, Record<string, number>> = {};
const tally = (kind: string, answer: string) => {
    const word = answer.startsWith("{")
        ? (JSON.parse(answer) as { outcome: string }).outcome
        : answer.includes("To change it, revise")
          ? "refused: revise the newer"
          : "refused: other";
    said[kind] ??= {};
    said[kind][word] = (said[kind][word] ?? 0) + 1;
};
for (let i = 0; i < n; i += 1) {
    const base = await call(`s-${label}-${i}`, "create", {
        category: "CONSTRAINTS",
        content: `bench ${label} ${i}: the gate opens at five`,
    });
    const target = (JSON.parse(base) as { objectId: string }).objectId;
    const args = { objectId: target, content: `bench ${label} ${i}: the gate opens at six` };
    const first = await timed(times.first, () => call(`r-${label}-${i}`, "revise", args));
    tally("first", first);
    tally("retry", await timed(times.retry, () => call(`r-${label}-${i}`, "revise", args)));
    const written = (JSON.parse(first) as { objectId: string }).objectId;
    await call(`m-${label}-${i}`, "revise", {
        objectId: written,
        content: `bench ${label} ${i}: the gate opens at seven`,
    });
    tally("repeat", await timed(times.repeat, () => call(`r2-${label}-${i}`, "revise", args)));
    tally(
        "retry-moved",
        await timed(times["retry-moved"], () => call(`r-${label}-${i}`, "revise", args)),
    );
}
const at = (sorted: number[], q: number) =>
    Number(sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))]?.toFixed(3));
const line: Record<string, unknown> = { label, n };
for (const [kind, values] of Object.entries(times)) {
    const sorted = [...values].sort((a, b) => a - b);
    line[kind] = { p50: at(sorted, 0.5), p10: at(sorted, 0.1), p90: at(sorted, 0.9), said: said[kind] };
}
console.log(JSON.stringify(line));
disconnectKernelTransports();
process.exit(0);
