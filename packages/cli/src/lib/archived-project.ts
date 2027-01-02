import { randomUUID } from "node:crypto";
import type { StoredProject } from "@eidnara/opencode/shared/host-client";
import {
    connectionFilePath,
    resolveLifecycleDataRoot,
} from "@eidnara/opencode/shared/host-lifecycle";
import { evaluateWire } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import {
    defaultDependencies,
    REVIEW_HARNESS,
    type ReviewCommandDependencies,
} from "../commands/review";
import { escapeControls } from "./terminal-text";

type StandingArchive = NonNullable<StoredProject["archive"]>;

/** The time is in UTC to the second, as `eidnara-host workspace show` prints it. */
export function archivedText({ operator_id, at_ms }: StandingArchive): string {
    const at = new Date(at_ms).toISOString().replace(/\.\d+Z$/, "Z");
    return `archived since ${at} by ${operator_id}`;
}

/**
 * What a doctor says of the project of `directory` that an operator has archived. Nothing where the daemon does not
 * answer: the doctor's own check of the daemon says that. `connectionFile` is the one that the configuration names.
 */
export async function archivedProjectLine(
    directory: string,
    connectionFile?: string,
    dependencies: Pick<
        ReviewCommandDependencies,
        "connect" | "env" | "resolveProjectRoot"
    > = defaultDependencies,
): Promise<string | undefined> {
    const root = resolveLifecycleDataRoot(dependencies.env);
    const file = connectionFile ?? (root.ok ? connectionFilePath(root.root) : undefined);
    if (file === undefined) return undefined;
    try {
        const connection = await dependencies.connect(file);
        try {
            const expectedDaemonId = connection.authenticated?.daemonId;
            if (!expectedDaemonId) return undefined;
            const { wireDigest } = await connection.hostStatus({ expectedDaemonId });
            if (!evaluateWire(wireDigest).ok) return undefined;
            const project_root = dependencies.resolveProjectRoot(directory);
            const session = `eidnara-doctor:${randomUUID()}`;
            const handle = await connection.routeOpen(
                { kind: "tool_provider", module_id: "context" },
                { project_root, harness: REVIEW_HARNESS, session },
                { expectedDaemonId, consumerIdentity: null },
            );
            const ask = { method: "kernel.project.show", session_id: session, project_root };
            const answer = (await connection.request(handle, ask)) as {
                archive?: { state?: string } & StandingArchive;
            };
            if (answer.archive?.state !== "archived") return undefined;
            return escapeControls(
                `Memory: ${archivedText(answer.archive)}, so no session in this project is served it. \`eidnara-host workspace restore\` with the project's folder as \`--directory\` ends that.`,
            );
        } finally {
            await connection.closeAsync().catch(() => {});
        }
    } catch {
        return undefined;
    }
}
