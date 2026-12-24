import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { setTimeout as delay } from "node:timers/promises";
import { probeCapabilities } from "@eidnara/shm-native";
import { FrameType, HEADER_LEN, MAX_FRAME_BODY_LEN } from "../../shared/host-client/protocol";
import {
    census,
    keepWindow,
    type RingRequest,
    ScriptedRingDaemon,
} from "./__tests__/scripted-ring-daemon";
import { HostModuleTransport } from "./module-transport";

/**
 * The plugin's module transport against a scripted daemon on real shared-memory rings, one frame
 * fault at a time: an answer twice, cut short, under another request's id, on another route, as
 * another frame type, late, never, at the size bound and past it. Each case states what the
 * caller is told, that the next call is answered, and what the process still holds afterwards.
 * All of them hold; the finding of this seat stands one layer up, in what a well-formed answer
 * may insert (`opencode-daemon-wrong-answer.test.ts`, and the Pi plugin's
 * `pi-daemon-wrong-answer.test.ts`).
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
const SESSION = "session-ring-wrong-answer";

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

interface Outcome {
    ok?: unknown;
    error?: { kind: string | undefined; code: string | undefined };
}

function call(method: "transform" | "session.status", timeoutMs: number): Promise<Outcome> {
    const body =
        method === "transform"
            ? {
                  method,
                  session_id: SESSION,
                  base_revision: "rev-1",
                  native_messages: [{ id: "m-1" }],
              }
            : { method, session_id: SESSION };
    return transport
        .call({ method, sessionId: SESSION, projectRoot: daemon.root, body, timeoutMs })
        .then(
            (value) => ({ ok: value }),
            (error: unknown) => ({
                error: {
                    kind: (error as { kind?: string }).kind,
                    code: (error as { code?: string }).code,
                },
            }),
        );
}

const isRouted = (request: RingRequest) => request.header.channel !== 0;
const json = (value: unknown) => new Uint8Array(Buffer.from(JSON.stringify(value)));
const at = (request: RingRequest) => ({
    channel: request.header.channel,
    epoch: request.header.epoch,
    corr: request.header.corr,
});

/** Answers the first routed request with `fault` and every later request as a healthy daemon does. */
function faultFirst(fault: (request: RingRequest) => void): void {
    let faulted = false;
    daemon.script = (request) => {
        if (!isRouted(request) || faulted) return undefined;
        faulted = true;
        fault(request);
        return "handled";
    };
}

const KEPT = { ok: expect.objectContaining({ status: "ok" }) };
// A frame the wire document forbids ends the connection's generation; the caller's outcome is unknown.
const RETIRED = { error: { kind: "outcome_unknown", code: "generation_retired" } };
const EMPTY = new Uint8Array();

/** Header bytes as given, for what `encodeHeader` refuses to write. */
function rawHeader(fields: {
    ty: number;
    channel: number;
    epoch: number;
    corr: bigint;
    flags?: number;
    len?: number;
}): Uint8Array {
    const header = new Uint8Array(HEADER_LEN);
    const view = new DataView(header.buffer);
    view.setUint32(0, fields.len ?? 0, true);
    header[4] = fields.ty;
    header[5] = fields.flags ?? 0;
    view.setUint16(6, fields.channel, true);
    view.setUint32(8, fields.epoch, true);
    view.setBigUint64(12, fields.corr, true);
    return header;
}
// The request's own deadline and the transport's end together; either names the expiry.
const EXPIRED = {
    error: {
        kind: "outcome_unknown",
        code: expect.stringMatching(/^(deadline_expired|request_deadline)$/),
    },
};

