import { afterEach, beforeEach, describe, expect, it, jest, mock, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { HostCallError } from "../../shared/host-client";
import * as logger from "../../shared/logger";
import { Database } from "../../shared/sqlite";
import { closeQuietly } from "../../shared/sqlite-helpers";
import { onStoppedClock } from "../../testing/stopped-clock";
import { canonicalJsonLength } from "./edit-recipe";
import * as eventResolvers from "./event-resolvers";
import { chargeInvocation } from "./invocation-budget";
import {
    createRustModeTransform,
    encodeOpenCodeWindowToCk,
    openCodeHostView,
    type RustModeModuleClient,
    type RustModeTransformDeps,
} from "./opencode-transform-adapter";
import { closeReadOnlySessionDb } from "./read-session-db";
import type { MessageLike } from "./tag-content-primitives";
import {
    defaultTransformCaptureAdmission,
    filterMayHold,
    fnv1a32,
    TransformCaptureAdmission,
} from "./transform-capture";
import { hostIdFilter, scanHostIds } from "./transform-session-client";
import { HALF_CAP_BLOCKS } from "./window-cap";

/** The OpenCode adapter's discovery view, read through the client's id scan and filter. */
function scanMessageIds(host: unknown[], stop: (id: string, index: number) => boolean): number {
    return scanHostIds(openCodeHostView(host), stop);
}

function messageIdFilter(
    host: unknown[],
    reserve: (bytes: number) => boolean,
): Uint32Array | undefined {
    return hostIdFilter(openCodeHostView(host), reserve);
}

function makeDeps(): RustModeTransformDeps {
    return {
        client: {
            app: { agents: async () => ({ data: [] }) },
            session: { get: async () => ({ data: { directory: "/tmp/project" } }) },
        } as never,
        contextUsageMap: new BoundedSessionMap(8),
        protectedTags: 4,
        clearReasoningAge: 50,
        cacheTtl: "5m",
        directory: "/tmp/project",
        sessionDirectoryBySession: new Map(),
        isSubagentSession: () => false,
        systemPromptHashFor: () => "",
        reduceOff: false,
    };
}

const message = (sessionId: string, id: string): MessageLike => ({
    info: { id, role: "user", sessionID: sessionId },
    parts: [{ type: "text", text: `message ${id}` }],
});

const hostArray = (sessionId: string, count: number): MessageLike[] =>
    Array.from({ length: count }, (_, index) => message(sessionId, `m-${index}`));

type Anchor = { mid: string; sequence: number };
type Body = Record<string, unknown>;

let outputCounter = 0;

/** Keeps the whole submitted window and reports `boundary` as the rendered boundary. */
function keepAll(body: Body, boundary: Anchor | null, extra: Body = {}): Body {
    outputCounter += 1;
    const count = (body.native_messages as unknown[]).length;
    return {
        base_revision: body.base_revision,
        output_revision: `window-out-${outputCounter}`,
        boundary,
        operations: count === 0 ? [] : [{ op: "keep", source: "input", start: 0, count }],
        ...extra,
    };
}

/** A daemon fake: `pages` answers `transform.boundary`, `transform` answers each transform body. */
function fakeDaemon(args: {
    pages?: (before: number | undefined, index: number) => unknown;
    transform?: (body: Body, index: number) => unknown;
    /** Answers `session.status`. */
    status?: () => unknown;
}): {
    client: RustModeModuleClient;
    bodies: Body[];
    cursors: Array<number | undefined>;
    timeouts: Array<number | undefined>;
} {
    const bodies: Body[] = [];
    const cursors: Array<number | undefined> = [];
    const timeouts: Array<number | undefined> = [];
    const client: RustModeModuleClient = {
        call: async ({ method, body, timeoutMs }) => {
            const request = body as Body;
            if (method === "transform.boundary") {
                expect(Object.keys(request).sort()).toEqual(
                    request.before_sequence === undefined
                        ? ["method", "session_id"]
                        : ["before_sequence", "method", "session_id"],
                );
                const before = request.before_sequence as number | undefined;
                cursors.push(before);
                timeouts.push(timeoutMs);
                return (args.pages ?? (() => ({ anchors: [] })))(before, cursors.length - 1);
            }
            if (method === "session.status" && args.status) return args.status();
            if (method !== "transform") return { ok: true };
            bodies.push(request);
            return (args.transform ?? ((b) => keepAll(b, null)))(request, bodies.length - 1);
        },
    };
    return { client, bodies, cursors, timeouts };
}

function logsOf(spy: { mock: { calls: unknown[][] } }, sessionId: string): string[] {
    return spy.mock.calls.filter(([id]) => id === sessionId).map(([, text]) => String(text));
}

describe("id scan and membership filter", () => {
    it("names a message by its top-level id when info carries none, as the daemon's decoder does", () => {
        const host: unknown[] = [
            { id: "bare" },
            { info: { role: "user" }, id: "top" },
            { info: { id: "nested" }, id: "shadowed" },
        ];
        expect(scanMessageIds(host, (id) => id === "bare")).toBe(0);
        expect(scanMessageIds(host, (id) => id === "top")).toBe(1);
        expect(scanMessageIds(host, (id) => id === "nested")).toBe(2);
        expect(scanMessageIds(host, (id) => id === "shadowed")).toBe(-1);
    });

    it("crosses planted proxies, accessors, and revoked proxies without invoking any hook", () => {
        let traps = 0;
        const count = (): never => {
            traps += 1;
            throw new Error("hook ran");
        };
        const handler: ProxyHandler<object> = {
            get: count,
            has: count,
            ownKeys: count,
            getOwnPropertyDescriptor: count,
            getPrototypeOf: count,
        };
        const revoked = Proxy.revocable({ info: { id: "target" } }, handler);
        revoked.revoke();
        const revokedInfo = Proxy.revocable({ id: "target" }, handler);
        revokedInfo.revoke();
        const host: unknown[] = [
            { info: { id: "target" } },
            new Proxy({ info: { id: "target" } }, handler),
            { info: new Proxy({ id: "target" }, handler) },
            { info: Object.defineProperty({}, "id", { get: count, enumerable: true }) },
            Object.defineProperty({}, "info", { get: count, enumerable: true }),
            revoked.proxy,
            { info: revokedInfo.proxy },
            "not an object",
        ];
        Object.defineProperty(host, 7, { get: count, enumerable: true, configurable: true });
        // Enabling state: every hostile hop sits between the end and the one readable match.
        expect(scanMessageIds(host, (id) => id === "target")).toBe(0);
        expect(scanMessageIds(host, (id) => id === "absent")).toBe(-1);
        let charged = 0;
        const filter = messageIdFilter(host, (bytes) => {
            charged += bytes;
            return true;
        });
        // The falsifier reads `host[i].info.id` before checking for a proxy and trips a trap here.
        expect(traps).toBe(0);
        expect(charged).toBe(host.length * 4);
        expect(filter).toBeInstanceOf(Uint32Array);
        expect(Array.from(filter ?? [])).toEqual([fnv1a32("target")]);
    });

    it("holds every present id, refuses an unaffordable filter, and retains no id string", () => {
        const ids = Array.from({ length: 2_000 }, (_, index) => `msg_${index.toString(36)}`);
        const host = ids.map((id) => ({ info: { id } }));
        const filter = messageIdFilter(host, () => true);
        if (!filter) throw new Error("filter refused");
        for (const id of ids) expect(filterMayHold(filter, id)).toBe(true);
        let absentHits = 0;
        for (let index = 0; index < 2_000; index += 1)
            if (filterMayHold(filter, `absent_${index}`)) absentHits += 1;
        expect(absentHits).toBe(0);
        expect(Object.getPrototypeOf(filter)).toBe(Uint32Array.prototype);
        expect(messageIdFilter(host, () => false)).toBeUndefined();
    });
});

describe("window capture and publication", () => {
    it("sends the declared native window and publishes the recipe at boundaryIndex + i", async () => {
        const sessionId = `window-steady-${Date.now()}`;
        const first = hostArray(sessionId, 10);
        const { client, bodies, cursors } = fakeDaemon({
            pages: () => ({
                anchors: [
                    { mid: "m-6", sequence: 3 },
                    { mid: "gone", sequence: 2 },
                ],
            }),
            transform: (body, index) =>
                index === 0
                    ? {
                          base_revision: body.base_revision,
                          output_revision: "window-first",
                          boundary: { mid: "m-7", sequence: 4 },
                          operations: [{ op: "keep", source: "input", start: 1, count: 2 }],
                      }
                    : keepAll(body, { mid: "m-7", sequence: 4 }),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const output = { messages: [...first] as unknown[] };
        await transform.run(sessionId, output);
        const body = bodies[0] as Body;
        expect(Object.hasOwn(body, "v")).toBe(false);
        expect(body.boundary).toEqual({ mid: "m-6", sequence: 3 });
        expect(body.native_messages).toEqual(first.slice(6));
        expect(Object.hasOwn(body, "messages")).toBe(false);
        expect(JSON.stringify(body)).not.toContain("ordinal");
        // Window position i is host index 6 + i.
        expect(output.messages).toEqual([first[7], first[8]]);
        expect(output.messages[0]).toBe(first[7]);
        expect(transform.getState(sessionId).boundary).toEqual({ mid: "m-7", sequence: 4 });

        const second = hostArray(sessionId, 11);
        await transform.run(sessionId, { messages: [...second] });
        expect(cursors).toEqual([undefined]);
        expect(bodies[1]?.boundary).toEqual({ mid: "m-7", sequence: 4 });
        expect(bodies[1]?.native_messages).toEqual(second.slice(7));
    });

    it("rejects a duplicate id inside the window and ignores one outside it", async () => {
        const sessionId = `window-duplicate-${Date.now()}`;
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: [{ mid: "m-4", sequence: 1 }] }),
            transform: (body) => keepAll(body, { mid: "m-4", sequence: 1 }),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const outside = hostArray(sessionId, 6);
        outside[1] = message(sessionId, "m-0");
        await transform.run(sessionId, { messages: [...outside] });
        expect(bodies).toHaveLength(1);

        const inside = hostArray(sessionId, 7);
        inside[6] = message(sessionId, "m-5");
        const output = { messages: [...inside] as unknown[] };
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            expect(logsOf(debug, sessionId)).toContain(
                `rust session ${sessionId} pass declined: unsupported_source (duplicate id m-5)`,
            );
        } finally {
            debug.mockRestore();
        }
        expect(bodies).toHaveLength(1);
        expect(output.messages).toEqual(inside);
    });

    it("brings the newest message of the user ahead of the window, and passes over OpenCode's own lines and answers", async () => {
        const sessionId = `window-ahead-${Date.now()}`;
        const anchor = { mid: "m-4", sequence: 3 };
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: [anchor] }),
            transform: (body) => keepAll(body, anchor),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const host = hostArray(sessionId, 6);
        host[2] = {
            info: { id: "m-2", role: "user", sessionID: sessionId },
            parts: [{ type: "text", text: "The user ran a command.", synthetic: true }],
        };
        host[3] = {
            info: { id: "m-3", role: "assistant", sessionID: sessionId },
            parts: [{ type: "text", text: "Done." }],
        };
        for (const text of ["as it was", "as it is now"]) {
            host[1] = { ...message(sessionId, "m-1"), parts: [{ type: "text", text }] };
            await transform.run(sessionId, { messages: [...host] as unknown[] });
            expect(bodies.at(-1)?.boundary).toEqual(anchor);
            expect(bodies.at(-1)?.message_ahead).toEqual(host[1]);
        }
    });

    it("declines a matched boundary that fails the hostile walk instead of picking another", async () => {
        const sessionId = `window-hostile-boundary-${Date.now()}`;
        const { client, bodies, cursors } = fakeDaemon({
            pages: () => ({ anchors: [{ mid: "m-6", sequence: 3 }] }),
            transform: (body) => keepAll(body, { mid: "m-6", sequence: 3 }),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 8) });
        expect(bodies).toHaveLength(1);

        const host = hostArray(sessionId, 9);
        let getterCalls = 0;
        Object.defineProperty(host[6], "parts", {
            get: () => {
                getterCalls += 1;
                return [];
            },
            enumerable: true,
        });
        const output = { messages: [...host] as unknown[] };
        await transform.run(sessionId, output);
        expect(getterCalls).toBe(0);
        expect(bodies).toHaveLength(1);
        expect(cursors).toHaveLength(1);
        expect(output.messages).toEqual(host);
        expect(transform.getState(sessionId).boundary).toEqual({ mid: "m-6", sequence: 3 });
    });

    const mutations: Record<string, (output: { messages: unknown[] }) => void> = {
        "prefix deletion": (output) => {
            output.messages.splice(0, 1);
        },
        "same-length reorder": (output) => {
            const [covered, windowed] = [output.messages[1], output.messages[7]];
            output.messages[1] = windowed;
            output.messages[7] = covered;
        },
        "root rebinding": (output) => {
            output.messages = [...output.messages];
        },
        "interior window omission": (output) => {
            output.messages.splice(8, 1);
            output.messages.push(message("rebuilt", "m-late"));
        },
    };
    for (const [name, mutate] of Object.entries(mutations)) {
        it(`declines ${name} during the await with no candidate write and no promotion`, async () => {
            const sessionId = `window-fixed-${name.replaceAll(" ", "-")}-${Date.now()}`;
            const pending = Promise.withResolvers<unknown>();
            const reached = Promise.withResolvers<void>();
            const candidate = { info: { id: "candidate" }, parts: [] };
            const { client, bodies } = fakeDaemon({
                pages: () => ({ anchors: [{ mid: "m-6", sequence: 3 }] }),
                transform: (body, index) => {
                    if (index === 0) return keepAll(body, { mid: "m-6", sequence: 3 });
                    reached.resolve();
                    return pending.promise;
                },
            });
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            await transform.run(sessionId, { messages: hostArray(sessionId, 10) });
            const output = { messages: [...hostArray(sessionId, 10)] as unknown[] };
            const pass = transform.run(sessionId, output);
            await Promise.race([reached.promise, pass]);
            // Enabling state: the window starts past index 0 and the host changes during the await.
            expect(bodies[1]?.boundary).toEqual({ mid: "m-6", sequence: 3 });
            expect(bodies[1]?.native_messages).toHaveLength(4);
            mutate(output);
            const mutated = [...output.messages];
            pending.resolve({
                base_revision: bodies[1]?.base_revision,
                output_revision: "window-late",
                boundary: { mid: "m-9", sequence: 9 },
                operations: [{ op: "insert", values: [candidate] }],
            });
            await pass;
            expect(output.messages).toEqual(mutated);
            expect(output.messages).not.toContain(candidate);
            expect(transform.getState(sessionId).boundary).toEqual({ mid: "m-6", sequence: 3 });
            expect(defaultTransformCaptureAdmission.chargedBytes).toBe(0);
        });
    }
});

