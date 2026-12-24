import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    census,
    keepWindow,
    type RingRequest,
    ScriptedRingDaemon,
} from "@eidnara/opencode/hooks/context/__tests__/scripted-ring-daemon";
import { FrameType, MAX_FRAME_BODY_LEN } from "@eidnara/opencode/shared/host-client/protocol";
import { probeCapabilities } from "@eidnara/shm-native";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

/**
 * A whole Pi session (Pi's own `createAgentSession`, the extension, a faux provider) over the
 * plugin's real transport and real shared-memory rings, against a scripted daemon. The user tier
 * names the daemon's connection file, as it does for the direct-host fixture.
 *
 * Each case answers one of the session's calls wrongly, at the answer's top level or in its
 * frame, and states that both turns reach the provider with no stored error, no rejection left
 * unhandled, and no descriptor more than the session's one connection. All of them hold. What
 * does not hold is one layer down in a well-formed transform answer
 * (`pi-daemon-wrong-answer.test.ts`).
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;
let daemon: ScriptedRingDaemon;
const rejections: string[] = [];
const onRejection = (reason: unknown) => {
    rejections.push(reason instanceof Error ? reason.message : String(reason));
};

beforeEach(async () => {
    if (!NATIVE) return;
    rejections.length = 0;
    process.on("unhandledRejection", onRejection);
    daemon = await ScriptedRingDaemon.start();
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-ring-"));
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
    process.off("unhandledRejection", onRejection);
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);

/** The `errorMessage` of every assistant entry Pi stored with `stopReason: "error"`. */
function storedErrors(session: TestAgentSession): (string | undefined)[] {
    return (
        session.sessionManager.getEntries() as {
            message?: { stopReason?: string; errorMessage?: string };
        }[]
    )
        .filter((entry) => entry.message?.stopReason === "error")
        .map((entry) => entry.message?.errorMessage);
}

/** Runs two turns of a fresh session and states what holds for every wrong answer here. */
async function twoTurns(): Promise<void> {
    const before = census();
    harness = await createTestAgentSession({ cwd: root, extensionFactories: [eidnaraPiExtension] });
    const errors: string[] = [];
    harness.session.extensionRunner?.onError((error) => {
        errors.push(`${error.event}: ${error.error}`);
    });
    await harness.session.prompt("first question");
    await harness.session.prompt("second question");
    await Bun.sleep(100);
    // Each turn reached the provider, with Pi's own first message at least.
    expect(harness.requests).toHaveLength(2);
    expect(JSON.stringify(harness.requests[0]?.messages)).toContain("first question");
    // No turn ended in an error, no handler threw, and no promise was left to reject alone.
    expect(storedErrors(harness)).toEqual([]);
    expect(errors).toEqual([]);
    expect(rejections).toEqual([]);
    // What stays open is the session's one connection: one ring pair.
    await daemon.until(() => daemon.reap() <= 1);
    const one = NATIVE_PAIR_DESCRIPTORS;
    expect(census().descriptors - before.descriptors).toBeLessThanOrEqual(one);
    expect(census().nativeChannels - before.nativeChannels).toBeLessThanOrEqual(2);
}

/** A ring pair held 14 descriptors on the host of this test; two more is the allowance. */
const NATIVE_PAIR_DESCRIPTORS = 16;

/** What a Pi session of two turns asks: `route.open` on the control channel, the rest on its route. */
const METHODS = [
    "route.open",
    "transform.boundary",
    "transform",
    "memory.capture",
    "memory.capture.next",
];

/** Answers of another type at the top level. */
const WRONG: [string, unknown][] = [
    ["null", null],
    ["a string", "x"],
    ["a number", 7],
    ["true", true],
    ["an array", []],
    ["an empty object", {}],
    [
        "an object whose members are of other types",
        {
            op: 7,
            route_channel: "7",
            route_epoch: "1",
            status: 7,
            state: 7,
            anchors: "x",
            operations: "x",
            lease: 7,
            result: 7,
        },
    ],
    ["an object whose result is an array", { result: [] }],
];

const json = (value: unknown) => new Uint8Array(Buffer.from(JSON.stringify(value)));

