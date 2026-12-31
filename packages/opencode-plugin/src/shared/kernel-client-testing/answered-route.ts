import { mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    createKernelClient,
    resetKernelClientsForTest,
    sharedStateForTest,
} from "../../hooks/context/kernel-transport";
import { type HostClient, RouteHandle } from "../host-client";
import { readRouteAnswer } from "../host-client/route-answer";
import { WIRE_DIGEST } from "../host-lifecycle/compatibility";
import type { KernelClient } from "../kernel-client";
import { FakeKernel } from "./fake-kernel";

export const ANSWERED_PROJECT = "/repo/project";

/** What the daemon answers of a project whose file gives no JSON object. */
export const UNREAD_PROJECT_FILE = {
    memory_off: { cause: "unread_file", tier: "project", file: "eidnara.jsonc" },
} as const;

/** The same of a project whose file holds a `false`. */
export const SWITCHED_OFF_PROJECT = {
    memory_off: { ...UNREAD_PROJECT_FILE.memory_off, cause: "switch" },
} as const;

/**
 * Runs `use` with a client of the production factory. Its host is a stub under the shared module transport, whose
 * `route.open` was answered with the wire record `answer`; a memory that the record holds off is off in `kernel` too. So
 * every layer between the record and a screen's text is the production one.
 */
export async function overAnsweredRoute<T>(
    answer: Readonly<Record<string, unknown>>,
    use: (client: KernelClient, kernel: FakeKernel) => Promise<T>,
): Promise<T> {
    const directory = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-answered-route-"));
    const connection_file = join(directory, "host.json");
    writeFileSync(connection_file, "{}", { mode: 0o600 });
    const kernel = new FakeKernel();
    kernel.memoryOff = answer.memory_off !== undefined;
    let channel = 0;
    const host = {
        isClosed: false,
        authenticated: { daemonVer: "test", daemonId: Uint8Array.of(1) },
        hostStatus: async () => ({ health: "ok", metrics: {}, wireDigest: WIRE_DIGEST }),
        routeOpen: async () => {
            channel += 1;
            return new RouteHandle(channel, 1, readRouteAnswer(answer));
        },
        request: async (_route: RouteHandle, body: Record<string, unknown>) =>
            kernel.reply({
                sessionId: String(body.session_id),
                projectRoot: String(body.project_root),
                method: String(body.method),
                body,
            }),
        closeRoute: async () => {},
    } as unknown as HostClient;
    const config = { host: { connection_file } };
    try {
        const client = createKernelClient({
            sessionId: "ses-answered",
            projectRoot: ANSWERED_PROJECT,
            config,
            lifetime: new AbortController().signal,
        });
        // A client that reads memory as off takes its shared state at its first call.
        client.forUserList().connectionIdentity();
        const state = sharedStateForTest(config);
        Object.assign(state?.module as object, { client: host, connectionCertification: {} });
        return await use(client, kernel);
    } finally {
        resetKernelClientsForTest();
        rmSync(directory, { recursive: true, force: true });
    }
}