describe("boundary discovery", () => {
    it("declares a match found past page one", async () => {
        const sessionId = `discovery-page-two-${Date.now()}`;
        const host = hostArray(sessionId, 8);
        const { client, bodies, cursors, timeouts } = fakeDaemon({
            pages: (before) =>
                before === undefined
                    ? {
                          anchors: [
                              { mid: "reverted-2", sequence: 90 },
                              { mid: "reverted-1", sequence: 80 },
                          ],
                      }
                    : { anchors: [{ mid: "m-3", sequence: 12 }] },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: [...host] });
        expect(cursors).toEqual([undefined, 80]);
        // Discovery carries the transform deadline class, within its share of a first pass.
        for (const timeout of timeouts) expect(timeout).toBeLessThanOrEqual(3_000);
        expect(bodies[0]?.boundary).toEqual({ mid: "m-3", sequence: 12 });
        expect(bodies[0]?.native_messages).toEqual(host.slice(3));
    });

    /** Runs one pass and returns its `work=scanned` counter. */
    async function scannedItems(
        sessionId: string,
        host: unknown[],
        pages: Parameters<typeof fakeDaemon>[0]["pages"],
    ): Promise<{ scanned: number; bodies: Body[]; cursors: Array<number | undefined> }> {
        const { client, bodies, cursors } = fakeDaemon({ pages });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: host });
            const line = logsOf(debug, sessionId).find((text) => text.startsWith("rust pass:"));
            const work = /work=scanned:(\d+) /.exec(line ?? "");
            if (!work) throw new Error(`no work counters in ${line}`);
            return { scanned: Number(work[1]), bodies, cursors };
        } finally {
            debug.mockRestore();
        }
    }

    it("finds a cold start's anchor with one backward scan of the window's distance", async () => {
        for (const covered of [10_000, 100_000]) {
            const sessionId = `discovery-cold-${covered}-${Date.now()}`;
            const host: unknown[] = Array.from({ length: covered }, (_, index) => ({
                info: { id: `c-${index}` },
            }));
            host.push(...hostArray(sessionId, 5));
            const { scanned, bodies, cursors } = await scannedItems(sessionId, host, () => ({
                anchors: [
                    { mid: "reverted", sequence: 9 },
                    { mid: "m-0", sequence: 8 },
                    { mid: "c-7", sequence: 1 },
                ],
            }));
            expect(cursors).toEqual([undefined]);
            // Five window slots, not the host length a membership filter would cost.
            expect(scanned).toBe(5);
            expect(bodies[0]?.boundary).toEqual({ mid: "m-0", sequence: 8 });
        }
    });

    it("matches a cold start's first page by the daemon's top-level id fallback", async () => {
        const sessionId = `discovery-top-level-${Date.now()}`;
        const host: unknown[] = hostArray(sessionId, 5);
        host[1] = { id: "top-1", info: { role: "user", sessionID: sessionId }, parts: [] };
        const { scanned, bodies, cursors } = await scannedItems(sessionId, host, () => ({
            anchors: [{ mid: "top-1", sequence: 3 }],
        }));
        expect(cursors).toEqual([undefined]);
        expect(scanned).toBe(4);
        expect(bodies[0]?.boundary).toEqual({ mid: "top-1", sequence: 3 });
    });

    it("builds the membership filter only after the first page misses the whole host", async () => {
        const sessionId = `discovery-filter-${Date.now()}`;
        const host = hostArray(sessionId, 8);
        const { scanned, bodies, cursors } = await scannedItems(sessionId, [...host], (before) =>
            before === undefined
                ? { anchors: [{ mid: "reverted", sequence: 90 }] }
                : { anchors: [{ mid: "m-3", sequence: 12 }] },
        );
        expect(cursors).toEqual([undefined, 90]);
        // The missed scan (8), the filter over every host id (8), and the verifying scan to m-3 (5).
        expect(scanned).toBe(21);
        expect(bodies[0]?.boundary).toEqual({ mid: "m-3", sequence: 12 });
    });

    // A host that orders anchors against their sequence breaks D16. Both discovery paths then
    // declare the anchor latest in the host; the rendered boundary's mid sits before that
    // window, so the daemon reverts through the declared row (window_coverage tests: "the
    // rendered boundary's message is gone from the window"). Two anchors sharing a mid declare
    // the newer sequence.
    it("declares the anchor latest in the host on either path, the newer of two sharing a mid", async () => {
        const firstPage = [
            { mid: "m-1", sequence: 9 },
            { mid: "m-3", sequence: 8 },
        ];
        for (const [name, pages] of [
            ["first page", () => ({ anchors: firstPage })],
            [
                "filter",
                (before: number | undefined) =>
                    before === undefined
                        ? { anchors: [{ mid: "reverted", sequence: 90 }] }
                        : { anchors: firstPage },
            ],
        ] as const) {
            const sessionId = `discovery-order-${name}-${Date.now()}`;
            const host = hostArray(sessionId, 6);
            const { bodies } = await scannedItems(sessionId, [...host], pages);
            expect(bodies[0]?.boundary, name).toEqual({ mid: "m-3", sequence: 8 });
            expect(bodies[0]?.native_messages, name).toEqual(host.slice(3));
        }
        for (const [name, pages] of [
            [
                "first page",
                () => ({
                    anchors: [
                        { mid: "m-3", sequence: 9 },
                        { mid: "m-3", sequence: 8 },
                    ],
                }),
            ],
            [
                "filter",
                (before: number | undefined) =>
                    before === undefined
                        ? { anchors: [{ mid: "reverted", sequence: 90 }] }
                        : {
                              anchors: [
                                  { mid: "m-3", sequence: 9 },
                                  { mid: "m-3", sequence: 8 },
                              ],
                          },
            ],
        ] as const) {
            const sessionId = `discovery-duplicate-${name}-${Date.now()}`;
            const { bodies } = await scannedItems(sessionId, hostArray(sessionId, 6), pages);
            expect(bodies[0]?.boundary, name).toEqual({ mid: "m-3", sequence: 9 });
        }
    });

    it("sends null with the whole array only after an empty page", async () => {
        const sessionId = `discovery-exhausted-${Date.now()}`;
        const host = hostArray(sessionId, 4);
        const { client, bodies, cursors } = fakeDaemon({
            pages: (before) =>
                before === undefined
                    ? { anchors: [{ mid: "gone", sequence: 5 }] }
                    : { anchors: [] },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: [...host] });
        expect(cursors).toEqual([undefined, 5]);
        expect(bodies[0]?.boundary).toBeNull();
        expect(bodies[0]?.native_messages).toEqual(host);
    });

    it("verifies a filter hit by id scan and rejects a colliding absent id", async () => {
        const seen = new Map<number, string>();
        let pair: [string, string] | undefined;
        for (let index = 0; !pair; index += 1) {
            const id = `c${index}`;
            const other = seen.get(fnv1a32(id));
            if (other) pair = [other, id];
            else seen.set(fnv1a32(id), id);
        }
        const [present, absent] = pair;
        const sessionId = `discovery-collision-${Date.now()}`;
        const host = [message(sessionId, present), message(sessionId, "tail")];
        const filter = messageIdFilter(host, () => true);
        // Enabling state: the absent anchor passes the filter.
        expect(filter && filterMayHold(filter, absent)).toBe(true);
        const { client, bodies } = fakeDaemon({
            pages: (before) =>
                before === undefined
                    ? { anchors: [{ mid: absent, sequence: 3 }] }
                    : { anchors: [] },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: [...host] });
        expect(bodies[0]?.boundary).toBeNull();
    });

    const declines: Record<string, Parameters<typeof fakeDaemon>[0]["pages"]> = {
        "a repeated cursor": (before) => ({
            anchors: [{ mid: "gone", sequence: before === undefined ? 10 : before }],
        }),
        "an ascending page": () => ({
            anchors: [
                { mid: "gone-1", sequence: 5 },
                { mid: "gone-2", sequence: 6 },
            ],
        }),
        "a malformed page": () => ({ anchors: [{ mid: "", sequence: 1 }] }),
        "an oversized page": (before) => ({
            // A second, empty page would end the walk with `null`; the first page must decline on its own.
            anchors:
                before === undefined
                    ? Array.from({ length: 4097 }, (_, i) => ({
                          mid: `gone-${i}`,
                          sequence: 5000 - i,
                      }))
                    : [],
        }),
        "an unsafe sequence": () => ({ anchors: [{ mid: "gone", sequence: 2 ** 53 }] }),
        "a timeout": () => {
            throw Object.assign(new Error("module transport deadline expired"), {
                code: "ETIMEDOUT",
            });
        },
        "a daemon without discovery": () => {
            throw Object.assign(new Error("unrecognized request shape"), {
                code: "unrecognized_request_shape",
            });
        },
    };
    for (const [name, pages] of Object.entries(declines)) {
        it(`declines ${name} without sending null`, async () => {
            const sessionId = `discovery-decline-${name.replaceAll(" ", "-")}-${Date.now()}`;
            const host = hostArray(sessionId, 3);
            const { client, bodies } = fakeDaemon({ pages });
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const warn = spyOn(logger.sessionLog, "warn");
            const debug = spyOn(logger.sessionLog, "debug");
            const output = { messages: [...host] as unknown[] };
            try {
                await transform.run(sessionId, output);
                const lines = [...logsOf(warn, sessionId), ...logsOf(debug, sessionId)];
                expect(lines.some((line) => line.includes("discovery_declined"))).toBe(true);
            } finally {
                warn.mockRestore();
                debug.mockRestore();
            }
            expect(bodies).toHaveLength(0);
            expect(output.messages).toEqual(host);
            expect(transform.getState(sessionId).boundary).toBeUndefined();
            expect(transform.getState(sessionId).failureCount).toBe(0);
        });
    }

    it("gives the first walk of a session three seconds and a later one a single second", async () => {
        const sessionId = `discovery-first-${Date.now()}`;
        const { client, bodies, timeouts } = fakeDaemon({
            pages: (_before, index) => {
                if (index === 0) throw new Error("managed startup waiter detached: deadline");
                return { anchors: [] };
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 3) });
        expect(bodies).toHaveLength(0);
        await transform.run(sessionId, { messages: hostArray(sessionId, 3) });
        expect(bodies).toHaveLength(1);

        expect(timeouts).toHaveLength(2);
        expect(timeouts[0]).toBeGreaterThan(2_000);
        expect(timeouts[0]).toBeLessThanOrEqual(3_000);
        expect(timeouts[1]).toBeLessThanOrEqual(1_000);
    });

    // Rejects a short budget for the first pass alone: the session's next request would wait for the same start.
    it("gives each walk a tenth of a second while the daemon's first start under its data root copies", async () => {
        const sessionId = `discovery-first-start-${Date.now()}`;
        const { client, bodies, timeouts } = fakeDaemon({
            pages: (_before, index) => {
                if (index < 2) throw new Error("managed startup waiter detached: deadline");
                return { anchors: [] };
            },
        });
        client.awaitsFirstStart = () => timeouts.length < 2;
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await onStoppedClock({ jest, spyOn }, async () => {
            for (const count of [3, 3, 3])
                await transform.run(sessionId, { messages: hostArray(sessionId, count) });
        });

        // The third pass is no first one, and the start is over.
        expect(timeouts).toEqual([100, 100, 1_000]);
        expect(bodies).toHaveLength(1);
    });

    it("gives a walk behind a request that did not fit three seconds until an answer comes", async () => {
        const sessionId = `discovery-lost-${Date.now()}`;
        const { client, bodies, timeouts } = fakeDaemon({
            pages: (_before, index) => {
                if (index === 1) throw new Error("the daemon is slow");
                return { anchors: [] };
            },
            transform: (body, index) => {
                if (index === 1)
                    throw new HostCallError("not_sent", "too long", "frame_body_too_large");
                return keepAll(body, index === 2 ? { mid: "m-3", sequence: 1 } : null);
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        for (const count of [3, 3, 3, 3, 2])
            await transform.run(sessionId, { messages: hostArray(sessionId, count) });
        // The first pass is answered and the second does not fit. The walk of the third fails, so nothing goes out. The
        // fourth is answered. The fifth lacks the message of that boundary, and its walk has a second again.
        expect(bodies).toHaveLength(4);
        expect(timeouts).toHaveLength(4);
        for (const timeout of timeouts.slice(0, 3)) expect(timeout).toBeGreaterThan(2_000);
        expect(timeouts[3]).toBeLessThanOrEqual(1_000);
    });

    it("declines when the time budget fires with no null submission", async () => {
        const sessionId = `discovery-budget-${Date.now()}`;
        let sequence = 1_000_000;
        const { client, bodies, cursors } = fakeDaemon({
            pages: async (_before, index) => {
                // The first pass of the session ends here, so the walk under test has a later pass's second.
                if (index === 0) throw new Error("no daemon yet");
                await Bun.sleep(300);
                sequence -= 1;
                return { anchors: [{ mid: `gone-${sequence}`, sequence }] };
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 3) });
        const output = { messages: hostArray(sessionId, 3) as unknown[] };
        await transform.run(sessionId, output);
        // Enabling state: the walk passed page one before the budget fired.
        expect(cursors.length).toBeGreaterThan(2);
        expect(bodies).toHaveLength(0);
    });

    it("rediscovers once after boundary_unknown and declines the second in one pass", async () => {
        const sessionId = `discovery-unknown-${Date.now()}`;
        const { client, bodies, cursors } = fakeDaemon({
            pages: () => ({ anchors: [{ mid: "m-2", sequence: 7 }] }),
            transform: (body, index) =>
                index === 0
                    ? keepAll(body, { mid: "m-2", sequence: 7 })
                    : { status: "boundary_unknown" },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
        expect(cursors).toHaveLength(1);
        const host = hostArray(sessionId, 6);
        const output = { messages: [...host] as unknown[] };
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            // One pass: one pass line, with the rediscovery visible in it.
            const passes = logsOf(debug, sessionId).filter((line) => line.startsWith("rust pass:"));
            expect(passes).toHaveLength(1);
            expect(passes[0]).toContain("decision=declined:boundary_unknown");
            expect(passes[0]).toContain("rediscovered=true");
        } finally {
            debug.mockRestore();
        }
        // One rediscovery, then the second boundary_unknown declines the pass.
        expect(cursors).toHaveLength(2);
        expect(bodies).toHaveLength(3);
        expect(output.messages).toEqual(host);
        expect(transform.getState(sessionId).passCount).toBe(2);
        // The next pass starts with discovery.
        expect(transform.getState(sessionId).boundary).toBeUndefined();

        // A cold pass rediscovers once, then declines a second `boundary_unknown`.
        const cold = createRustModeTransform(makeDeps(), { moduleClient: client });
        await cold.run(`${sessionId}-cold`, { messages: hostArray(`${sessionId}-cold`, 5) });
        expect(bodies).toHaveLength(5);
        expect(cursors).toHaveLength(4);
    });

    it("rediscovers and publishes when an anchor it just discovered draws boundary_unknown", async () => {
        const sessionId = `discovery-lost-${Date.now()}`;
        // The daemon drops segment 7 between the walk and the send; the next walk lists 6.
        const { client, bodies, cursors } = fakeDaemon({
            pages: (_before, index) =>
                index < 2
                    ? { anchors: [{ mid: "m-2", sequence: 7 }] }
                    : { anchors: [{ mid: "m-1", sequence: 6 }] },
            transform: (body, index) =>
                index === 0
                    ? keepAll(body, { mid: "m-3", sequence: 8 })
                    : index === 1
                      ? { status: "boundary_unknown" }
                      : keepAll(body, { mid: "m-1", sequence: 6 }),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
        expect(transform.getState(sessionId).boundary).toEqual({ mid: "m-3", sequence: 8 });
        // Enabling state: the stored anchor m-3 is gone from the host, so the scan misses it.
        const host = hostArray(sessionId, 6).filter((entry) => entry.info.id !== "m-3");
        const output = { messages: [...host] as unknown[] };
        await transform.run(sessionId, output);
        // One walk, `boundary_unknown`, one more walk, then publication at the new anchor.
        expect(cursors).toEqual([undefined, undefined, undefined]);
        expect(bodies).toHaveLength(3);
        expect(bodies[1]?.boundary).toEqual({ mid: "m-2", sequence: 7 });
        expect(bodies[2]?.boundary).toEqual({ mid: "m-1", sequence: 6 });
        expect(bodies[2]?.native_messages).toEqual(host.slice(1));
        expect(output.messages).toEqual(host.slice(1));
        expect(transform.getState(sessionId).boundary).toEqual({ mid: "m-1", sequence: 6 });
    });

    /** A pass with a known anchor `m-2` whose first send answers through `unknown`; returns its pass lines. */
    async function rediscoveryPass(
        sessionId: string,
        unknown: (
            transform: ReturnType<typeof createRustModeTransform>,
            output: { messages: unknown[] },
        ) => Promise<void> | void,
    ) {
        let transform: ReturnType<typeof createRustModeTransform> | undefined;
        const output = { messages: hostArray(sessionId, 6) as unknown[] };
        const daemon = fakeDaemon({
            pages: () => ({ anchors: [{ mid: "m-2", sequence: 7 }] }),
            transform: async (body, index) => {
                if (index !== 1) return keepAll(body, { mid: "m-2", sequence: 7 });
                if (transform) await unknown(transform, output);
                return { status: "boundary_unknown" };
            },
        });
        transform = createRustModeTransform(makeDeps(), { moduleClient: daemon.client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            const lines = logsOf(debug, sessionId);
            const passes = lines.filter((line) => line.startsWith("rust pass:"));
            return { ...daemon, lines, passes, output };
        } finally {
            debug.mockRestore();
        }
    }

    it("stops at boundary_unknown for a session cleared during the send", async () => {
        const sessionId = `discovery-cleared-${Date.now()}`;
        const { cursors, bodies, passes } = await rediscoveryPass(sessionId, (transform) =>
            transform.clearSession(sessionId),
        );
        // The falsifier reruns into a fresh state entry for the cleared session and declines superseded.
        expect(passes).toHaveLength(1);
        expect(passes[0]).toContain("decision=declined:cleared");
        expect(passes[0]).toContain("rediscovered=false");
        expect(cursors).toHaveLength(1);
        expect(bodies).toHaveLength(2);
    });

    it("logs one pass line when the host locks its container before a rerun", async () => {
        const sessionId = `discovery-locked-${Date.now()}`;
        const { cursors, passes } = await rediscoveryPass(sessionId, (_, output) => {
            Object.preventExtensions(output.messages);
        });
        expect(cursors).toHaveLength(2);
        expect(passes).toHaveLength(1);
        expect(passes[0]).toContain("rediscovered=true");
        expect(passes[0]).toContain("applied=false");
    });

    it("declines cleanly when the host replaces its root array before a rerun", async () => {
        let traps = 0;
        const trapped = new Proxy([], {
            get: (...args) => {
                traps += 1;
                return Reflect.get(...args);
            },
        });
        for (const replacement of [null, trapped]) {
            const sessionId = `discovery-replaced-${Date.now()}-${traps}`;
            const { passes } = await rediscoveryPass(sessionId, (_, output) => {
                (output as { messages: unknown }).messages = replacement;
            });
            expect(passes).toHaveLength(1);
            expect(passes[0]).toContain("rediscovered=true");
            expect(passes[0]).toContain("applied=false");
        }
        expect(traps).toBe(0);
    });

    it("declines a rediscovery once a slow first send spent the pass's discovery budget", async () => {
        const sessionId = `discovery-slow-${Date.now()}`;
        const { cursors, bodies, lines, passes, output } = await rediscoveryPass(sessionId, () =>
            Bun.sleep(1_100),
        );
        expect(lines).toContain(
            `rust session ${sessionId} pass declined: discovery_declined (time budget)`,
        );
        // The first pass walked once; the rerun sent no page and no second transform.
        expect(cursors).toHaveLength(1);
        expect(bodies).toHaveLength(2);
        expect(passes[0]).toContain("rediscovered=true");
        expect(output.messages).toEqual(hostArray(sessionId, 6));
    });

    it("releases the first attempt's captured window before the rerun captures again", async () => {
        const sessionId = `discovery-unwound-${Date.now()}`;
        let firstWindow: WeakRef<object> | undefined;
        let releasedBeforeRerun: boolean | undefined;
        let sends = 0;
        // Not `fakeDaemon`: that fake retains every body, which would hold the first window itself.
        const client: RustModeModuleClient = {
            call: async ({ method, body }) => {
                if (method === "transform.boundary")
                    return { anchors: [{ mid: "m-2", sequence: 7 }] };
                if (method !== "transform") return { ok: true };
                sends += 1;
                const request = body as Body;
                if (sends === 2) {
                    firstWindow = new WeakRef(request.native_messages as object);
                    return { status: "boundary_unknown" };
                }
                if (sends === 3) {
                    // The collector scans stacks conservatively, so a stale slot can keep an
                    // unreferenced window for one collection; a held window survives them all.
                    for (let attempt = 0; attempt < 10 && firstWindow?.deref(); attempt += 1) {
                        await Bun.sleep(1);
                        // Fresh allocations overwrite the scratch slots a stale pointer sits in.
                        Array.from({ length: 4096 }, (_, index) => ({ index }));
                        Bun.gc(true);
                    }
                    releasedBeforeRerun = firstWindow?.deref() === undefined;
                }
                return keepAll(request, { mid: "m-2", sequence: 7 });
            },
        };
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        // A retained, verified previous output arms the fail-open source and the recheck closures.
        await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
        await transform.run(sessionId, { messages: hostArray(sessionId, 6) });
        expect(sends).toBe(3);
        // Enabling state: the rerun ran and could observe the first attempt's members array.
        expect(releasedBeforeRerun).toBe(true);
    });

    it("refunds the first attempt so a rediscovered window near the byte limit still publishes", async () => {
        const run = async (maxBytes: number, unknownAt: number | undefined) => {
            const sessionId = "discovery-refund";
            let sends = 0;
            const { client, bodies, cursors } = fakeDaemon({
                pages: () => ({ anchors: [{ mid: "m-2", sequence: 7 }] }),
                transform: (body) => {
                    sends += 1;
                    return sends === unknownAt
                        ? { status: "boundary_unknown" }
                        : keepAll(body, { mid: "m-2", sequence: 7 });
                },
            });
            const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes });
            const transform = createRustModeTransform(makeDeps(), {
                moduleClient: client,
                captureAdmission: admission,
            });
            await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
            const host = hostArray(sessionId, 6);
            const output = { messages: [...host] as unknown[] };
            const debug = spyOn(logger.sessionLog, "debug");
            try {
                await transform.run(sessionId, output);
                const line = logsOf(debug, sessionId).find((text) => text.startsWith("rust pass:"));
                return { line: line ?? "", output, bodies, cursors };
            } finally {
                debug.mockRestore();
            }
        };
        // A known-anchor pass's charge, measured with room to spare.
        const probe = await run(Number.MAX_SAFE_INTEGER, undefined);
        const charged = Number(/charged:(\d+)/.exec(probe.line)?.[1]);
        expect(charged).toBeGreaterThan(0);
        // The rerun adds a 4-byte filter slot per host message; a doubled charge does not fit.
        const limited = await run(charged + 6 * 4 + 64, 2);
        expect(limited.cursors).toHaveLength(2);
        expect(limited.bodies).toHaveLength(3);
        expect(limited.line).toContain("applied=true");
        expect(limited.line).toContain("rediscovered=true");
        expect(limited.output.messages).toEqual(hostArray("discovery-refund", 6).slice(2));
    });

    it("declines when the host moves the discovered anchor before the window is copied", async () => {
        const sessionId = `discovery-moved-${Date.now()}`;
        const page = Promise.withResolvers<unknown>();
        const reached = Promise.withResolvers<void>();
        const bodies: Body[] = [];
        const client: RustModeModuleClient = {
            // Not async: discovery awaits this promise directly, so tick order is fixed.
            call: ({ method, body }) => {
                if (method === "transform.boundary") {
                    reached.resolve();
                    return page.promise;
                }
                bodies.push(body as Body);
                return Promise.resolve(keepAll(body as Body, { mid: "m-2", sequence: 7 }));
            },
        };
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const output = { messages: hostArray(sessionId, 6) as unknown[] };
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            const pass = transform.run(sessionId, output);
            await reached.promise;
            page.resolve({ anchors: [{ mid: "m-2", sequence: 7 }] });
            // Runs after discovery's scan fixes index 2 and before the capture resumes.
            queueMicrotask(() => output.messages.splice(0, 1));
            await pass;
            expect(logsOf(debug, sessionId)).toContain(
                `rust session ${sessionId} pass declined: source_changed (boundary moved)`,
            );
        } finally {
            debug.mockRestore();
        }
        expect(bodies).toHaveLength(0);
        expect(transform.getState(sessionId).boundary).toBeUndefined();
    });

    it("names a callID-less tool call by its unfiltered window position after a compaction summary", async () => {
        const sessionId = `callid-position-${Date.now()}`;
        const host: MessageLike[] = [
            message(sessionId, "m-0"),
            message(sessionId, "m-1"),
            {
                info: {
                    id: "m-2",
                    role: "assistant",
                    sessionID: sessionId,
                    summary: true,
                    finish: "stop",
                },
                parts: [{ type: "text", text: "summary" }],
            },
            {
                info: { id: "m-3", role: "assistant", sessionID: sessionId },
                parts: [{ type: "tool", tool: "read", state: { status: "pending", input: {} } }],
            },
        ];
        const { client, bodies } = fakeDaemon({});
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: [...host] });
        expect(bodies[0]?.native_messages).toEqual(host);
        // The daemon derives this CK from the native window (opencode-codec-parity.json).
        const ck = encodeOpenCodeWindowToCk(host);
        expect(ck.map((entry) => entry.mid)).toEqual(["m-0", "m-1", "m-3"]);
        const headed = encodeOpenCodeWindowToCk(host.slice(2));
        expect(headed.map((entry) => entry.mid)).toEqual(["m-2", "m-3"]);
        for (const role of [undefined, 7, "user", "assistant"]) {
            const summary = { info: { id: "s", role, summary: true, finish: "stop" }, parts: [] };
            const unnamed = { info: { id: "u" }, parts: [] };
            const roles = encodeOpenCodeWindowToCk([summary, unnamed]).map((e) => e.ck.role);
            expect(roles).toEqual(["assistant", "user"]);
        }
        // The native decoder numbers the tool part's message 4, counting the summary.
        expect(JSON.stringify(ck[2]?.ck.content)).toContain('"id":"synth-tool-4-0-read-');
    });

    it("keeps a later tool call whose callID a dropped compaction summary also carries", async () => {
        const sessionId = `callid-summary-call-${Date.now()}`;
        const tool = {
            type: "tool",
            tool: "read",
            callID: "call-1",
            state: { status: "pending", input: {} },
        };
        const host: MessageLike[] = [
            message(sessionId, "m-0"),
            message(sessionId, "m-1"),
            {
                info: {
                    id: "m-2",
                    role: "assistant",
                    sessionID: sessionId,
                    summary: true,
                    finish: "stop",
                },
                parts: [tool],
            },
            { info: { id: "m-3", role: "assistant", sessionID: sessionId }, parts: [tool] },
        ];
        const { client, bodies } = fakeDaemon({});
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: [...host] });
        expect(bodies[0]?.native_messages).toEqual(host);
        const ck = encodeOpenCodeWindowToCk(host);
        expect(ck.map((entry) => entry.mid)).toEqual(["m-0", "m-1", "m-3"]);
        expect(JSON.stringify(ck[2]?.ck.content)).toContain('"type":"tool_call","id":"call-1"');
    });

    it("serves raw when the daemon refuses the pass", async () => {
        const sessionId = `pass-refused-${Date.now()}`;
        const { client } = fakeDaemon({
            transform: () => {
                throw Object.assign(new Error("transform requires boundary"), {
                    code: "invalid_params",
                });
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const host = hostArray(sessionId, 3);
        const output = { messages: [...host] as unknown[] };
        const warn = spyOn(logger.sessionLog, "warn");
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, output);
            const lines = [...logsOf(warn, sessionId), ...logsOf(debug, sessionId)];
            expect(lines).toContain("rust transform failed; serving the input unchanged:");
            expect(
                lines.some(
                    (line) => line.includes("decision=error") && line.includes("served_from=raw"),
                ),
            ).toBe(true);
        } finally {
            warn.mockRestore();
            debug.mockRestore();
        }
        expect(output.messages).toEqual(host);
    });
});