/** Frame faults on the first `transform` of the session. */
const FRAMES: [string, (request: RingRequest) => void][] = [
    [
        "twice",
        (request) => {
            request.link.respond(request.header, keepWindow(request.json));
            request.link.respond(request.header, keepWindow(request.json));
        },
    ],
    [
        "cut short",
        (request) => {
            const whole = JSON.stringify(keepWindow(request.json));
            request.link.respondText(request.header, whole.slice(0, whole.length - 9));
        },
    ],
    [
        "as an Error frame whose body is no error body",
        (request) =>
            request.link.send(
                {
                    ty: FrameType.Error,
                    channel: request.header.channel,
                    epoch: request.header.epoch,
                    corr: request.header.corr,
                },
                json({ no: 1 }),
            ),
    ],
    [
        "with another request's base revision",
        (request) =>
            request.link.respond(request.header, {
                ...keepWindow(request.json),
                base_revision: "another-request",
            }),
    ],
];

describe.skipIf(!NATIVE)("a Pi session on the ring whose daemon answers one call wrongly", () => {
    // The first session of a process takes descriptors that stay (Pi's own, and the addon's
    // reactor), so one runs against a healthy daemon before any case counts.
    it("goes on with both turns: every call answered as a healthy daemon does", async () => {
        harness = await createTestAgentSession({
            cwd: root,
            extensionFactories: [eidnaraPiExtension],
        });
        await harness.session.prompt("first question");
        await harness.session.prompt("second question");
        expect(harness.requests).toHaveLength(2);
        expect(storedErrors(harness)).toEqual([]);
    });

    for (const method of METHODS) {
        for (const [name, value] of WRONG) {
            it(`goes on with both turns: ${method} answered with ${name}`, async () => {
                daemon.script = (request) => {
                    if (methodOf(request) !== method) return undefined;
                    request.link.respond(request.header, value);
                    return "handled";
                };
                await twoTurns();
            });
        }
    }

    for (const [name, fault] of FRAMES) {
        it(`goes on with both turns: the first transform answered ${name}`, async () => {
            let faulted = false;
            daemon.script = (request) => {
                if (methodOf(request) !== "transform" || faulted) return undefined;
                faulted = true;
                fault(request);
                return "handled";
            };
            await twoTurns();
        });
    }

    it("goes on with both turns: the first transform answered with a frame at the size bound", async () => {
        let faulted = false;
        daemon.script = (request) => {
            if (methodOf(request) !== "transform" || faulted) return undefined;
            faulted = true;
            // A healthy answer with one more member, so that the body is 64 MiB to the byte.
            const answer = JSON.stringify({ ...keepWindow(request.json), pad: "" });
            const pad = "a".repeat(MAX_FRAME_BODY_LEN - Buffer.byteLength(answer));
            const body = Buffer.from(JSON.stringify({ ...keepWindow(request.json), pad }));
            expect(body.byteLength).toBe(MAX_FRAME_BODY_LEN);
            request.link.send(
                {
                    ty: FrameType.Response,
                    channel: request.header.channel,
                    epoch: request.header.epoch,
                    corr: request.header.corr,
                },
                new Uint8Array(body),
            );
            return "handled";
        };
        await twoTurns();
        expect(daemon.links).toHaveLength(1);
    }, 30_000);

    it("goes on with both turns, the first after the transform's five seconds: a transform answered late", async () => {
        let faulted = false;
        daemon.script = (request) => {
            if (methodOf(request) !== "transform" || faulted) return undefined;
            faulted = true;
            setTimeout(() => {
                if (!request.link.closed && !request.link.peer.peerClosed())
                    request.link.respond(request.header, keepWindow(request.json));
            }, 5_400);
            return "handled";
        };
        const startedAt = performance.now();
        await twoTurns();
        const elapsed = performance.now() - startedAt;
        // The first turn waits for the transform's deadline and no longer.
        expect(elapsed).toBeGreaterThan(4_900);
        expect(elapsed).toBeLessThan(7_500);
        // The late answer met a connection the plugin had let go of; the second turn dialed another.
        expect(daemon.links).toHaveLength(2);
    }, 30_000);
});
