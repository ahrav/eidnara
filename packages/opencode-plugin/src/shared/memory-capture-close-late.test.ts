import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { probeCapabilities } from "@eidnara/shm-native";
import {
    type RingRequest,
    ScriptedRingDaemon,
} from "../hooks/context/__tests__/scripted-ring-daemon";
import { createHostModuleClient, type HostModuleClient } from "../hooks/context/module-transport";
import { createMemoryCaptureDrain, type NativeCaptureExecutor } from "./memory-capture";

/**
 * A capture drain over the plugin's real transport and real rings, whose daemon is late with a
 * `memory.capture.next` or a `memory.capture.submit`, closed while that call is in flight.
 *
 * `close` is what a harness awaits when a session ends: Pi's `session_shutdown` handler, and
 * OpenCode's instance disposal. Its contract says it "cancels the batch in flight", and
 * `flushMemoryCapture` says an aborted signal "cancels the batch in flight" as well. The signal
 * reaches the executor and not the daemon call: `call` of `flushMemoryCapture` passes
 * `timeoutMs: 30_000` and no `signal`, so a close waits out the call's 30 seconds. These cases
 * hold `close` to its word, and fail.
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
const SESSION = "session-capture-close";
/** A close has the in-flight call to cancel and nothing to wait for. */
const CLOSE_BUDGET_MS = 2_000;

let daemon: ScriptedRingDaemon;
let client: HostModuleClient;

beforeEach(async () => {
    if (!NATIVE) return;
    daemon = await ScriptedRingDaemon.start();
    client = createHostModuleClient(daemon.connectionFile);
});

afterEach(async () => {
    if (!NATIVE) return;
    client.disconnect();
    await daemon.stop();
});

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);

/** Schedules one drain, waits until the daemon holds `method` unanswered, and times the close. */
async function closeDuring(method: string, execute: NativeCaptureExecutor): Promise<number> {
    const drain = createMemoryCaptureDrain(client, execute, {
        onSettled: () => {},
        onFailed: () => {},
    });
    drain.schedule({ sessionId: SESSION, projectRoot: daemon.root });
    await daemon.until(() => daemon.requests(method).length === 1);
    const startedAt = performance.now();
    await drain.close();
    return performance.now() - startedAt;
}

describe.skipIf(!NATIVE)("closing a capture drain whose daemon is late", () => {
    test("ends a drain that waits for memory.capture.next", async () => {
        daemon.script = (request) =>
            methodOf(request) === "memory.capture.next" ? "handled" : undefined;
        const elapsed = await closeDuring("memory.capture.next", async () => {
            throw new Error("the daemon handed out no work");
        });
        expect(elapsed).toBeLessThan(CLOSE_BUDGET_MS);
    }, 60_000);

    test("ends a drain that waits for memory.capture.submit", async () => {
        daemon.script = (request) => {
            const method = methodOf(request);
            if (method === "memory.capture.next") {
                request.link.respond(request.header, {
                    state: "work",
                    lease: "0123456789abcdef0123456789abcdef",
                    model: "fixture/deterministic",
                    system: "Extract what the user stated.",
                    prompt: "The user said: always run the tests before committing.",
                    max_output_tokens: 256,
                    max_output_bytes: 4_096,
                    max_duration_ms: 5_000,
                });
                return "handled";
            }
            return method === "memory.capture.submit" ? "handled" : undefined;
        };
        const elapsed = await closeDuring("memory.capture.submit", async (work) => ({
            model: work.model,
            text: "[]",
        }));
        expect(elapsed).toBeLessThan(CLOSE_BUDGET_MS);
    }, 60_000);
});