describe("work counters", () => {
    /** The steady-state pass's scanned items, lease charge, retained charge, and window bytes. */
    async function steadyWork(covered: number, sessionId: string): Promise<number[]> {
        const window = Array.from({ length: 5 }, (_, index) => message(sessionId, `w-${index}`));
        const build = (): unknown[] => {
            const host: unknown[] = Array.from({ length: covered }, (_, index) => ({
                info: { id: `c-${index}` },
            }));
            for (const entry of window) host.push(structuredClone(entry));
            return host;
        };
        const anchor = { mid: "w-0", sequence: 1 };
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: [anchor] }),
            transform: (body) => keepAll(body, anchor),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: build() });
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            await transform.run(sessionId, { messages: build() });
            const line = logsOf(debug, sessionId).find((text) => text.startsWith("rust pass:"));
            const work = /work=scanned:(\d+) charged:(\d+) retained:(\d+)$/.exec(line ?? "");
            if (!work) throw new Error(`no work counters in ${line}`);
            const body = bodies[1] as Body;
            const windowBytes = JSON.stringify(body.native_messages).length;
            return [...work.slice(1).map(Number), windowBytes];
        } finally {
            debug.mockRestore();
        }
    }

    it("stays equal at a fixed window for 10k and 100k host messages", async () => {
        const small = await steadyWork(10_000, "work-small");
        const large = await steadyWork(100_000, "work-large");
        expect(small[0]).toBe(5);
        expect(large).toEqual(small);
    });
});

