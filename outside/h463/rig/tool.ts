// tool.ts: seat h463's driver, seat h411's tool.ts with the names of this seat (which follows h395's, h383's, h354's, h249's and h313's): one
// process that stands where a harness with the plugin stands. It runs the plugins' own `eidnara_memory` tool body and
// `/eidnara-memory-mark` as a person types it, over the plugins' kernel client and shared-memory transport, against
// the daemon that the connection file names. The model's place is taken by the steps: each step is one call that a
// model or a person would make. A new process is the plugin's process started again.
//
//   bun tool.ts <connection.json> <harness: pi|opencode> <principal or -> '<json array of steps>'
//
// A step: {"project": dir, "session": id, "kind": "memory", "toolCallId": id, "action": a, "args": {...}}
//      or {"project": dir, "session": id, "kind": "mark", "line": "mark_stale <id>"}   (the dialog answers yes)
//      or {"project": dir, "session": id, "kind": "search", "query": q, "limit": n}    (the plugins' eidnara_search body)
//      or {"project": dir, "session": id, "kind": "create-checked", "toolCallId": id, "args": {...}}   (read, compare, create)
//      or {"project": dir, "session": id, "kind": "fill", "count": n, "prefix": word}   (n creates of distinct words)
//      or {"kind": "until", "at": epoch ms}   (wait for an instant that several processes share)
//      or {"kind": "wait", "ms": n}
// Each line carries `ms`, the time of its step in this process.
// One JSON line an answer on standard output.
//
// H463_PLUGIN_SRC names the plugin's source directory (the checkout's, or a copy of another commit's).
// H463_CLOCK_OFFSET_MS moves `Date.now()` of this process alone by that many milliseconds, as a plugin process sees
// a later day; the host's clock and the daemon's stay as they are.
const offset = Number(process.env.H463_CLOCK_OFFSET_MS ?? "0");
if (offset !== 0) {
    const real = Date.now.bind(Date);
    Date.now = () => real() + offset;
}
const SRC = process.env.H463_PLUGIN_SRC ?? "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(
    `${SRC}/hooks/context/kernel-transport.ts`
);
const { configurePrincipal } = await import(`${SRC}/hooks/context/module-transport.ts`);
const { executeEidnaraMemory } = await import(`${SRC}/tools/eidnara-memory/execute.ts`);
const { setHarness } = await import(`${SRC}/shared/harness.ts`);
const mark = await import(`${SRC}/shared/memory-mark-command.ts`);
const list = await import(`${SRC}/shared/memory-list.ts`);
const search = await import(`${SRC}/tools/eidnara-search/execute.ts`);
const kernel = await import(`${SRC}/shared/kernel-client/index.ts`);

const [connectionFile, harness, principal, stepsJson] = process.argv.slice(2);
setHarness(harness as "pi" | "opencode");
if (principal !== "-")
    configurePrincipal({ name: principal, file: "/rig/eidnara.jsonc", readAtMs: Date.now() });
const resolver = kernelClientResolver({ host: { connection_file: connectionFile } });
const actor = harness === "pi" ? "agent:pi" : "agent:opencode";
for (const step of JSON.parse(stepsJson) as Record<string, any>[]) {
    const client =
        step.kind === "wait" || step.kind === "until"
            ? undefined
            : resolver({ sessionId: step.session, projectRoot: step.project });
    let line: Record<string, unknown>;
    const began = performance.now();
    try {
        if (step.kind === "until") {
            // Several processes that hold the same instant send their next step together.
            await new Promise((resolve) => setTimeout(resolve, Math.max(0, step.at - Date.now())));
            line = { until: step.at, late: Date.now() - step.at };
        } else if (step.kind === "create-checked") {
            // The comparison's arm "check": the client reads the project's memories, compares the words, and creates
            // where none is equal. The create itself is the plugin's own, of the source that this process loads.
            const read = await client.read({ surface: "explicit_search", gated: false });
            if (!kernel.isAvailable(read)) line = { answer: `Error: read ${JSON.stringify(read.state)}` };
            else {
                const equal = read.rows.find(
                    (row: any) =>
                        row.decision !== undefined &&
                        row.object.domain_id === "memory" &&
                        row.decision.decision_kind === step.args.category &&
                        row.decision.payload.summary === String(step.args.content).trim() &&
                        row.decision.payload.rationale === String(step.args.reason ?? "").trim(),
                );
                const seen = { rowsRead: read.rows.length, truncated: read.truncated };
                if (equal)
                    line = {
                        answer: JSON.stringify({ action: "create", outcome: "already stored", objectId: equal.object.object_id }),
                        ...seen,
                    };
                else {
                    const answer = await executeEidnaraMemory({
                        client,
                        action: "create",
                        args: { ...step.args, action: "create" },
                        identity: { sessionId: step.session, toolCallId: step.toolCallId },
                        actor,
                        disputeAdmitted: false,
                    });
                    line = { answer, ...seen };
                }
            }
        } else if (step.kind === "fill") {
            // `count` creates of distinct words in one process, to give a project a size. The answers are not kept.
            let stored = 0;
            for (let at = 0; at < step.count; at += 1) {
                const answer = await executeEidnaraMemory({
                    client,
                    action: "create",
                    args: {
                        action: "create",
                        category: "PROJECT_RULES",
                        content: `${step.prefix} rule number ${at} of the fill: keep the ${step.prefix}${at} flag set.`,
                        reason: "a fill row",
                    },
                    identity: { sessionId: step.session, toolCallId: `fill-${step.prefix}-${at}` },
                    actor,
                    disputeAdmitted: false,
                });
                if (answer.includes('"outcome":"applied"')) stored += 1;
            }
            line = { filled: stored, of: step.count };
        } else if (step.kind === "memory") {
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
        } else if (step.kind === "search") {
            // The plugins' own `eidnara_search` body over the memories alone, as the model calls it.
            const found = await search.executeEidnaraSearch(
                { kernelClient: resolver, resolveProjectPath: (directory: string) => directory },
                { query: step.query, limit: step.limit, sources: ["memory"] },
                { sessionID: step.session, directory: step.project, hasOneRoot: true },
            );
            line = {
                status: found.status,
                delivered: found.status === "complete" ? found.delivered.length : 0,
                ids:
                    found.status === "complete"
                        ? found.delivered.map((r: { objectId?: string }) => r.objectId)
                        : [],
                answer: found.text,
            };
        } else if (step.kind === "wait") {
            await new Promise((resolve) => setTimeout(resolve, step.ms));
            line = { waited: step.ms };
        } else line = { threw: `unknown kind ${String(step.kind)}` };
    } catch (error) {
        line = { threw: String(error) };
    }
    console.log(JSON.stringify({ label: step.label, ms: Math.round((performance.now() - began) * 1000) / 1000, ...line }));
}
disconnectKernelTransports();
process.exit(0);
