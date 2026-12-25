import { describe, expect, it, spyOn } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";

import * as logger from "../../shared/logger";
import { canonicalJsonLength } from "./edit-recipe";
import { type CaptureLease, TransformCaptureAdmission } from "./transform-capture";
import {
    createTransformSessionClient,
    isOtherFront,
    type RustModeModuleClient,
    type TransformPassOutcome,
    type TransformPassSource,
} from "./transform-session-client";
import { HALF_CAP_BLOCKS, HALF_CAP_BYTES } from "./window-cap";

/** A plain-data host: values in order, each carrying its id. */
interface PlainHost {
    values: { id: string; text: string }[];
    published: unknown[][];
    windows: [number, number][];
}

function plainHost(count: number, from = 1): PlainHost {
    return {
        values: Array.from({ length: count }, (_, index) => ({
            id: `m${index + from}`,
            text: `message ${index + from}`,
        })),
        published: [],
        windows: [],
    };
}

function source(
    host: PlainHost,
    fields: Record<string, unknown> = { model_key: "test/model" },
): TransformPassSource {
    return {
        serializerProfile: "pi",
        invocationProfile: "pi-heuristic",
        host: {
            get length() {
                return host.values.length;
            },
            idAt: (index) => host.values[index]?.id,
        },
        preflight: async () => "/project",
        readWindow: (start, end) => {
            host.windows.push([start, end]);
            return host.values.slice(start, end);
        },
        idOf: (value) => (value as { id?: string }).id,
        liveWindow: (start, end) => host.values.slice(start, end),
        contextLimit: () => undefined,
        prepare: async () => ({
            fields,
        }),
        publicationRejection: () => null,
        publish(values) {
            host.published.push([...values]);
            return undefined;
        },
    };
}

type Reply = (body: Record<string, unknown>) => unknown;

/** A transport that answers each method from a queue of scripted replies and records every body. */
function fakeTransport(replies: Record<string, Reply[]>): {
    client: RustModeModuleClient;
    calls: { method: string; body: Record<string, unknown> }[];
} {
    const calls: { method: string; body: Record<string, unknown> }[] = [];
    return {
        calls,
        client: {
            async call({ method, body }) {
                const record = body as Record<string, unknown>;
                calls.push({ method, body: record });
                const reply = replies[method]?.shift();
                if (!reply) throw new Error(`no scripted reply for ${method}`);
                return reply(record);
            },
        },
    };
}

let outputCounter = 0;

/** An `ok` response that keeps the submitted window after one synthetic summary value. */
function foldReply(boundary: { mid: string; sequence: number } | null): Reply {
    return (body) => {
        outputCounter += 1;
        const window = body.native_messages as unknown[];
        return {
            status: "ok",
            action: "HARD",
            boundary,
            base_revision: body.base_revision,
            output_revision: `out-${outputCounter}`,
            operations: [
                { op: "insert", values: [{ id: "eidnara:synthetic:m0", text: "summary" }] },
                { op: "keep", source: "input", start: 0, count: window.length },
            ],
        };
    };
}

async function pass(
    client: ReturnType<typeof createTransformSessionClient>,
    admission: TransformCaptureAdmission,
    host: PlainHost,
    fields?: Record<string, unknown>,
): Promise<TransformPassOutcome> {
    const admitted = admission.admit("ses");
    if (!("lease" in admitted)) throw new Error("admission declined");
    return client.run("ses", admitted.lease, source(host, fields));
}

const ids = (values: unknown) => (values as { id: string }[]).map((value) => value.id);