describe("window-scoped fail-open", () => {
    const GATED_MODEL = { providerID: "eidnara-test", modelID: "gated-window" };

    const folded = (sessionId: string): MessageLike => ({
        info: { id: "fold", role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: "folded" }],
    });

    /** Pass one discovers `m-2` and folds its window; every later transform fails for real, or declines with `status`. */
    function failAfterFold(sessionId: string, rendered: Anchor, status?: string) {
        return fakeDaemon({
            pages: () => ({ anchors: [{ mid: "m-2", sequence: 5 }] }),
            transform: (body, index) => {
                if (index > 0 && status) return { status };
                if (index > 0) throw new Error("request deadline expired after a possible send");
                return {
                    base_revision: body.base_revision,
                    output_revision: "fold-out",
                    boundary: rendered,
                    operations: [{ op: "insert", values: [folded(sessionId)] }],
                };
            },
        });
    }

    it("appends exactly the unacknowledged window suffix and promotes no basis", async () => {
        const sessionId = `fail-open-window-${Date.now()}`;
        const anchor = { mid: "m-2", sequence: 5 };
        const { client, bodies } = failAfterFold(sessionId, anchor);
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
        const grown = hostArray(sessionId, 8);
        const output = { messages: [...grown] as unknown[] };
        await transform.run(sessionId, output);
        // The acknowledged prefix is host[2..5); only host[5..8) follows the applied output.
        expect(bodies[1]?.boundary).toEqual(anchor);
        expect(output.messages).toHaveLength(4);
        expect(output.messages[0]).toEqual(folded(sessionId));
        for (const [index, member] of grown.slice(5).entries())
            expect(output.messages[index + 1]).toBe(member);
        expect(transform.getState(sessionId).failureCount).toBe(1);
        expect(transform.getState(sessionId).boundary).toEqual(anchor);

        // The basis is still pass one's: a later failure appends from the same prefix.
        const again = hostArray(sessionId, 9);
        const againOutput = { messages: [...again] as unknown[] };
        await transform.run(sessionId, againOutput);
        expect(againOutput.messages).toHaveLength(5);
        expect(againOutput.messages.slice(1)).toEqual(again.slice(5));
    });

    for (const [status, reason] of [
        ["session_busy", "daemon_session_busy"],
        ["status_added_later", "daemon_status_unrecognized"],
    ]) {
        it(`appends the unacknowledged window suffix on a ${status} decline`, async () => {
            const sessionId = `fail-open-window-${status}-${Date.now()}`;
            const anchor = { mid: "m-2", sequence: 5 };
            const { client, bodies } = failAfterFold(sessionId, anchor, status);
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const debug = spyOn(logger.sessionLog, "debug");
            try {
                await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
                const grown = hostArray(sessionId, 8);
                const output = { messages: [...grown] as unknown[] };
                await transform.run(sessionId, output);
                expect(bodies[1]?.boundary).toEqual(anchor);
                expect(output.messages).toHaveLength(4);
                expect(output.messages[0]).toEqual(folded(sessionId));
                for (const [index, member] of grown.slice(5).entries())
                    expect(output.messages[index + 1]).toBe(member);
                expect(transform.getState(sessionId).failureCount).toBe(0);
                expect(transform.getState(sessionId).boundary).toEqual(anchor);
                const passLines = logsOf(debug, sessionId).filter((line) =>
                    line.startsWith("rust pass:"),
                );
                expect(passLines[1]).toContain(
                    `decision=declined:${reason} reason=none served_from=last_applied in=6 out=4`,
                );
            } finally {
                debug.mockRestore();
            }
        });
    }

    for (const status of [undefined, "session_busy"]) {
        it(`serves raw when a rerun ${status ? `declines ${status}` : "fails"} after rediscovering the basis the daemon disowned`, async () => {
            const sessionId = `fail-open-rerun-${status}-${Date.now()}`;
            const anchor = { mid: "m-2", sequence: 5 };
            const { client, bodies } = fakeDaemon({
                pages: () => ({ anchors: [anchor] }),
                transform: (body, index) => {
                    if (index === 1) return { status: "boundary_unknown" };
                    if (index > 1 && status) return { status };
                    if (index > 1)
                        throw new Error("request deadline expired after a possible send");
                    return {
                        base_revision: body.base_revision,
                        output_revision: "fold-out",
                        boundary: anchor,
                        operations: [{ op: "insert", values: [folded(sessionId)] }],
                    };
                },
            });
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            await transform.run(sessionId, { messages: hostArray(sessionId, 5) });
            const grown = hostArray(sessionId, 8);
            const output = { messages: [...grown] as unknown[] };
            await transform.run(sessionId, output);
            // Enabling state: both attempts declared the retained basis, and the rerun failed or declined.
            expect(bodies.map((body) => body.boundary)).toEqual([anchor, anchor, anchor]);
            expect(output.messages).toEqual(grown);
            expect(transform.getState(sessionId).failureCount).toBe(status ? 0 : 1);

            // No pass has published since the daemon disowned the basis, so the next call that
            // rediscovers it and fails still serves raw.
            const next = hostArray(sessionId, 9);
            const nextOutput = { messages: [...next] as unknown[] };
            await transform.run(sessionId, nextOutput);
            expect(bodies.at(-1)?.boundary).toEqual(anchor);
            expect(bodies).toHaveLength(4);
            expect(nextOutput.messages).toEqual(next);
        });
    }

    for (const fits of [false, true]) {
        it(`${fits ? "serves the last applied output when it and the appended suffix fit" : "serves raw when the last applied output plus the appended suffix exceeds"} the context limit`, async () => {
            const sessionId = `fail-open-budget-${fits}-${Date.now()}`;
            const anchor = { mid: "m-2", sequence: 5 };
            const gated = (count: number): MessageLike[] =>
                hostArray(sessionId, count).map((member) => {
                    (member.info as Record<string, unknown>).model = GATED_MODEL;
                    return member;
                });
            // The retained output grew past its three-message input, as an inserted expansion does.
            const expanded: MessageLike = {
                info: { id: "fold", role: "user", sessionID: sessionId },
                parts: [{ type: "text", text: "x".repeat(4_000) }],
            };
            const bytes = (values: readonly unknown[]): number =>
                values.map(canonicalJsonLength).reduce((sum, length) => sum + length, 0);
            const charged = (values: readonly unknown[]): number =>
                chargeInvocation(values.map(canonicalJsonLength), {
                    headroomPermille: 250,
                    profile: "opencode-heuristic",
                }).chargedTokens;
            const grown = gated(8);
            const fallback = [expanded, ...grown.slice(5)];
            const limit = fits ? charged(fallback) : charged([expanded]);
            const { client, bodies } = fakeDaemon({
                pages: () => ({ anchors: [anchor] }),
                transform: (body, index) => {
                    if (index > 0)
                        throw new Error("request deadline expired after a possible send");
                    return {
                        base_revision: body.base_revision,
                        output_revision: "expanded-out",
                        boundary: anchor,
                        operations: [{ op: "insert", values: [expanded] }],
                    };
                },
            });
            const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockImplementation(
                (providerID, modelID) =>
                    providerID === GATED_MODEL.providerID && modelID === GATED_MODEL.modelID
                        ? limit
                        : undefined,
            );
            const debug = spyOn(logger.sessionLog, "debug");
            try {
                const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
                const first = { messages: gated(5) as unknown[] };
                await transform.run(sessionId, first);
                // Enabling state: the expansion alone fits the limit and was published.
                expect(first.messages).toEqual([expanded]);
                // Enabling state: the fallback is larger than the window it replaces, so only fitting admits it.
                expect(bytes(fallback)).toBeGreaterThan(bytes(grown.slice(2)));
                expect(charged(fallback) <= limit).toBe(fits);

                const output = { messages: [...grown] as unknown[] };
                await transform.run(sessionId, output);
                expect(bodies[1]?.boundary).toEqual(anchor);
                const logs = logsOf(debug, sessionId);
                const passLines = logs.filter((line) => line.startsWith("rust pass:"));
                if (fits) {
                    expect(output.messages).toEqual(fallback);
                    expect(passLines[1]).toContain("served_from=last_applied in=6 out=4");
                } else {
                    expect(output.messages).toEqual(grown);
                    expect(passLines[1]).toContain("served_from=raw in=6 out=8");
                    expect(logs).toContain(
                        `rust transform fail-open declined: invocation_budget (${charged(fallback)} charged tokens over ${limit}, growing from ${bytes(grown.slice(2))} to ${bytes(fallback)} bytes)`,
                    );
                }
            } finally {
                debug.mockRestore();
                limitSpy.mockRestore();
            }
        });
    }

    it("publishes a candidate over the limit that is smaller than the window plus the host messages a decline serves before it", async () => {
        const sessionId = `invocation-before-window-${Date.now()}`;
        const anchor = { mid: "m-2", sequence: 5 };
        const host = hostArray(sessionId, 6).map((member, index) => {
            (member.info as Record<string, unknown>).model = GATED_MODEL;
            // The folded head dwarfs the rendered summary, as covered history does.
            if (index === 0) member.parts = [{ type: "text", text: "y".repeat(20_000) }];
            return member;
        });
        const summary: MessageLike = {
            info: { id: "fold", role: "user", sessionID: sessionId },
            parts: [{ type: "text", text: "x".repeat(4_000) }],
        };
        const window = host.slice(2);
        const candidate = [summary, ...window];
        const bytes = (values: readonly unknown[]): number =>
            values.map(canonicalJsonLength).reduce((sum, length) => sum + length, 0);
        const charged = (values: readonly unknown[]): number =>
            chargeInvocation(values.map(canonicalJsonLength), {
                headroomPermille: 250,
                profile: "opencode-heuristic",
            }).chargedTokens;
        // Enabling state: the candidate grows past its window yet stays under the whole host array.
        expect(bytes(candidate)).toBeGreaterThan(bytes(window));
        expect(bytes(candidate)).toBeLessThan(bytes(host));
        const limit = charged(window);
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: [anchor] }),
            transform: (body) => ({
                base_revision: body.base_revision,
                output_revision: "summary-out",
                boundary: anchor,
                operations: [{ op: "insert", values: candidate }],
            }),
        });
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockImplementation(
            (providerID, modelID) =>
                providerID === GATED_MODEL.providerID && modelID === GATED_MODEL.modelID
                    ? limit
                    : undefined,
        );
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            const output = { messages: [...host] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies[0]?.boundary).toEqual(anchor);
            expect(output.messages).toEqual(candidate);
            const passLine = logsOf(debug, sessionId).find((line) => line.startsWith("rust pass:"));
            expect(passLine).toContain("applied=true");
            expect(passLine).toContain("admission=shrinks ");
        } finally {
            debug.mockRestore();
            limitSpy.mockRestore();
        }
    });

    it.each([
        "counted",
        "placeholder",
    ] as const)("checks the capture before reading a window changed during the %s pass", async (mode) => {
        const sessionId = `read-capture-${mode}`;
        const limit = 10_000;
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(limit);
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            const host = hostArray(sessionId, 5);
            const [first, , , answer, prompt] = host;
            if (!first || !answer || !prompt) throw new Error("fixture has no prompt or answer");
            Object.assign(first.info, { model: GATED_MODEL });
            Object.assign(prompt.info, { model: GATED_MODEL });
            Object.assign(answer.info, {
                role: "assistant",
                ...GATED_MODEL,
                time: { created: 1, completed: 2 },
                finish: "stop",
                tokens: { input: 9_500 },
            });
            const parts = prompt.parts;
            const readParts = mock(() => parts);
            const { client, bodies } = fakeDaemon({
                transform: async (body, index) => {
                    if (index === 0) return keepAll(body, null);
                    await Promise.resolve();
                    Object.defineProperty(prompt, "parts", { get: readParts, enumerable: true });
                    if (mode === "counted") return keepAll(body, null);
                    const placeholder = { parts: [{ type: "text", text: "<REDACTED:scan>" }] };
                    return keepAll(
                        body,
                        { mid: "m-2", sequence: 1 },
                        {
                            operations: [{ op: "insert", values: [placeholder] }],
                        },
                    );
                },
            });
            const waits: string[] = [];
            const transform = createRustModeTransform(
                { ...makeDeps(), onSummaryWait: (_, wait) => void waits.push(wait) },
                { moduleClient: client },
            );
            expect((await transform.run(sessionId, { messages: host.slice(0, 3) }))?.kind).toBe(
                "applied",
            );
            expect(transform.getState(sessionId).requests[0]?.window?.endId).toBe("m-2");
            const output = { messages: [...host] };
            expect(await transform.run(sessionId, output)).toEqual({
                kind: "declined",
                servedLastApplied: false,
            });
            expect(bodies).toHaveLength(2);
            expect(output.messages.at(-1)).toBe(prompt);
            expect(readParts).not.toHaveBeenCalled();
            expect(waits).toEqual([]);
            expect(
                logsOf(debug, sessionId).find(
                    (line) =>
                        line.startsWith("rust pass:") && line.includes("declined:source_changed"),
                ),
            ).toBeDefined();
        } finally {
            limitSpy.mockRestore();
            debug.mockRestore();
        }
    });

    it("does not wait on a provider count paired with a stopped turn's shorter output", async () => {
        const limit = 10_000;
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(limit);
        try {
            for (const mode of ["stopped", "matched", "raw"] as const) {
                const sessionId = `sent-window-${mode}`;
                const before = { mid: "m-0", sequence: 1 };
                const after = { mid: "m-4", sequence: 2 };
                const row = (index: number, text: string, input?: number): MessageLike => ({
                    info: {
                        id: `m-${index}`,
                        sessionID: sessionId,
                        ...(input === undefined
                            ? { role: "user", model: GATED_MODEL }
                            : {
                                  role: "assistant",
                                  ...GATED_MODEL,
                                  time: { created: 1, completed: 2 },
                                  finish: "stop",
                                  tokens: { input },
                              }),
                    },
                    parts: [{ type: "text", text }],
                });
                const first = [row(0, "begin"), row(1, "word ".repeat(1_500)), row(2, "ask")];
                const next = [...first, row(3, "answer", 9_500), row(4, "stop")];
                const inFlight = Promise.withResolvers<void>();
                const release = Promise.withResolvers<void>();
                const { client, bodies } = fakeDaemon({
                    transform: async (body, index) => {
                        if (index === 0) {
                            return keepAll(body, before, {
                                operations: [
                                    { op: "insert", values: [folded(sessionId)] },
                                    { op: "keep", source: "input", start: 1, count: 2 },
                                ],
                            });
                        }
                        if (index === 1 && mode !== "matched") {
                            inFlight.resolve();
                            await release.promise;
                            return keepAll(body, after, {
                                operations: [{ op: "insert", values: [folded(sessionId)] }],
                            });
                        }
                        throw Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
                    },
                });
                const told: string[] = [];
                const transform = createRustModeTransform(
                    {
                        ...makeDeps(),
                        onSummaryWait: (_, wait) => {
                            told.push(wait);
                            // Stop a control's wait as soon as it is observed.
                            if (wait === "absent") transform.turnOver(sessionId);
                        },
                    },
                    { moduleClient: client },
                );
                const output = { messages: [...first] };
                expect((await transform.run(sessionId, output))?.kind).toBe("applied");
                expect(output.messages).toEqual([folded(sessionId), ...first.slice(1)]);
                if (mode !== "matched") {
                    const stopped = { messages: [...next] };
                    const pending = transform.run(sessionId, stopped);
                    await inFlight.promise;
                    transform.turnOver(sessionId);
                    release.resolve();
                    // The turn is over, so its pass has no outcome, and what it applied counts all the same.
                    expect(await pending).toBeUndefined();
                    expect(stopped.messages).toEqual([folded(sessionId)]);
                    expect(transform.getState(sessionId).boundary).toEqual(after);
                    expect(
                        transform.getState(sessionId).requests.map((request) => request.newestId),
                    ).toEqual(["m-2"]);
                }
                // With the first kept output, 9,500 plus a few words fits. Its 1,500 words would
                // be counted anew against the shorter output. The controls add 750 words against
                // the matching output or make the raw transcript alone longer than the limit.
                const words = mode === "raw" ? 10_500 : mode === "matched" ? 750 : 1;
                const raw = [...next, row(5, "word ".repeat(words))];
                const final = { messages: [...raw] };
                const outcome = await transform.run(sessionId, final);
                // The wait of a control ended with its turn.
                if (mode === "stopped")
                    expect(outcome).toMatchObject({ kind: "declined", servedLastApplied: false });
                else expect(outcome).toBeUndefined();
                expect(final.messages).toEqual(raw);
                expect(bodies).toHaveLength(mode === "matched" ? 2 : 3);
                expect(bodies.at(-1)?.boundary).toEqual(mode === "matched" ? before : after);
                expect(told).toEqual(mode === "stopped" ? [] : ["absent"]);
            }
        } finally {
            limitSpy.mockRestore();
        }
    });

    it("waits for a daemon that does not answer where OpenCode's own array is longer than the model takes, but not in a subagent's session", async () => {
        const limit = 1_000;
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(limit);
        try {
            for (const [name, words, isSubagent, waits] of [
                ["long", 1_100, false, ["absent"]],
                ["fits", 900, false, []],
                ["subagent", 1_100, true, []],
            ] as const) {
                const sessionId = `absent-${name}-${Date.now()}`;
                let looks = 0;
                const { client, bodies, timeouts } = fakeDaemon({
                    pages: () => {
                        looks += 1;
                        if (looks > 1) return { anchors: [] };
                        throw Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
                    },
                });
                client.awaitsFirstStart = () => true;
                const told: string[] = [];
                const transform = createRustModeTransform(
                    {
                        ...makeDeps(),
                        isSubagentSession: () => isSubagent,
                        onSummaryWait: (_, wait) => void told.push(wait),
                    },
                    { moduleClient: client },
                );
                const host = hostArray(sessionId, 4);
                Object.assign(host[3]?.info ?? {}, { model: GATED_MODEL });
                (host[1]?.parts[0] as { text: string }).text = "word ".repeat(words);
                await onStoppedClock({ jest, spyOn }, async (advance) => {
                    let isOver = false;
                    let pauses = 0;
                    const pass = transform.run(sessionId, { messages: host }).finally(() => {
                        isOver = true;
                    });
                    for (let turn = 0; !isOver && turn < 10_000; turn += 1) {
                        if (told.length > pauses) {
                            pauses += 1;
                            advance(1_000);
                        }
                        await new Promise((resolve) => setImmediate(resolve));
                    }
                    expect(isOver).toBe(true);
                    await pass;
                });
                expect([name, told, bodies.length]).toEqual([name, [...waits], waits.length]);
                // A pass that waits has the five seconds of a call, also for a first start.
                expect(timeouts).toEqual(waits.length > 0 ? [100, 5_000] : [100]);
            }
        } finally {
            limitSpy.mockRestore();
        }
    });

    it("ends the wait for a daemon with the instance, and leaves the session's place to the next one", async () => {
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(1_000);
        try {
            const sessionId = `disposed-${Date.now()}`;
            let looks = 0;
            const { client, bodies } = fakeDaemon({
                pages: () => {
                    looks += 1;
                    throw Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
                },
            });
            const waits = Promise.withResolvers<void>();
            const lifetime = new AbortController();
            const captureAdmission = new TransformCaptureAdmission();
            const transform = createRustModeTransform(
                {
                    ...makeDeps(),
                    lifetime: lifetime.signal,
                    onSummaryWait: () => waits.resolve(),
                },
                { moduleClient: client, captureAdmission },
            );
            const host = hostArray(sessionId, 4);
            Object.assign(host[3]?.info ?? {}, { model: GATED_MODEL });
            (host[1]?.parts[0] as { text: string }).text = "word ".repeat(1_100);
            const waiting = transform.run(sessionId, { messages: host });
            await waits.promise;
            expect(captureAdmission.activePasses).toBe(1);
            const disposedAt = performance.now();
            lifetime.abort();
            expect(await waiting).toBeUndefined();
            // Well ahead of the end of the pause, which is a second.
            expect(performance.now() - disposedAt).toBeLessThan(500);
            expect(captureAdmission.activePasses).toBe(0);
            expect([looks, bodies.length]).toEqual([1, 0]);
        } finally {
            limitSpy.mockRestore();
        }
    });

    it("serves raw against a mismatched basis anchor or a changed terminal message", async () => {
        const moved = `fail-open-moved-${Date.now()}`;
        const movedDaemon = failAfterFold(moved, { mid: "m-3", sequence: 6 });
        const movedTransform = createRustModeTransform(makeDeps(), {
            moduleClient: movedDaemon.client,
        });
        await movedTransform.run(moved, { messages: hostArray(moved, 5) });
        const movedHost = hostArray(moved, 7);
        const movedOutput = { messages: [...movedHost] as unknown[] };
        await movedTransform.run(moved, movedOutput);
        // Enabling state: the failed pass declared an anchor other than the retained basis.
        expect(movedDaemon.bodies[1]?.boundary).toEqual({ mid: "m-3", sequence: 6 });
        expect(movedOutput.messages).toEqual(movedHost);

        const edited = `fail-open-terminal-${Date.now()}`;
        const editedDaemon = failAfterFold(edited, { mid: "m-2", sequence: 5 });
        const editedTransform = createRustModeTransform(makeDeps(), {
            moduleClient: editedDaemon.client,
        });
        await editedTransform.run(edited, { messages: hostArray(edited, 5) });
        const editedHost = hostArray(edited, 7);
        (editedHost[4]?.parts[0] as { text: string }).text = "terminal edited in place";
        const editedOutput = { messages: [...editedHost] as unknown[] };
        await editedTransform.run(edited, editedOutput);
        expect(editedDaemon.bodies[1]?.boundary).toEqual({ mid: "m-2", sequence: 5 });
        expect(editedOutput.messages).toEqual(editedHost);
    });
});

