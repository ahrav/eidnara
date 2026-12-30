// pcaller.ts: one long-lived caller that stands where a harness with the plugin stands: the plugin's own kernel
// client over the plugin's shared-memory transport, and through it the plugin's own `eidnara_memory` tool body and
// its mark command (after seat h249's tool.ts, made long-lived). One JSON request a line on standard input, one JSON
// answer a line on standard output:
//   {"id":1,"kind":"memory","toolCallId":"c1","action":"create","args":{...}}
//   {"id":2,"kind":"mark","line":"mark_stale mem_... --yes"}
// H313_PLUGIN_SRC names another copy of the plugin's source (the planted fault's); the default is the checkout's.
import { resolve } from "node:path";

const SRC = process.env.H313_PLUGIN_SRC ?? resolve(import.meta.dir, "../../../packages/opencode-plugin/src");
const { kernelClientResolver, disconnectKernelTransports } = await import(`${SRC}/hooks/context/kernel-transport.ts`);
const { executeEidnaraMemory, EIDNARA_MEMORY_ACTOR } = await import(`${SRC}/tools/eidnara-memory/execute.ts`);
const mark = await import(`${SRC}/shared/memory-mark-command.ts`);
const list = await import(`${SRC}/shared/memory-list.ts`);
const search = await import(`${SRC}/tools/eidnara-search/execute.ts`);

const [connectionFile, projectRoot, sessionId, actor] = process.argv.slice(2);
const client = kernelClientResolver({ host: { connection_file: connectionFile } })({ sessionId, projectRoot });

async function one(request: Record<string, unknown>): Promise<Record<string, unknown>> {
    try {
        if (request.kind === "memory") {
            const answer = await executeEidnaraMemory({
                client,
                action: request.action,
                args: request.args,
                identity: { sessionId, toolCallId: request.toolCallId },
                actor: EIDNARA_MEMORY_ACTOR,
                disputeAdmitted: true,
            });
            return { answer };
        }
        if (request.kind === "mark") {
            const parsed = mark.parseMemoryMarkArgs(request.line);
            if (!parsed.ok) return { usage: parsed.message };
            const outcome = await mark.runMemoryMarkCommand({
                client,
                operationId: mark.memoryMarkOperationId(sessionId, parsed.args),
                repeats: true,
                actor: actor ?? "user:pi",
                args: parsed.args,
            });
            return { mark: outcome };
        }
        if (request.kind === "list") {
            // The list of `/eidnara-memory-mark list <words>`, as the command renders it.
            const page = await list.renderMemoryList({ client, projectRoot, request: { page: 1, words: request.words } });
            return { list: page?.text ?? null };
        }
        if (request.kind === "search") {
            // The `eidnara_search` tool's body over the same client.
            const found = await search.executeEidnaraSearch(
                { kernelClient: () => client, resolveProjectPath: (directory: string) => directory },
                { query: request.query, sources: ["memory"] },
                { sessionID: sessionId, directory: projectRoot, hasOneRoot: true },
            );
            return { search: found.text ?? null, status: found.status };
        }
        if (request.kind === "warm") {
            const read = await client.read({ surface: "explicit_search", gated: false });
            return { warm: (read as { state?: unknown }).state ?? null };
        }
        return { threw: `unknown kind ${String(request.kind)}` };
    } catch (error) {
        return { threw: String(error) };
    }
}

let buffer = "";
for await (const chunk of Bun.stdin.stream()) {
    buffer += new TextDecoder().decode(chunk);
    for (;;) {
        const at = buffer.indexOf("\n");
        if (at < 0) break;
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        if (line.trim() === "") continue;
        const request = JSON.parse(line) as Record<string, unknown>;
        const answer = await one(request);
        process.stdout.write(`${JSON.stringify({ id: request.id, ...answer })}\n`);
    }
}
disconnectKernelTransports();
process.exit(0);