describe("transform session client over plain data", () => {
    it("discovers an anchor through the id reader and reaches a steady state", async () => {
        const host = plainHost(10);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m7", sequence: 3 }] })],
            transform: [
                foldReply({ mid: "m7", sequence: 3 }),
                foldReply({ mid: "m7", sequence: 3 }),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();

        expect(await pass(client, admission, host)).toEqual({
            kind: "applied",
            boundary: { mid: "m7", sequence: 3 },
        });
        expect(host.windows).toEqual([[6, 10]]);
        const first = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(first.boundary).toEqual({ mid: "m7", sequence: 3 });
        expect(first.serializer_profile).toBe("pi");
        expect(first.model_key).toBe("test/model");
        expect((first.native_messages as { id: string }[]).map((value) => value.id)).toEqual([
            "m7",
            "m8",
            "m9",
            "m10",
        ]);
        expect(host.published[0]?.map((value) => (value as { id: string }).id)).toEqual([
            "eidnara:synthetic:m0",
            "m7",
            "m8",
            "m9",
            "m10",
        ]);
        expect(client.state("ses").boundary).toEqual({ mid: "m7", sequence: 3 });

        host.values.push({ id: "m11", text: "message 11" });
        await pass(client, admission, host);
        const calls = transport.calls.map((call) => call.method);
        expect(calls).toEqual(["transform.boundary", "transform", "transform"]);
        expect(host.windows).toEqual([
            [6, 10],
            [6, 11],
        ]);
        const second = transport.calls.at(-1)?.body ?? {};
        expect(second.boundary).toEqual({ mid: "m7", sequence: 3 });
        expect(ids(second.native_messages)).toEqual(["m7", "m8", "m9", "m10", "m11"]);
        expect(second.previous_output_revision).toBe(`out-${outputCounter - 1}`);
        expect(host.published).toHaveLength(2);
        expect(client.state("ses")).toMatchObject({
            initialized: true,
            consecutiveFailures: 0,
            passCount: 2,
        });
        expect(admission.activePasses).toBe(0);
        expect(admission.chargedBytes).toBe(0);
    });

    it("walks to a later anchor page through the id filter", async () => {
        const host = plainHost(8);
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({
                    anchors: [
                        { mid: "gone-1", sequence: 9 },
                        { mid: "gone-2", sequence: 8 },
                    ],
                }),
                (body) => {
                    expect(body.before_sequence).toBe(8);
                    return { anchors: [{ mid: "m5", sequence: 4 }] };
                },
            ],
            transform: [foldReply({ mid: "m5", sequence: 4 })],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        await pass(client, new TransformCaptureAdmission(), host);
        expect(host.windows).toEqual([[4, 8]]);
        expect(transport.calls.at(-1)?.body.boundary).toEqual({ mid: "m5", sequence: 4 });
    });

    it("sends protocol fields over any pass input of the same name", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
            transform: [
                foldReply({ mid: "m3", sequence: 1 }),
                foldReply({ mid: "m3", sequence: 1 }),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        const fields = {
            model_key: "test/model",
            method: "adapter",
            session_id: "adapter",
            previous_output_revision: "adapter-stale",
        };

        await pass(client, admission, host, fields);
        const first = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(first.method).toBe("transform");
        expect(first.session_id).toBe("ses");
        expect(first.model_key).toBe("test/model");
        expect(Object.hasOwn(first, "previous_output_revision")).toBe(false);

        host.values.push({ id: "m7", text: "message 7" });
        await pass(client, admission, host, fields);
        const second = transport.calls.at(-1)?.body ?? {};
        expect(second.previous_output_revision).toBe(`out-${outputCounter - 1}`);
    });

    it("keeps the boundary and fails open when the daemon answers a busy session", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
            transform: [
                foldReply({ mid: "m3", sequence: 1 }),
                () => ({ status: "session_busy", action: "SESSION_BUSY" }),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const applied = host.published[0] ?? [];
        host.values.push({ id: "m7", text: "message 7" });
        expect(await pass(client, admission, host)).toEqual({
            kind: "declined",
            servedLastApplied: true,
        });
        expect(host.published[1]).toEqual([...applied, host.values[6]]);
        expect(client.state("ses")).toMatchObject({
            boundary: { mid: "m3", sequence: 1 },
            failureCount: 0,
            consecutiveFailures: 0,
        });
    });

    it("declines a busy session without publishing or moving the boundary", async () => {
        const host = plainHost(4);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [() => ({ status: "session_busy", action: "SESSION_BUSY" })],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        await pass(client, new TransformCaptureAdmission(), host);
        expect(transport.calls.at(-1)?.body.boundary).toBeNull();
        expect(host.published).toEqual([]);
        expect(client.state("ses")).toMatchObject({
            initialized: false,
            boundary: undefined,
            failureCount: 0,
        });
    });

    it("fails open to the applied output with the messages appended since", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
            transform: [
                foldReply({ mid: "m3", sequence: 1 }),
                () => {
                    throw new Error("daemon unavailable");
                },
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const applied = host.published[0];
        expect(applied).toBeDefined();

        host.values.push({ id: "m7", text: "message 7" });
        expect(await pass(client, admission, host)).toEqual({
            kind: "declined",
            servedLastApplied: true,
        });
        expect(host.published).toHaveLength(2);
        expect(host.published[1]).toEqual([...(applied ?? []), host.values[6]]);
        expect(client.state("ses")).toMatchObject({ consecutiveFailures: 1, failureCount: 1 });
    });

    async function passEditedDuringPrepare(
        host: PlainHost,
        edit: () => void,
    ): Promise<TransformPassOutcome> {
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m2", sequence: 1 }] })],
            transform: [foldReply({ mid: "m2", sequence: 1 })],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admitted = new TransformCaptureAdmission().admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        return client.run("ses", admitted.lease, {
            ...source(host),
            prepare: async () => {
                edit();
                return { fields: { model_key: "test/model" } };
            },
        });
    }

    it("rechecks a window's contents", async () => {
        const host = plainHost(4);
        const outcome = await passEditedDuringPrepare(host, () => {
            (host.values[3] as { text: string }).text = "edited in place";
        });
        expect(outcome.kind).toBe("declined");
        expect(host.published).toHaveLength(0);
    });

    it("keeps a window's verified tapes", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
            transform: [
                foldReply({ mid: "m3", sequence: 1 }),
                foldReply({ mid: "m3", sequence: 1 }),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        const debugSpy = spyOn(logger.sessionLog, "debug");
        try {
            expect((await pass(client, admission, host)).kind).toBe("applied");
            host.values.push({ id: "m7", text: "message 7" });
            expect((await pass(client, admission, host)).kind).toBe("applied");
            const captures = debugSpy.mock.calls
                .map(([, line]) => String(line))
                .flatMap((line) => {
                    const match = /phase=capture .* verified=(\d+) taped=(true|false)$/.exec(line);
                    return match ? [[Number(match[1]), match[2] === "true"] as const] : [];
                });
            expect(captures.at(-1)?.[0]).toBeGreaterThan(0);
            expect(captures.at(-1)?.[1]).toBe(true);
        } finally {
            debugSpy.mockRestore();
        }
    });

    it("declines a taped window edited during the daemon await at a nonzero boundary, without running a hook", async () => {
        const edits: Array<[string, (host: PlainHost, trap: () => never) => void]> = [
            [
                "content",
                (host) => {
                    (host.values[3] as { text: string }).text = "edited in place";
                },
            ],
            [
                "accessor",
                (host, trap) => {
                    Object.defineProperty(host.values[4] as object, "text", {
                        enumerable: true,
                        get: trap,
                    });
                },
            ],
        ];
        for (const [name, edit] of edits) {
            const host = plainHost(6);
            let reads = 0;
            const trap = (): never => {
                reads += 1;
                throw new Error("a recheck ran host code");
            };
            const fold = foldReply({ mid: "m3", sequence: 1 });
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
                transform: [
                    fold,
                    (body) => {
                        edit(host, trap);
                        return fold(body);
                    },
                ],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            const debugSpy = spyOn(logger.sessionLog, "debug");
            try {
                expect((await pass(client, admission, host)).kind).toBe("applied");
                host.values.push({ id: "m7", text: "message 7" });
                expect(await pass(client, admission, host)).toMatchObject({ kind: "declined" });
                expect(host.published, name).toHaveLength(1);
                const lines = debugSpy.mock.calls.map(([, line]) => String(line));
                const capture = lines.filter((line) => /phase=capture /.test(line)).at(-1);
                expect(capture, name).toMatch(/boundary_index=2 verified=[1-9]\d* taped=true$/);
                expect(
                    lines.some((line) => line.includes("source_changed")),
                    name,
                ).toBe(true);
                expect(reads, name).toBe(0);
            } finally {
                debugSpy.mockRestore();
            }
        }
    });

    it("declines a window whose slot now holds another value", async () => {
        const host = plainHost(4);
        const outcome = await passEditedDuringPrepare(host, () => {
            host.values[3] = { id: "m4", text: "another message" };
        });
        expect(outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(host.published).toEqual([]);
    });

    it("skips the id scan for anchors a host reports it does not hold", async () => {
        const host = plainHost(1_000);
        const newer = { mid: "m901", sequence: 3 };
        const older = { mid: "m601", sequence: 2 };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [newer, older] }),
                () => ({ anchors: [newer, older] }),
            ],
            transform: [foldReply(newer), foldReply(older)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        let idReads = 0;
        const counted = (): TransformPassSource => {
            const plain = source(host);
            return {
                ...plain,
                host: {
                    get length() {
                        return host.values.length;
                    },
                    idAt: (index) => {
                        idReads += 1;
                        return host.values[index]?.id;
                    },
                    holds: (id) => host.values.some((value) => value.id === id),
                },
            };
        };
        const run = () => {
            const admitted = admission.admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            return client.run("ses", admitted.lease, counted());
        };
        expect(await run()).toEqual({ kind: "applied", boundary: newer });
        host.values.length = 900;
        idReads = 0;
        expect(await run()).toEqual({ kind: "applied", boundary: older });
        expect(idReads).toBe(300);
        expect(host.windows.at(-1)).toEqual([600, 900]);
    });
});