describe("a host longer than the window cap by fold authority", () => {
    const deps = (compactionOff: boolean): RustModeTransformDeps => ({
        ...makeDeps(),
        compactionOff,
        reduceOff: compactionOff,
    });
    const synthetic = (sessionId: string, id: string): MessageLike => ({
        info: { id: `eidnara-${id}`, role: "user", sessionID: sessionId },
        parts: [{ type: "text", text: id }],
    });
    const additive = (sessionId: string, body: Body, m0 = "m0"): Body => ({
        base_revision: body.base_revision,
        output_revision: `additive-${String(body.base_revision)}`,
        boundary: null,
        operations: [
            { op: "insert", values: [synthetic(sessionId, m0), synthetic(sessionId, "m1")] },
            {
                op: "keep",
                source: "input",
                start: 0,
                count: (body.native_messages as unknown[]).length,
            },
        ],
    });
    const CAP_BLOCKS = 2 * HALF_CAP_BLOCKS;
    const beyondCap = (sessionId: string) => hostArray(sessionId, CAP_BLOCKS + 1);
    const nativeAuthority = {
        fired: false,
        state: "disabled",
        reason: "native_authority; fold authority pending eidnara: another binding is open on this session",
        no_fire: "native_authority",
    };

    it("publishes the whole array where the daemon serves its window under native authority, and submits it whole next", async () => {
        const sessionId = `pending-native-${Date.now()}`;
        const { client, bodies } = fakeDaemon({
            transform: (body) => ({
                ...additive(sessionId, body),
                history_summarizer: nativeAuthority,
            }),
        });
        const transform = createRustModeTransform(deps(false), { moduleClient: client });
        for (const [count, submitted] of [
            [CAP_BLOCKS + 1, CAP_BLOCKS],
            [CAP_BLOCKS + 3, CAP_BLOCKS + 3],
        ] as const) {
            const host = hostArray(sessionId, count);
            const output = { messages: [...host] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies.at(-1)?.native_messages).toEqual(host.slice(0, submitted));
            expect(bodies.at(-1)?.suffix_follows).toBe(submitted < count ? true : undefined);
            expect(output.messages).toHaveLength(count + 2);
            for (const [index, member] of host.entries())
                expect(output.messages[index + 2]).toBe(member);
        }
    });

    const longTurn = (sessionId: string) => {
        const answers = Array.from({ length: 40 }, (_, index) => ({
            info: { id: `a-${index}`, role: "assistant", sessionID: sessionId },
            parts: [{ type: "text", text: `step ${index}` }],
        }));
        const goOn = {
            info: {
                id: "go-on",
                role: "user",
                sessionID: sessionId,
                model: { providerID: "eidnara-test", modelID: "long-turn" },
            },
            parts: [{ type: "text", text: "Continue", synthetic: true }],
        };
        return { goOn, messages: [...beyondCap(sessionId), goOn, ...answers] };
    };

    it("takes the newest message of the user for the turn, however many rows stand behind it and the window", async () => {
        const sessionId = `long-turn-${Date.now()}`;
        const { client, bodies } = fakeDaemon({});
        const transform = createRustModeTransform(deps(false), { moduleClient: client });
        await transform.run(sessionId, longTurn(sessionId));
        expect(bodies[0]?.suffix_follows).toBe(true);
        expect(transform.getState(sessionId).syntheticTurnCount).toBe(1);
    });

    it.each([
        "parts",
        "model",
    ] as const)("declines an unreadable distant prompt before reading its %s", async (field) => {
        const sessionId = `unreadable-long-turn-${field}`;
        const { client, bodies } = fakeDaemon({});
        const transform = createRustModeTransform(deps(false), { moduleClient: client });
        const { goOn, messages } = longTurn(sessionId);
        const value = field === "parts" ? goOn.parts : goOn.info.model;
        const getter = mock(() => value);
        Object.defineProperty(field === "parts" ? goOn : goOn.info, field, {
            get: getter,
            enumerable: true,
        });
        const limit = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(
            field === "parts" ? undefined : 20_000,
        );
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            const outcome = await transform.run(sessionId, { messages });
            expect(getter).not.toHaveBeenCalled();
            expect(outcome).toEqual({ kind: "declined", servedLastApplied: false });
            expect(bodies).toEqual([]);
            expect(messages[CAP_BLOCKS + 1]).toBe(goOn);
            expect(transform.getState(sessionId).syntheticTurnCount).toBe(0);
            const passLine = logsOf(debug, sessionId).find((line) => line.startsWith("rust pass:"));
            expect(passLine).toContain("decision=declined:unsupported_source");
        } finally {
            debug.mockRestore();
            limit.mockRestore();
        }
    });

    it("sends no boundary again behind a lost answer while other sessions leave a distant prompt no room", async () => {
        const sessionId = `crowded-long-turn-${Date.now()}`;
        const { client, bodies, cursors } = fakeDaemon({
            transform: (body, index) => {
                if (index === 0) throw new Error("the connection is lost");
                return keepAll(body, null);
            },
        });
        const captureAdmission = new TransformCaptureAdmission();
        const transform = createRustModeTransform(deps(false), {
            moduleClient: client,
            captureAdmission,
        });
        const { goOn, messages } = longTurn(sessionId);
        goOn.parts[0]!.text = "word ".repeat(1_000_000);
        const send = () => transform.run(sessionId, { messages: [...messages] });
        expect((await send())?.kind).toBe("declined");

        const other = captureAdmission.admit("other");
        if (!("lease" in other)) throw new Error("admission declined");
        other.lease.reserve(captureAdmission.remainingBytes - 4_000_000);
        expect((await send())?.kind).toBe("declined");
        expect(bodies).toHaveLength(1);
        other.lease.release();

        expect((await send())?.kind).toBe("applied");
        expect(bodies.map((body) => body.boundary)).toEqual([null, null]);
        expect(cursors).toHaveLength(1);
    });

    for (const [when, learned, first] of [
        ["ahead of the window of its first pass", "in preflight", CAP_BLOCKS + 1],
        ["behind a window that ended at the cap", "later", CAP_BLOCKS],
    ] as const) {
        it(`submits a subagent's array to its newest message, since no fold moves its window on: known ${when}`, async () => {
            const sessionId = `subagent-${learned}-${Date.now()}`;
            const { client, bodies } = fakeDaemon({});
            let isSubagent = false;
            const transform = createRustModeTransform(
                {
                    ...deps(false),
                    client: {
                        app: { agents: async () => ({ data: [] }) },
                        session: {
                            // The read of the directory brings the parent with it.
                            get: async () => {
                                isSubagent = learned === "in preflight";
                                return { data: { directory: "/tmp/project" } };
                            },
                        },
                    } as never,
                    isSubagentSession: () => isSubagent,
                },
                { moduleClient: client },
            );
            const host = beyondCap(sessionId);
            await transform.run(sessionId, { messages: [...host] });
            expect(bodies[0]?.native_messages).toEqual(host.slice(0, first));
            expect(bodies[0]?.suffix_follows).toBe(first < host.length ? true : undefined);

            isSubagent = true;
            host.push(
                {
                    info: { id: "m-tool", role: "assistant", sessionID: sessionId },
                    parts: [
                        {
                            type: "tool",
                            tool: "read",
                            callID: "call-1",
                            state: {
                                status: "completed",
                                input: {},
                                output: "read behind the cap",
                            },
                        },
                    ],
                },
                message(sessionId, "m-newest"),
            );
            await transform.run(sessionId, { messages: [...host] });
            expect(bodies).toHaveLength(2);
            expect(bodies[1]?.native_messages).toEqual(host);
            expect(bodies[1]).not.toHaveProperty("suffix_follows");
        });
    }

    // The next pass asks once more by the count, but where a wait for the same prompt was in vain.
    for (const [when, learned, asks] of [
        ["behind the first answer", "answer", 2],
        ["while it waits for a run", "wait", 1],
    ] as const) {
        it(`gives up a pass whose session is known as a subagent's ${when}, and says so of the whole array next`, async () => {
            const trusted = spyOn(eventResolvers, "resolveTrustedContextLimit");
            trusted.mockReturnValue(100_000);
            const geometry = spyOn(eventResolvers, "resolveContextWindowGeometry");
            geometry.mockReturnValue(undefined);
            const sessionId = `subagent-retry-${learned}-${Date.now()}`;
            let isSubagent = false;
            const { client, bodies } = fakeDaemon({
                transform: (body, index) => {
                    if (learned === "answer") isSubagent = true;
                    const waits = learned === "wait" && index === 0;
                    return keepAll(
                        body,
                        null,
                        waits ? { history_summarizer: { fired: false, no_fire: "busy" } } : {},
                    );
                },
                status: () => {
                    isSubagent = true;
                    return { ok: true, history_summarizer: { run_alive: false } };
                },
            });
            const transform = createRustModeTransform(
                {
                    ...deps(false),
                    isSubagentSession: () => isSubagent,
                    terse_text_compressionTextCompression: { enabled: true, minChars: 500 },
                },
                { moduleClient: client },
            );
            const model = { providerID: "eidnara-test", modelID: "model-a" };
            const host = beyondCap(sessionId);
            const answer = {
                ...model,
                time: { created: 1, completed: 2 },
                finish: "stop",
                tokens: { input: 99_900 },
            };
            Object.assign(host.at(-3)?.info ?? {}, { role: "assistant", ...answer });
            Object.assign(host.at(-1)?.info ?? {}, { model });
            host.at(-1)?.parts.push({ type: "text", text: "x y ".repeat(875) });
            const output = { messages: [...host] as unknown[] };
            const sent: number[] = [];
            try {
                for (const kind of ["declined", "applied"]) {
                    expect((await transform.run(sessionId, output))?.kind).toBe(kind);
                    expect(output.messages).toEqual(host);
                    sent.push(bodies.length);
                }
            } finally {
                trusted.mockRestore();
                geometry.mockRestore();
            }

            expect(sent).toEqual([1, 1 + asks]);
            const [first, ...later] = bodies as [Body, ...Body[]];
            expect(first).toMatchObject({
                suffix_follows: true,
                is_subagent: false,
                terse_text_compression_enabled: true,
            });
            expect(first.native_messages).toEqual(host.slice(0, CAP_BLOCKS));
            for (const body of later) {
                expect(body).toMatchObject({
                    is_subagent: true,
                    terse_text_compression_enabled: false,
                });
                expect(body).not.toHaveProperty("suffix_follows");
                expect(body.native_messages).toEqual(host);
            }
            const usage = later[1]?.usage as Record<string, number> | undefined;
            if (asks === 2) expect(usage?.current_total_input_tokens).toBeGreaterThan(100_000);
        });
    }

    it.each([
        ["the newest row", "last", 0],
        ["a row behind the window, with the answers of a sub-task since", "behind", 0],
        ["a row ahead of the window", "ahead", 1],
        ["the first of the slots that are read from the end", "farthest", 0],
        ["no row, where it stands one slot further from the end", "beyond", 0],
    ] as const)("names the model of the user row that asks: %s", async (_, place, first) => {
        const sessionId = `asking-model-${place}-${Date.now()}`;
        // More rows follow the window than are read ahead of it, and more than its pass reads whole.
        const isLong = place === "farthest" || place === "beyond";
        const host = hostArray(sessionId, CAP_BLOCKS + (isLong ? 4200 : 71));
        const asks = {
            last: host.length - 1,
            behind: CAP_BLOCKS + 1,
            ahead: 0,
            farthest: host.length - 4096,
            beyond: host.length - 4097,
        }[place];
        host.forEach(({ info }, index) => {
            const model = (modelID: string) => ({ providerID: "eidnara-test", modelID });
            Object.assign(info, { time: { created: index + 1 } });
            if (index === asks) Object.assign(info, { model: model("asked") });
            else if (index > asks) Object.assign(info, { role: "assistant", ...model("sub-task") });
            else Object.assign(info, { model: model("older") });
        });
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: first > 0 ? [{ mid: `m-${first}`, sequence: 1 }] : [] }),
        });
        const transform = createRustModeTransform(deps(false), { moduleClient: client });
        await transform.run(sessionId, { messages: [...host] });
        expect((bodies[0]?.native_messages as unknown[])[0]).toEqual(host[first]);
        expect(bodies[0]).toMatchObject({
            suffix_follows: true,
            model_key: `eidnara-test/${place === "beyond" ? "sub-task" : "asked"}`,
        });
    });

    it("ends its window at the cap again once the daemon no longer reports native authority", async () => {
        const sessionId = `authority-settled-${Date.now()}`;
        const { client, bodies } = fakeDaemon({
            transform: (body, index) =>
                index === 0
                    ? { ...additive(sessionId, body), history_summarizer: nativeAuthority }
                    : {
                          ...keepAll(body, null),
                          history_summarizer: {
                              fired: false,
                              state: "idle",
                              no_fire: "below_threshold",
                          },
                      },
        });
        const transform = createRustModeTransform(deps(false), { moduleClient: client });
        await transform.run(sessionId, { messages: beyondCap(sessionId) });
        const whole = hostArray(sessionId, CAP_BLOCKS + 2);
        await transform.run(sessionId, { messages: [...whole] });
        const grown = hostArray(sessionId, CAP_BLOCKS + 3);
        await transform.run(sessionId, { messages: [...grown] });

        expect(bodies[1]?.native_messages).toEqual(whole);
        expect(bodies[2]?.native_messages).toEqual(grown.slice(0, CAP_BLOCKS));
    });

    it("submits and publishes the whole array past the cap under native authority", async () => {
        const sessionId = `native-whole-${Date.now()}`;
        const { client, bodies } = fakeDaemon({
            transform: (body) => ({
                ...additive(sessionId, body),
                history_summarizer: nativeAuthority,
            }),
        });
        const transform = createRustModeTransform(deps(true), { moduleClient: client });
        const host = beyondCap(sessionId);
        const output = { messages: [...host] as unknown[] };

        await transform.run(sessionId, output);

        expect(bodies[0]?.boundary).toBeNull();
        expect(bodies[0]?.native_messages).toEqual(host);
        expect(output.messages).toHaveLength(host.length + 2);
        for (const [index, member] of host.entries())
            expect(output.messages[index + 2]).toBe(member);

        const grown = hostArray(sessionId, CAP_BLOCKS + 3);
        const again = { messages: [...grown] as unknown[] };
        await transform.run(sessionId, again);
        expect(bodies[1]?.native_messages).toEqual(grown);
        expect(again.messages.slice(2)).toEqual(grown);
    });

    it("sends the array from its first message to the cap while Eidnara folds, and publishes the rest behind it", async () => {
        const sessionId = `folding-front-${Date.now()}`;
        const { client, bodies } = fakeDaemon({});
        const transform = createRustModeTransform(deps(false), { moduleClient: client });
        for (const count of [CAP_BLOCKS + 1, CAP_BLOCKS + 3]) {
            const host = hostArray(sessionId, count);
            const output = { messages: [...host] as unknown[] };
            await transform.run(sessionId, output);
            expect(bodies.at(-1)?.native_messages).toEqual(host.slice(0, CAP_BLOCKS));
            expect(output.messages.slice(-(count - CAP_BLOCKS))).toEqual(host.slice(CAP_BLOCKS));
        }
    });

    it("declines a candidate over the invocation budget and leaves the host array unchanged", async () => {
        const sessionId = `native-invocation-${Date.now()}`;
        const model = { providerID: "eidnara-test", modelID: "native-window" };
        const host = beyondCap(sessionId);
        for (const member of host) (member.info as Record<string, unknown>).model = model;
        const limit = chargeInvocation(host.map(canonicalJsonLength), {
            headroomPermille: 250,
            profile: "opencode-heuristic",
        }).chargedTokens;
        const oversizedM0 = "m".repeat(400_000);
        const { client, bodies } = fakeDaemon({
            transform: (body) => additive(sessionId, body, oversizedM0),
        });
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit").mockImplementation(
            (providerID, modelID) =>
                providerID === model.providerID && modelID === model.modelID ? limit : undefined,
        );
        const debug = spyOn(logger.sessionLog, "debug");
        try {
            const transform = createRustModeTransform(deps(true), { moduleClient: client });
            const output = { messages: [...host] as unknown[] };
            await transform.run(sessionId, output);

            expect(bodies[0]?.native_messages).toEqual(host);
            expect(output.messages).toHaveLength(host.length);
            for (const [index, member] of host.entries())
                expect(output.messages[index]).toBe(member);
            const passLine = logsOf(debug, sessionId).find((line) => line.startsWith("rust pass:"));
            expect(passLine).toContain("decision=declined:invocation_budget");
        } finally {
            debug.mockRestore();
            limitSpy.mockRestore();
        }
    });

    it("publishes the retained output and the new tail when a later native pass declines", async () => {
        const sessionId = `native-fail-open-${Date.now()}`;
        const { client, bodies } = fakeDaemon({
            transform: (body, index) => {
                if (index > 0)
                    throw Object.assign(new Error("transform queue is full"), {
                        code: "queue_full",
                    });
                return additive(sessionId, body);
            },
        });
        const transform = createRustModeTransform(deps(true), { moduleClient: client });
        const host = beyondCap(sessionId);
        await transform.run(sessionId, { messages: [...host] });

        const grown = hostArray(sessionId, CAP_BLOCKS + 3);
        const output = { messages: [...grown] as unknown[] };
        await transform.run(sessionId, output);

        expect(bodies).toHaveLength(2);
        expect(bodies[1]?.native_messages).toEqual(grown);
        expect(output.messages.slice(0, 2)).toEqual([
            synthetic(sessionId, "m0"),
            synthetic(sessionId, "m1"),
        ]);
        expect(output.messages.slice(2)).toEqual(grown);
    });

    describe("small additions over the limit", () => {
        const model = { providerID: "eidnara-test", modelID: "long-window" };
        const FRONT = "m".repeat(10_000);
        let limit: ReturnType<typeof spyOn>;
        let info: ReturnType<typeof spyOn>;
        beforeEach(() => {
            limit = spyOn(eventResolvers, "resolveTrustedContextLimit").mockReturnValue(50_000);
            info = spyOn(logger.sessionLog, "info");
        });
        afterEach(() => {
            limit.mockRestore();
            info.mockRestore();
        });

        const text = (bytes: number) => [{ type: "text", text: "x".repeat(bytes) }];
        const row = (id: string, role: string, parts: unknown[]): MessageLike => ({
            info: { id, role, sessionID: "ses", model } as MessageLike["info"],
            parts,
        });
        /** Four answers, each charged about 14,000 tokens. */
        const LONG = [0, 1, 2, 3].map((index) => row(`a-${index}`, "assistant", text(40_000)));
        const OVER = [row("ask", "user", text(1_000)), ...LONG];
        const FITS = OVER.slice(0, 2);
        /** The same rows as OpenCode gives them behind a compaction of its own. */
        const compacted = (rows: MessageLike[]) => [
            row("cut", "user", [{ type: "compaction", auto: true }]),
            row("summary", "assistant", text(100)),
            ...rows,
        ];

        /** `reply` adds to the daemon's answer to pass `index`, or throws in its place. */
        function session(
            args: { off?: boolean; front?: string; reply?: (index: number) => Body } = {},
        ) {
            let output: { messages: unknown[] } = { messages: [] };
            let locked = false;
            const { client } = fakeDaemon({
                transform: (body, index) => {
                    // The host can lock its array while a request is under way.
                    if (locked) Object.freeze(output.messages);
                    return {
                        ...additive("ses", body, args.front ?? FRONT),
                        ...args.reply?.(index),
                    };
                },
            });
            const methods: string[] = [];
            const transform = createRustModeTransform(deps(args.off ?? true), {
                moduleClient: {
                    call: (call) => {
                        methods.push(call.method);
                        return client.call(call);
                    },
                },
            });
            const outcomes: unknown[] = [];
            /** Whether the request goes out with the block. */
            const serve = async (rows: MessageLike[], lock = false): Promise<boolean> => {
                output = { messages: [...rows] };
                locked = lock;
                outcomes.push(await transform.run("ses", output));
                return output.messages[0] !== rows[0];
            };
            return {
                serve,
                outcomes,
                methods,
                unanswered: () => transform.settle("ses", false),
                ends: (answered: boolean, rowId: string) =>
                    transform.settle("ses", answered, rowId),
            };
        }

        const image = `data:image/png;base64,${"A".repeat(200_000)}`;
        for (const [name, latest, grows] of [
            ["70,000 bytes of text", [row("u", "user", text(70_000))], true],
            ["more text than that", [row("u", "user", text(70_001))], false],
            [
                "an image of 200 KB",
                [row("u", "user", [...text(9), { type: "file", mime: "image/png", url: image }])],
                true,
            ],
            [
                "two messages that hold more together",
                [row("u", "user", text(40_000)), row("v", "user", text(30_001))],
                false,
            ],
            [
                "a short message after a longer one that was answered",
                [
                    row("u", "user", text(70_001)),
                    row("a", "assistant", text(2)),
                    row("v", "user", text(9)),
                ],
                true,
            ],
            [
                "more text than that and has come to its tool calls",
                [row("u", "user", text(70_001)), row("a", "assistant", text(2))],
                false,
            ],
            [
                "more text than that and that OpenCode carries on with a row of its own",
                [
                    row("u", "user", text(70_001)),
                    row("a", "assistant", text(2)),
                    row("v", "user", [{ type: "text", text: "Continue", synthetic: true }]),
                ],
                false,
            ],
            [
                "nothing the user wrote",
                [row("v", "user", [{ type: "text", text: "Continue", synthetic: true }])],
                false,
            ],
        ] as const) {
            it(`${grows ? "go" : "do not go"} into a turn that begins with ${name}`, async () => {
                expect(await session().serve([...LONG, ...latest])).toBe(grows);
            });
        }

        for (const [bytes, grows] of [
            [1_000, true],
            [70_001, false],
        ] as const) {
            it(`count the ${bytes} bytes the user sent where the window begins behind them`, async () => {
                const head = [row("ask", "user", text(bytes)), row("a", "assistant", text(2))];
                const { serve } = session({
                    off: false,
                    front: "m".repeat(bytes + 10_000),
                    reply: (index) =>
                        index === 0
                            ? {
                                  boundary: { mid: "a", sequence: 1 },
                                  operations: [{ op: "keep", source: "input", start: 0, count: 2 }],
                              }
                            : {},
                });
                await serve(head);
                expect(await serve([...head, ...LONG])).toBe(grows);
            });
        }

        for (const name of ["text", "parts"] as const) {
            it(`stay out where the ${name} of the message ahead of the window cannot be read`, async () => {
                const read = mock();
                // An older message that is short is not to stand in for the one that is not read.
                const older = [row("old", "user", text(9)), row("b", "assistant", text(2))];
                const plain = row("ask", "user", text(9));
                const hidden = row("ask", "user", text(9));
                const holder = name === "parts" ? hidden : (hidden.parts[0] as object);
                Object.defineProperty(holder, name, { get: read });
                const answer = row("a", "assistant", text(2));
                const { serve } = session({
                    off: false,
                    reply: (index) =>
                        index === 0
                            ? {
                                  boundary: { mid: "a", sequence: 1 },
                                  operations: [{ op: "keep", source: "input", start: 0, count: 4 }],
                              }
                            : { boundary: { mid: "a", sequence: 1 } },
                });
                await serve([...older, plain, answer]);
                expect(await serve([...older, hidden, answer, ...LONG])).toBe(false);
                expect(await serve([...older, plain, answer, ...LONG])).toBe(true);
                expect(read).not.toHaveBeenCalled();
            });
        }

        const goesOn = row("go-on", "user", [{ type: "text", text: "Continue", synthetic: true }]);
        for (const [name, last, grows] of [
            ["no message of the user", goesOn, false],
            ["a short one", row("go-on", "user", text(9)), true],
        ] as const) {
            it(`${grows ? "go" : "do not go"} into a run behind a compaction with ${name} left in it`, async () => {
                expect(await session().serve(compacted([...LONG, last]))).toBe(grows);
            });
        }

        it("count what OpenCode adds to a message of the user, and not what it leaves out of the request", async () => {
            const beside = (mark: object) =>
                row("u", "user", [...text(9), { ...text(70_001)[0], ...mark }]);
            expect(await session().serve([...LONG, beside({ ignored: true })])).toBe(true);
            expect(await session().serve([...LONG, beside({ synthetic: true })])).toBe(false);
        });

        it("stay out after a request that was not answered until one fits behind another fold", async () => {
            const boundary = { mid: "a-0", sequence: 1 };
            const { serve, unanswered } = session({
                off: false,
                reply: (index) => (index < 4 ? {} : { boundary }),
            });
            expect(await serve(OVER)).toBe(true);
            unanswered();
            expect(await serve(OVER)).toBe(false);
            // A request that fits behind the same history shows no new room.
            expect(await serve(FITS)).toBe(true);
            expect(await serve(OVER)).toBe(false);
            // Behind the fold the first request is still over the limit.
            expect(await serve(OVER)).toBe(false);
            expect(await serve(FITS)).toBe(true);
            expect(await serve(OVER)).toBe(true);
            expect(logsOf(info, "ses")).toEqual([
                "additions over the limit are held back: a request that had one was not answered",
                "additions over the limit are allowed again: a request fitted behind another fold or compaction",
            ]);
        });

        it("ask where a request that fits stands now, and not what an earlier one stood behind", async () => {
            const { serve, unanswered } = session();
            expect(await serve(OVER)).toBe(true);
            unanswered();
            expect(await serve(compacted(OVER))).toBe(false);
            // Back ahead of the compaction, as after a revert.
            expect(await serve(FITS)).toBe(true);
            expect(await serve(OVER)).toBe(false);
            expect(await serve(compacted(FITS))).toBe(true);
            expect(await serve(compacted(OVER))).toBe(true);
        });

        const nameless = {
            info: { role: "user", sessionID: "ses", model } as MessageLike["info"],
            parts: text(9),
        };
        it("do not go behind a newest message that has no id", async () => {
            expect(await session().serve([...LONG, nameless])).toBe(false);
        });

        it("stay out where a request that fits begins with a message that has no id", async () => {
            const { serve, unanswered } = session({
                off: false,
                reply: () => ({ boundary: { mid: "a-0", sequence: 1 } }),
            });
            expect(await serve(OVER)).toBe(true);
            unanswered();
            expect(await serve([nameless, ...LONG.slice(0, 1)])).toBe(true);
            expect(await serve(OVER)).toBe(false);
            expect(await serve(compacted(LONG.slice(0, 1)))).toBe(true);
            expect(await serve(OVER)).toBe(true);
        });

        it("know the answer's row where a client gave the user's message a later id", async () => {
            const { serve, ends } = session();
            const asked = [...LONG, row("z-ask", "user", text(9))];
            expect(await serve(asked)).toBe(true);
            ends(true, "b-answer");
            expect(await serve(asked)).toBe(true);
            ends(false, "b-later");
            expect(await serve(asked)).toBe(false);
        });

        it("take nothing from a request that was judged and then not published", async () => {
            const { serve, unanswered } = session();
            expect(await serve(OVER, true)).toBe(false);
            unanswered();
            expect(await serve(OVER)).toBe(true);
            unanswered();
            expect(await serve(compacted(FITS), true)).toBe(false);
            expect(await serve(compacted(OVER))).toBe(false);
            expect(await serve(compacted(FITS))).toBe(true);
            expect(await serve(compacted(OVER))).toBe(true);
        });

        it("are judged on the retained output too, which says so when it is too large", async () => {
            const { serve, unanswered, outcomes } = session({
                reply: (index) => {
                    if (index > 0)
                        throw new Error("request deadline expired after a possible send");
                    return {};
                },
            });
            expect(await serve(FITS)).toBe(true);
            expect(await serve(OVER)).toBe(true);
            unanswered();
            expect(await serve([...OVER, row("next", "user", text(9))])).toBe(false);
            expect(outcomes.slice(1)).toEqual([
                { kind: "declined", servedLastApplied: true },
                { kind: "declined", servedLastApplied: false, overLimit: expect.anything() },
            ]);
        });

        it("wait one request where a note is to be delivered", async () => {
            const { serve, outcomes, methods } = session({
                reply: (index) =>
                    index === 0 ? { note_deliveries: [{ transform_pass_id: "pass-1" }] } : {},
            });
            expect(await serve(OVER)).toBe(false);
            expect(outcomes).toEqual([{ kind: "declined", servedLastApplied: false }]);
            expect(methods.slice(-2)).toEqual(["transform", "transform.nack"]);
            expect(await serve(OVER)).toBe(true);
        });
    });

    it("sends the same pass fields under either authority", async () => {
        const sent: Body[] = [];
        for (const compactionOff of [false, true]) {
            const sessionId = `authority-fields-${compactionOff}-${Date.now()}`;
            const { client, bodies } = fakeDaemon({});
            const transform = createRustModeTransform(deps(compactionOff), {
                moduleClient: client,
            });
            await transform.run(sessionId, { messages: beyondCap(sessionId) });
            sent.push(bodies[0] ?? {});
        }
        // Capability fields follow the adapter's registration rules for each mode.
        const perSession = new Set([
            "session_id",
            "base_revision",
            "native_messages",
            "request_observed_at_ms",
            "tool_present",
            "todo_tool_present",
        ]);
        const shared = (body: Body) =>
            Object.fromEntries(Object.entries(body).filter(([key]) => !perSession.has(key)));
        // Only where Eidnara folds does the window end at the cap, and the request says so.
        const { suffix_follows: follows, ...folding } = sent[0] ?? {};
        expect(follows).toBe(true);
        expect(Object.keys(sent[1] ?? {}).sort()).toEqual(Object.keys(folding).sort());
        expect(shared(sent[1] ?? {})).toEqual(shared(folding));
    });
});

