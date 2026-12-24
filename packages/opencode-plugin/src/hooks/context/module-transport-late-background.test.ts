import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { probeCapabilities } from "@eidnara/shm-native";
import { type RingRequest, ScriptedRingDaemon } from "./__tests__/scripted-ring-daemon";
import { HostModuleTransport } from "./module-transport";

/**
 * The module transport on real rings, with a daemon that is late with one background call of a
 * session and answers that session's `transform` at once.
 *
 * Every call of a session takes the session's serial lane for as long as it waits for its answer,
 * so the transform is not written to the ring until the background call ends, and where that is
 * later than the transform's own deadline it is never written. The case states that a transform
 * the daemon would answer at once is answered, and fails.
 *
 * The case needs the native addon (`bun run --cwd packages/shm-native build:native`) and is
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
const SESSION = "session-late-background";

let daemon: ScriptedRingDaemon;
let transport: HostModuleTransport;

beforeEach(async () => {
    if (!NATIVE) return;
    daemon = await ScriptedRingDaemon.start();
    transport = new HostModuleTransport(daemon.connectionFile);
});

afterEach(async () => {
    if (!NATIVE) return;
    transport.disconnect();
    await daemon.stop();
});

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);

describe.skipIf(!NATIVE)("a transform behind a background call whose answer is late", () => {
    test("is answered while memory.capture.next of its session waits for its answer", async () => {
        daemon.script = (request) =>
            methodOf(request) === "memory.capture.next" ? "handled" : undefined;
        const capture = transport
            .call({
                method: "memory.capture.next",
                sessionId: SESSION,
                projectRoot: daemon.root,
                body: { method: "memory.capture.next", session_id: SESSION },
                timeoutMs: 30_000,
            })
            .catch(() => undefined);
        await daemon.until(() => daemon.requests("memory.capture.next").length === 1);
        const startedAt = performance.now();
        const outcome = await transport
            .call({
                method: "transform",
                sessionId: SESSION,
                projectRoot: daemon.root,
                body: {
                    method: "transform",
                    session_id: SESSION,
                    base_revision: "rev-1",
                    native_messages: [{ id: "m-1" }],
                },
            })
            .then(
                (value) => ({ ok: value }),
                (error: unknown) => ({
                    error: {
                        kind: (error as { kind?: string }).kind,
                        code: (error as { code?: string }).code,
                        message: error instanceof Error ? error.message : String(error),
                    },
                }),
            );
        const elapsed = performance.now() - startedAt;
        transport.disconnect();
        await capture;
        // The daemon answers a transform at once, so the caller has its answer at once.
        expect(outcome).toEqual({ ok: expect.objectContaining({ status: "ok" }) });
        expect(daemon.requests("transform")).toHaveLength(1);
        expect(elapsed).toBeLessThan(1_000);
    }, 60_000);
});
