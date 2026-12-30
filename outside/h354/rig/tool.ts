// tool.ts: seat h354's driver for the plugins' own `eidnara_memory` tool body and mark command, after seat h249's
// tool.ts and seat h313's pcaller.ts: one process that stands where a harness with the plugin stands (the plugin's
// kernel client over the plugin's shared-memory transport, against the daemon that the connection file names).
//
//   bun tool.ts <connection.json> <harness: pi|opencode> <principal or -> '<json array of steps>'
//
// A step: {"project": dir, "session": id, "kind": "memory", "toolCallId": id, "action": a, "args": {...}}
//      or {"project": dir, "session": id, "kind": "mark", "line": "mark_stale mem_... --yes"}
//      or {"project": dir, "session": id, "kind": "list", "words": "..."}
// One JSON line an answer on standard output. A new process is the plugin's process started again.
const REPO = "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(`${REPO}/hooks/context/kernel-transport.ts`);
const { configurePrincipal } = await import(`${REPO}/hooks/context/module-transport.ts`);
const { executeEidnaraMemory } = await import(`${REPO}/tools/eidnara-memory/execute.ts`);
const { setHarness } = await import(`${REPO}/shared/harness.ts`);
const mark = await import(`${REPO}/shared/memory-mark-command.ts`);
const list = await import(`${REPO}/shared/memory-list.ts`);
const show = await import(`${REPO}/shared/memory-show.ts`);

const [connectionFile, harness, principal, stepsJson] = process.argv.slice(2);
setHarness(harness as "pi" | "opencode");
if (principal !== "-") configurePrincipal({ name: principal, file: "/rig/eidnara.jsonc", readAtMs: Date.now() });
const resolver = kernelClientResolver({ host: { connection_file: connectionFile } });
const actor = harness === "pi" ? "agent:pi" : "agent:opencode";
for (const step of JSON.parse(stepsJson) as Record<string, any>[]) {
    const client = resolver({ sessionId: step.session, projectRoot: step.project });
    let line: Record<string, unknown>;
    try {
        if (step.kind === "memory") {
            const answer = await executeEidnaraMemory({
                client,
                action: step.action,
                args: { ...step.args, action: step.action },
                identity: { sessionId: step.session, toolCallId: step.toolCallId },
                actor,
                disputeAdmitted: true,
            });
            line = { answer };
        } else if (step.kind === "mark") {
            const parsed = mark.parseMemoryMarkArgs(step.line);
            if (!parsed.ok) line = { usage: parsed.message };
            else {
                const outcome = await mark.runMemoryMarkCommand({
                    client,
                    operationId: mark.memoryMarkOperationId(step.session, parsed.args),
                    repeats: true,
                    actor: `user:${harness}`,
                    args: parsed.args,
                });
                // The answer as the command gives it: a mark under an earlier version's id names the newest version.
                const answer = await list.memoryMarkAnswer({ client, outcome, args: parsed.args });
                line = { outcome, answer: answer.text };
            }
        } else if (step.kind === "list") {
            const page = await list.renderMemoryList({ client, projectRoot: step.project, request: { page: step.page ?? 1, words: step.words ?? [] } });
            line = { list: page?.text ?? null };
        } else if (step.kind === "show") {
            const shown = await show.renderMemoryShow(client, step.project, step.objectId);
            line = { show: shown?.text ?? null };
        } else line = { threw: `unknown kind ${String(step.kind)}` };
    } catch (error) {
        line = { threw: String(error) };
    }
    console.log(JSON.stringify({ label: step.label, ...line }));
}
disconnectKernelTransports();
process.exit(0);