describe("first-user tool policy", () => {
    const dataHomes: string[] = [];
    const originalDataHome = process.env.XDG_DATA_HOME;
    afterEach(() => {
        closeReadOnlySessionDb();
        for (const home of dataHomes.splice(0)) rmSync(home, { recursive: true, force: true });
        process.env.XDG_DATA_HOME = originalDataHome;
    });

    /** An OpenCode database whose earliest user row carries `tools`, or no row when absent. */
    function installDb(sessionId: string, tools?: Record<string, boolean>): void {
        const home = mkdtempSync(join(tmpdir(), "window-first-user-"));
        dataHomes.push(home);
        const path = join(home, "opencode", "opencode.db");
        mkdirSync(dirname(path), { recursive: true });
        const db = new Database(path);
        db.exec(
            "CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, time_created INTEGER NOT NULL, time_updated INTEGER NOT NULL, data TEXT NOT NULL)",
        );
        if (tools)
            db.prepare("INSERT INTO message VALUES (?, ?, 1, 1, ?)").run(
                "m-0",
                sessionId,
                JSON.stringify({ id: "m-0", role: "user", tools }),
            );
        closeQuietly(db);
        process.env.XDG_DATA_HOME = home;
    }

    /** A cold pass whose window starts past the session's first user message. */
    async function toolPresent(sessionId: string, windowTools: Record<string, boolean>) {
        const host = hostArray(sessionId, 6);
        (host[3]?.info as { tools?: Record<string, boolean> }).tools = windowTools;
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: [{ mid: "m-3", sequence: 2 }] }),
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        await transform.run(sessionId, { messages: host });
        expect(bodies[0]?.boundary).toEqual({ mid: "m-3", sequence: 2 });
        return [bodies[0]?.tool_present, bodies[0]?.todo_tool_present];
    }

    it("takes the verdict from the earliest user row in both signal directions", async () => {
        const denied = `first-user-deny-${Date.now()}`;
        installDb(denied, { eidnara_reduce: false, todowrite: false });
        expect(await toolPresent(denied, { eidnara_reduce: true, todowrite: true })).toEqual([
            false,
            false,
        ]);
        const allowed = `first-user-allow-${Date.now()}`;
        installDb(allowed, {});
        expect(await toolPresent(allowed, { eidnara_reduce: false, todowrite: false })).toEqual([
            true,
            true,
        ]);
    });

    it("freezes fail-open without a database and stays fail-closed for an unpersisted session", async () => {
        const home = mkdtempSync(join(tmpdir(), "window-no-db-"));
        dataHomes.push(home);
        process.env.XDG_DATA_HOME = home;
        const missing = `first-user-no-db-${Date.now()}`;
        expect(await toolPresent(missing, { eidnara_reduce: false })).toEqual([true, true]);
        const unpersisted = `first-user-no-row-${Date.now()}`;
        installDb(unpersisted);
        expect(await toolPresent(unpersisted, { eidnara_reduce: true })).toEqual([false, false]);
    });

    /** `todo_tool_present` for a pass over a user turn run by `plan`, whose agent config denies todowrite. */
    async function todoPresentUnderPlan(
        sessionId: string,
        anchor: Anchor | null,
        assistant: Record<string, unknown>,
    ) {
        installDb(sessionId, {});
        const host: MessageLike[] = [
            { info: { id: "m-0", role: "user", sessionID: sessionId, agent: "plan" }, parts: [] },
            ...Array.from({ length: 5 }, (_, index) => ({
                info: {
                    id: `m-${index + 1}`,
                    role: "assistant",
                    sessionID: sessionId,
                    ...assistant,
                },
                parts: [{ type: "text", text: `step ${index + 1}` }],
            })),
        ];
        const deps = makeDeps();
        deps.client = {
            app: {
                agents: async () => ({
                    data: [
                        {
                            name: "plan",
                            permission: [{ permission: "todowrite", pattern: "*", action: "deny" }],
                        },
                    ],
                }),
            },
            session: { get: async () => ({ data: { directory: "/tmp/project" } }) },
        } as never;
        const { client, bodies } = fakeDaemon({
            pages: () => ({ anchors: anchor ? [anchor] : [] }),
        });
        await createRustModeTransform(deps, { moduleClient: client }).run(sessionId, {
            messages: host,
        });
        expect(bodies[0]?.boundary).toEqual(anchor);
        return bodies[0]?.todo_tool_present;
    }

    it("keeps the agent's todowrite deny for a window that starts after the newest user message", async () => {
        const stamp = Date.now();
        // Control: the whole array holds the user message that names `plan`.
        expect(await todoPresentUnderPlan(`agent-whole-${stamp}`, null, { mode: "plan" })).toBe(
            false,
        );
        const past = { mid: "m-3", sequence: 4 };
        // The window holds only assistant messages, which OpenCode stamps with the agent's name.
        expect(await todoPresentUnderPlan(`agent-mode-${stamp}`, past, { mode: "plan" })).toBe(
            false,
        );
        expect(await todoPresentUnderPlan(`agent-field-${stamp}`, past, { agent: "plan" })).toBe(
            false,
        );
        // No message in the window names an agent, so the permission evidence is missing.
        expect(await todoPresentUnderPlan(`agent-none-${stamp}`, past, {})).toBe(false);
    });
});

