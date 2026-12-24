import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { probeCapabilities } from "@eidnara/shm-native";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { keepWindow, type RingRequest, ScriptedRingDaemon } from "./__tests__/scripted-ring-daemon";
import {
    createHostModuleClient,
    type HostModuleClient,
    TRANSFORM_SEND_TIMEOUT_MS,
} from "./module-transport";
import { createRustModeTransform, type RustModeTransformDeps } from "./opencode-transform-adapter";
import { setRawMessageProvider } from "./read-session-chunk";
import { closeReadOnlySessionDb } from "./read-session-db";
import type { RawMessage } from "./read-session-raw";
import type { MessageLike } from "./tag-content-primitives";

/**
 * An OpenCode pass over the plugin's real transport and real rings, whose daemon answers a
 * `transform` in time with one note delivery and is late with the `transform.ack` or
 * `transform.nack` that follows.
 *
 * `run` of the transform session client returns the pass's outcome only behind
 * `deliverTransformNotes`: one call for each delivery id, one behind the other, each under the
 * transport's default 15 seconds. The `experimental.chat.messages.transform` hook awaits `run`,
 * so OpenCode's request to the model waits for the acknowledgements. The transform itself is
 * held to `TRANSFORM_SEND_TIMEOUT_MS` because it runs on the prompt path; these cases hold what
 * follows it on the same path to that bound, and fail.
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
/** What the prompt path may take for one pass, and a second for the rest of the hook. */
const PROMPT_PATH_BUDGET_MS = TRANSFORM_SEND_TIMEOUT_MS + 1_000;

let daemon: ScriptedRingDaemon;
let moduleClient: HostModuleClient;
const unregisters: Array<() => void> = [];

beforeEach(async () => {
    if (!NATIVE) return;
    daemon = await ScriptedRingDaemon.start();
    moduleClient = createHostModuleClient(daemon.connectionFile);
});

afterEach(async () => {
    if (!NATIVE) return;
    closeReadOnlySessionDb();
    for (const unregister of unregisters.splice(0)) unregister();
    moduleClient.disconnect();
    await daemon.stop();
});

function makeDeps(): RustModeTransformDeps {
    return {
        client: {
            app: { agents: async () => ({ data: [] }) },
            session: { get: async () => ({ data: { directory: daemon.root } }) },
        } as never,
        contextUsageMap: new BoundedSessionMap(8),
        protectedTags: 4,
        clearReasoningAge: 50,
        cacheTtl: "5m",
        directory: daemon.root,
        sessionDirectoryBySession: new Map(),
        isSubagentSession: () => false,
        systemPromptHashFor: () => "",
    };
}

/** Runs one pass of a fresh session and returns what it took and what it left in OpenCode's array. */
async function pass(): Promise<{ elapsed: number; outcome: unknown; texts: unknown[] }> {
    const sessionId = `oc-late-ack-${Math.random().toString(36).slice(2)}`;
    const rows = [{ id: "m-1", timeCreated: 1, contributesOrdinal: true, hasValidInfo: true }];
    unregisters.push(
        setRawMessageProvider(sessionId, {
            readMessages: () => rows as unknown as RawMessage[],
            readMessageOrdinalPage: (after, limit) =>
                rows.filter((row) => !after || row.timeCreated > after.timeCreated).slice(0, limit),
        }),
    );
    const messages: MessageLike[] = [
        {
            info: { id: "m-1", role: "user", sessionID: sessionId },
            parts: [{ type: "text", text: "first question" }],
        },
    ];
    const transform = createRustModeTransform(makeDeps(), { moduleClient });
    const output = { messages: messages as unknown[] };
    const startedAt = performance.now();
    const outcome = await transform.run(sessionId, output);
    return {
        elapsed: performance.now() - startedAt,
        outcome,
        texts: (output.messages as MessageLike[]).map((message) => message.parts[0]?.text),
    };
}

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);
const delivery = { note_deliveries: [{ transform_pass_id: "pass-0" }] };

describe.skipIf(!NATIVE)("an OpenCode pass whose daemon is late with a note's disposition", () => {
    it("returns an applied pass to the hook within the prompt path's budget: no transform.ack", async () => {
        daemon.script = (request) => {
            const method = methodOf(request);
            if (method === "transform") {
                request.link.respond(request.header, { ...keepWindow(request.json), ...delivery });
                return "handled";
            }
            return method === "transform.ack" ? "handled" : undefined;
        };
        const { elapsed, outcome, texts } = await pass();
        expect(outcome).toMatchObject({ kind: "applied" });
        expect(texts).toEqual(["first question"]);
        expect(elapsed).toBeLessThan(PROMPT_PATH_BUDGET_MS);
    }, 60_000);

    it("returns a declined pass to the hook within the prompt path's budget: no transform.nack", async () => {
        daemon.script = (request) => {
            const method = methodOf(request);
            if (method === "transform") {
                // Another request's base revision, so the recipe is refused and the delivery is not applied.
                request.link.respond(request.header, {
                    ...keepWindow(request.json),
                    ...delivery,
                    base_revision: "another-request",
                });
                return "handled";
            }
            return method === "transform.nack" ? "handled" : undefined;
        };
        const { elapsed, outcome, texts } = await pass();
        expect(outcome).toMatchObject({ kind: "declined" });
        expect(texts).toEqual(["first question"]);
        expect(elapsed).toBeLessThan(PROMPT_PATH_BUDGET_MS);
    }, 60_000);
});
