// The agent's search as the two plugins run it: the function both tools share (`executeEidnaraSearch`), entered once
// with OpenCode's client resolver and context and once with Pi's (its own resolver, `hasOneRoot`).
import { join } from "node:path";
import { resolveProjectIdentityForSession } from "../packages/opencode-plugin/src/features/context/project-identity";
import { disconnectKernelTransports, kernelClientResolver } from "../packages/opencode-plugin/src/hooks/context/kernel-transport";
import { memoryMarkOperationId, runMemoryMarkCommand } from "../packages/opencode-plugin/src/shared/memory-mark-command";
import { executeEidnaraSearch } from "../packages/opencode-plugin/src/tools/eidnara-search/execute";
import { createPiKernelClientResolver } from "../packages/pi-plugin/src/kernel-client-pi";
import type { Host } from "./host";

export interface PluginAnswer {
    status: string;
    /** The ranked object ids ahead of packing. */
    ranked: string[];
    /** The object ids whose blocks the answer holds. */
    delivered: string[];
    matchTypes: string[];
    /** The policy label of each ranked result: `labeled`, `stale` or none. */
    labels: string[];
    omitted: number;
    text: string;
}

export type PluginRoad = "oc" | "pi";

export function pluginSearch(host: Host) {
    const config = { host: { connection_file: join(host.env.XDG_DATA_HOME as string, "eidnara/run/connection.json") } };
    const resolveProjectPath = (directory: string) => resolveProjectIdentityForSession(directory);
    const oc = kernelClientResolver(config);
    const pi = createPiKernelClientResolver(() => config);
    let n = 0;
    return {
        async ask(road: PluginRoad, directory: string, query: string, limit: number): Promise<PluginAnswer> {
            const deps = { kernelClient: road === "oc" ? oc : pi, resolveProjectPath };
            const context = { sessionID: `ses-h315-${road}-${++n}`, directory, ...(road === "pi" ? { hasOneRoot: true } : {}) };
            const execution = await executeEidnaraSearch(deps, { query, limit, sources: ["memory"] }, context);
            if (execution.status !== "complete") return { status: execution.status, ranked: [], delivered: [], matchTypes: [], labels: [], omitted: 0, text: execution.text };
            return {
                status: execution.status,
                ranked: execution.prePack.map((result) => result.objectId),
                delivered: execution.delivered.map((result) => result.objectId),
                matchTypes: execution.prePack.map((result) => result.matchType),
                labels: execution.prePack.map((result) => result.policyLabel ?? ""),
                omitted: execution.omittedCount,
                text: execution.text,
            };
        },
        /** A mark as the user's command files it (`/eidnara-memory-mark <event> <id> --yes`), through the plugin's own client. */
        async mark(directory: string, objectId: string, event: "mark_stale" | "mark_disputed" | "explicit_reject" | "contradict" | "quarantine"): Promise<string> {
            const sessionId = `ses-h315-mark-${++n}`;
            const cites = event === "mark_disputed" || event === "contradict" ? { evidenceRef: { path: "notes/evidence.md", git_object_id: "0123456789abcdef0123456789abcdef01234567" } } : {};
            const args = { event, objectId, confirmed: true, ...cites };
            const outcome = await runMemoryMarkCommand({ client: oc({ sessionId, projectRoot: directory }), operationId: memoryMarkOperationId(sessionId, args), actor: "user:opencode", args });
            return outcome.kind === "applied" ? "applied" : JSON.stringify(outcome).slice(0, 400);
        },
        close(): void {
            disconnectKernelTransports();
        },
    };
}