describe("window-scoped fail-open behind a refusal that stays", () => {
    const GATED_MODEL = { providerID: "eidnara-test", modelID: "gated-window" };

    it("judges the last applied output without the memory block at the size of the whole one", async () => {
        const sessionId = `fail-open-budget-cut-${Date.now()}`;
        const anchor = { mid: "m-2", sequence: 5 };
        const gated = (count: number): MessageLike[] =>
            hostArray(sessionId, count).map((member) => {
                (member.info as Record<string, unknown>).model = GATED_MODEL;
                return member;
            });
        const ahead = (text: string, id = "eidnara_m0") => ({
            info: { id, role: "user" },
            parts: [{ type: "text", text }],
        });
        const history = `<session-history>\n${"x".repeat(4_000)}\n</session-history>`;
        const whole = ahead(
            `${history}\n\n<project-memory>\n${"y".repeat(200)}\n</project-memory>`,
        );
        const charged = (values: readonly unknown[]): number =>
            chargeInvocation(values.map(canonicalJsonLength), {
                headroomPermille: 250,
                profile: "opencode-heuristic",
            }).chargedTokens;
        const grown = gated(8);
        // The id of what the cut message shows, as long as each id of the daemon's.
        const shown = JSON.stringify(["user", [{ text: history, type: "text" }]]);
        const digest = createHash("sha256").update(shown).digest("hex").slice(0, 24);
        const cut = [ahead(history, `eidnara_${digest}`), ...grown.slice(5)];
        // Enabling state: the retained form alone is under each limit, and its block puts it over one with what follows.
        expect(charged([whole])).toBeLessThan(charged(cut));
        expect(charged(cut)).toBeLessThan(charged([whole, ...grown.slice(5)]));
        const { client } = fakeDaemon({
            pages: () => ({ anchors: [anchor] }),
            transform: (body, index) => {
                if (index > 0)
                    throw Object.assign(new Error("refused"), { code: "incompatible_daemon" });
                return {
                    base_revision: body.base_revision,
                    output_revision: "whole-out",
                    boundary: anchor,
                    operations: [{ op: "insert", values: [structuredClone(whole)] }],
                };
            },
        });
        const limitSpy = spyOn(eventResolvers, "resolveTrustedContextLimit");
        try {
            const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
            limitSpy.mockReturnValue(charged([whole, ...grown.slice(5)]));
            const first = { messages: gated(5) as unknown[] };
            await transform.run(sessionId, first);
            expect(first.messages).toEqual([whole]);
            // The whole form fits, the form that only fits without its block, and one token under that.
            for (const [limit, served] of [
                [charged([whole, ...grown.slice(5)]), cut],
                [charged(cut), grown],
                [charged(cut) - 1, grown],
            ] as const) {
                limitSpy.mockReturnValue(limit);
                const output = { messages: [...grown] as unknown[] };
                await transform.run(sessionId, output);
                expect([limit, output.messages]).toEqual([limit, served]);
            }
        } finally {
            limitSpy.mockRestore();
        }
    });
});
