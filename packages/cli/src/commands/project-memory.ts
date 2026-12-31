import { randomUUID } from "node:crypto";
import { realpathSync } from "node:fs";
import { loadSessionConfigDetailed } from "@eidnara/opencode/config";
import * as lifecycle from "@eidnara/opencode/shared/host-lifecycle";
import { evaluateWire } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { memoryOffCause } from "@eidnara/opencode/shared/kernel-client/state";
import { defaultDependencies, REVIEW_HARNESS, type ReviewCommandDependencies } from "./review";

/**
 * What the answer to a route's open says of the memory of the current directory's project. The route is one of the harness
 * `cli`, as `eidnara review` opens it: it observes, and nothing is asked over it. It binds the directory itself, as a
 * session that starts there does for its memory block and its capture, so a file there counts beside the one at the
 * checkout's root. An answer that names no file says what the files say, and not that memory is on, since an operator can
 * have archived the project.
 */
export async function projectMemoryLine(
    dependencies: Pick<ReviewCommandDependencies, "connect" | "cwd" | "env"> = defaultDependencies,
): Promise<string> {
    const data = lifecycle.resolveLifecycleDataRoot(dependencies.env);
    if (!data.ok) throw new Error(data.reason);
    const project_root = realpathSync.native(dependencies.cwd());
    const connection = await dependencies.connect(lifecycle.connectionFilePath(data.root));
    try {
        const fence = { expectedDaemonId: connection.authenticated?.daemonId };
        const { wireDigest } = await connection.hostStatus(fence);
        // Without the daemon's id the open is not held to the daemon that the status came of.
        if (!fence.expectedDaemonId || !evaluateWire(wireDigest).ok)
            throw new Error("the daemon is gone or of another build");
        const { memoryOff } = await connection.routeOpen(
            { kind: "tool_provider", module_id: "context" },
            { project_root, harness: REVIEW_HARNESS, session: `eidnara-status:${randomUUID()}` },
            { ...fence, consumerIdentity: null },
        );
        if (memoryOff) return `Memory is off for this project: ${memoryOffCause([memoryOff])}.`;
        // As a plugin's session here loads them, by the checkout's root. A load that refuses a file for one of its keys has
        // read an object in it.
        const load = async () => loadSessionConfigDetailed(project_root).config.memoryOffSources;
        const sources = await load().catch(() => undefined);
        const file = sources?.find(({ unread }) => unread);
        if (file === undefined) return "Memory is on for this project, by its configuration files.";
        const daemon =
            file.tier === "project"
                ? "The daemon reads memory as on by the version of the file that it accepted earlier"
                : "The daemon names no file that turns memory off: it goes by a version of this file that it accepted earlier, or by the file of another configuration home";
        return `${file.shownPath} gives no JSON object. ${daemon}; a plugin's new session reads it as off. Repair the file.`;
    } finally {
        await connection.closeAsync().catch(() => {});
    }
}