it("takes a front for another one only where both are known and differ", () => {
    const fold = (sequence: number) => ({ mid: `m${sequence}`, sequence });
    const front = { boundary: fold(1), hostHead: "a" };
    for (const [now, other] of [
        [{}, false],
        [{ hostHead: "b" }, true],
        [{ boundary: fold(2) }, true],
        [{ boundary: null }, true],
        [{ hostHead: undefined }, false],
        [{ boundary: undefined }, false],
        [{ hostHead: undefined, boundary: fold(2) }, true],
        [{ hostHead: "b", boundary: undefined }, true],
    ] as const) {
        const changed = { ...front, ...now };
        expect([isOtherFront(front, changed), isOtherFront(changed, front)]).toEqual([
            other,
            other,
        ]);
    }
});

describe("transform session client invocation gate before the window", () => {
    async function gatedPass(
        host: PlainHost,
        anchor: { mid: string; sequence: number } | null,
        options: {
            source?: Partial<TransformPassSource>;
            lease?: (lease: CaptureLease) => CaptureLease;
            reply?: Reply;
        } = {},
    ) {
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: anchor ? [anchor] : [] })],
            transform: [options.reply ?? foldReply(anchor)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admitted = new TransformCaptureAdmission().admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        return client.run("ses", options.lease?.(admitted.lease) ?? admitted.lease, {
            ...source(host),
            contextLimit: () => 1,
            ...options.source,
        });
    }

    function wideFoldReply(summaryBytes: number): Reply {
        return (body) => ({
            status: "ok",
            action: "HARD",
            boundary: null,
            base_revision: body.base_revision,
            output_revision: "wide-out",
            operations: [
                {
                    op: "insert",
                    values: [{ id: "eidnara:synthetic:m0", text: "x".repeat(summaryBytes) }],
                },
                {
                    op: "keep",
                    source: "input",
                    start: 0,
                    count: (body.native_messages as unknown[]).length,
                },
            ],
        });
    }

    it("counts what the user sent last no further than the share allows", async () => {
        for (const [bytes, asked, outcome] of [
            [40_000, [9, 8], { kind: "declined", servedLastApplied: false, overLimit: true }],
            [9, [9, 8, 7, 6, 5, 4, 3, 2, 1, 0], { kind: "applied", boundary: null, grew: true }],
        ] as const) {
            const host = plainHost(10);
            for (const value of host.values) value.text = "x".repeat(20_000);
            const slots: number[] = [];
            const gate = {
                contextLimit: () => 50_000,
                userBytesAt: (index: number) => {
                    slots.push(index);
                    return bytes;
                },
            };
            const options = { reply: wideFoldReply(10_000), source: gate };
            expect(await gatedPass(host, null, options)).toEqual(outcome);
            expect(slots).toEqual([...asked]);
        }
    });

    it("reads only the host messages before the window that cover the candidate's growth", async () => {
        const host = plainHost(100);
        const anchor = { mid: "m91", sequence: 9 };
        const growth = canonicalJsonLength({ id: "eidnara:synthetic:m0", text: "summary" });
        expect(growth).toBeLessThan(canonicalJsonLength(host.values.slice(80, 90)));
        expect(await gatedPass(host, anchor)).toEqual({ kind: "applied", boundary: anchor });
        expect(ids(host.published[0])).toEqual([
            "eidnara:synthetic:m0",
            ...host.values.slice(90).map((value) => value.id),
        ]);
        const [windowRead, ...beforeReads] = host.windows;
        expect(windowRead).toEqual([90, 100]);
        expect(beforeReads[0]?.[1]).toBe(90);
        const slotsRead = beforeReads.reduce((sum, [start, end]) => sum + end - start, 0);
        expect(slotsRead).toBeLessThan(90);
    });

    it("reads to the host's head and declines when the messages before the window cannot cover the growth", async () => {
        const host = plainHost(5);
        const anchor = { mid: "m2", sequence: 1 };
        expect(await gatedPass(host, anchor)).toEqual({
            kind: "declined",
            servedLastApplied: false,
            overLimit: true,
        });
        expect(host.published).toEqual([]);
        expect(host.windows).toEqual([
            [1, 5],
            [0, 1],
        ]);
    });

    it("counts the host messages a cold import skips between its lead and its head", async () => {
        const host = plainHost(HALF_CAP_BLOCKS * 2);
        const head = HALF_CAP_BLOCKS + 1;
        const outcome = await gatedPass(host, null, {
            source: { measure: () => () => ({ blocks: 1, bytes: 10 }), coldLead: 1 },
        });
        expect(outcome).toEqual({ kind: "applied", boundary: null });
        expect(ids(host.published[0])).toEqual([
            "eidnara:synthetic:m0",
            "m1",
            ...host.values.slice(head).map((value) => value.id),
        ]);
        const skippedReads = host.windows.filter(([start, end]) => start >= 1 && end <= head);
        expect(skippedReads.length).toBeGreaterThan(0);
        expect(skippedReads[0]?.[1]).toBe(head);
    });

    it("measures the messages before the window ahead of the final publication guards", async () => {
        const host = plainHost(100);
        const anchor = { mid: "m91", sequence: 9 };
        const outcome = await gatedPass(host, anchor, {
            source: {
                readWindow: (start, end) => {
                    if (end <= 90) host.values[99] = { id: "m100", text: "edited while measuring" };
                    return host.values.slice(start, end);
                },
            },
        });
        expect(outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(host.published).toEqual([]);
    });

    it("declines when a message before the window is a proxy, however large it reports itself", async () => {
        const host = plainHost(100);
        const anchor = { mid: "m91", sequence: 9 };
        const planted = host.values[89] as { id: string; text: string };
        host.values[89] = new Proxy(planted, {
            getOwnPropertyDescriptor(target, key) {
                const slot = Reflect.getOwnPropertyDescriptor(target, key);
                return key === "text" && slot ? { ...slot, value: "x".repeat(10_000) } : slot;
            },
        });
        expect(await gatedPass(host, anchor)).toEqual({
            kind: "declined",
            servedLastApplied: false,
            overLimit: true,
        });
        expect(host.published).toEqual([]);
    });

    it("declines when a message before the window holds a cycle", async () => {
        const host = plainHost(100);
        const anchor = { mid: "m91", sequence: 9 };
        const cyclic: Record<string, unknown> = { id: "m90", text: "message 90" };
        cyclic.self = cyclic;
        host.values[89] = cyclic as { id: string; text: string };
        expect(await gatedPass(host, anchor)).toEqual({
            kind: "declined",
            servedLastApplied: false,
            overLimit: true,
        });
        expect(host.published).toEqual([]);
    });

    it("charges each chunk of messages read before the window to the capture lease", async () => {
        const host = plainHost(200);
        const anchor = { mid: "m191", sequence: 19 };
        const summaryBytes = canonicalJsonLength(host.values.slice(140, 190)) + 1;
        let refuse = false;
        const outcome = await gatedPass(host, anchor, {
            reply: wideFoldReply(summaryBytes),
            source: {
                readWindow: (start, end) => {
                    host.windows.push([start, end]);
                    if (end <= 190) refuse = true;
                    return host.values.slice(start, end);
                },
            },
            lease: (lease) => ({
                get signal() {
                    return lease.signal;
                },
                get chargedBytes() {
                    return lease.chargedBytes;
                },
                get remainingBytes() {
                    return lease.remainingBytes;
                },
                get freeBytes() {
                    return lease.freeBytes;
                },
                reserve: (bytes) => !refuse && lease.reserve(bytes),
                reclaim: (bytes) => !refuse && lease.reclaim(bytes),
                reserveReclaimable: (bytes, reclaim) =>
                    !refuse && lease.reserveReclaimable(bytes, reclaim),
                refund: () => lease.refund(),
                requestCancel: (reason) => lease.requestCancel(reason),
                release: () => lease.release(),
            }),
        });
        expect(outcome).toEqual({ kind: "declined", servedLastApplied: false, overLimit: true });
        expect(host.published).toEqual([]);
        expect(host.windows.filter(([, end]) => end <= 190)).toHaveLength(1);
    });
});

