import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    keepWindow,
    type RingRequest,
    ScriptedRingDaemon,
} from "@eidnara/opencode/hooks/context/__tests__/scripted-ring-daemon";
import { TRANSFORM_SEND_TIMEOUT_MS } from "@eidnara/opencode/hooks/context/module-transport";
import { probeCapabilities } from "@eidnara/shm-native";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

/**
 * A whole Pi session over the plugin's real transport and real rings, whose daemon answers a
 * `transform` in time with one note delivery and is late with the `transform.ack` that follows.
 *
 * The pass's result reaches Pi's `context` handler only behind `deliverTransformNotes`, which
 * sends one call for each delivery id, one behind the other, each under the transport's default
 * 15 seconds and with no signal of the turn. So the turn's request to the model waits for the
 * acknowledgements, and an interrupt waits with it. The transform itself is held to
 * `TRANSFORM_SEND_TIMEOUT_MS` because it runs on the prompt path; these cases hold what follows
 * it on the same path to that bound, and fail.
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
/** What the prompt path may take for one pass, and a second for the rest of the turn. */
const PROMPT_PATH_BUDGET_MS = TRANSFORM_SEND_TIMEOUT_MS + 1_000;

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;
let daemon: ScriptedRingDaemon;

beforeEach(async () => {
    if (!NATIVE) return;
    daemon = await ScriptedRingDaemon.start();
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-late-ack-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({
            history_summarizer: { model: "fixture/deterministic" },
            host: { connection_file: daemon.connectionFile },
        }),
    );
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    if (!NATIVE) return;
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
    await daemon.stop();
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);

/** A daemon that answers each transform at once, with `deliveries` note deliveries, and no `transform.ack`. */
function ackless(deliveries: number): void {
    daemon.script = (request) => {
        const method = methodOf(request);
        if (method === "transform") {
            request.link.respond(request.header, {
                ...keepWindow(request.json),
                note_deliveries: Array.from({ length: deliveries }, (_, index) => ({
                    transform_pass_id: `pass-${index}`,
                })),
            });
            return "handled";
        }
        return method === "transform.ack" ? "handled" : undefined;
    };
}

describe.skipIf(!NATIVE)("a Pi turn whose daemon is late with a transform.ack", () => {
    it("sends the turn's request to the model within the prompt path's budget", async () => {
        ackless(1);
        harness = await createTestAgentSession({
            cwd: root,
            extensionFactories: [eidnaraPiExtension],
        });
        const startedAt = performance.now();
        let arrivedAt: number | undefined;
        const watch = setInterval(() => {
            if (arrivedAt === undefined && (harness?.requests.length ?? 0) > 0)
                arrivedAt = performance.now() - startedAt;
        }, 5);
        try {
            await harness.session.prompt("first question");
        } finally {
            clearInterval(watch);
        }
        expect(harness.requests).toHaveLength(1);
        // The pass was answered at once; only the acknowledgement is outstanding.
        expect(arrivedAt).toBeLessThan(PROMPT_PATH_BUDGET_MS);
    }, 60_000);

    it("ends the turn at an interrupt", async () => {
        ackless(1);
        harness = await createTestAgentSession({
            cwd: root,
            extensionFactories: [eidnaraPiExtension],
        });
        const prompting = harness.session.prompt("first question").catch(() => undefined);
        await Bun.sleep(1_000);
        const interruptedAt = performance.now();
        await harness.session.abort();
        await prompting;
        // Pi's interrupt returns once the turn has let go; it has nothing of its own to wait for.
        expect(performance.now() - interruptedAt).toBeLessThan(2_000);
    }, 60_000);
});
