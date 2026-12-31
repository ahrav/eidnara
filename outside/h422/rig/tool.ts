// tool.ts: seat h395's driver, after seat h383's tool.ts (which follows h354's, h249's and h313's): one process that
// stands where a harness with the plugin stands. It runs the plugins' own `eidnara_memory` tool body, their own
// `eidnara_search` tool body, and `/eidnara-memory-mark` as a person types it, over the plugins' kernel client and
// shared-memory transport, against the daemon that the connection file names. The model's place is taken by the
// steps: each step is one call that a model or a person would make.
//
//   bun tool.ts <connection.json> <harness: pi|opencode> <principal or -> '<json array of steps>'
//
// A step: {"project": dir, "session": id, "kind": "memory", "toolCallId": id, "action": a, "args": {...}}
//      or {"project": dir, "session": id, "kind": "search", "query": "...", "limit": n}
//      or {"project": dir, "session": id, "kind": "cmd", "line": "list tabs", "confirm": "yes"|"no"}
//         the words a person types behind /eidnara-memory-mark, parsed in the order of Pi's command
//         (packages/pi-plugin/src/commands/eidnara-memory-mark.ts): help, the list, show, a mark. With "confirm" a
//         dialog stands (as in Pi with a terminal) and answers the question; without it there is none, as in OpenCode.
//      or {"kind": "wait", "ms": n}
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
    const client = step.kind === "wait" ? undefined : resolver({ sessionId: step.session, projectRoot: step.project });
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
        } else if (step.kind === "cmd") {
            const raw: string = step.line;
            const asked = mark.parseMemoryMarkArgs(raw);
            const listed = list.parseMemoryListArgs(raw);
            const shown = mark.parseMemoryShowArgs(raw);
            if (!asked.ok && asked.help) line = { help: mark.formatMemoryMarkUsage(asked) };
            else if (listed) {
                const page = await list.renderMemoryList({ client, projectRoot: step.project, request: listed });
                line = { parsedAs: listed, list: page?.text ?? null };
            } else if (shown?.ok) {
                const text = await show.renderMemoryShow(client, step.project, shown.objectId);
                line = { show: text?.text ?? null };
            } else {
                const parsed = shown ?? asked;
                if (!parsed.ok) line = { usage: mark.formatMemoryMarkUsage(parsed) };
                else {
                    const questions: string[] = [];
                    const outcome = await mark.runMemoryMarkCommand({
                        client,
                        operationId: mark.memoryMarkOperationId(step.session, parsed.args),
                        repeats: true,
                        actor: `user:${harness}`,
                        args: parsed.args,
                        readListed: () => list.listedMemory(client, parsed.args.objectId),
                        readReach: () => list.projectMemoryReach(client, parsed.args.objectId),
                        ...(step.confirm === undefined
                            ? {}
                            : {
                                  confirm: async (_preview: unknown, question: string) => {
                                      questions.push(question);
                                      return step.confirm === "yes";
                                  },
                              }),
                    });
                    const answer = await list.memoryMarkAnswer({ client, outcome, args: parsed.args });
                    line = { outcome: outcome.kind, questions, answer: answer.text };
                }
            }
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