describe("transform session client cold import", () => {
    /** A source whose every slot is one CK block; `lead` slots head every cold window. */
    function sizedSource(host: PlainHost, lead = 0): TransformPassSource {
        return { ...source(host), measure: () => () => ({ blocks: 1, bytes: 10 }), coldLead: lead };
    }

    function coldReply(boundary: { mid: string; sequence: number } | null): Reply {
        return (body) => ({
            status: "ok",
            action: "SOFT",
            boundary,
            base_revision: body.base_revision,
            output_revision: `cold-${outputCounter++}`,
            operations: [
                {
                    op: "keep",
                    source: "input",
                    start: 0,
                    count: (body.native_messages as unknown[]).length,
                },
            ],
        });
    }

    async function coldPass(
        client: ReturnType<typeof createTransformSessionClient>,
        admission: TransformCaptureAdmission,
        source: TransformPassSource,
    ): Promise<TransformPassOutcome> {
        const admitted = admission.admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        return client.run("ses", admitted.lease, source);
    }

    it("sends the newest half-cap suffix with no anchor and keeps its head pinned until one exists", async () => {
        const host = plainHost(HALF_CAP_BLOCKS * 3);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null), coldReply(null), coldReply({ mid: "m1000", sequence: 1 })],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        const head = HALF_CAP_BLOCKS * 3 - HALF_CAP_BLOCKS + 1;

        await coldPass(client, admission, sizedSource(host));
        const sends = () => transport.calls.filter((call) => call.method === "transform");
        const first = sends()[0]?.body ?? {};
        expect(first.boundary).toBeNull();
        expect(ids(first.native_messages)).toHaveLength(HALF_CAP_BLOCKS);
        expect(ids(first.native_messages)[0]).toBe(`m${head}`);
        expect(client.state("ses").pinnedHead).toBe(`m${head}`);

        host.values.push({ id: "m1201", text: "new" }, { id: "m1202", text: "newer" });
        await coldPass(client, admission, sizedSource(host));
        const second = sends()[1]?.body ?? {};
        expect(ids(second.native_messages)[0]).toBe(`m${head}`);
        expect(ids(second.native_messages)).toHaveLength(HALF_CAP_BLOCKS + 2);

        await coldPass(client, admission, sizedSource(host));
        expect(client.state("ses")).toMatchObject({
            boundary: { mid: "m1000", sequence: 1 },
            pinnedHead: undefined,
        });
    });

    it("sends the cold lead slots ahead of the suffix", async () => {
        const host = plainHost(HALF_CAP_BLOCKS * 2);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const outcome = await coldPass(
            client,
            new TransformCaptureAdmission(),
            sizedSource(host, 1),
        );
        expect(outcome.kind).toBe("applied");
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        const sentIds = ids(sent.native_messages);
        expect(sentIds[0]).toBe("m1");
        expect(sentIds[1]).toBe(`m${HALF_CAP_BLOCKS + 2}`);
        expect(sentIds).toHaveLength(HALF_CAP_BLOCKS);
        expect(host.published[0]?.map((value) => (value as { id: string }).id)).toEqual(sentIds);
    });

    it("stops the suffix before a message that would carry it past half the cap", async () => {
        const host = plainHost(HALF_CAP_BLOCKS);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        // Three blocks a message: 133 messages carry 399 blocks and a 134th would carry 402.
        const threeBlocks = { ...source(host), measure: () => () => ({ blocks: 3, bytes: 10 }) };
        await coldPass(client, new TransformCaptureAdmission(), threeBlocks);
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        const fit = Math.floor(HALF_CAP_BLOCKS / 3);
        expect(ids(sent.native_messages)).toHaveLength(fit);
        expect(ids(sent.native_messages)[0]).toBe(`m${HALF_CAP_BLOCKS - fit + 1}`);
    });

    it("bounds the suffix by bytes as well as blocks", async () => {
        const host = plainHost(10);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const heavy = {
            ...source(host),
            measure: () => () => ({ blocks: 1, bytes: Math.floor(HALF_CAP_BYTES / 4) + 1 }),
        };
        await coldPass(client, new TransformCaptureAdmission(), heavy);
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(ids(sent.native_messages)).toEqual(["m8", "m9", "m10"]);
    });

    it("sends a whole array at exactly half the cap", async () => {
        const host = plainHost(HALF_CAP_BLOCKS);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        await coldPass(client, new TransformCaptureAdmission(), sizedSource(host));
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(ids(sent.native_messages)).toHaveLength(HALF_CAP_BLOCKS);
        expect(client.state("ses").pinnedHead).toBeNull();
    });

    it("sends every array whole once it sent one whole, whatever message heads it", async () => {
        const grown = plainHost(HALF_CAP_BLOCKS + 50).values;
        const arrays = [
            plainHost(HALF_CAP_BLOCKS - 1).values,
            grown,
            // The harness compacts the session and puts two rows ahead of what it keeps.
            [{ id: "c1", text: "compaction" }, { id: "c2", text: "its summary" }, ...grown],
            // The first message is taken back.
            plainHost(HALF_CAP_BLOCKS * 2, 2).values,
        ];
        for (const lead of [0, 1]) {
            const host = plainHost(0);
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: arrays.map(() => coldReply(null)),
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            for (const values of arrays) {
                host.values = values;
                await coldPass(client, admission, sizedSource(host, lead));
                const sent = transport.calls.at(-1)?.body ?? {};
                expect(ids(sent.native_messages)).toEqual(ids(values));
                expect(ids(host.published.at(-1))).toEqual(ids(values));
            }
        }
    });

    /** Runs a pass over each array in turn and gives the ids that each one sent, `undefined` where none were. */
    async function sentOver(
        arrays: PlainHost["values"][],
        replies: { "transform.boundary": Reply[]; transform: Reply[] },
        sourceOf: (host: PlainHost, index: number) => TransformPassSource = (host) =>
            sizedSource(host),
    ) {
        const host = plainHost(0);
        const transport = fakeTransport(replies);
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        const sent: { ids: string[] | undefined; kind: string; boundary: unknown }[] = [];
        for (const [index, values] of arrays.entries()) {
            host.values = values;
            const before = transport.calls.length;
            const { kind } = await coldPass(client, admission, sourceOf(host, index));
            const body = transport.calls
                .slice(before)
                .findLast(({ method }) => method === "transform")?.body;
            sent.push({
                ids: body && ids(body.native_messages),
                kind,
                boundary: body?.boundary,
            });
        }
        return { sent, host, client };
    }
    const none: Reply = () => ({ anchors: [] });
    const whole = (values: PlainHost["values"]) => ({
        ids: ids(values),
        kind: "applied",
        boundary: null,
    });
    const SHORT = plainHost(HALF_CAP_BLOCKS - 1).values;
    const PAST = plainHost(HALF_CAP_BLOCKS + 50).values;
    const LONGER = plainHost(HALF_CAP_BLOCKS + 60).values;

    it("sends a session whole behind a pass without a measure, once it sent it whole within half the cap", async () => {
        const { sent } = await sentOver(
            [SHORT, PAST, LONGER],
            {
                "transform.boundary": [none],
                transform: [coldReply(null), coldReply(null), coldReply(null)],
            },
            (host, index) => (index === 1 ? source(host) : sizedSource(host)),
        );
        expect(sent).toEqual([whole(SHORT), whole(PAST), whole(LONGER)]);
    });

    it("sends a session whole from its first measured array within half the cap on, where an earlier pass had no measure", async () => {
        const { sent } = await sentOver(
            [SHORT, SHORT, PAST],
            {
                "transform.boundary": [none],
                transform: [coldReply(null), coldReply(null), coldReply(null)],
            },
            (host, index) => (index === 0 ? source(host) : sizedSource(host)),
        );
        expect(sent).toEqual([whole(SHORT), whole(SHORT), whole(PAST)]);
    });

    it("sends a session whole behind a change of the fold authority, once it sent it whole within half the cap", async () => {
        const under =
            (no_fire: string): Reply =>
            (body) => ({
                ...(coldReply(null)(body) as Record<string, unknown>),
                history_summarizer: { fired: false, state: "idle", no_fire },
            });
        const { sent } = await sentOver([SHORT, PAST, LONGER], {
            "transform.boundary": [none],
            transform: [
                under("native_authority"),
                under("below_threshold"),
                under("below_threshold"),
            ],
        });
        expect(sent).toEqual([whole(SHORT), whole(PAST), whole(LONGER)]);
    });

    it("sends a session whole again once the host no longer holds its anchor", async () => {
        const anchor = { mid: "m300", sequence: 1 };
        const undone = PAST.filter(({ id }) => id !== anchor.mid);
        const { sent } = await sentOver([SHORT, PAST, undone], {
            "transform.boundary": [none, () => ({ anchors: [anchor] }), none],
            transform: [coldReply(anchor), coldReply(anchor), coldReply(null)],
        });
        expect(sent).toEqual([
            whole(SHORT),
            { ids: ids(PAST.slice(299)), kind: "applied", boundary: anchor },
            whole(undone),
        ]);
    });

    it("sends a session whole again once the daemon no longer knows its anchor", async () => {
        const anchor = { mid: "m300", sequence: 1 };
        const unknown: Reply = () => ({
            status: "boundary_unknown",
            action: "BOUNDARY_UNKNOWN",
            committed: false,
        });
        const { sent } = await sentOver([SHORT, PAST], {
            "transform.boundary": [none, none],
            transform: [coldReply(anchor), unknown, coldReply(null)],
        });
        expect(sent).toEqual([whole(SHORT), whole(PAST)]);
    });

    it("sends a session whole that went out untouched within half the cap, since its discovery failed", async () => {
        const fails: Reply = () => {
            throw new Error("timed out");
        };
        const { sent, host } = await sentOver([SHORT, PAST], {
            "transform.boundary": [fails, none],
            transform: [coldReply(null)],
        });
        const declined = { ids: undefined, kind: "declined", boundary: undefined };
        expect(sent).toEqual([declined, whole(PAST)]);
        expect(host.published.map(ids)).toEqual([ids(PAST)]);

        // One that was longer all along starts at its newest half cap.
        const long = await sentOver([PAST, LONGER], {
            "transform.boundary": [fails, none],
            transform: [coldReply(null)],
        });
        expect(long.sent[0]).toEqual(declined);
        expect(long.sent[1]?.ids).toEqual(ids(LONGER.slice(-HALF_CAP_BLOCKS)));
    });

    it("runs a pass at its anchor where an older slot throws when it is measured", async () => {
        const anchor = { mid: "m300", sequence: 1 };
        const { sent, client } = await sentOver(
            [SHORT],
            {
                "transform.boundary": [() => ({ anchors: [anchor] })],
                transform: [coldReply(anchor)],
            },
            (host) => ({
                ...sizedSource(host),
                measure: () => (index) => {
                    if (index === 10) throw new Error("a slot that cannot be read");
                    return { blocks: 1, bytes: 10 };
                },
            }),
        );
        expect(sent).toEqual([{ ids: ids(SHORT.slice(299)), kind: "applied", boundary: anchor }]);
        expect(client.state("ses").pinnedHead).toBeUndefined();
    });

    it("leaves a host with an unmeasured slot whole, for its capture to refuse", async () => {
        const host = plainHost(HALF_CAP_BLOCKS * 3);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const unmeasured = HALF_CAP_BLOCKS * 3 - 10;
        const gap = {
            ...source(host),
            measure: () => (index: number) =>
                index === unmeasured ? undefined : { blocks: 1, bytes: 10 },
        };
        await coldPass(client, new TransformCaptureAdmission(), gap);
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(ids(sent.native_messages)).toHaveLength(HALF_CAP_BLOCKS * 3);
        expect(client.state("ses").pinnedHead).toBeUndefined();
    });

    it("sends a newest slot past half the cap on its own", async () => {
        const host = plainHost(5);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const oversized = {
            ...source(host),
            measure: () => () => ({ blocks: HALF_CAP_BLOCKS + 1, bytes: 1 }),
        };
        await coldPass(client, new TransformCaptureAdmission(), oversized);
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(ids(sent.native_messages)).toEqual(["m5"]);
        expect(client.state("ses").pinnedHead).toBe("m5");
    });

    it("measures a new head once the pinned head leaves the host", async () => {
        const host = plainHost(HALF_CAP_BLOCKS * 2);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null), coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await coldPass(client, admission, sizedSource(host));
        expect(client.state("ses").pinnedHead).toBe(`m${HALF_CAP_BLOCKS + 1}`);
        // A navigation leaves a host that no longer holds the pinned message.
        host.values.splice(HALF_CAP_BLOCKS - 10);
        host.values.push(
            ...Array.from({ length: HALF_CAP_BLOCKS }, (_, n) => ({ id: `b${n}`, text: "b" })),
        );
        await coldPass(client, admission, sizedSource(host));
        const second = transport.calls.filter((call) => call.method === "transform")[1]?.body ?? {};
        expect(ids(second.native_messages)).toHaveLength(HALF_CAP_BLOCKS);
        expect(ids(second.native_messages)[0]).toBe("b0");
        expect(client.state("ses").pinnedHead).toBe("b0");
        expect(host.published[1]?.map((value) => (value as { id: string }).id)).toEqual(
            ids(second.native_messages),
        );
    });

    it("moves a head `startsWindow` refuses to the nearest accepted slot, a later one first", async () => {
        const firstSent = async (host: PlainHost, refused: (id: string) => boolean) => {
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [coldReply(null)],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const refusing = {
                ...sizedSource(host),
                startsWindow: (index: number) => !refused(host.values[index]?.id ?? ""),
            };
            await coldPass(client, new TransformCaptureAdmission(), refusing);
            const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
            return { ids: ids(sent.native_messages), pinned: client.state("ses").pinnedHead };
        };
        const total = HALF_CAP_BLOCKS * 2;
        const head = total - HALF_CAP_BLOCKS + 1;

        const later = await firstSent(plainHost(total), (id) => id === `m${head}`);
        expect(later.ids[0]).toBe(`m${head + 1}`);
        expect(later.ids).toHaveLength(HALF_CAP_BLOCKS - 1);
        expect(later.pinned).toBe(`m${head + 1}`);

        const earlier = await firstSent(plainHost(total), (id) => Number(id.slice(1)) >= head);
        expect(earlier.ids[0]).toBe(`m${head - 1}`);
        expect(earlier.ids).toHaveLength(HALF_CAP_BLOCKS + 1);

        const none = await firstSent(plainHost(total), (id) => id !== "m1");
        expect(none.ids).toHaveLength(total);
        expect(none.pinned).toBeUndefined();
    });

    it("sends the whole array and drops a pinned head for a source without a cold import", async () => {
        const host = plainHost(HALF_CAP_BLOCKS * 2);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
            transform: [
                () => {
                    throw new Error("daemon unavailable");
                },
                coldReply(null),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await coldPass(client, admission, sizedSource(host));
        expect(client.state("ses").pinnedHead).toBe(`m${HALF_CAP_BLOCKS + 1}`);

        const outcome = await coldPass(client, admission, source(host));
        expect(outcome.kind).toBe("applied");
        const second = transport.calls.filter((call) => call.method === "transform")[1]?.body ?? {};
        expect(ids(second.native_messages)).toHaveLength(HALF_CAP_BLOCKS * 2);
        expect(ids(host.published[0])).toEqual(ids(second.native_messages));
        expect(client.state("ses").pinnedHead).toBeUndefined();
    });

    it("sends the whole array below half the cap", async () => {
        const host = plainHost(HALF_CAP_BLOCKS - 1);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [coldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        await coldPass(client, new TransformCaptureAdmission(), sizedSource(host));
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(ids(sent.native_messages)).toHaveLength(HALF_CAP_BLOCKS - 1);
        expect(client.state("ses").pinnedHead).toBeNull();
    });
});

