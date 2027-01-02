import type { BindIdentity } from "../shared/host-client";
import { RouteHandle } from "../shared/host-client";

/** A daemon that takes in what a session hands it, and keeps each text for whom the route of that session names. */
export function daemonByName() {
    const daemonId = Uint8Array.of(1);
    const names = new Map<number, string | undefined>();
    const roots: string[] = [];
    const kept: { text: string; name: string | undefined }[] = [];
    const handed: string[] = [];
    const status: { capture?: string; capture_refused?: boolean } = { capture: "on" };
    const client = {
        isClosed: false,
        authenticated: { daemonId },
        closeAsync: async () => {},
        closeRoute: async () => {},
        routeOpen: async (_target: unknown, { principal, project_root }: BindIdentity) => {
            roots.push(project_root);
            const route = new RouteHandle(names.size + 7, 1);
            names.set(route.channel, principal);
            return route;
        },
        request: async (route: RouteHandle, body: Record<string, unknown>) => {
            if (body.method === "session.status") return { ...status };
            if (body.method !== "memory.capture") return { state: "ready" };
            const messages = body.messages as { role: string; text: string }[];
            handed.push(...messages.map(({ text }) => text));
            if (status.capture === "off") return { state: "disabled" };
            if (status.capture_refused) return { state: "project_mismatch" };
            for (const { role, text } of messages)
                if (role === "user") kept.push({ text, name: names.get(route.channel) });
            return { state: "accepted" };
        },
    };
    const demandStart = async () => ({
        result: { ok: true, reason: "started", checks: [] },
        storage: "ready",
        authenticatedDaemonId: daemonId,
    });
    return {
        kept,
        /** Each text that was handed in, whatever became of it. */
        handed,
        /** The folder of each route that was opened. */
        roots,
        /** What it answers to `session.status`. */
        status,
        client,
        // The process keeps a policy that has a launch target, for every test file behind this one.
        policy: { hasLaunchTarget: false, obstacle: () => undefined, demandStart },
    };
}
