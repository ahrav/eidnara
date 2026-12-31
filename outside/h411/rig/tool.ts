// tool.ts: seat h411's driver, after seat h395's tool.ts (which follows h383's, h354's, h249's and h313's): one
// process that stands where a harness with the plugin stands. It runs the plugins' own `eidnara_memory` tool body and
// `/eidnara-memory-mark` as a person types it, over the plugins' kernel client and shared-memory transport, against
// the daemon that the connection file names. The model's place is taken by the steps: each step is one call that a
// model or a person would make. A new process is the plugin's process started again.
//
//   bun tool.ts <connection.json> <harness: pi|opencode> <principal or -> '<json array of steps>'
//
// A step: {"project": dir, "session": id, "kind": "memory", "toolCallId": id, "action": a, "args": {...}}
//      or {"project": dir, "session": id, "kind": "mark", "line": "mark_stale <id>"}   (the dialog answers yes)
//      or {"kind": "wait", "ms": n}
// One JSON line an answer on standard output.
//
// H411_PLUGIN_SRC names the plugin's source directory (the checkout's, or a copy of another commit's).
// H411_CLOCK_OFFSET_MS moves `Date.now()` of this process alone by that many milliseconds, as a plugin process sees
// a later day; the host's clock and the daemon's stay as they are.
const offset = Number(process.env.H411_CLOCK_OFFSET_MS ?? "0");
if (offset !== 0) {
    const real = Date.now.bind(Date);
    Date.now = () => real() + offset;
}
const SRC = process.env.H411_PLUGIN_SRC ?? "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(
    `${SRC}/hooks/context/kernel-transport.ts`
);
const { configurePrincipal } = await import(`${SRC}/hooks/context/module-transport.ts`);
const { executeEidnaraMemory } = await import(`${SRC}/tools/eidnara-memory/execute.ts`);
const { setHarness } = await import(`${SRC}/shared/harness.ts`);
const mark = await import(`${SRC}/shared/memory-mark-command.ts`);
const list = await import(`${SRC}/shared/memory-list.ts`);

const [connectionFile, harness, principal, stepsJson] = process.argv.slice(2);
setHarness(harness as "pi" | "opencode");
if (principal !== "-")
    configurePrincipal({ name: principal, file: "/rig/eidnara.jsonc", readAtMs: Date.now() });
const resolver = kernelClientResolver({ host: { connection_file: connectionFile } });
const actor = harness === "pi" ? "agent:pi" : "agent:opencode";
for (const step of JSON.parse(stepsJson) as Record<string, any>[]) {
    const client =
        step.kind === "wait"
            ? undefined
            : resolver({ sessionId: step.session, projectRoot: step.project });
    let line: Record<string, unknown>;
    try {
        if (step.kind === "memory") {
            const answer = await executeEidnaraMemory({
                client,
                action: step.action,
                args: { ...step.args, action: step.action },
                identity: { sessionId: step.session, toolCallId: step.toolCallId },
                actor,
                disputeAdmitted: false,
            });
            line = { answer };
        } else if (step.kind === "mark") {
            const parsed = mark.parseMemoryMarkArgs(step.line);
            if (!parsed.ok) line = { usage: mark.formatMemoryMarkUsage(parsed) };
            else {
                const outcome = await mark.runMemoryMarkCommand({
                    client,
                    operationId: mark.memoryMarkOperationId(step.session, parsed.args),
                    repeats: true,
                    actor: `user:${harness}`,
                    args: parsed.args,
                    readListed: () => list.listedMemory(client, parsed.args.objectId),
                    readReach: () => list.projectMemoryReach(client, parsed.args.objectId),
                    confirm: async () => true,
                });
                const answer = await list.memoryMarkAnswer({ client, outcome, args: parsed.args });
                line = { outcome: outcome.kind, answer: answer.text };
            }
        } else if (step.kind === "wait") {
            await new Promise((resolve) => setTimeout(resolve, step.ms));
            line = { waited: step.ms };
        } else line = { threw: `unknown kind ${String(step.kind)}` };
    } catch (error) {
        line = { threw: String(error) };
    }
    console.log(JSON.stringify({ label: step.label, ...line }));
}
disconnectKernelTransports();
process.exit(0);