/** What one module's source loads at runtime: static specifiers (value imports, re-exports, side-effect imports) and the argument text of each dynamic import. */
function runtimeSpecifiers(path: string): { static: string[]; dynamic: string[] } {
    const text = readFileSync(path, "utf8");
    const found = { static: [] as string[], dynamic: [] as string[] };
    for (const match of text.matchAll(/^(import|export)\s+(type\s+)?[^;]*?from\s+"([^"]+)";/gms))
        if (!match[2] && match[3]) found.static.push(match[3]);
    for (const match of text.matchAll(/^import\s+"([^"]+)";/gm))
        if (match[1]) found.static.push(match[1]);
    for (const match of text.matchAll(/\bimport\(\s*([^)]*?)\s*\)/g))
        found.dynamic.push(match[1] ?? "");
    return found;
}

/** Every module the client reaches at runtime, relative to `src/`; a new edge fails until reviewed. */
const CLIENT_MODULES = [
    "hooks/context/edit-recipe.ts",
    "hooks/context/invocation-budget.ts",
    "hooks/context/module-transport.ts",
    "hooks/context/module-wire.ts",
    "hooks/context/transform-capture.ts",
    "hooks/context/transform-session-client.ts",
    "hooks/context/transform-stage-logger.ts",
    "hooks/context/window-cap.ts",
    "shared/atomic-file.ts",
    "shared/data-path.ts",
    "shared/harness-closure-fit.ts",
    "shared/harness.ts",
    "shared/host-client/aws-source.ts",
    "shared/host-client/bytes.ts",
    "shared/host-client/client.ts",
    "shared/host-client/connection-file.ts",
    "shared/host-client/connection.ts",
    "shared/host-client/credential-fingerprint.ts",
    "shared/host-client/deadline.ts",
    "shared/host-client/errors.ts",
    "shared/host-client/exact-json.ts",
    "shared/host-client/frame-channel.ts",
    "shared/host-client/index.ts",
    "shared/host-client/owner.ts",
    "shared/host-client/protocol.ts",
    "shared/host-client/route-handle.ts",
    "shared/host-client/serialized-json-body.ts",
    "shared/host-client/shm-frame-channel.ts",
    "shared/host-client/source-claim.ts",
    "shared/host-client/types.ts",
    "shared/host-lifecycle/bootstrap.ts",
    "shared/host-lifecycle/compatibility.ts",
    "shared/host-lifecycle/contract.ts",
    "shared/host-lifecycle/index.ts",
    "shared/host-lifecycle/managed-policy.ts",
    "shared/host-lifecycle/native-launcher.ts",
    "shared/host-lifecycle/owner.ts",
    "shared/host-lifecycle/ownership.ts",
    "shared/host-lifecycle/paths.ts",
    "shared/host-lifecycle/policy.ts",
    "shared/host-release-layout.ts",
    "shared/logger.ts",
    "shared/path-spelling.ts",
    "shared/record-type-guard.ts",
    "shared/regular-file.ts",
    "shared/shell-quote.ts",
    "shared/source-health.ts",
    "shared/stable-json.ts",
    "shared/summarizer-failure.ts",
    "shared/write-all.ts",
];