/** `[name, the fault, what the first call is told, connections the two calls take]` */
const FAULTS: [string, (request: RingRequest) => void, Outcome, number][] = [
    [
        "twice",
        (request) => {
            request.link.respond(request.header, keepWindow(request.json));
            request.link.respond(request.header, keepWindow(request.json));
        },
        KEPT,
        1,
    ],
    [
        "cut short",
        (request) => {
            const whole = JSON.stringify(keepWindow(request.json));
            request.link.respondText(request.header, whole.slice(0, whole.length - 9));
        },
        { error: { kind: "terminal", code: "invalid_response_body" } },
        1,
    ],
    [
        "with an empty body",
        (request) => request.link.respondText(request.header, ""),
        { error: { kind: "terminal", code: "invalid_response_body" } },
        1,
    ],
    [
        "under another request's id",
        (request) =>
            request.link.send(
                { ty: FrameType.Response, ...at(request), corr: request.header.corr + 1000n },
                json(keepWindow(request.json)),
            ),
        EXPIRED,
        2,
    ],
    [
        "on another route's channel",
        (request) =>
            request.link.send(
                { ty: FrameType.Response, ...at(request), channel: request.header.channel + 50 },
                json(keepWindow(request.json)),
            ),
        EXPIRED,
        2,
    ],
    [
        "under another epoch of the route",
        (request) =>
            request.link.send(
                { ty: FrameType.Response, ...at(request), epoch: request.header.epoch + 1 },
                json(keepWindow(request.json)),
            ),
        EXPIRED,
        2,
    ],
    [
        "as a binary body",
        (request) =>
            request.link.send(
                { ty: FrameType.Response, flags: 1, ...at(request) },
                json(keepWindow(request.json)),
            ),
        { error: { kind: "terminal", code: "unexpected_binary_response" } },
        1,
    ],
    [
        "as a stream",
        (request) => {
            request.link.send({ ty: FrameType.StreamData, ...at(request) }, json({ part: 1 }));
            request.link.send({ ty: FrameType.StreamEnd, ...at(request) });
        },
        { error: { kind: "terminal", code: "unexpected_stream" } },
        1,
    ],
    [
        "as an Error frame whose body is no error body",
        (request) => request.link.send({ ty: FrameType.Error, ...at(request) }, json({ no: 1 })),
        { error: { kind: "outcome_unknown", code: "protocol_violation" } },
        2,
    ],
    [
        "late",
        (request) => {
            setTimeout(() => {
                if (!request.link.closed && !request.link.peer.peerClosed())
                    request.link.respond(request.header, keepWindow(request.json));
            }, 500);
        },
        EXPIRED,
        2,
    ],
    ["never", () => {}, EXPIRED, 2],
    [
        "on the control channel",
        (request) =>
            request.link.send(
                { ty: FrameType.Response, channel: 0, epoch: 0, corr: request.header.corr },
                json(keepWindow(request.json)),
            ),
        EXPIRED,
        2,
    ],
    [
        "that is a route Goodbye",
        (request) => request.link.send({ ty: FrameType.Goodbye, ...at(request), corr: 0n }),
        { error: { kind: "outcome_unknown", code: "route_gone" } },
        2,
    ],
    [
        "that is a connection Goodbye",
        (request) => request.link.send({ ty: FrameType.Goodbye }),
        RETIRED,
        2,
    ],
    [
        "that is a Ping under an id the daemon used before",
        (request) => {
            request.link.send({ ty: FrameType.Ping, corr: 5n });
            request.link.send({ ty: FrameType.Ping, corr: 5n });
        },
        RETIRED,
        2,
    ],
    [
        "that is a frame of an unknown type",
        (request) => request.link.sendRaw(rawHeader({ ...at(request), ty: 42 }), EMPTY),
        RETIRED,
        2,
    ],
    [
        "with reserved flag bits",
        (request) =>
            request.link.sendRaw(
                rawHeader({ ...at(request), ty: FrameType.Response, flags: 0b1100_0000, len: 2 }),
                json({}),
            ),
        RETIRED,
        2,
    ],
    [
        "under the id 0",
        (request) =>
            request.link.sendRaw(
                rawHeader({ ...at(request), ty: FrameType.Response, corr: 0n, len: 2 }),
                json({}),
            ),
        RETIRED,
        2,
    ],
    [
        "that is a Request of the daemon's own",
        (request) =>
            request.link.sendRaw(
                rawHeader({ ...at(request), ty: FrameType.Request, corr: 9n, len: 2 }),
                json({}),
            ),
        RETIRED,
        2,
    ],
    [
        "that is a Hello",
        (request) =>
            request.link.sendRaw(
                rawHeader({ channel: 0, epoch: 0, corr: 0n, ty: FrameType.Hello, len: 2 }),
                json({}),
            ),
        RETIRED,
        2,
    ],
];

