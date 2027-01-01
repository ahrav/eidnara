// tool.ts: seat h507's driver of the plugins' own tool bodies, taken whole from seat h383's rig (which follows h354's, h249's and h313's): one process that stands
// where a harness with the plugin stands. It runs the plugins' own `eidnara_memory` tool body, their own
// `eidnara_search` tool body, and the mark, list and show of `/eidnara-memory-mark`, over the plugins' kernel client
// and shared-memory transport, against the daemon that the connection file names. The model's place is taken by the
// steps: each step is one call that a model or a person would make.
//
//   bun tool.ts <connection.json> <harness: pi|opencode> <principal or -> '<json array of steps>'
//
// A step: {"project": dir, "session": id, "kind": "memory", "toolCallId": id, "action": a, "args": {...}}
//      or {"project": dir, "session": id, "kind": "search", "query": "...", "limit": n}
//      or {"project": dir, "session": id, "kind": "mark", "line": "mark_stale mem_... --yes"}
//      or {"project": dir, "session": id, "kind": "list", "words": ["..."], "page": 1}
//      or {"project": dir, "session": id, "kind": "show", "objectId": "mem_..."}
//      or {"kind": "wait", "ms": n}, which holds the process, and with it its open route, for that long
// One JSON line an answer on standard output. A new process is the plugin's process started again.
const REPO = "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(`${REPO}/hooks/context/kernel-transport.ts`);
const { configurePrincipal } = await import(`${REPO}/hooks/context/module-transport.ts`);
const { executeEidnaraMemory } = await import(`${REPO}/tools/eidnara-memory/execute.ts`);
const { executeEidnaraSearch } = await import(`${REPO}/tools/eidnara-search/execute.ts`);
const { resolveProjectIdentityForSession } = await import(`${REPO}/features/context/project-identity.ts`);
const { setHarness } = await import(`${REPO}/shared/harness.ts`);
const mark = await import(`${REPO}/shared/memory-mark-command.ts`);
const list = await import(`${REPO}/shared/memory-list.ts`);
const show = await import(`${REPO}/shared/memory-show.ts`);

const [connectionFile, harness, principal, stepsJson] = process.argv.slice(2);
setHarness(harness as "pi" | "opencode");
if (principal !== "-") configurePrincipal({ name: principal, file: "/rig/eidnara.jsonc", readAtMs: Date.now() });
const resolver = kernelClientResolver({ host: { connection_file: connectionFile } });
const actor = harness === "pi" ? "agent:pi" : "agent:opencode";
const startedAt = Date.now();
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
                disputeAdmitted: false,
            });
            line = { answer };
        } else if (step.kind === "search") {
            const execution = await executeEidnaraSearch(
                { kernelClient: resolver, resolveProjectPath: (d: string) => resolveProjectIdentityForSession(d) },
                { query: step.query, ...(step.limit ? { limit: step.limit } : {}), sources: ["memory"] },
                { sessionID: step.session, directory: step.project, hasOneRoot: harness === "pi" },
            );
            line = { search: execution.text };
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
                    // As the command of both plugins passes them (`command-handler.ts`, `eidnara-memory-mark.ts`).
                    readListed: () => list.listedMemory(client, parsed.args.objectId),
                    readReach: () => list.projectMemoryReach(client, parsed.args.objectId),
                });
                const answer = await list.memoryMarkAnswer({ client, outcome, args: parsed.args });
                line = { outcome, answer: answer.text };
            }
        } else if (step.kind === "list") {
            const page = await list.renderMemoryList({
                client,
                projectRoot: step.project,
                request: { page: step.page ?? 1, words: step.words ?? [] },
            });
            line = { list: page?.text ?? null };
        } else if (step.kind === "show") {
            const shown = await show.renderMemoryShow(client, step.project, step.objectId);
            line = { show: shown?.text ?? null };
        } else if (step.kind === "wait") {
            await new Promise((resolve) => setTimeout(resolve, step.ms));
            line = { waited: step.ms };
        } else line = { threw: `unknown kind ${String(step.kind)}` };
    } catch (error) {
        line = { threw: String(error) };
    }
    console.log(JSON.stringify({ label: step.label, atMs: Date.now() - startedAt, ...line }));
}
disconnectKernelTransports();
process.exit(0);
