import { describe, expect, test } from "bun:test";
import { WIRE_DIGEST } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import type { ReviewConnection } from "../commands/review";
import { archivedProjectLine } from "./archived-project";

const daemonId = Uint8Array.of(7);
const ARCHIVED = {
    state: "archived",
    operator_id: "fri\u001bday",
    at_ms: Date.UTC(2027, 0, 2, 5, 41, 19, 250),
};
const LINE =
    "Memory: archived since 2027-01-02T05:41:19Z by fri\\u001bday, so no session in this project is served it. `eidnara-host workspace restore` with the project's folder as `--directory` ends that.";

/** The line for `/work/repo/below`, whose root is `/work/repo`, and what the daemon was asked. */
async function told(
    answer: unknown,
    {
        wireDigest = WIRE_DIGEST,
        connectionFile,
    }: { wireDigest?: string; connectionFile?: string } = {},
) {
    const calls: unknown[] = [];
    const connection = {
        authenticated: { daemonVer: "test", daemonId, proof: "current" },
        hostStatus: async (fence: unknown) => {
            calls.push(fence);
            return { health: "ok", metrics: { components: {} }, wireDigest };
        },
        routeOpen: async (target: unknown, identity: { session: string }, fence: unknown) => {
            calls.push(target, { ...identity, session: typeof identity.session }, fence);
            return "route";
        },
        request: async (route: unknown, body: { session_id: string }) => {
            calls.push(route, { ...body, session_id: typeof body.session_id });
            if (answer instanceof Error) throw answer;
            return answer;
        },
        closeAsync: async () => {
            calls.push("closed");
        },
    } as unknown as ReviewConnection;
    const line = await archivedProjectLine("/work/repo/below", connectionFile, {
        connect: async (file) => {
            calls.push(file);
            return connection;
        },
        env: { HOME: "/home/made-up", XDG_DATA_HOME: "/data/made-up" },
        resolveProjectRoot: () => "/work/repo",
    });
    return { line, calls };
}

describe("archivedProjectLine", () => {
    // Rejects a look at another root than the project's, one that leaves its connection open, and an operator's id whose
    // control characters reach the terminal.
    test("says who archived the project of a directory and when, by one read on a route at its root", async () => {
        const { line, calls } = await told({ state: { kind: "available" }, archive: ARCHIVED });
        expect(line).toBe(LINE);
        const fence = { expectedDaemonId: daemonId };
        const root = { project_root: "/work/repo" };
        expect(calls).toEqual([
            "/data/made-up/eidnara/run/connection.json",
            fence,
            { kind: "tool_provider", module_id: "context" },
            { ...root, harness: "cli", session: "string" },
            { ...fence, consumerIdentity: null },
            "route",
            { ...root, method: "kernel.project.show", session_id: "string" },
            "closed",
        ]);
    });

    // Rejects a doctor that says of a project that it is open what it says of an archived one, or that fails for a daemon
    // that does not answer, which its own check of the daemon tells.
    test("says nothing of an open project, or where the daemon of this build does not answer", async () => {
        const open = { state: { kind: "available" }, archive: { state: "open" } };
        const unread = { state: { kind: "unavailable", reason: "store_busy" } };
        for (const answer of [open, unread, null, new Error("made up")]) {
            const { line, calls } = await told(answer);
            expect(line).toBeUndefined();
            expect(calls.at(-1)).toBe("closed");
        }
        const archived = { archive: ARCHIVED };
        const another = await told(archived, { wireDigest: "0".repeat(64) });
        expect([another.line, another.calls.length]).toEqual([undefined, 3]);
        const named = await told(archived, { connectionFile: "/made/up.json" });
        expect([named.line, named.calls[0]]).toEqual([LINE, "/made/up.json"]);
        const gone = async () => Promise.reject(new Error("no daemon"));
        const deps = { connect: gone, resolveProjectRoot: (path: string) => path };
        for (const env of [{ HOME: "/home/made-up" }, {}])
            expect(await archivedProjectLine("/work", undefined, { ...deps, env })).toBeUndefined();
    });
});
