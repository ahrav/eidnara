// tool.ts: seat h249's driver for the plugin's own memory tool and mark command, in one process that stands where a
// harness with the plugin stands: the plugin's kernel client over the plugin's shared-memory transport, against a
// daemon that the caller names by its connection file. It prints one JSON line: what the tool or the command answered.
//
//   bun tool.ts <connection.json> <projectRoot> <sessionId> memory <toolCallId> <action> '<json args>' [abortMs]
//   bun tool.ts <connection.json> <projectRoot> <sessionId> mark '<event> <objectId> [--yes]' [abortMs]
//
// abortMs: the harness's cancel key, as the tool sees it: the call's abort signal fires that many ms after the call began.
const REPO = "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(
    `${REPO}/hooks/context/kernel-transport.ts`
);
const { executeEidnaraMemory, EIDNARA_MEMORY_ACTOR } = await import(
    `${REPO}/tools/eidnara-memory/execute.ts`
);
const mark = await import(`${REPO}/shared/memory-mark-command.ts`);

const [connectionFile, projectRoot, sessionId, kind, ...rest] = process.argv.slice(2);
const client = kernelClientResolver({ host: { connection_file: connectionFile } })({
    sessionId,
    projectRoot,
});
// H249_PAUSE_MS: stand where a long-lived harness stands. A first read opens the connection and the route; the driver
// then waits that many ms (the script stops the daemon meanwhile) before it makes the call under test.
if (process.env.H249_PAUSE_MS !== undefined) {
    await client.read({ surface: "explicit_search", gated: false });
    console.error("warm");
    await Bun.sleep(Number(process.env.H249_PAUSE_MS));
}
const started = performance.now();
const abortMs = kind === "memory" ? rest[3] : rest[1];
const controller = new AbortController();
let aborted = false;
if (abortMs !== undefined) {
    setTimeout(() => {
        aborted = true;
        controller.abort();
    }, Number(abortMs));
}
let line: Record<string, unknown>;
try {
    if (kind === "memory") {
        const [toolCallId, action, json] = rest;
        const answer = await executeEidnaraMemory({
            client,
            action,
            args: JSON.parse(json),
            identity: { sessionId, toolCallId },
            actor: EIDNARA_MEMORY_ACTOR,
            disputeAdmitted: true,
            signal: controller.signal,
        });
        line = { answer };
    } else {
        const parsed = mark.parseMemoryMarkArgs(rest[0]);
        if (!parsed.ok) {
            line = { usage: parsed.message };
        } else {
            const outcome = await mark.runMemoryMarkCommand({
                client,
                operationId: mark.memoryMarkOperationId(sessionId, parsed.args),
                repeats: true,
                actor: "user:pi",
                args: parsed.args,
                signal: controller.signal,
            });
            line = {
                outcome: outcome.kind,
                open: "open" in outcome ? outcome.open : undefined,
                replayed: "replayed" in outcome ? outcome.replayed : undefined,
                answer: mark.formatMemoryMarkOutcome(outcome, parsed.args),
            };
        }
    }
} catch (error) {
    line = { threw: String(error) };
}
console.log(
    JSON.stringify({ ...line, aborted, elapsed_ms: Math.round(performance.now() - started) }),
);
// H249_LINGER_MS: the process stays, with its connection open, that long behind the answer, as a harness does whose
// turn was cancelled.
if (process.env.H249_LINGER_MS !== undefined) await Bun.sleep(Number(process.env.H249_LINGER_MS));
disconnectKernelTransports();
process.exit(0);
