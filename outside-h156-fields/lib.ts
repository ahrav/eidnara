// Seat h156: a client of the daemon's Context route, built on the plugins' own host client.
// It plays the part of a harness plugin: the calls are those the Pi and OpenCode plugins send.
import { HostClient } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client";

export const DATA = process.env.XDG_DATA_HOME ?? "";
export const CONNECTION_FILE = `${DATA}/eidnara/run/connection.json`;
export const PROJECT = process.env.H156_PROJECT ?? `${process.env.S}/proj`;

export interface Session {
    client: HostClient;
    route: Awaited<ReturnType<HostClient["routeOpen"]>>;
    harness: string;
    session: string;
    call(body: Record<string, unknown>, timeoutMs?: number): Promise<any>;
    close(): Promise<void>;
}

export async function open(harness: string, session: string, project = PROJECT): Promise<Session> {
    const identity = { project_root: project, harness, session };
    const client = await HostClient.connect({
        connectionFile: CONNECTION_FILE,
        identity,
        targetKind: "tool_provider",
    });
    const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
    return {
        client,
        route,
        harness,
        session,
        call: (body, timeoutMs = 120_000) =>
            client.request(route, { session_id: session, project_root: project, ...body }, { timeoutMs }),
        close: async () => {
            await client.closeRoute(route).catch(() => undefined);
            await client.closeAsync().catch(() => undefined);
        },
    };
}

export const now = () => performance.now();
export function stats(xs: number[]): { min: number; med: number; max: number } {
    const s = [...xs].sort((a, b) => a - b);
    return { min: s[0], med: s[Math.floor(s.length / 2)], max: s[s.length - 1] };
}

import {
    KernelClient,
    type KernelTransport,
} from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/client";

/** The plugins' own kernel client over this session's route. */
export function kernel(s: Session, project = PROJECT): KernelClient {
    const transport: KernelTransport = {
        connectionFileExists: () => true,
        connectionIdentity: () => "h156",
        call: ({ body, timeoutMs, signal }) =>
            s.client.request(s.route, body as Record<string, unknown>, { timeoutMs, signal }),
        ensureRoute: async () => undefined,
    };
    return new KernelClient({
        transport,
        enabled: true,
        sessionId: s.session,
        projectRoot: project,
        defaultDeadlineMs: 120_000,
    });
}

/** The first pass of a session: one typed user message, as each plugin's serializer sends it. */
export function firstPass(s: Session, text: string, tag: string): Record<string, unknown> {
    const id = `${s.session}-m1`;
    const pi = s.harness === "pi";
    return {
        kind: "transform",
        boundary: null,
        base_revision: `${s.session}-${tag}`,
        serializer_profile: pi ? "pi" : "opencode-aisdk",
        render_config: "h156",
        native_messages: pi
            ? [{ type: "message", id, parentId: null, message: { role: "user", content: text, timestamp: Date.now() } }]
            : [{ info: { id, sessionID: s.session, role: "user" }, parts: [{ type: "text", text }] }],
    };
}