describe.skipIf(!NATIVE)("a transform over a real ring whose daemon answers wrongly", () => {
    for (const [name, fault, told, connections] of FAULTS) {
        test(`an answer ${name}: the caller is told, the next call is answered, one ring stays`, async () => {
            faultFirst(fault);
            expect(await call("transform", 300)).toEqual(told);
            // The session goes on: the next pass is answered.
            expect(await call("transform", 300)).toEqual(KEPT);
            expect(daemon.links).toHaveLength(connections);
            // A connection the plugin let go of has its ring closed; the one it uses stays.
            await daemon.until(() => daemon.reap() === 1);
            expect(daemon.clients.filter((client) => !client.isClosed)).toHaveLength(1);
        });
    }

    test("twelve answers in a row that never come leave no ring, descriptor or thread behind", async () => {
        daemon.script = (request) => (isRouted(request) ? "handled" : undefined);
        // One turnover first, so the count below starts from a process that has had one.
        expect(await call("transform", 150)).toEqual(EXPIRED);
        await daemon.until(() => daemon.reap() === 0);
        const settled = census();
        for (let round = 0; round < 12; round += 1) {
            expect(await call("transform", 150)).toEqual(EXPIRED);
        }
        await daemon.until(() => daemon.reap() === 0);
        expect(daemon.links).toHaveLength(13);
        expect(daemon.clients.every((client) => client.isClosed)).toBe(true);
        // Every abandoned connection gave its ring pair and its doorbells back, and left no thread.
        expect(census()).toEqual(settled);
    }, 30_000);

    const rawResponse = (request: RingRequest, len: number): Uint8Array =>
        rawHeader({ ...at(request), ty: FrameType.Response, len });

    /** A JSON object of exactly `bytes` bytes. */
    function padded(bytes: number): Uint8Array {
        const body = Buffer.alloc(bytes, 0x61);
        body.write('{"pad":"', 0);
        body.write('"}', bytes - 2);
        return new Uint8Array(body);
    }

    test("an answer at the size bound is read, and the next call is answered", async () => {
        faultFirst((request) =>
            request.link.sendRaw(
                rawResponse(request, MAX_FRAME_BODY_LEN),
                padded(MAX_FRAME_BODY_LEN),
            ),
        );
        const first = await call("session.status", 10_000);
        expect((first.ok as { pad: string }).pad).toHaveLength(MAX_FRAME_BODY_LEN - 10);
        expect(await call("session.status", 2_000)).toEqual({ ok: expect.anything() });
        expect(daemon.links).toHaveLength(1);
    }, 30_000);

    test("an answer one byte past the size bound cannot be put on the ring", async () => {
        let refusal: unknown;
        faultFirst((request) => {
            try {
                request.link.sendRaw(
                    rawResponse(request, MAX_FRAME_BODY_LEN + 1),
                    padded(MAX_FRAME_BODY_LEN + 1),
                );
            } catch (error) {
                refusal = error;
            }
        });
        // The ring has no block for it, so nothing arrives and the call ends at its deadline.
        expect(await call("session.status", 300)).toEqual(EXPIRED);
        expect(String(refusal)).toContain("shared-memory reservation failed");
        expect(await call("session.status", 2_000)).toEqual({ ok: expect.anything() });
        await delay(50);
        expect(daemon.reap()).toBe(1);
    }, 30_000);
});

describe.skipIf(!NATIVE)(
    "two sessions over one real ring whose daemon answers out of order",
    () => {
        test("each caller gets the answer to its own request", async () => {
            const held: RingRequest[] = [];
            daemon.script = (request) => {
                if (!isRouted(request)) return undefined;
                held.push(request);
                return "handled";
            };
            const ask = (sessionId: string) =>
                transport.call({
                    method: "transform",
                    sessionId,
                    projectRoot: daemon.root,
                    body: {
                        method: "transform",
                        session_id: sessionId,
                        base_revision: `rev-of-${sessionId}`,
                        native_messages: [{ id: "m-1" }],
                    },
                    timeoutMs: 2_000,
                });
            const first = ask("session-out-of-order-a");
            const second = ask("session-out-of-order-b");
            await daemon.until(() => held.length === 2);
            // The later request is answered first.
            for (const request of [...held].reverse())
                request.link.respond(request.header, keepWindow(request.json));
            expect(await first).toMatchObject({ base_revision: "rev-of-session-out-of-order-a" });
            expect(await second).toMatchObject({ base_revision: "rev-of-session-out-of-order-b" });
            expect(daemon.links).toHaveLength(1);
        });
    },
);