/** The packages the client reaches; none reads a database. */
const CLIENT_PACKAGES = [
    "@eidnara/shm-native",
    "node:buffer",
    "node:child_process",
    "node:crypto",
    "node:fs",
    "node:fs/promises",
    "node:os",
    "node:path",
    "node:url",
    "node:util",
];

describe("transform session client import rule", () => {
    it("reaches only reviewed modules, none of them a database reader or host-array writer", () => {
        const src = resolve(import.meta.dir, "../..");
        const seen = new Set<string>();
        const pending = [resolve(import.meta.dir, "transform-session-client.ts")];
        const external = new Set<string>();
        const dynamic: string[] = [];
        while (pending.length > 0) {
            const path = pending.pop() as string;
            if (seen.has(path)) continue;
            seen.add(path);
            const specifiers = runtimeSpecifiers(path);
            for (const argument of specifiers.dynamic)
                dynamic.push(`${relative(src, path)}: import(${argument})`);
            for (const specifier of specifiers.static) {
                if (!specifier.startsWith(".")) {
                    external.add(specifier);
                    continue;
                }
                const resolved = resolve(dirname(path), specifier);
                if (/\.(json|js|mjs)$/.test(resolved)) continue;
                const file = resolved.endsWith(".ts") ? resolved : `${resolved}.ts`;
                pending.push(existsSync(file) ? file : resolve(resolved, "index.ts"));
            }
        }
        expect([...seen].map((path) => relative(src, path)).sort()).toEqual(CLIENT_MODULES);
        expect([...external].sort()).toEqual(CLIENT_PACKAGES);
        expect(dynamic).toEqual([]);
    });
});
