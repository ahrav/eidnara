import { describe, expect, it, jest, spyOn } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { HostCallError } from "../../shared/host-client";
import { WaiterDetachedError } from "../../shared/host-lifecycle/policy";
import { checkedFields } from "../../shared/log-facts";
import * as logger from "../../shared/logger";
import { onStoppedClock } from "../../testing/stopped-clock";
import { canonicalJsonLength } from "./edit-recipe";
import { chargeInvocation } from "./invocation-budget";
import { untilAborted } from "./module-transport";
import {
    type CaptureLease,
    inspectReferenceableMessages,
    TransformCaptureAdmission,
} from "./transform-capture";
import {
    createTransformSessionClient,
    isOtherFront,
    overLimitNotice,
    type RustModeModuleClient,
    type TransformPassOutcome,
    type TransformPassSource,
} from "./transform-session-client";
import { HALF_CAP_BLOCKS, HALF_CAP_BYTES } from "./window-cap";

const CAP_BLOCKS = 2 * HALF_CAP_BLOCKS;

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
        publish(values, _window, _boundaryIndex, end) {
            host.published.push([...values, ...host.values.slice(end)]);
            return undefined;
        },
    };
}

type Reply = (body: Record<string, unknown>) => unknown;

/** A transport that answers each method from a queue of scripted replies and records every body. */
function fakeTransport(
    replies: Record<string, Reply[]>,
    /** What a `transform.applied` waits for ahead of its send, as for its place in the session's lane. */
    lane: Promise<void> = Promise.resolve(),
): {
    client: RustModeModuleClient;
    calls: { method: string; body: Record<string, unknown> }[];
    /** The boundary of each `transform.applied`. The daemon records each, but for one that `replies` has an answer to. */
    confirmations: unknown[];
} {
    const calls: { method: string; body: Record<string, unknown> }[] = [];
    const confirmations: unknown[] = [];
    return {
        calls,
        confirmations,
        client: {
            // Like the real one, it gives a call up with its signal. A promise that is resolved with
            // an answer that never comes can no longer be rejected, so the two are raced.
            async call({ method, body, signal }) {
                const record = body as Record<string, unknown>;
                if (method === "transform.applied") {
                    // Like the real one, it sends no call whose signal has ended while the call waited for its place.
                    await lane;
                    if (signal?.aborted)
                        throw new HostCallError("not_sent", "the call was aborted", "aborted");
                    confirmations.push(record.boundary);
                    const answer = replies[method]?.shift();
                    return answer ? answer(record) : { recorded: true };
                }
                calls.push({ method, body: record });
                const reply = replies[method]?.shift();
                if (!reply) throw new Error(`no scripted reply for ${method}`);
                return await untilAborted(Promise.resolve(reply(record)), signal);
            },
        },
    };
}

let outputCounter = 0;

/** An `ok` response that keeps the submitted window after one synthetic summary value. */
function foldReply(boundary: { mid: string; sequence: number } | null, text = "summary"): Reply {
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
                { op: "insert", values: [{ id: "eidnara:synthetic:m0", text }] },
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

describe("a session whose requests are refused", () => {
    const refusal = (code: string) => () => {
        throw new HostCallError("terminal", `refused: ${code}`, code);
    };
    /** What each request of a session gets, with one more message ahead of each but where `again` says so. */
    async function told(answers: Reply[], texts: string[] = [], again: number[] = []) {
        const host = plainHost(2);
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
            transform: answers.flatMap((answer) => [answer]),
        });
        const client = createTransformSessionClient({ moduleClient });
        const admission = new TransformCaptureAdmission();
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        try {
            const outcomes: unknown[] = [];
            for (const at of answers.keys()) {
                if (!again.includes(at))
                    host.values.push({ id: `n${at}`, text: texts[at] ?? `text ${at}` });
                const outcome = await pass(client, admission, host);
                outcomes.push(causeOf(outcome));
            }
            const lines = warn.mock.calls.map((call) => String(call[1]));
            return { outcomes, lines: lines.filter((line) => line.startsWith("each request")) };
        } finally {
            warn.mockRestore();
        }
    }
    const shape = refusal("unrecognized_request_shape");
    const failure = refusal("transform_failed");
    const unwritten = () => {
        throw new HostCallError(
            "terminal",
            "store: store: storage backend: disk I/O error",
            "transform_failed",
        );
    };
    const away = () => {
        throw new WaiterDetachedError("deadline");
    };
    const lostUnderway = () => {
        throw new HostCallError("terminal", "the connection closed", "internal_error");
    };
    const causeOf = (outcome: TransformPassOutcome) =>
        outcome.kind === "applied" ? "applied" : outcome.refusedFor;

    // Rejects a word at a failure that passes, silence at one that stays, and a count of one request sent twice.
    it.each<[string, Reply[], unknown[], number[]]>([
        [
            "a form that the daemon does not read",
            [shape, shape, shape],
            [undefined, "form", "form"],
            [],
        ],
        [
            "one request sent twice, and the next one",
            [shape, shape, shape],
            [undefined, undefined, "form"],
            [1],
        ],
        [
            "a failure three times in a row",
            Array.from({ length: 4 }, () => failure),
            [undefined, undefined, "failed", "failed"],
            [],
        ],
        [
            "a failure that passes",
            [shape, foldReply(null), shape, shape],
            [undefined, "applied", undefined, "form"],
            [],
        ],
        [
            "a daemon that is full",
            Array.from({ length: 4 }, () => refusal("queue_full")),
            [undefined, undefined, undefined, undefined],
            [],
        ],
        [
            "one cause behind another",
            [shape, shape, failure, failure, failure, shape, shape],
            [undefined, "form", undefined, undefined, "failed", undefined, "form"],
            [],
        ],
        [
            "two causes in turn",
            [shape, failure, shape, failure, shape, failure],
            Array.from({ length: 6 }, () => undefined),
            [],
        ],
    ])("says so of %s", async (_, answers, outcomes, again) => {
        const said = await told(answers, [], again);
        expect(said.outcomes).toStrictEqual(outcomes);
        const begins = outcomes.filter(
            (outcome, at) =>
                (outcome === "form" || outcome === "failed") && outcome !== outcomes[at - 1],
        );
        expect(said.lines).toHaveLength(begins.length);
    });

    // Rejects a refusal that is told for a daemon that is not up, and a count that such a pass sets back.
    it.each<[string, Reply[], unknown[]]>([
        ["ahead of the first refusal", [away, shape, shape], ["not up", undefined, "form"]],
        [
            "between two, and behind what was told",
            [shape, away, shape, away, shape, foldReply(null), shape],
            [undefined, "not up", "form", "not up", "form", "applied", undefined],
        ],
        [
            "where the last output goes out once more",
            [foldReply(null), shape, away, shape],
            ["applied", undefined, "not up", "form"],
        ],
        [
            "under a code that refuses too",
            [lostUnderway, lostUnderway, lostUnderway],
            ["not up", "not up", "not up"],
        ],
        [
            "beside a failure that needs three",
            [failure, away, failure, away, failure],
            [undefined, "not up", undefined, "not up", "failed"],
        ],
        [
            "beside a store that could not be written",
            [unwritten, away, unwritten, away, unwritten],
            [undefined, "not up", undefined, "not up", "unwritten"],
        ],
    ])("is counted without the requests of a daemon that is not up: %s", async (_, answers, expected) => {
        const host = plainHost(2);
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
            transform: [...answers],
        });
        const client = createTransformSessionClient({
            moduleClient: { ...moduleClient, hasSessionRoute: () => false },
        });
        const outcomes: unknown[] = [];
        for (const at of answers.keys()) {
            host.values.push({ id: `n${at}`, text: "a line" });
            const outcome = await pass(client, new TransformCaptureAdmission(), host);
            const isNotUp = outcome.kind === "declined" && outcome.isNotUp;
            if (isNotUp) expect(causeOf(outcome)).toBeUndefined();
            outcomes.push(isNotUp ? "not up" : causeOf(outcome));
        }
        expect(outcomes).toStrictEqual(expected);
    });

    // Rejects a cause that is read of what the message has become, and a pass that ends with an error over it.
    it.each([
        ["half of a character", "a line \ud83d..."],
        ["a value that JSON has no form for", 1n],
    ])("names the store by its own words where a message has turned into %s meanwhile", async (_, text) => {
        const host = plainHost(2);
        const changed = () => {
            (host.values.at(-1) as { text: unknown }).text = text;
            return unwritten();
        };
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
            transform: [changed, changed, changed],
        });
        const client = createTransformSessionClient({ moduleClient });
        const outcomes: unknown[] = [];
        for (const id of ["n1", "n2", "n3"]) {
            host.values.splice(2, host.values.length, { id, text: "a line" });
            outcomes.push(causeOf(await pass(client, new TransformCaptureAdmission(), host)));
        }
        expect(outcomes).toStrictEqual([undefined, undefined, "unwritten"]);
    });

    // Rejects a status that names half of a character on, when the message that held it is gone.
    it("names what is there now, behind a message that was taken back", async () => {
        const host = plainHost(2);
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
            transform: [shape, shape, shape],
        });
        const client = createTransformSessionClient({ moduleClient });
        const outcomes: unknown[] = [];
        for (const [id, text] of [
            ["n1", "a line \ud83d..."],
            ["n2", "a line"],
            ["n3", "a line"],
        ]) {
            host.values.splice(2, host.values.length, { id, text });
            outcomes.push(causeOf(await pass(client, new TransformCaptureAdmission(), host)));
        }
        expect(outcomes).toStrictEqual(["half", undefined, "form"]);
    });

    // Rejects a status that falls silent, or that a stopped turn sets back to its start.
    it("stands behind a turn that the user stopped", async () => {
        const host = plainHost(2);
        const turn = new AbortController();
        const stopped = () => {
            turn.abort();
            throw new Error("the call was given up");
        };
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
            transform: [shape, shape, stopped, shape],
        });
        const client = createTransformSessionClient({ moduleClient });
        const outcomes: unknown[] = [];
        for (const [at, isStopped] of [false, false, true, false].entries()) {
            host.values.push({ id: `n${at}`, text: "a line" });
            const admitted = new TransformCaptureAdmission().admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            const outcome = await client.run("ses", admitted.lease, {
                ...source(host),
                ...(isStopped ? { turn: turn.signal } : {}),
            });
            outcomes.push(causeOf(outcome));
        }
        expect(outcomes).toStrictEqual([undefined, "form", "form", "form"]);
    });

    // Rejects silence where no request can ever fit, and a word where another session holds the room.
    it.each([
        ["more than a pass may hold", 0, [undefined, undefined, "large", "large"]],
        [
            "what another session leaves no room for",
            1,
            [undefined, undefined, undefined, undefined],
        ],
    ])("says so of %s", async (_, others, expected) => {
        const maxBytes = 400_000;
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes });
        if (others > 0) {
            const other = admission.admit("another");
            if (!("lease" in other)) throw new Error("admission declined");
            expect(other.lease.reserve(maxBytes - 1_000)).toBe(true);
        }
        const host = plainHost(2);
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
        });
        const client = createTransformSessionClient({ moduleClient });
        const text = others > 0 ? "x".repeat(10_000) : "x".repeat(maxBytes);
        const outcomes: unknown[] = [];
        for (const at of expected.keys()) {
            host.values.push({ id: `n${at}`, text });
            const outcome = await pass(client, admission, host);
            outcomes.push(causeOf(outcome));
        }
        expect(outcomes).toStrictEqual(expected);
    });

    // Rejects a session that is told that it holds too much, where another one holds the room for the list of its ids.
    it("says nothing where another session leaves no room for the ids of the messages", async () => {
        const maxBytes = 400_000;
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes });
        const other = admission.admit("another");
        if (!("lease" in other)) throw new Error("admission declined");
        expect(other.lease.reserve(maxBytes - 8)).toBe(true);
        const host = plainHost(2);
        const gone = () => ({ anchors: [{ mid: "gone", sequence: 9 }] });
        const { client: moduleClient, calls } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => gone),
        });
        const client = createTransformSessionClient({ moduleClient });
        const outcomes: unknown[] = [];
        for (let at = 0; at < 4; at += 1) {
            host.values.push({ id: `n${at}`, text: "a line" });
            outcomes.push(causeOf(await pass(client, admission, host)));
        }
        expect(outcomes).toStrictEqual([undefined, undefined, undefined, undefined]);
        expect(calls.map(({ method }) => method)).toEqual(Array(4).fill("transform.boundary"));
    });

    // Rejects a count that stands still, since a message that no session holds has no id.
    it("counts a request whose newest message has no id, and one that is sent twice once", async () => {
        const host = plainHost(2);
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": Array.from({ length: 20 }, () => () => ({ anchors: [] })),
            transform: [shape, shape, shape],
        });
        const client = createTransformSessionClient({ moduleClient });
        const outcomes: unknown[] = [];
        for (const isAnother of [true, false, true]) {
            if (isAnother) host.values.push({ text: "a line" });
            outcomes.push(causeOf(await pass(client, new TransformCaptureAdmission(), host)));
        }
        expect(outcomes).toStrictEqual([undefined, undefined, "form"]);
    });

    it("names half of a character at the first refusal, by the message's id and none of its words", async () => {
        const half = await told([shape, shape], ["a line \ud83d..."]);
        expect(half.outcomes).toEqual(["half", "half"]);
        expect(half.lines).toEqual([
            "each request of the session is refused: message n0 holds half of a surrogate pair",
        ]);
        // A source file can spell the escape, and a whole emoji is none.
        const whole = await told([shape], ["\\ud83d and \u{1f600}"]);
        expect(whole.outcomes).toEqual([undefined]);
    });

    it("keeps the names inside of a message out of the log", async () => {
        const host = plainHost(2);
        const message = { details: { "a) name/of the\nuser's (own)": new Date(0) } };
        const deep = { id: "m3", text: "t", message };
        const { client: moduleClient } = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
        });
        const client = createTransformSessionClient({ moduleClient });
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        const debug = spyOn(logger.sessionLog, "debug").mockImplementation(() => {});
        try {
            host.values.push(deep);
            await pass(client, new TransformCaptureAdmission(), host);
            host.values.push({ id: "m4", text: "t" });
            const outcome = await pass(client, new TransformCaptureAdmission(), host);
            expect(outcome).toMatchObject({ refusedFor: "form" });
            expect(warn.mock.calls.map((call) => String(call[1]))).toEqual([
                "each request of the session is refused: rust session ses pass declined: unsupported_source (prototype at /2/message/details)",
            ]);
            const older = debug.mock.calls.map((call) => String(call[1]));
            expect(older.filter((line) => line.includes("pass declined"))).toEqual([
                "rust session ses pass declined: unsupported_source (prototype at /2/message/details)",
                "rust session ses pass declined: unsupported_source (prototype at /2/message/details)",
            ]);
        } finally {
            debug.mockRestore();
            warn.mockRestore();
        }
    });
});

describe("transform session client over plain data", () => {
    const MISSING = [{ named: "openai/gpt", taken: "openai/gpt-mini" }];
    it.each<[string, unknown, object]>([
        [
            "keeps failing",
            { fired: false, no_fire: "backoff", keeps_failing: true },
            { keepsFailing: true },
        ],
        [
            "has failed less often",
            { fired: false, no_fire: "backoff", keeps_failing: false },
            { keepsFailing: false },
        ],
        ["the daemon did not look at", { fired: false, no_fire: "native_authority" }, {}],
        ["is told in no form that is known", { keeps_failing: "yes" }, {}],
        ["is not told of", undefined, {}],
        [
            "has a notice of its own, since Pi has none of the models",
            { keeps_failing: true, refused_models: { models: MISSING, summarizer_stopped: true } },
            { refusedModels: { models: MISSING, summarizerStopped: true }, keepsFailing: false },
        ],
        [
            "keeps failing with the model that Pi has",
            { keeps_failing: true, refused_models: { models: MISSING } },
            { refusedModels: { models: MISSING, summarizerStopped: false }, keepsFailing: true },
        ],
    ])("reports whether the session's summaries keep failing: one that %s", async (_, history_summarizer, told) => {
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [
                (body) => ({
                    ...(foldReply(null)(body) as object),
                    ...(history_summarizer ? { history_summarizer } : {}),
                }),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        expect(await pass(client, new TransformCaptureAdmission(), plainHost(2))).toEqual({
            kind: "applied",
            boundary: null,
            ...told,
        });
    });

    describe("the word to the daemon that an answer was applied", () => {
        const [m7, m9] = [
            { mid: "m7", sequence: 3 },
            { mid: "m9", sequence: 4 },
        ];
        /** A session over ten messages, and what the daemon confirmed to its source. */
        function told(replies: Record<string, Reply[]>, lane?: Promise<void>) {
            const host = plainHost(10);
            const transport = fakeTransport(replies, lane);
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            const confirmed: unknown[] = [];
            const send = async (
                changes: Partial<TransformPassSource> = {},
            ): Promise<TransformPassOutcome> => {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const outcome = await client.run("ses", admitted.lease, {
                    ...source(host),
                    confirmed: (boundary) => void confirmed.push(boundary),
                    ...changes,
                });
                // The pass does not wait for the daemon's answer to the word.
                await Bun.sleep(0);
                return outcome;
            };
            const declared = () =>
                transport.calls
                    .filter(({ method }) => method === "transform")
                    .map(({ body }) => body.boundary);
            return { send, declared, confirmed, confirmations: transport.confirmations };
        }

        // Rejects a word for each answer, which would write the session's row at each pass, and a word for none,
        // which leaves the boundary of an applied answer out of the next walk.
        it("goes out once for a published answer that names another boundary than its request declared", async () => {
            const { send, declared, confirmed, confirmations } = told({
                "transform.boundary": [() => ({ anchors: [m7] })],
                transform: [foldReply(m7), foldReply(m9), foldReply(m9)],
            });
            // The request declares what the walk listed, and the answer names the same.
            expect(await send()).toEqual({ kind: "applied", boundary: m7 });
            expect(confirmations).toEqual([]);
            expect(await send()).toEqual({ kind: "applied", boundary: m9 });
            expect(confirmations).toEqual([m9]);
            expect(confirmed).toEqual([m9]);
            // The next request declares it, which says the same.
            expect(await send()).toEqual({ kind: "applied", boundary: m9 });
            expect(confirmations).toEqual([m9]);
            expect(declared()).toEqual([m7, m7, m9]);
        });

        it.each<[string, Reply]>([
            [
                "answers with an error",
                () => {
                    throw new HostCallError("terminal", "no store is open", "store_unavailable");
                },
            ],
            ["records nothing", () => ({ recorded: false })],
            ["answers in another form", () => ({ recorded: "true" })],
        ])("is no failure of the pass where the daemon %s", async (_, answer) => {
            const { send, declared, confirmed, confirmations } = told({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [foldReply(m7), foldReply(m7)],
                "transform.applied": [answer],
            });
            expect(await send()).toEqual({ kind: "applied", boundary: m7 });
            expect(confirmations).toEqual([m7]);
            expect(confirmed).toEqual([]);
            // The next request declares the boundary as before.
            expect(await send()).toEqual({ kind: "applied", boundary: m7 });
            expect(declared()).toEqual([null, m7]);
            expect(confirmations).toEqual([m7]);
        });

        // Rejects a word for an answer that came behind the stop of its turn: no request of the model held its
        // summary, and a process that starts behind it would begin there.
        it("goes out for no answer that came behind the stop of its turn", async () => {
            const turn = new AbortController();
            const { send, declared, confirmed, confirmations } = told({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [
                    (body) => {
                        turn.abort();
                        return foldReply(m7)(body);
                    },
                    foldReply(m7),
                ],
            });
            await send({ turn: turn.signal });
            expect(confirmations).toEqual([]);
            expect(confirmed).toEqual([]);
            // The next request declares the boundary, as it did before there was a word.
            expect(await send()).toEqual({ kind: "applied", boundary: m7 });
            expect(declared()).toEqual([null, m7]);
            expect(confirmations).toEqual([]);
        });

        // Rejects a look at the stop where the answer is published alone: the word goes out behind the receipts of
        // the answer's notes, and a turn that is stopped meanwhile sends no request either.
        it("goes out for no answer whose turn was stopped while a note's receipt was outstanding", async () => {
            const turn = new AbortController();
            const noted: Reply = (body) => ({
                ...(foldReply(m7)(body) as Record<string, unknown>),
                note_deliveries: [{ transform_pass_id: "pass-1" }],
            });
            const { send, confirmed, confirmations } = told({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [noted],
                "transform.ack": [
                    () => {
                        turn.abort();
                        return { ok: true };
                    },
                ],
            });
            // The answer is applied, and the receipt of its note has stopped the turn.
            expect(await send({ turn: turn.signal })).toMatchObject({
                kind: "applied",
                boundary: m7,
            });
            expect(turn.signal.aborted).toBe(true);
            expect(confirmations).toEqual([]);
            expect(confirmed).toEqual([]);
        });

        // Rejects a word that goes by the turn as it stood where the call was made: the transport sends the calls of
        // a session one behind the other, and a turn that is stopped while the word waits for its place has sent no
        // request.
        it("goes out for no answer whose turn was stopped while the word waited for its place", async () => {
            const turn = new AbortController();
            const lane = Promise.withResolvers<void>();
            const { send, confirmed, confirmations } = told(
                { "transform.boundary": [() => ({ anchors: [] })], transform: [foldReply(m7)] },
                lane.promise,
            );
            expect(await send({ turn: turn.signal })).toEqual({ kind: "applied", boundary: m7 });
            turn.abort();
            lane.resolve();
            await Bun.sleep(0);
            expect(confirmations).toEqual([]);
            expect(confirmed).toEqual([]);
        });

        // Rejects a client that tells nothing of an answer with a note: the word goes out once the note's receipt
        // has come, within the request's wait for it.
        it("goes out for an answer with a note once the receipt of the note has come", async () => {
            const noted: Reply = (body) => ({
                ...(foldReply(m7)(body) as Record<string, unknown>),
                note_deliveries: [{ transform_pass_id: "pass-1" }],
            });
            const { send, confirmations } = told({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [noted],
                "transform.ack": [() => ({ ok: true })],
            });
            expect(await send()).toMatchObject({ kind: "applied", boundary: m7 });
            expect(confirmations).toEqual([m7]);
        });
    });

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

    /** The ends of two folds, newest first. */
    const ENDS = [
        { mid: "m4", sequence: 2 },
        { mid: "m2", sequence: 1 },
    ] as const;
    const nothingFolded: Reply = () => ({ anchors: [] });
    const lost: Reply = () => {
        throw new Error("the connection is lost");
    };

    const refused: Reply = () => {
        throw new HostCallError("terminal", "refused", "transform_failed");
    };
    /** What each request declared and which messages it had, and how often the anchors were asked for. */
    function requestsOf(calls: { method: string; body: Record<string, unknown> }[]) {
        const sent = calls.filter((call) => call.method === "transform");
        return {
            boundaries: sent.map(({ body }) => body.boundary),
            newest: ids(sent.at(-1)?.body.native_messages),
            walks: calls.filter((call) => call.method === "transform.boundary").length,
        };
    }

    it("sends no boundary again behind such a request whose answer says nothing of what is in use", async () => {
        const unknown: Reply = () => ({ status: "boundary_unknown" });
        const unreadable: Reply = (body) => ({ ...(foldReply(null)(body) as object), boundary: 7 });
        for (const [name, answer] of Object.entries({ lost, refused, unknown, unreadable })) {
            const host = plainHost(6);
            const transport = fakeTransport({
                "transform.boundary": [nothingFolded],
                transform: [foldReply(null), answer, foldReply(ENDS[0]), foldReply(ENDS[0])],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            await pass(client, admission, host);
            // Behind `boundary_unknown` the whole goes out in the same pass, and here it ends ahead of that.
            const admitted = admission.admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            let prepared = 0;
            const plain = source(host);
            await client.run("ses", admitted.lease, {
                ...plain,
                prepare: async (...args) => {
                    prepared += 1;
                    if (prepared === 2) throw new Error("the inputs cannot be read");
                    return plain.prepare(...args);
                },
            });

            // The daemon has the messages from the first one on, so it sees the one that came in ahead of the folds.
            host.values.splice(1, 0, { id: "n1", text: "a message that no fold has read" });
            await pass(client, admission, host);
            expect(requestsOf(transport.calls), name).toEqual({
                boundaries: [null, null, null],
                newest: ["m1", "n1", "m2", "m3", "m4", "m5", "m6"],
                walks: 1,
            });
            await pass(client, admission, host);
            expect(requestsOf(transport.calls).boundaries.at(-1), name).toEqual(ENDS[0]);
        }
    });

    it("walks the anchors where a request from the first message on does not fit", async () => {
        const long = "word ".repeat(40_000);
        const oversized: Reply = () => {
            throw new HostCallError("not_sent", "the frame is too long", "frame_body_too_large");
        };
        for (const answers of [[refused, refused], [refused, lost, refused], [oversized], [lost]]) {
            const isRefused = answers.length > 1 || answers[0] === oversized;
            const nulls = [null, ...answers.map(() => null)];
            const host = plainHost(6);
            const transport = fakeTransport({
                "transform.boundary": [nothingFolded, () => ({ anchors: ENDS })],
                transform: [foldReply(null), ...answers, foldReply(ENDS[0])],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
            for (const _ of nulls) await pass(client, admission, host);
            if (!isRefused) {
                // The answer was lost, and by now the array holds more than a pass may.
                (host.values[0] as { text: string }).text = long;
                expect((await pass(client, admission, host)).kind).toBe("declined");
                expect(requestsOf(transport.calls)).toMatchObject({ boundaries: [null, null] });
            }
            expect((await pass(client, admission, host)).kind).toBe("applied");
            expect(requestsOf(transport.calls)).toEqual({
                boundaries: [...nulls, ENDS[0]],
                newest: ["m4", "m5", "m6"],
                walks: 2,
            });
        }
    });

    // Rejects a consumer that begins at an anchor which is not in use as at any other, and one that never does: the
    // session whose first summary's answer was lost, and whose array fits no request, would send nothing.
    it("begins at an anchor that is not in use only where none is in use and the array fits no request", async () => {
        const unused = { ...ENDS[0], in_use: false };
        const long = "word ".repeat(40_000);
        for (const isTooLong of [true, false]) {
            const host = plainHost(6);
            if (isTooLong) (host.values[0] as { text: string }).text = long;
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [unused] }), nothingFolded],
                transform: [foldReply(isTooLong ? ENDS[0] : null)],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
            expect((await pass(client, admission, host)).kind).toBe("applied");
            expect(requestsOf(transport.calls)).toEqual({
                boundaries: [isTooLong ? ENDS[0] : null],
                newest: isTooLong ? ["m4", "m5", "m6"] : ["m1", "m2", "m3", "m4", "m5", "m6"],
                walks: 2,
            });
            // The request declared the segment, which says that it is in use.
            await Bun.sleep(0);
            expect(transport.confirmations).toEqual([]);
        }
        // No place to begin at: an anchor that the array does not hold, which one walk tells, one beside an anchor that
        // is in use, and a page whose `in_use` has another form than `false`.
        const gone = { mid: "gone", sequence: 1 };
        for (const anchors of [[{ ...gone, in_use: false }], [unused, gone]]) {
            const host = plainHost(6);
            (host.values[0] as { text: string }).text = long;
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors }), nothingFolded],
                transform: [],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
            expect((await pass(client, admission, host)).kind).toBe("declined");
            const asked = transport.calls.map(({ method }) => method);
            expect(asked.filter((method) => method !== "transform.boundary")).toEqual([]);
        }
        // A page whose `in_use` has another form than `false` is no page: the pass ends at it, also where the array
        // from the first message fits a request, which a client that left the anchor out would send.
        {
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [{ ...ENDS[0], in_use: "false" }] })],
                transform: [foldReply(null)],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
            expect((await pass(client, admission, plainHost(6))).kind).toBe("declined");
            expect(transport.calls.map(({ method }) => method)).toEqual(["transform.boundary"]);
        }
        // Of two anchors that are not in use, the newest that the array holds.
        const host = plainHost(6);
        (host.values[0] as { text: string }).text = long;
        const older = { ...ENDS[1], in_use: false };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [{ mid: "gone", sequence: 2, in_use: false }, older] }),
                nothingFolded,
            ],
            transform: [foldReply(ENDS[1])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
        expect((await pass(client, admission, host)).kind).toBe("applied");
        expect(requestsOf(transport.calls)).toEqual({
            boundaries: [ENDS[1]],
            newest: ["m2", "m3", "m4", "m5", "m6"],
            walks: 2,
        });
    });

    // Rejects a pair that is declared again behind `boundary_unknown`: the daemon has said that it names nothing.
    it("walks anew where the daemon does not know the anchor that was not in use", async () => {
        const host = plainHost(6);
        (host.values[0] as { text: string }).text = "word ".repeat(40_000);
        const unknown: Reply = () => ({ status: "boundary_unknown" });
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [{ ...ENDS[0], in_use: false }] }),
                nothingFolded,
                () => ({ anchors: [ENDS[1]] }),
            ],
            transform: [unknown, foldReply(ENDS[1])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
        expect((await pass(client, admission, host)).kind).toBe("applied");
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [ENDS[0], ENDS[1]],
            walks: 3,
        });
    });

    // Rejects a rerun behind `boundary_unknown` that asks from the first message because that request had no answer:
    // the frame of that very request was refused, and the daemon holds another anchor by now.
    it("walks anew behind `boundary_unknown` also where the frame from the first message was refused", async () => {
        const oversized: Reply = () => {
            throw new HostCallError("not_sent", "the frame is too long", "frame_body_too_large");
        };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [{ ...ENDS[0], in_use: false }] }),
                nothingFolded,
                () => ({ anchors: [ENDS[1]] }),
            ],
            transform: [oversized, () => ({ status: "boundary_unknown" }), foldReply(ENDS[1])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
        expect((await pass(client, admission, plainHost(6))).kind).toBe("applied");
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [null, ENDS[0], ENDS[1]],
            walks: 3,
        });
    });

    // Rejects the anchor as a place to begin behind any failure of that kind: an answer has come, which says that
    // the request from the first message fit.
    it("begins at no anchor that is not in use behind an answer whose output the pass has no room for", async () => {
        const host = plainHost(6);
        // More rows than a pass holds, were it alone.
        const values = Array.from({ length: 40_000 }, (_, at) => ({
            id: `eidnara:synthetic:m${at}`,
            text: "",
        }));
        const vast: Reply = (body) => {
            const reply = foldReply(null)(body) as { operations: Record<string, unknown>[] };
            return { ...reply, operations: [{ op: "insert", values }, reply.operations[1]] };
        };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [{ ...ENDS[0], in_use: false }] }),
                nothingFolded,
            ],
            transform: [vast, foldReply(ENDS[0])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
        expect((await pass(client, admission, host)).kind).toBe("declined");
        expect(requestsOf(transport.calls).boundaries).toEqual([null]);
    });

    // Rejects a boundary that the client remembers ahead of a walk that is owed: a session whose array has grown past
    // a request would never be given its anchors.
    it("walks where a window from the first message is too large, also behind an answer that it could not publish", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [nothingFolded, () => ({ anchors: ENDS })],
            transform: [foldReply(null), foldReply(ENDS[0]), foldReply(ENDS[0])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission({ maxPasses: 4, maxBytes: 600_000 });
        expect((await pass(client, admission, host)).kind).toBe("applied");
        // The answer with the first fold cannot be published, so the client goes on without a boundary.
        const admitted = admission.admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        const sealed = { ...source(host), publicationRejection: () => "the array is sealed" };
        expect((await client.run("ses", admitted.lease, sealed)).kind).toBe("declined");
        // The array grows past a request. The pass that finds it so walks and begins at the fold.
        (host.values[0] as { text: string }).text = "word ".repeat(40_000);
        expect((await pass(client, admission, host)).kind).toBe("applied");
        expect(requestsOf(transport.calls)).toEqual({
            boundaries: [null, null, ENDS[0]],
            newest: ["m4", "m5", "m6"],
            walks: 2,
        });
    });

    it("sends no boundary again behind such a request while other sessions fill the pool or the connection", async () => {
        const crowded: Reply = () => {
            throw new HostCallError("not_sent", "other frames wait", "memory_cap");
        };
        // What the other session leaves is too little for a slot, for the messages, and for those behind the window.
        for (const [blocks, free] of [
            [1, 0],
            [1, 1_000],
            [200, 0],
            [200, 100],
            [1, undefined],
        ] as const) {
            const host = plainHost(6);
            const answers = free === undefined ? [lost, crowded] : [lost];
            const transport = fakeTransport({
                "transform.boundary": [nothingFolded, () => ({ anchors: ENDS })],
                transform: [...answers, foldReply(ENDS[0])],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            const send = async () => {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const measure = () => () => ({ blocks, bytes: 100 });
                return client.run("ses", admitted.lease, { ...source(host), measure });
            };
            expect((await send()).kind).toBe("declined");

            // The lost answer can have put a fold to use, and one of its messages is another one by now.
            host.values[1] = { id: "n2", text: "a message that no fold has read" };
            const other = admission.admit("other");
            if (!("lease" in other)) throw new Error("admission declined");
            if (free !== undefined) other.lease.reserve(admission.remainingBytes - free);
            expect((await send()).kind).toBe("declined");
            expect(client.state("ses").unanswered).toBe("again");
            other.lease.release();

            expect((await send()).kind).toBe("applied");
            const { boundaries, newest, walks } = requestsOf(transport.calls);
            expect(boundaries).toEqual([...answers.map(() => null), null]);
            expect(newest).toEqual(["m1", "n2", "m3", "m4", ...(blocks === 1 ? ["m5", "m6"] : [])]);
            expect(walks).toBe(1);
        }
    });

    it("sends no boundary again where other sessions leave no room for the answer to such a request", async () => {
        for (const boundary of [7, undefined]) {
            const host = plainHost(6);
            const admission = new TransformCaptureAdmission();
            const other = admission.admit("other");
            if (!("lease" in other)) throw new Error("admission declined");
            // The request is sent and answered. Then nothing is left for the arrays of the answer.
            const crowding: Reply = (body) => {
                other.lease.reserve(admission.remainingBytes);
                return { ...(foldReply(null)(body) as object), boundary };
            };
            const transport = fakeTransport({
                "transform.boundary": [nothingFolded, () => ({ anchors: ENDS })],
                transform: [crowding, foldReply(ENDS[0])],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            expect(await pass(client, admission, host)).toEqual({
                kind: "declined",
                servedLastApplied: false,
            });
            expect(host.published).toEqual([]);
            expect(client.state("ses").unanswered).toBe("again");
            other.lease.release();

            expect((await pass(client, admission, host)).kind).toBe("applied");
            expect(requestsOf(transport.calls)).toEqual({
                boundaries: [null, null],
                newest: ["m1", "m2", "m3", "m4", "m5", "m6"],
                walks: 1,
            });
        }
    });

    it("takes a request that was stopped ahead of its send for none that was refused", async () => {
        const host = plainHost(6);
        const turn = new AbortController();
        const stopped: Reply = () => {
            turn.abort();
            throw new HostCallError("not_sent", "the call was aborted", "aborted");
        };
        const transport = fakeTransport({
            "transform.boundary": [nothingFolded],
            transform: [foldReply(null), stopped, foldReply(ENDS[0])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const admitted = admission.admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        await client.run("ses", admitted.lease, { ...source(host), turn: turn.signal });
        await pass(client, admission, host);
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [null, null, null],
            walks: 1,
        });
    });

    it("goes on from no boundary that it did not declare last, whatever became of the answer", async () => {
        const [newer, older] = ENDS;
        const both: Reply = () => ({ anchors: ENDS });
        for (const isAnswered of [true, false]) {
            const host = plainHost(6);
            const transport = fakeTransport({
                "transform.boundary": [both, nothingFolded],
                transform: [foldReply(newer), isAnswered ? foldReply(null) : lost, foldReply(null)],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            await pass(client, admission, host);
            // Its message is gone, so none is in use as far as the walk says. The answer does not go out.
            const taken = host.values.splice(3, 1);
            const admitted = admission.admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            await client.run("ses", admitted.lease, {
                ...source(host),
                publicationRejection: () => "a frozen array",
            });
            expect(client.state("ses").boundary).toBe(isAnswered ? null : undefined);
            // The message is back, and the fold of before can be gone all the same.
            host.values.splice(3, 0, ...taken);
            await pass(client, admission, host);
            expect(requestsOf(transport.calls)).toMatchObject({
                boundaries: [newer, null, null],
                walks: 2,
            });
        }

        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [both, both, () => ({ anchors: [older] })],
            transform: [foldReply(newer), lost, foldReply(older)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const taken = host.values.splice(3, 1);
        await pass(client, admission, host);
        host.values.splice(3, 0, ...taken);
        await pass(client, admission, host);
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [newer, older, older],
            walks: 3,
        });
    });

    // Rejects a client that wraps the daemon's refusal as a declined discovery, one that names each terminal error of a
    // discovery so, one that sends a pass behind it, one that lets go of what it served last, and one that takes the
    // refusal at the walk's first page alone.
    it("ends a pass whose discovery the daemon refuses as one that it refuses, and declines behind any other error", async () => {
        const told = "not open on this route";
        for (const [code, unresolved, failureCount] of [
            ["session_unresolved", { sessionUnresolved: told }, 2],
            ["store_unavailable", {}, 0],
        ] as const) {
            const refused: Reply = () => {
                throw new HostCallError("terminal", told, code);
            };
            // The host holds no message of the first page's anchor, so the walk asks for the page behind it.
            const elsewhere: Reply = () => ({ anchors: [{ mid: "m0", sequence: 9 }] });
            const later = plainHost(6);
            const walk = fakeTransport({ "transform.boundary": [elsewhere, refused] });
            const walking = createTransformSessionClient({ moduleClient: walk.client });
            const behind = await pass(walking, new TransformCaptureAdmission(), later);
            expect(behind).toEqual({ kind: "declined", servedLastApplied: false, ...unresolved });
            expect(walk.calls.map(({ body }) => body.before_sequence)).toEqual([undefined, 9]);
            expect(later.published).toEqual([]);
            const host = plainHost(6);
            const transport = fakeTransport({
                "transform.boundary": [refused, () => ({ anchors: [ENDS[1]] }), refused],
                // The host holds no message of the fold that the daemon names, so the next pass discovers.
                transform: [foldReply({ mid: "m0", sequence: 2 })],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            const declined = { kind: "declined", ...unresolved } as const;
            const first = await pass(client, admission, host);
            expect(first).toEqual({ ...declined, servedLastApplied: false });
            expect(host.published).toEqual([]);
            expect(transport.calls.map(({ method }) => method)).toEqual(["transform.boundary"]);

            expect((await pass(client, admission, host)).kind).toBe("applied");
            const [applied = []] = host.published;
            host.values.push({ id: "m7", text: "message 7" });
            const last = await pass(client, admission, host);
            expect(last).toEqual({ ...declined, servedLastApplied: true });
            expect(host.published.at(-1)).toEqual([...applied, host.values[6]]);
            expect(transport.calls.map(({ method }) => method)).toEqual([
                "transform.boundary",
                "transform.boundary",
                "transform",
                "transform.boundary",
            ]);
            expect(client.state("ses")).toMatchObject({ failureCount });
            expect(admission.chargedBytes).toBe(0);
        }
    });

    // Of alice's route, what was served last goes out again behind each failure. Once the route goes by another name, or by
    // none, it does not, and the harness keeps its own array. Rejects a client that asks for the person at one of the
    // places alone, one that takes a missing name for any name, and one that keeps nobody's output from nobody.
    it("serves what it served last to the person whose route gave it, and to no other", async () => {
        const refusal: Reply = () => {
            throw new HostCallError("terminal", "not open on this route", "session_unresolved");
        };
        const nowhere = { mid: "m0", sequence: 2 };
        const busy: Reply = () => ({ status: "session_busy" });
        const failures = {
            "a refused discovery": [nowhere, [refusal], []],
            "a lost discovery": [nowhere, [lost], []],
            "a refused transform": [ENDS[1], [], [refusal]],
            "a refused transform from the first message on": [null, [], [refusal]],
            "a lost transform": [ENDS[1], [], [lost]],
            "a busy daemon": [ENDS[1], [], [busy]],
        } as const;
        for (const [name, [boundary, discovery, transform]] of Object.entries(failures)) {
            for (const [before, after] of [
                ["alice", "alice"],
                ["alice", "bob"],
                ["alice", undefined],
                [undefined, "alice"],
                [undefined, undefined],
            ]) {
                const host = plainHost(6);
                const transport = fakeTransport({
                    "transform.boundary": [
                        () => ({ anchors: boundary === ENDS[1] ? [ENDS[1]] : [] }),
                        ...discovery,
                    ],
                    transform: [foldReply(boundary, "her summary"), ...transform],
                });
                let person = before;
                const personOf = () => (person === undefined ? undefined : { name: person });
                const client = createTransformSessionClient({
                    moduleClient: { ...transport.client, personOf } as RustModeModuleClient,
                });
                const admission = new TransformCaptureAdmission();
                expect((await pass(client, admission, host)).kind).toBe("applied");
                host.values.push({ id: "m7", text: "message 7" });
                person = after;
                const outcome = await pass(client, admission, host);
                const isServed = before === after;
                // What this request carries beside its own messages: the summary that the first name's route gave, or nothing.
                const carried = JSON.stringify(host.published.slice(1)).includes("her summary");
                const said = [name, before, after, outcome.kind, carried];
                expect(said).toEqual([name, before, after, "declined", isServed]);
                expect(host.published).toHaveLength(isServed ? 2 : 1);
                expect(outcome).toMatchObject({ servedLastApplied: isServed });
                expect(admission.chargedBytes).toBe(0);
            }
        }
    });

    // Behind the daemon's refusal the pass looks at what was served last, and that look can fail or begin again. Rejects a
    // client that tells of the look's failure alone, one that asks for the anchors, or sends a pass, once more, and one that
    // counts the look's own failure for a refusal of the request.
    it.each([
        [
            "refusal",
            new HostCallError("terminal", "not open on this route", "session_unresolved"),
            { sessionUnresolved: "not open on this route" },
        ],
        [
            "silence",
            new HostCallError("outcome_unknown", "no answer", "request_deadline"),
            { noAnswer: true },
        ],
        ["start", new WaiterDetachedError("deadline"), { isNotUp: true }],
        // The daemon had the call and said so, which is no silence and no start.
        ["closed route", new HostCallError("outcome_unknown", "closed", "route_gone"), {}],
    ] as const)("tells of the daemon's %s where the look at what was served last fails or begins anew", async (_what, error, member) => {
        const refusal: Reply = () => {
            throw error;
        };
        const isSmall = (value: unknown) => (value as { text: string }).text === "cut";
        for (const edit of ["a duplicate id", "a window that ends elsewhere"]) {
            const host = plainHost(6);
            const transport = fakeTransport({
                "transform.boundary": [nothingFolded, refusal, refusal, nothingFolded],
                transform: [foldReply({ mid: "m0", sequence: 2 })],
            });
            const moduleClient = { ...transport.client, hasSessionRoute: () => false };
            const client = createTransformSessionClient({ moduleClient });
            const admission = new TransformCaptureAdmission();
            const run = () => {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const measure = () => (index: number) => ({
                    blocks: isSmall(host.values[index]) ? 1 : CAP_BLOCKS / 4,
                    bytes: 10,
                });
                return client.run("ses", admitted.lease, { ...source(host), measure });
            };
            expect((await run()).kind).toBe("applied");
            const published = host.published.length;
            host.values[1] =
                edit === "a duplicate id"
                    ? { id: "m1", text: "message 2" }
                    : { id: "m2", text: "cut" };
            expect([edit, await run()]).toEqual([
                edit,
                { kind: "declined", servedLastApplied: false, ...member },
            ]);
            expect(host.published).toHaveLength(published);
            const called = transport.calls.map(({ method }) => method);
            expect(called).toEqual(["transform.boundary", "transform", "transform.boundary"]);
            expect(admission.chargedBytes).toBe(0);
            // One refusal of the request itself is the first of its row, whatever the requests ahead of it met.
            for (const isAway of [true, false]) {
                host.values[1] = { id: "m1", text: "message 2" };
                host.values.push({ id: `n${host.values.length}`, text: "a line" });
                const again = await run();
                expect([edit, again]).toMatchObject([edit, isAway ? member : { kind: "declined" }]);
                expect(again).not.toHaveProperty("refusedFor");
            }
        }
    });

    // A pass of a session that was cleared ends as that alone, also where the daemon has refused its discovery: the session
    // is told of no refusal. It is cleared while the discovery is answered, and where the look at what was served
    // last begins anew behind the refusal. The control is the same pass with nothing cleared, which tells of the refusal.
    // Rejects a client that throws the refusal ahead of the check that the pass is still the session's, and one that
    // tells of the refusal behind a pass that ended as cleared.
    it("tells a session that was cleared of no refusal of its discovery", async () => {
        const told = "not open on this route";
        const isSmall = (value: unknown) => (value as { text: string }).text === "cut";
        for (const cleared of ["never", "in the discovery", "where the look begins anew"]) {
            const host = plainHost(6);
            let preflights = 0;
            const refusal: Reply = () => {
                if (cleared === "in the discovery") client.clear("ses");
                throw new HostCallError("terminal", told, "session_unresolved");
            };
            const transport = fakeTransport({
                "transform.boundary": [nothingFolded, refusal],
                transform: [foldReply({ mid: "m0", sequence: 2 })],
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const admission = new TransformCaptureAdmission();
            const run = () => {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const measure = () => (index: number) => ({
                    blocks: isSmall(host.values[index]) ? 1 : CAP_BLOCKS / 4,
                    bytes: 10,
                });
                // The first pass, the second, and the second where it begins anew.
                const preflight = async () => {
                    preflights += 1;
                    if (cleared === "where the look begins anew" && preflights === 3)
                        client.clear("ses");
                    return "/project";
                };
                return client.run("ses", admitted.lease, { ...source(host), measure, preflight });
            };
            expect((await run()).kind).toBe("applied");
            const published = host.published.length;
            // The window ends elsewhere now, so the look at what was served last begins anew.
            host.values[1] = { id: "m2", text: "cut" };
            const outcome = await run();
            expect([cleared, outcome, preflights]).toEqual([
                cleared,
                {
                    kind: "declined",
                    servedLastApplied: false,
                    ...(cleared === "never" ? { sessionUnresolved: told } : {}),
                },
                cleared === "in the discovery" ? 2 : 3,
            ]);
            expect(host.published).toHaveLength(published);
            const called = transport.calls.map(({ method }) => method);
            expect(called).toEqual(["transform.boundary", "transform", "transform.boundary"]);
        }
    });

    // The route can be opened anew under another name while the pass waits for the daemon. What the first name's route gave
    // goes out behind no failure then, and a request of the second name says nothing of it to the daemon, which could have
    // the client take messages over from it. Rejects a client that asks for the person ahead of the pass alone.
    it("takes nothing of what another name's route gave where the name changes during the pass", async () => {
        const host = plainHost(6);
        let person = "alice";
        const renamed: Reply = () => {
            person = "bob";
            throw new HostCallError("terminal", "not open on this route", "session_unresolved");
        };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [ENDS[1]] })],
            transform: [
                foldReply(ENDS[1], "her summary"),
                foldReply(ENDS[1], "her summary"),
                renamed,
                foldReply(ENDS[1], "his own"),
                foldReply(ENDS[1], "his own"),
            ],
        });
        const personOf = () => ({ name: person });
        const client = createTransformSessionClient({
            moduleClient: { ...transport.client, personOf } as RustModeModuleClient,
        });
        const admission = new TransformCaptureAdmission();
        const kinds: string[] = [];
        for (let count = 0; count < 5; count += 1)
            kinds.push((await pass(client, admission, host)).kind);
        expect(kinds).toEqual(["applied", "applied", "declined", "applied", "applied"]);
        const carried = host.published.map((sent) => JSON.stringify(sent).includes("her summary"));
        expect(carried).toEqual([true, true, false, false]);
        const named = transport.calls
            .filter(({ method }) => method === "transform")
            .map(({ body }) => Object.hasOwn(body, "previous_output_revision"));
        expect(named).toEqual([false, true, true, false, true]);
        expect(admission.chargedBytes).toBe(0);
    });

    it("serves what it served last behind a fold while the daemon does not answer to a request from the first message on", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: ENDS }), nothingFolded],
            transform: [foldReply(ENDS[0]), lost, lost],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const [applied = []] = host.published;
        const taken = host.values.splice(3, 1);
        expect(await pass(client, admission, host)).toMatchObject({ servedLastApplied: false });

        host.values.splice(3, 0, ...taken);
        host.values.push({ id: "m7", text: "message 7" });
        expect(await pass(client, admission, host)).toEqual({
            kind: "declined",
            servedLastApplied: true,
        });
        expect(host.published.at(-1)).toEqual([...applied, host.values[6]]);
        expect(client.state("ses")).toMatchObject({ consecutiveFailures: 2 });
        expect(admission.chargedBytes).toBe(0);
    });

    it("declares what the request before it declared behind an answer that it could not put into the request, without another walk", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [nothingFolded],
            transform: [foldReply(null), foldReply(ENDS[0]), foldReply(ENDS[0])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const admitted = admission.admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        const refused = await client.run("ses", admitted.lease, {
            ...source(host),
            publicationRejection: () => "a frozen array",
        });
        expect(refused.kind).toBe("declined");

        await pass(client, admission, host);
        // The answer that named a fold was not published, so no request declares that fold.
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [null, null, null],
            walks: 1,
        });
    });

    it("declares the fold that a walk found until an answer that names a later one is published", async () => {
        const host = plainHost(6);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [ENDS[1]] })],
            transform: [foldReply(ENDS[1]), foldReply(ENDS[0]), lost, foldReply(ENDS[0])],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const admitted = admission.admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        // The answer names the later fold, and the request cannot take it.
        const refused = await client.run("ses", admitted.lease, {
            ...source(host),
            publicationRejection: () => "a frozen array",
        });
        expect(refused.kind).toBe("declined");
        // The request behind it brings no answer, and the one behind that declares the walk's fold still.
        await pass(client, admission, host);
        await pass(client, admission, host);
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [ENDS[1], ENDS[1], ENDS[1], ENDS[1]],
            walks: 1,
        });
    });

    it("serves what it served last while the daemon is away", async () => {
        const host = plainHost(4);
        const transport = fakeTransport({
            "transform.boundary": [nothingFolded],
            transform: [foldReply(null), lost, lost, foldReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        await pass(client, admission, host);
        const [applied = []] = host.published;
        for (const id of ["m5", "m6"]) {
            host.values.push({ id, text: `message ${id}` });
            expect(await pass(client, admission, host)).toEqual({
                kind: "declined",
                servedLastApplied: true,
            });
            expect(host.published.at(-1)).toEqual([...applied, ...host.values.slice(4)]);
        }
        expect(await pass(client, admission, host)).toEqual({ kind: "applied", boundary: null });
        expect(requestsOf(transport.calls)).toMatchObject({
            boundaries: [null, null, null, null],
            walks: 1,
        });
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

    it("writes each pass as a fact: what the daemon decided, or why the plugin declined", async () => {
        const host = plainHost(6);
        const answer = foldReply({ mid: "m3", sequence: 1 });
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
            transform: [
                (body) => ({
                    ...(answer(body) as Record<string, unknown>),
                    served_from: "transform",
                    history_summarizer: {
                        fired: false,
                        no_fire: "trigger_false: 12 of /home/acme",
                    },
                }),
                () => ({ status: "session_busy", action: "SESSION_BUSY" }),
            ],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        const facts = spyOn(logger, "logFact");
        try {
            expect((await pass(client, admission, host)).kind).toBe("applied");
            expect((await pass(client, admission, host)).kind).toBe("declined");
            const turns = facts.mock.calls
                .filter(([kind]) => kind === "pass")
                .map(([kind, fields, sessionId]) => ({
                    sessionId,
                    ...checkedFields(kind, fields),
                }));
            expect(turns).toEqual([
                {
                    sessionId: "ses",
                    decision: "HARD",
                    served_from: "transform",
                    applied: true,
                    summary_begun: false,
                    no_summary: "trigger_false",
                    elapsed_ms: expect.any(Number),
                    daemon_ms: 0,
                    messages: expect.any(Number),
                },
                {
                    sessionId: "ses",
                    decision: "declined",
                    declined: "daemon_session_busy",
                    served_from: "last_applied",
                    applied: false,
                    elapsed_ms: expect.any(Number),
                    daemon_ms: 0,
                    messages: expect.any(Number),
                },
            ] as never);
        } finally {
            facts.mockRestore();
        }
    });

    it("tells of a summary that a pass began, and not of one whose run never started", async () => {
        const answer = foldReply({ mid: "m3", sequence: 1 });
        const facts = spyOn(logger, "logFact");
        try {
            for (const [summarizer, begun] of [
                [{ fired: true, started: true }, true],
                // The run goes on behind the pass.
                [{ fired: true }, true],
                [{ fired: true, started: false }, false],
                // One that an earlier pass began.
                [{ fired: false, no_fire: "busy" }, false],
                [{}, undefined],
                [undefined, undefined],
            ] as const) {
                facts.mockClear();
                const transport = fakeTransport({
                    "transform.boundary": [() => ({ anchors: [{ mid: "m3", sequence: 1 }] })],
                    transform: [
                        (body) => ({
                            ...(answer(body) as Record<string, unknown>),
                            ...(summarizer && { history_summarizer: summarizer }),
                        }),
                    ],
                });
                const client = createTransformSessionClient({ moduleClient: transport.client });
                await pass(client, new TransformCaptureAdmission(), plainHost(6));
                const [, fields] = facts.mock.calls.find(([kind]) => kind === "pass") ?? [];
                expect(fields?.summary_begun, JSON.stringify(summarizer)).toBe(begun as never);
            }
        } finally {
            facts.mockRestore();
        }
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
                () => {
                    throw new Error("the connection is lost");
                },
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

        // Nor is what was served last looked for behind a walk that fails.
        host.values.length = 500;
        idReads = 0;
        expect(await run()).toEqual({ kind: "declined", servedLastApplied: false });
        expect(idReads).toBe(0);
    });

    it("looks for nothing that was served last where the harness keeps its own array on a failed pass", async () => {
        const host = plainHost(1_000);
        const anchor = { mid: "m901", sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [anchor] }),
                () => {
                    throw new Error("the connection is lost");
                },
            ],
            transform: [foldReply(anchor)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        let idReads = 0;
        const run = () => {
            const admitted = admission.admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            const plain = source(host);
            return client.run("ses", admitted.lease, {
                ...plain,
                failOpen: false,
                host: {
                    length: host.values.length,
                    idAt: (index) => {
                        idReads += 1;
                        return host.values[index]?.id;
                    },
                },
            });
        };
        expect(await run()).toEqual({ kind: "applied", boundary: anchor });
        host.values.length = 900;
        idReads = 0;
        expect(await run()).toEqual({ kind: "declined", servedLastApplied: false });
        // Once for the boundary that is known, and not again for the output behind it.
        expect(idReads).toBe(900);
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
            [
                40_000,
                [9, 8],
                { kind: "declined", servedLastApplied: false, overLimit: expect.anything() },
            ],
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
            overLimit: expect.anything(),
        });
        expect(host.published).toEqual([]);
        expect(host.windows).toEqual([
            [1, 5],
            [0, 1],
        ]);
    });

    it("weighs what stands behind the window with what the pass sends and with what a decline sends", async () => {
        const host = plainHost(CAP_BLOCKS + HALF_CAP_BLOCKS);
        for (const value of host.values) value.text = "x".repeat(1_000);
        const bytes = (from: number, to: number) =>
            canonicalJsonLength(host.values.slice(from, to));
        // The window alone is under the limit, and with the rest of the host the request is over it.
        const window = bytes(0, CAP_BLOCKS);
        const whole = bytes(0, host.values.length);
        const limit = Math.round(((window + whole) / 2 / 3.5) * 1.25);
        const gate = {
            contextLimit: () => limit,
            measure: () => () => ({ blocks: 1, bytes: 10 }),
        };
        expect(await gatedPass(host, null, { reply: wideFoldReply(9), source: gate })).toEqual({
            kind: "declined",
            servedLastApplied: false,
            overLimit: expect.anything(),
        });
        // A fold that takes away more than it adds goes out, though the request stays over the limit.
        const folded = await gatedPass(host, null, {
            source: gate,
            reply: (body) => ({
                ...(wideFoldReply(9)(body) as Record<string, unknown>),
                operations: [
                    { op: "insert", values: [{ id: "eidnara:synthetic:m0", text: "summary" }] },
                    { op: "keep", source: "input", start: 1, count: CAP_BLOCKS - 1 },
                ],
            }),
        });
        expect(folded).toEqual({ kind: "applied", boundary: null });
        expect(ids(host.published.at(-1))).toEqual([
            "eidnara:synthetic:m0",
            ...ids(host.values.slice(1)),
        ]);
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
            overLimit: expect.anything(),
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
            overLimit: expect.anything(),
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
                get aloneBytes() {
                    return lease.aloneBytes;
                },
                get freeBytes() {
                    return lease.freeBytes;
                },
                reserve: (bytes) => !refuse && lease.reserve(bytes),
                reclaim: (bytes) => !refuse && lease.reclaim(bytes),
                reserveReclaimable: (bytes, reclaim) =>
                    !refuse && lease.reserveReclaimable(bytes, reclaim),
                giveBack: (bytes) => lease.giveBack(bytes),
                refund: () => lease.refund(),
                requestCancel: (reason) => lease.requestCancel(reason),
                release: () => lease.release(),
            }),
        });
        expect(outcome).toEqual({
            kind: "declined",
            servedLastApplied: false,
            overLimit: expect.anything(),
        });
        expect(host.published).toEqual([]);
        expect(host.windows.filter(([, end]) => end <= 190)).toHaveLength(1);
    });
});

describe("a request that would pass the model's limit", () => {
    const LIMIT = 10_000;
    /** Text of 1,000 tokens, at 3.5 bytes each. */
    const THOUSAND = "x y ".repeat(875);
    /** 9,800 counted, and "an answer" and a new message of 1,000 since. */
    const AHEAD = 10_803;

    interface CountedHost extends PlainHost {
        values: { id: string; text: string; tokens?: number; parts?: unknown[] }[];
    }

    /**
     * Ten messages, of which the last is an answer to a request that the provider counted as
     * `tokens`, and a new one of `added` thousand tokens.
     */
    function edgeHost(tokens: number, added = 1): CountedHost {
        const host: CountedHost = plainHost(8);
        for (const value of host.values) value.text = `${value.id} ${"word ".repeat(200)}`;
        host.values.push(
            { id: "m9", text: "what next" },
            { id: "m10", text: "an answer", tokens },
            { id: "m11", text: THOUSAND.repeat(added) },
        );
        return host;
    }

    type Summarizer = Record<string, unknown>;
    const BUSY: Summarizer = { fired: false, no_fire: "busy" };
    const FIRED: Summarizer = { fired: true, started: true };
    const TAKEN_UP: Summarizer = { fired: false, no_fire: "reattaching" };
    const IDLE: Summarizer = { fired: false, no_fire: "trigger_false" };
    const FAILED: Summarizer = { fired: false, no_fire: "backoff" };

    /** The daemon keeps the window as it is. */
    const whole =
        (summarizer: Summarizer): Reply =>
        (body) => ({
            status: "ok",
            action: "SOFT",
            boundary: body.boundary,
            base_revision: body.base_revision,
            output_revision: `edge-${outputCounter++}`,
            history_summarizer: summarizer,
            operations: [
                { op: "keep", source: "input", start: 0, count: ids(body.native_messages).length },
            ],
        });

    /** The daemon keeps the window and puts a block with `text` in front. */
    const withBlock =
        (summarizer: Summarizer, text: string): Reply =>
        (body) => {
            const kept = whole(summarizer)(body) as { operations: unknown[] };
            const insert = { op: "insert", values: [{ id: "eidnara:synthetic:memory", text }] };
            return { ...kept, operations: [insert, ...kept.operations] };
        };

    /** The daemon has the summary of the messages up to `mid`. */
    const foldedWith =
        (summarizer: Summarizer, mid = "m8"): Reply =>
        (body) => {
            const start = ids(body.native_messages).indexOf(mid) + 1;
            return {
                ...(whole(summarizer)(body) as Record<string, unknown>),
                action: "HARD",
                boundary: { mid, sequence: 1 },
                operations: [
                    { op: "insert", values: [{ id: "eidnara:synthetic:m0", text: "summary" }] },
                    {
                        op: "keep",
                        source: "input",
                        start,
                        count: ids(body.native_messages).length - start,
                    },
                ],
            };
        };
    const folded = foldedWith(IDLE);

    /** An answer that never comes. */
    const silent: Reply = () => new Promise(() => {});
    const lost: Reply = () => {
        throw Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
    };
    const alive: Reply = () => ({ ok: true, history_summarizer: { run_alive: true } });
    const over: Reply = () => ({ ok: true, history_summarizer: { run_alive: false } });
    const NOW = { forMs: 60_000, everyMs: 0, lastMs: 0 };

    function edge(
        host: CountedHost,
        replies: Reply[],
        looks: Reply[] = [],
        wait = NOW,
        sessionId = "ses",
        admission = new TransformCaptureAdmission(),
    ) {
        const discoveries: Reply[] = [() => ({ anchors: [] })];
        const transport = fakeTransport({
            "transform.boundary": discoveries,
            "session.status": looks,
            transform: replies,
        });
        /** Called when the last of `replies` has settled, ahead of what the client does with it. */
        const settled = { last: (): void => {} };
        const client = createTransformSessionClient({
            moduleClient: {
                async call(request) {
                    const answer = await transport.client.call(request);
                    if (request.method === "transform" && replies.length === 0) settled.last();
                    return answer;
                },
            },
            summaryWait: wait,
        });
        const told: string[] = [];
        const turn = new AbortController();
        const fields = { geometry: { usable_soft: LIMIT, usable_hard: LIMIT } };
        return {
            client,
            told,
            turn,
            settled,
            discoveries,
            /** The boundary that each request declared. */
            /** The boundary of each word that an answer was applied. */
            confirmations: transport.confirmations,
            declared: () =>
                transport.calls
                    .filter(({ method }) => method === "transform")
                    .map(({ body }) => body.boundary),
            /** What the client asked: a pass by the count that it gave, or a look. */
            asked: () =>
                transport.calls
                    .filter(({ method }) => method !== "transform.boundary")
                    .map(({ method, body }) => {
                        if (method !== "transform") return "look";
                        const usage = body.usage as Record<string, unknown> | undefined;
                        return usage?.current_total_input_tokens ?? "pass";
                    }),
            async send(changes: Partial<TransformPassSource> = {}): Promise<TransformPassOutcome> {
                const { activePasses, chargedBytes } = admission;
                const admitted = admission.admit(sessionId);
                if (!("lease" in admitted)) throw new Error("admission declined");
                // Like the rows of Pi: a value is made anew at each read, and the latest one is live.
                const made = new Map<number, unknown>();
                const outcome = await client.run(sessionId, admitted.lease, {
                    ...source(host, fields),
                    readWindow: (start, end) =>
                        host.values.slice(start, end).map((value, index) => {
                            const row = { ...value };
                            made.set(start + index, row);
                            return row;
                        }),
                    liveWindow: (start, end) =>
                        host.values
                            .slice(start, end)
                            .map((value, index) => made.get(start + index) ?? value),
                    requestTokensAt: (index) => host.values[index]?.tokens,
                    waits: (wait) => told.push(wait),
                    turn: turn.signal,
                    ...changes,
                });
                expect(admission.activePasses).toBe(activePasses);
                expect(admission.chargedBytes).toBe(chargedBytes);
                return outcome;
            },
        };
    }

    const all = (host: PlainHost) => ids(host.values);
    const FOLDED = ["eidnara:synthetic:m0", "m9", "m10", "m11"];

    it("waits for the summary with a look that begins no pass, and goes out with it", async () => {
        for (const summarizer of [BUSY, FIRED, TAKEN_UP]) {
            const host = edgeHost(LIMIT - 200);
            const { send, told, asked } = edge(
                host,
                [whole(summarizer), folded],
                [alive, alive, over],
            );
            expect((await send()).kind).toBe("applied");
            expect(host.published.map(ids)).toEqual([FOLDED]);
            expect(asked()).toEqual(["pass", "look", "look", "look", AHEAD]);
            expect(told).toEqual(["begins"]);
        }
    });

    /** The daemon has the summary of the messages up to m8, and no scan could read it. */
    const unread: Reply = (body) => {
        const reply = folded(body) as { operations: unknown[] };
        const value = { id: "eidnara:synthetic:m0", text: "<REDACTED:secret>" };
        return { ...reply, operations: [{ op: "insert", values: [value] }, reply.operations[1]] };
    };
    /** A harness that makes no room by itself behind a refusal. */
    const stays: Partial<TransformPassSource> = {
        textAhead: (value) => {
            const { id, text } = value as { id: string; text: string };
            return id.startsWith("eidnara:") ? text : undefined;
        },
        isRefused: () => false,
        longestInput: () => LIMIT,
        measure: () => () => ({ bytes: 1, blocks: 1 }),
    };

    it("goes out without the history where no scan could read the summary that it made room by", async () => {
        for (const [summarizer, looks] of [
            [BUSY, [over]],
            [IDLE, []],
        ] as const) {
            const host = edgeHost(LIMIT - 200);
            const bed = edge(host, [whole(summarizer), unread], [...looks]);
            const { send, told, asked } = bed;
            const outcome = await send(stays);
            expect(outcome).toMatchObject({ kind: "applied", isWithoutHistory: true });
            expect(host.published.map(ids)).toEqual([FOLDED]);
            expect(asked()).toEqual(["pass", ...looks.map(() => "look"), AHEAD]);
            expect(told).toEqual(looks.map(() => "begins"));
            // Neither the turns nor their summary went out, so the daemon is told of no applied answer.
            await Bun.sleep(0);
            expect(bed.confirmations).toEqual([]);
        }
    });

    it("goes out without it behind the time of the wait as well, once the answer is there", async () => {
        const host = edgeHost(LIMIT - 200);
        const wait = { forMs: 50, everyMs: 0, lastMs: 0 };
        const { send, asked } = edge(host, [whole(BUSY), unread], [over], wait);
        const outcome = await send({
            ...stays,
            isRefused() {
                const until = performance.now() + 60;
                while (performance.now() < until);
                return false;
            },
        });
        expect(outcome).toMatchObject({ kind: "applied", isWithoutHistory: true });
        expect(host.published.map(ids)).toEqual([FOLDED]);
        expect(asked()).toEqual(["pass", "look", AHEAD]);
    });

    it("takes no count for the length of the harness's messages that the daemon's own block brought over the limit", async () => {
        // The block has 1,000 of the 9,800 counted, and each new thousand is some 700 for sure.
        for (const [added, kind] of [
            [1, "declined"],
            [3, "applied"],
        ] as const) {
            const host = edgeHost(LIMIT - 200, added);
            const { send, asked } = edge(host, [withBlock(IDLE, THOUSAND), unread]);
            expect([added, (await send(stays)).kind]).toEqual([added, kind]);
            expect(host.published).toHaveLength(kind === "applied" ? 1 : 0);
            expect(asked()).toHaveLength(2);
        }
    });

    it("gives the daemon the count where no run is alive, and waits for the one that it begins by it", async () => {
        const host = edgeHost(LIMIT - 200);
        const { send, told, asked } = edge(
            host,
            [whole(IDLE), whole(FIRED), folded],
            [alive, over],
        );
        expect((await send()).kind).toBe("applied");
        expect(host.published.map(ids)).toEqual([FOLDED]);
        expect(asked()).toEqual(["pass", AHEAD, "look", "look", AHEAD]);
        expect(told).toEqual(["begins"]);
    });

    it("waits for nothing where the daemon begins no run", async () => {
        for (const summarizer of [IDLE, FAILED]) {
            const host = edgeHost(LIMIT - 200);
            const { send, told, asked } = edge(host, [whole(summarizer), whole(summarizer)]);
            expect((await send()).kind).toBe("applied");
            expect(ids(host.published.at(-1))).toEqual(all(host));
            expect(asked()).toEqual(["pass", AHEAD]);
            expect(told).toEqual([]);
        }
    });

    it("goes out as it is where the summary comes too late, begins no pass while the run is alive, and does not wait at that place again", async () => {
        // A pass more would bring nothing while the run is alive.
        for (const summarizer of [BUSY, TAKEN_UP]) {
            const host = edgeHost(LIMIT - 200);
            const looks = Array.from({ length: 1_000 }, () => alive);
            const { send, told, asked } = edge(host, [whole(summarizer), whole(BUSY)], looks, {
                forMs: 60_030,
                everyMs: 5,
                lastMs: 60_000,
            });
            expect((await send()).kind).toBe("applied");
            expect(ids(host.published.at(-1))).toEqual(all(host));
            expect(told).toEqual(["begins", "without"]);
            expect(asked().filter((what) => what !== "look")).toEqual(["pass"]);
            host.values.push(
                { id: "m12", text: "ok", tokens: LIMIT },
                { id: "m13", text: THOUSAND },
            );
            await send();
            expect(ids(host.published.at(-1))).toEqual(all(host));
            expect(asked().at(-1)).toBe("pass");
            expect(told).toHaveLength(2);
        }
    });

    it("does not wait again at the place that its own fold has moved to, where the time ran out behind it", async () => {
        // Four thousand tokens more, so that the fold of this pass alone does not make enough room.
        const host = edgeHost(LIMIT - 200, 4);
        const looks = Array.from({ length: 1_000 }, () => alive);
        const { send, told, asked } = edge(host, [foldedWith(BUSY), whole(BUSY)], looks, {
            forMs: 60_030,
            everyMs: 5,
            lastMs: 60_000,
        });
        expect((await send()).kind).toBe("applied");
        expect(ids(host.published.at(-1))).toEqual(FOLDED);
        expect(told).toEqual(["begins", "without"]);
        host.values.push({ id: "m12", text: "ok", tokens: LIMIT }, { id: "m13", text: THOUSAND });
        await send();
        expect(asked().filter((what) => what !== "look")).toEqual(["pass", "pass"]);
        expect(asked().at(-1)).toBe("pass");
        expect(told).toHaveLength(2);
    });

    it("goes out whole where the daemon does not say in time whether the run is alive, and at once where it does not say it", async () => {
        const refuse: Reply = () => {
            throw new Error("no such method");
        };
        const mute: Reply = () => ({ ok: true });
        // A pass more would bring nothing while the run can still be alive.
        for (const [looks, wait] of [
            [[silent], { forMs: 60_030, everyMs: 0, lastMs: 60_000 }],
            [[refuse], NOW],
            [[mute], NOW],
            [[alive, refuse], NOW],
            [[alive, mute], NOW],
        ] as const) {
            const host = edgeHost(LIMIT - 200);
            const { send, told, asked } = edge(host, [whole(TAKEN_UP)], [...looks], wait);
            expect((await send()).kind).toBe("applied");
            expect(ids(host.published.at(-1))).toEqual(all(host));
            expect(asked()).toEqual(["pass", ...looks.map(() => "look")]);
            expect(told).toEqual(["begins", "without"]);
        }
    });

    it("goes out whole where the run fails", async () => {
        const host = edgeHost(LIMIT - 200);
        const { send, told, asked } = edge(host, [whole(BUSY), whole(FAILED)], [alive, over]);
        expect((await send()).kind).toBe("applied");
        expect(ids(host.published.at(-1))).toEqual(all(host));
        expect(asked()).toEqual(["pass", "look", "look", AHEAD]);
        expect(told).toEqual(["begins", "without"]);
    });

    it("says of the memory block also beside the advice behind a wait in vain", async () => {
        const host = edgeHost(LIMIT - 200);
        const memory = "<project-memory>\nA rule.\n</project-memory>";
        const { send, told } = edge(host, [whole(BUSY), withBlock(FAILED, memory)], [alive, over]);
        const textAhead = (value: unknown) => {
            const { id, text } = value as { id: string; text?: string };
            return id.startsWith("eidnara:") ? text : undefined;
        };
        // The plugin's notice of it waits for its turn behind that advice.
        expect(await send({ textAhead })).toMatchObject({ kind: "applied", hasMemoryBlock: true });
        expect(told).toEqual(["begins", "without"]);
    });

    it("leaves the array of the harness as it is where the last pass gets no answer, or puts what it served last there", async () => {
        const lost: Reply = () => {
            throw new Error("the connection is gone");
        };
        for (const [last, wait] of [
            [silent, { forMs: 60, everyMs: 0, lastMs: 30 }],
            [lost, NOW],
        ] as const) {
            const first = edgeHost(LIMIT - 200);
            const cold = edge(first, [whole(BUSY), last], [over], wait);
            expect(await cold.send()).toEqual({ kind: "declined", servedLastApplied: false });
            expect(first.published).toEqual([]);
            expect(cold.told).toEqual(["begins", "without"]);

            const host = edgeHost(LIMIT - 5_000);
            const warm = edge(host, [folded, whole(IDLE), whole(BUSY), last], [over], wait);
            await warm.send();
            host.values.push({ id: "m12", text: "an answer", tokens: LIMIT - 4_000 });
            await warm.send();
            host.values.push(
                { id: "m13", text: "an answer", tokens: LIMIT - 200 },
                { id: "m14", text: THOUSAND },
            );
            const next = await warm.send();
            expect(next).toEqual({ kind: "declined", servedLastApplied: true });
            // From the end of the fold on.
            expect(ids(host.published.at(-1))).toEqual(all(host).slice(all(host).indexOf("m8")));
            expect(warm.told).toEqual(["begins", "without"]);
        }
    });

    it("says that the daemon gave no answer where the end of the wait cuts off its last pass, which the daemon has", async () => {
        await onStoppedClock({ jest, spyOn }, async (advance) => {
            const cutOff: Reply = () => {
                advance(60);
                throw new HostCallError("outcome_unknown", "cut", "aborted");
            };
            const wait = { forMs: 60, everyMs: 0, lastMs: 30 };
            const { send, told } = edge(edgeHost(LIMIT - 200), [whole(BUSY), cutOff], [over], wait);
            expect(await send()).toEqual({
                kind: "declined",
                servedLastApplied: false,
                noAnswer: true,
            });
            expect(told).toEqual(["begins", "without"]);
        });
    });

    it("gives the room of its pages back while it waits, so that another session fits beside it", async () => {
        const both = async (maxBytes: number) => {
            const admission = new TransformCaptureAdmission({ maxPasses: 2, maxBytes });
            const charged = { sent: 0, kept: 0, other: 0 };
            const noting =
                (name: "sent" | "other", reply: Reply): Reply =>
                (body) => {
                    charged[name] = admission.chargedBytes;
                    return reply(body);
                };
            const beside = edgeHost(LIMIT - 5_000);
            const other = edge(beside, [noting("other", whole(IDLE))], [], NOW, "b", admission);
            const kinds: string[] = [];
            const looked: Reply = async (body) => {
                charged.kept = admission.chargedBytes;
                kinds.push((await other.send()).kind);
                return over(body);
            };
            const host = edgeHost(LIMIT - 200);
            const waits = edge(
                host,
                [noting("sent", whole(BUSY)), folded],
                [looked],
                NOW,
                "a",
                admission,
            );
            kinds.push((await waits.send()).kind);
            expect(ids(host.published.at(-1))).toEqual(FOLDED);
            return { kinds, charged };
        };
        const { charged } = await both(Number.MAX_SAFE_INTEGER);
        // The other pass fits beside what is kept, with a little for its answer, and not beside the pages.
        const little = 4_096;
        expect(charged.sent - charged.kept).toBeGreaterThan(2 * little);
        expect((await both(charged.other + little)).kinds).toEqual(["applied", "applied"]);
    });

    it("ends with the turn that the user stops, at every step, and publishes nothing", async () => {
        const unknown: Reply = () => ({ status: "boundary_unknown", action: "BOUNDARY_UNKNOWN" });
        let stop = (): void => {};
        const stopping =
            (reply: Reply): Reply =>
            (body) => {
                setTimeout(() => stop(), 0);
                return reply(body);
            };
        for (const [name, passes, looks, asks] of [
            ["while it looks", [], [stopping(silent)], ["pass", "look"]],
            ["between two looks", [], [stopping(alive)], ["pass", "look"]],
            ["in the last pass", [stopping(silent)], [over], ["pass", "look", AHEAD]],
            [
                "while the daemon has the whole array",
                [unknown, stopping(silent)],
                [over],
                ["pass", "look", AHEAD, AHEAD],
            ],
        ] as const) {
            const host = edgeHost(LIMIT - 200);
            const { send, told, turn, asked } = edge(host, [whole(BUSY), ...passes], [...looks], {
                forMs: 1_200_000,
                everyMs: 600_000,
                lastMs: 0,
            });
            stop = () => turn.abort();
            const outcome = await send();
            expect([name, outcome]).toEqual([name, { kind: "declined", servedLastApplied: false }]);
            expect(host.published).toEqual([]);
            expect(asked()).toEqual([...asks]);
            expect(told).toEqual(["begins"]);
        }
    });

    it("says nothing of a wait where the user stopped the turn before it, and waits at the next try", async () => {
        const host = edgeHost(LIMIT - 200);
        const stopping: Reply = (body) => {
            turn.abort();
            return whole(BUSY)(body);
        };
        const { send, told, turn, asked, discoveries } = edge(
            host,
            [stopping, whole(BUSY), folded],
            [over],
        );
        expect(await send()).toEqual({ kind: "declined", servedLastApplied: false });
        expect(host.published).toEqual([]);
        expect(asked()).toEqual(["pass"]);
        expect(told).toEqual([]);

        // The same newest message again, in a turn of its own.
        discoveries.push(() => ({ anchors: [] }));
        const { signal } = new AbortController();
        expect((await send({ turn: signal })).kind).toBe("applied");
        expect(host.published.map(ids)).toEqual([FOLDED]);
        expect(asked()).toEqual(["pass", "pass", "look", AHEAD]);
        expect(told).toEqual(["begins"]);
    });

    it("says nothing of the end of a wait where the turn was stopped behind the last answer", async () => {
        const host = edgeHost(LIMIT - 200);
        const { send, told, turn, asked, settled } = edge(
            host,
            [whole(BUSY), whole(FAILED)],
            [over],
        );
        settled.last = () => turn.abort();
        expect(await send()).toEqual({ kind: "declined", servedLastApplied: false });
        expect(asked()).toEqual(["pass", "look", AHEAD]);
        expect(host.published).toEqual([]);
        expect(told).toEqual(["begins"]);
    });

    it("says nothing of a wait where another call has taken its place, and waits at the next try", async () => {
        const host = edgeHost(LIMIT - 200);
        const admission = new TransformCaptureAdmission();
        const replies = [whole(BUSY)];
        const { send, told, asked, settled, discoveries } = edge(
            host,
            replies,
            [over],
            NOW,
            "ses",
            admission,
        );
        let other: unknown;
        settled.last = () => {
            settled.last = () => {};
            other = admission.admit("ses");
        };
        expect(await send()).toEqual({ kind: "declined", servedLastApplied: false });
        expect(other).toEqual({ declined: "session_busy" });
        expect(asked()).toEqual(["pass"]);
        expect(host.published).toEqual([]);
        expect(told).toEqual([]);

        // The same newest message again.
        replies.push(whole(BUSY), folded);
        discoveries.push(() => ({ anchors: [] }));
        expect((await send()).kind).toBe("applied");
        expect(asked()).toEqual(["pass", "pass", "look", AHEAD]);
        expect(told).toEqual(["begins"]);
    });

    it("ends with the turn also where the harness does not name the directory again for the last pass", async () => {
        const host = edgeHost(LIMIT - 200);
        const { send, told, turn, asked } = edge(host, [whole(BUSY)], [over]);
        let reads = 0;
        const outcome = await send({
            preflight: () => {
                reads += 1;
                if (reads === 1) return Promise.resolve("/project");
                setTimeout(() => turn.abort(), 0);
                return new Promise(() => {});
            },
        });
        expect(outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(reads).toBe(2);
        expect(host.published).toEqual([]);
        expect(asked()).toEqual(["pass", "look"]);
        expect(told).toEqual(["begins"]);
    });

    it("waits once for a request, and not again for another try of it", async () => {
        const host = edgeHost(LIMIT - 200);
        const { send, told, asked } = edge(
            host,
            [whole(BUSY), whole(FAILED), whole(BUSY), whole(BUSY), folded],
            [over, over],
        );
        await send();
        expect(asked()).toEqual(["pass", "look", AHEAD]);
        // The request got no answer and goes out again, while a new run is under way.
        await send();
        expect(asked()).toHaveLength(4);
        expect(told).toEqual(["begins", "without"]);
        // The next request of the session can wait again.
        host.values.push(
            { id: "m12", text: "an answer", tokens: LIMIT - 200 },
            { id: "m13", text: THOUSAND },
        );
        await send();
        expect(asked().slice(4)).toEqual(["pass", "look", AHEAD]);
        expect(told).toEqual(["begins", "without", "begins"]);
        expect(ids(host.published.at(-1))[0]).toBe("eidnara:synthetic:m0");
    });

    it("does not wait again for a request whose last pass was lost, when that request is sent again", async () => {
        const lost: Reply = () => {
            throw new Error("the connection is gone");
        };
        const host = edgeHost(LIMIT - 200);
        const { send, told, asked } = edge(host, [whole(BUSY), lost, whole(BUSY)], [over, over]);
        expect((await send()).kind).toBe("declined");
        expect(asked()).toEqual(["pass", "look", AHEAD]);
        // Nothing was put in the place of the array, so nothing else tells this try from a new request.
        expect((await send()).kind).toBe("applied");
        expect(asked()).toEqual(["pass", "look", AHEAD, "pass"]);
        expect(told).toEqual(["begins", "without"]);
        expect(ids(host.published.at(-1))).toEqual(all(host));
    });

    describe("that cannot be compared with the one before it", () => {
        /** `thousands` messages of 3,500 bytes behind the first eight, on a branch of their own. */
        const branch = (thousands: number, tokens?: number): CountedHost["values"] => [
            ...edgeHost(0).values.slice(0, 8),
            { id: "n1", text: "an answer", ...(tokens === undefined ? {} : { tokens }) },
            ...Array.from({ length: thousands }, (_, n) => ({ id: `n${n + 2}`, text: THOUSAND })),
        ];
        const longest = { longestInput: () => LIMIT };

        it("waits for the summary behind a return to a long branch, by the text of the request", async () => {
            const host = edgeHost(3_000);
            const { send, told, asked } = edge(
                host,
                [folded, whole(IDLE), whole(FIRED), foldedWith(IDLE, "n9")],
                [alive, over],
            );
            await send(longest);
            // 59,500 bytes, 11,900 tokens at five bytes each.
            host.values = branch(17, 3_000);
            expect((await send(longest)).kind).toBe("applied");
            const passes = asked();
            const count = Number(passes[2]);
            expect(passes).toEqual(["pass", "pass", count, "look", "look", count]);
            expect(count).toBeGreaterThan(11_900);
            expect(count).toBeLessThan(12_200);
            expect(told).toEqual(["begins"]);
        });

        it("waits behind a return to a long branch where the edit took every summary away", async () => {
            // The daemon removed the summaries for a short branch, and the last answer of the long one is of a folded request.
            const long = [
                { id: "n1", text: "an answer", tokens: 3_000 },
                ...Array.from({ length: 17 }, (_, n) => ({ id: `n${n + 2}`, text: THOUSAND })),
            ];
            for (const isDeclined of [false, true]) {
                const host = edgeHost(3_000);
                const { send, told, asked, discoveries } = edge(
                    host,
                    [folded, isDeclined ? lost : whole(IDLE), whole(BUSY), foldedWith(IDLE, "n9")],
                    [over],
                );
                await send(longest);
                const none: Reply = () => ({ anchors: [] });
                discoveries.push(none, none);
                host.values = [
                    { id: "x1", text: "another way" },
                    { id: "x2", text: "go on" },
                ];
                expect((await send(longest)).kind).toBe(isDeclined ? "declined" : "applied");
                host.values = long;
                expect((await send(longest)).kind).toBe("applied");
                expect(told).toEqual(["begins"]);
                expect(ids(host.published.at(-1))[1]).toBe("n10");
                expect(Number(asked().at(-1))).toBeGreaterThan(LIMIT);
            }
        });

        it("waits behind a start where the answer brings the first fold, and where the harness holds the end of none", async () => {
            for (const [page, first] of [
                [{ anchors: [] }, foldedWith(BUSY, "n1")],
                [{ anchors: [{ mid: "gone", sequence: 1 }] }, whole(BUSY)],
            ] as const) {
                const host = edgeHost(0);
                host.values = branch(17);
                const { send, told, discoveries } = edge(
                    host,
                    [first, foldedWith(IDLE, "n9")],
                    [over],
                );
                discoveries.unshift(() => page);
                expect((await send(longest)).kind).toBe("applied");
                expect(told).toEqual(["begins"]);
            }
        });

        it("waits again at the first message where a fold has come and gone since the time ran out there", async () => {
            const host = edgeHost(LIMIT - 200);
            const { send, told, discoveries } = edge(
                host,
                [whole(BUSY), folded, whole(BUSY)],
                Array.from({ length: 1_000 }, () => alive),
                { forMs: 60_030, everyMs: 5, lastMs: 60_000 },
            );
            await send(longest);
            expect(told).toEqual(["begins", "without"]);
            host.values.push({ id: "m12", text: "ok" }, { id: "m13", text: "go on" });
            await send(longest);
            expect(told).toHaveLength(2);
            discoveries.push(() => ({ anchors: [] }));
            host.values = branch(17).slice(8);
            await send(longest);
            expect(told).toEqual(["begins", "without", "begins", "without"]);
        });

        it("waits for one summary behind the other while each brings a fold, and says so once", async () => {
            const [m8, n3] = [
                { mid: "m8", sequence: 1 },
                { mid: "n3", sequence: 1 },
            ];
            const anchored: Reply = () => ({ anchors: [m8] });
            for (const [replies, looks, told] of [
                // 11,900 tokens, 10,500 behind the first fold and 9,100 behind the second.
                [[whole(BUSY), foldedWith(FIRED, "n3"), foldedWith(IDLE, "n5")], 2, ["begins"]],
                // The answer with the first fold names no run, and is asked for one.
                [
                    [whole(BUSY), foldedWith(IDLE, "n3"), whole(FIRED), foldedWith(IDLE, "n5")],
                    2,
                    ["begins"],
                ],
                // No run comes behind the first fold, and none that brings another one.
                [[whole(BUSY), foldedWith(IDLE, "n3"), whole(IDLE)], 1, ["begins", "without"]],
                [[whole(BUSY), foldedWith(BUSY, "n3"), whole(BUSY)], 2, ["begins", "without"]],
            ] as const) {
                const host = edgeHost(0);
                host.values = branch(17);
                const bed = edge(
                    host,
                    [...replies],
                    Array.from({ length: looks }, () => over),
                );
                bed.discoveries.splice(0, 1, anchored);
                expect((await bed.send(longest)).kind).toBe("applied");
                expect(bed.told).toEqual([...told]);
                const asked = bed.asked();
                expect(asked.filter((what) => what === "look")).toHaveLength(looks);
                expect(asked).toHaveLength(looks + replies.length);
                // An attempt declares the answer that it takes the place of: the first fold comes with the second answer.
                expect(bed.declared()).toEqual(replies.map((_, at) => (at < 2 ? m8 : n3)));
            }
        });

        it("goes back to what it published last where no attempt of a pass is published", async () => {
            const [m8, n3] = [
                { mid: "m8", sequence: 1 },
                { mid: "n3", sequence: 1 },
            ];
            const host = edgeHost(0);
            host.values = branch(17);
            const replies = [folded, whole(BUSY), foldedWith(FIRED, "n3"), lost, whole(IDLE)];
            const bed = edge(host, replies, [over, over]);
            bed.discoveries.splice(0, 1, () => ({ anchors: [] }));
            expect((await bed.send()).kind).toBe("applied");
            // The second attempt brings a fold, and the third, which declares it, brings no answer.
            expect((await bed.send(longest)).kind).toBe("declined");
            await bed.send();
            expect(bed.declared()).toEqual([null, m8, m8, n3, m8]);
        });

        // Rejects a return to the shared cache, which holds nothing where the first attempt walked: the next pass
        // would walk again and be given the boundary that only the attempt declared.
        it("goes back to the boundary that a walk gave the first attempt where no attempt of a pass is published", async () => {
            const [m8, n3] = [
                { mid: "m8", sequence: 1 },
                { mid: "n3", sequence: 1 },
            ];
            const host = edgeHost(0);
            host.values = branch(17);
            const replies = [whole(BUSY), foldedWith(FIRED, "n3"), lost, whole(IDLE)];
            const bed = edge(host, replies, [over, over]);
            bed.discoveries.splice(0, 1, () => ({ anchors: [m8] }));
            expect((await bed.send(longest)).kind).toBe("declined");
            await bed.send();
            expect(bed.declared()).toEqual([m8, m8, n3, m8]);
        });

        // Rejects a return that a stopped pass skips: its attempt's boundary would stay, and the next request would
        // declare a summary that went into no request.
        it("goes back to what it published last where another call takes the place of an attempt", async () => {
            const [m8, n3] = [
                { mid: "m8", sequence: 1 },
                { mid: "n3", sequence: 1 },
            ];
            const host = edgeHost(0);
            host.values = branch(17);
            const admission = new TransformCaptureAdmission();
            const replies = [folded, whole(BUSY), foldedWith(FIRED, "n3"), whole(IDLE)];
            const bed = edge(host, replies, [over, over], NOW, "ses", admission);
            bed.discoveries.splice(0, 1, () => ({ anchors: [] }));
            expect((await bed.send()).kind).toBe("applied");
            // The third attempt declares the fold of the second, and another call takes its place as its answer comes.
            bed.settled.last = () => {
                bed.settled.last = () => {};
                admission.admit("ses");
            };
            expect((await bed.send(longest)).kind).toBe("declined");
            replies.push(whole(IDLE));
            await bed.send();
            expect(bed.declared()).toEqual([null, m8, m8, n3, m8]);
        });

        it("waits for it at the first request behind a start as well, where the session has a summary", async () => {
            const host = edgeHost(0);
            host.values = branch(17);
            const { send, told, discoveries } = edge(
                host,
                [whole(BUSY), foldedWith(IDLE, "n9")],
                [over],
            );
            discoveries.splice(0, 1, () => ({ anchors: [{ mid: "m8", sequence: 1 }] }));
            expect((await send(longest)).kind).toBe("applied");
            expect(told).toEqual(["begins"]);
        });

        it("waits for it too where one look at what stands behind the window takes most of the room of a pass", async () => {
            const host = edgeHost(0);
            host.values = branch(17);
            for (let n = 0; n < 40; n += 1) {
                const part = { type: "image", data: "x".repeat(0.6 * 2 ** 20) };
                host.values.push({ id: `p${n}`, text: "", parts: [part] });
            }
            const { send, told, asked, discoveries } = edge(
                host,
                [whole(BUSY), foldedWith(IDLE, "n9")],
                [over],
            );
            discoveries.splice(0, 1, () => ({ anchors: [{ mid: "m8", sequence: 1 }] }));
            // The window ends ahead of the pictures.
            const measure = () => (index: number) => ({
                bytes: index < 20 ? 1 : 2 * HALF_CAP_BYTES,
                blocks: 1,
            });
            expect((await send({ ...longest, measure })).kind).toBe("applied");
            expect(asked()).toEqual(["pass", "look", expect.any(Number)]);
            expect(told).toEqual(["begins"]);
        });

        it("judges an anchored candidate before reserving its optional retained copy", async () => {
            const maxBytes = 150_000;
            for (const mode of ["shrinks", "refused", "changed during the wait"] as const) {
                const host = plainHost(4);
                const prefix = { id: "m1", text: "word ".repeat(12_000) };
                host.values[0] = prefix;
                const window = host.values.slice(1);
                const words = mode === "shrinks" ? 7_500 : mode === "refused" ? 13_000 : 11_000;
                const block = { id: "eidnara:synthetic:memory", text: "note ".repeat(words) };
                const candidate = [block, ...window];
                const charged = chargeInvocation(candidate.map(canonicalJsonLength), {
                    headroomPermille: 250,
                    profile: "pi-heuristic",
                });
                expect(charged.chargedTokens).toBeGreaterThan(LIMIT);
                expect(canonicalJsonLength(candidate)).toBeGreaterThan(canonicalJsonLength(window));
                expect(block.text.length < prefix.text.length).toBe(mode !== "refused");
                expect(block.text.length < LIMIT * 5).toBe(mode === "shrinks");
                expect(prefix.text.length).toBeGreaterThan(LIMIT * 5);
                if (mode === "shrinks") {
                    const before = inspectReferenceableMessages([prefix]);
                    const retained = inspectReferenceableMessages(candidate);
                    if (!before.ok || !retained.ok) throw new Error("unreadable fixture");
                    // The small window has room for either operation, but not for both at once.
                    expect(Math.max(before.estimatedBytes, retained.estimatedBytes)).toBeLessThan(
                        maxBytes - 10_000,
                    );
                    expect(before.estimatedBytes + retained.estimatedBytes).toBeGreaterThan(
                        maxBytes,
                    );
                }
                const anchor = { mid: "m2", sequence: 1 };
                const look: Reply = (body) => {
                    if (mode === "changed during the wait") {
                        host.values[0] = { id: "m1", text: "word ".repeat(8_000) };
                        return {};
                    }
                    return over(body);
                };
                const { send, told, asked, discoveries } = edge(
                    host,
                    [withBlock(BUSY, block.text), foldedWith(IDLE, anchor.mid)],
                    [look],
                    NOW,
                    "ses",
                    new TransformCaptureAdmission({ maxPasses: 1, maxBytes }),
                );
                discoveries.splice(0, 1, () => ({ anchors: [anchor] }));
                const outcome = await send({
                    ...longest,
                    contextLimit: () => LIMIT,
                    measure: () => () => ({ bytes: 1, blocks: 1 }),
                });
                if (mode === "shrinks") {
                    expect(outcome).toEqual({ kind: "applied", boundary: anchor });
                    expect(host.published).toEqual([candidate]);
                    expect(asked()).toEqual(["pass"]);
                    expect(told).toEqual([]);
                } else if (mode === "refused") {
                    expect(outcome).toEqual({ kind: "applied", boundary: anchor });
                    expect(ids(host.published[0])).toEqual(["eidnara:synthetic:m0", "m3", "m4"]);
                    expect(asked()).toEqual(["pass", "look", expect.any(Number)]);
                    expect(told).toEqual(["begins"]);
                } else {
                    expect(outcome).toEqual({
                        kind: "declined",
                        servedLastApplied: false,
                        overLimit: expect.anything(),
                    });
                    expect(host.published).toEqual([]);
                    expect(asked()).toEqual(["pass", "look"]);
                    expect(told).toEqual(["begins", "without"]);
                }
            }
        });

        it("counts the array of the harness where the answer of the daemon is too large to go out", async () => {
            const host = edgeHost(0);
            // 9,800 tokens at five bytes each, and with the block of the daemon 10,500.
            host.values = [...branch(14).slice(0, 8), ...branch(14).slice(9)];
            for (const value of host.values.slice(0, 8)) value.text = "";
            const { send, told, asked, discoveries } = edge(host, [
                withBlock(IDLE, THOUSAND),
                withBlock(IDLE, THOUSAND),
            ]);
            discoveries.splice(0, 1, () => ({ anchors: [{ mid: "m8", sequence: 1 }] }));
            const outcome = await send({ ...longest, contextLimit: () => LIMIT });
            expect(outcome).toEqual({
                kind: "declined",
                servedLastApplied: false,
                overLimit: expect.anything(),
            });
            expect(asked()).toEqual(["pass"]);
            expect(told).toEqual([]);
        });

        it("goes out at once where its text can fit, where the provider took more, and where the session has no summary", async () => {
            const anchored: Reply = () => ({ anchors: [{ mid: "m8", sequence: 1 }] });
            for (const [thousands, tokens, look] of [
                [13, 3_000, anchored],
                [17, LIMIT + 1, anchored],
                [17, undefined, () => ({ anchors: [] })],
            ] as const) {
                const host = edgeHost(0);
                host.values = branch(thousands, tokens);
                const { send, told, asked, discoveries } = edge(host, [whole(BUSY)]);
                discoveries.splice(0, 1, look);
                expect((await send(longest)).kind).toBe("applied");
                expect(asked()).toEqual(["pass"]);
                expect(told).toEqual([]);
            }
        });
    });

    describe("under a gate that has the provider's count", () => {
        const USABLE = 27_904;
        /** 46 percent of a window of 32,000 tokens. */
        const COUNTED = 14_720;
        const ENGLISH = "The harbour crew paints the northern pier before the winter storms. ";
        const JAPANESE = "港の作業員は冬の嵐が来る前に北の桟橋を塗る。";
        /** 1,750 bytes are 500 tokens, at 3.5 bytes each. */
        const RULES = "Name each boat by its berth. ".repeat(70).slice(0, 1_750);

        /** `bytes` of text at least, an answer to a request of `tokens`, and 7 bytes since: 2 tokens. */
        function talk(sentence: string, bytes: number, tokens?: number): CountedHost {
            const host: CountedHost = plainHost(8);
            const times = Math.ceil(bytes / 8 / Buffer.byteLength(sentence));
            for (const value of host.values) value.text = sentence.repeat(times);
            host.values.push(
                { id: "m9", text: "ok", ...(tokens === undefined ? {} : { tokens }) },
                { id: "m10", text: "go on" },
            );
            return host;
        }
        const english = (tokens?: number) => talk(ENGLISH, 78_000, tokens);
        const japanese = (tokens?: number, bytes = 44_000) => talk(JAPANESE, bytes, tokens);

        /** The next answer and the next message, 7 bytes again. */
        const goOn = (host: CountedHost, at: number, tokens?: number) =>
            host.values.push(
                { id: `a${at}`, text: "ok", ...(tokens === undefined ? {} : { tokens }) },
                { id: `u${at}`, text: "go on" },
            );

        /** How an end of the request before is reported: whether it was answered, and the id of the row that ended. */
        type Ended = [answered: boolean, rowId?: string];
        /** A session whose daemon puts one of `blocks` in front of each request, and what its log says of it. */
        function gated(host: CountedHost, blocks: (string | Reply)[], anchors: unknown[] = []) {
            const { send, discoveries, client } = edge(
                host,
                blocks.map((block) => (typeof block === "string" ? withBlock(IDLE, block) : block)),
            );
            discoveries.splice(0, 1, ...blocks.map(() => () => ({ anchors })));
            return async (changes: Partial<TransformPassSource> = {}, ends: Ended[] = [[true]]) => {
                const lines: string[] = [];
                const log = (["info", "warn", "debug"] as const).map((level) =>
                    spyOn(logger.sessionLog, level).mockImplementation((_, line) => {
                        lines.push(line);
                    }),
                );
                try {
                    for (const end of ends) client.settle("ses", ...end);
                    const outcome = await send({
                        ...stays,
                        contextLimit: () => USABLE,
                        longestInput: () => undefined,
                        prepare: async () => ({ fields: {} }),
                        ...changes,
                    });
                    const passLine = lines.find((line) => line.startsWith("rust pass:")) ?? "";
                    const [, branch, charged] =
                        /admission=(\w+) .*invocation_charged=(\d+)/.exec(passLine) ?? [];
                    return {
                        outcome,
                        branch,
                        charged: Number(charged),
                        decline: lines.find((line) => line.includes("invocation_budget")),
                    };
                } finally {
                    for (const spy of log) spy.mockRestore();
                }
            };
        }
        /** The charge of `host` behind a block, worked from the JSON of its rows. */
        const chargeOf = (host: CountedHost, block: string) => {
            const rows = [{ id: "eidnara:synthetic:memory", text: block }, ...host.values];
            const bytes = rows.reduce(
                (sum, row) => sum + Buffer.byteLength(JSON.stringify(row)),
                0,
            );
            return Math.ceil(Math.ceil(bytes / 3.5) * 1.25);
        };
        const over = (tokens: number, isAloneOver = false) => ({
            kind: "declined",
            servedLastApplied: false,
            overLimit: { tokens, usable: USABLE, isAloneOver },
        });

        // Rejects the charge as the judge. Any other divisor that lets the English one in lets the shorter Japanese one of
        // the next test in as well, which the provider's count puts over the limit.
        it("keeps the block of a request under the usable tokens, in English and in Japanese, also behind a declined one", async () => {
            for (const [make, isOver] of [
                [english, true],
                [japanese, false],
            ] as const) {
                const first = make(COUNTED);
                const grew = isOver ? { grew: true } : {};
                expect(await gated(first, [RULES])()).toEqual({
                    outcome: { kind: "applied", boundary: null, ...grew },
                    branch: "fits",
                    charged: chargeOf(first, RULES),
                    decline: undefined,
                });
                expect(chargeOf(first, RULES) > USABLE).toBe(isOver);

                const host = make(COUNTED);
                const request = gated(host, [RULES, RULES]);
                const declined = await request({ contextLimit: () => 14_000 });
                expect(declined.outcome).toEqual({
                    ...over(15_222),
                    overLimit: { tokens: 15_222, usable: 14_000, isAloneOver: false },
                });
                goOn(host, 1, COUNTED + 40);
                const { outcome, branch } = await request();
                expect([outcome.kind, branch]).toEqual(["applied", "fits"]);
                expect(ids(host.published.at(-1))[0]).toBe("eidnara:synthetic:memory");
            }
        });

        // Rejects a gate that reads the count only to admit, and one that puts the headroom on it. Each total is the count,
        // 2 tokens since, and 500 of the block.
        it("does not take a request for fitting that the count puts over the limit, though its charge is under it", async () => {
            for (const [tokens, total] of [
                [27_402, 27_904],
                [27_403, 27_905],
                [27_500, 28_002],
                [USABLE + 1_000, 29_406],
            ] as const) {
                const host = japanese(tokens, 70_000);
                const charge = chargeOf(host, RULES);
                expect(charge).toBeLessThan(USABLE);
                const { outcome, branch, charged, decline } = await gated(host, [RULES])();
                expect(charged).toBe(charge);
                if (total <= USABLE) expect([outcome.kind, branch]).toEqual(["applied", "fits"]);
                else {
                    expect([outcome, branch]).toEqual([over(total), "declined"]);
                    expect(decline).toContain(
                        `(${charge} charged tokens, ${total} counted, over ${USABLE}, growing from`,
                    );
                    expect(decline).toContain("under pi-heuristic utf8-bytes-div-3.5-v1");
                }
            }
        });

        // Rejects a gate that counts the block once more behind each request that carried it.
        it("counts the block once where the request before had it", async () => {
            for (const [tokens, total] of [
                [27_902, 27_904],
                [27_903, 27_905],
            ] as const) {
                const host = japanese(COUNTED);
                const request = gated(host, [RULES, RULES]);
                expect((await request()).branch).toBe("fits");
                goOn(host, 1, tokens);
                const { outcome, branch } = await request();
                if (total <= USABLE) expect([outcome.kind, branch]).toEqual(["applied", "fits"]);
                else expect([outcome, branch]).toEqual([over(total), "declined"]);
            }
        });

        // Rejects a record of the harness's own array for a request that went out as the last output. By that record the
        // next gate adds the block to a count that holds it, 28,404 and 28,405. Behind a compaction of the harness it sets
        // the count aside, and the charge keeps the English session out.
        it("counts the block once where the request before was the last output, sent again behind a busy daemon", async () => {
            const busy: Reply = () => ({ status: "session_busy" });
            for (const [make, isCompacted, tokens, total] of [
                [japanese, false, 27_902, 27_904],
                [japanese, false, 27_903, 27_905],
                [english, true, 27_902, 27_904],
                [english, true, 27_903, 27_905],
            ] as const) {
                const host = make(COUNTED);
                const request = gated(host, [RULES, busy, RULES]);
                expect((await request()).branch).toBe("fits");
                goOn(host, 1, COUNTED);
                expect((await request()).outcome).toEqual({
                    kind: "declined",
                    servedLastApplied: true,
                });
                goOn(host, 2, tokens);
                const { outcome, branch, charged } = await request({
                    isCompacted: () => isCompacted,
                });
                expect(charged > USABLE).toBe(isCompacted);
                if (total <= USABLE) expect([outcome.kind, branch]).toEqual(["applied", "fits"]);
                else expect([outcome, branch]).toEqual([over(total), "declined"]);
            }
        });

        // Rejects a count that is left alone once a session has folds. By the charge both requests are over the limit.
        it("keeps the count in a session with summaries, where the request before is on record", async () => {
            for (const [tokens, total] of [
                [27_902, 27_904],
                [27_903, 27_905],
            ] as const) {
                const host = talk(ENGLISH, 100_000, COUNTED);
                host.values[0] = { id: "m1", text: "hi" };
                const fold = foldedWith(IDLE, "m1");
                const request = gated(host, [fold, fold]);
                expect((await request()).outcome.kind).toBe("applied");
                goOn(host, 1, tokens);
                const { outcome, branch, charged } = await request();
                expect(charged).toBeGreaterThan(USABLE);
                if (total <= USABLE) expect([outcome.kind, branch]).toEqual(["applied", "fits"]);
                else expect([outcome, branch]).toEqual([over(total), "declined"]);
            }
        });

        // Rejects a charge as the judge of what is sent again. The English one is over the usable tokens by it.
        it("judges the last output by the count too, where the daemon is busy", async () => {
            const busy: Reply = () => ({ status: "session_busy" });
            for (const [tokens, total] of [
                [COUNTED, 14_722],
                [27_903, 27_905],
            ] as const) {
                const host = english(COUNTED);
                const request = gated(host, [RULES, busy]);
                expect((await request()).branch).toBe("fits");
                goOn(host, 1, tokens);
                const { outcome, branch } = await request();
                const isServed = total <= USABLE;
                expect([outcome, branch]).toEqual(
                    isServed
                        ? [{ kind: "declined", servedLastApplied: true }, "fits"]
                        : [over(total), "declined"],
                );
                expect(host.published).toHaveLength(isServed ? 2 : 1);
            }
        });

        // Rejects a fold that is taken for one of before this answer, by which the count could not be compared.
        it("judges the last output by the count behind an answer that brings the session's first fold", async () => {
            const host = english(COUNTED);
            const unreadable: Reply = (body) => {
                const reply = unread(body) as { operations: unknown[] };
                return { ...reply, boundary: { mid: "m9", sequence: 1 } };
            };
            const request = gated(host, [RULES, RULES, unreadable]);
            expect((await request()).branch).toBe("fits");
            goOn(host, 1, COUNTED);
            expect((await request({ contextLimit: () => 14_000 })).branch).toBe("declined");
            goOn(host, 2, COUNTED);
            const { outcome, branch } = await request();
            expect([outcome, branch]).toEqual([
                { kind: "declined", servedLastApplied: true },
                "fits",
            ]);
        });

        // The first request is let in by its count alone. Rejects a hold that such a request does not begin, one that the end
        // of an older row begins or keeps from beginning, also behind a message of more than 70,000 bytes, and one that sets
        // the count aside where that is over the limit.
        it("holds additions back by the charge behind a counted request without an answer, and lets no count over the limit in", async () => {
            for (const [ends, latest, tokens, limit, expected] of [
                [[[true]], 5, COUNTED, 16_000, "fits"],
                [[[false]], 5, COUNTED, 16_000, "declined"],
                [[[false]], 5, 15_998, 16_000, "declined"],
                [[[false, "m9"], [true]], 5, COUNTED, 16_000, "fits"],
                [[[false, "m9"], [true]], 80_000, 38_100, 40_000, "fits"],
                [[[true, "m9"], [false]], 80_000, 38_100, 40_000, "declined"],
                [[[false]], 5, COUNTED, USABLE, "fits"],
                [[[false]], 5, 27_903, USABLE, "declined"],
            ] as [Ended[], number, number, number, string][]) {
                const host = japanese(COUNTED);
                host.values[9] = { id: "m10", text: "w".repeat(latest) };
                const rows = (contextLimit: number): Partial<TransformPassSource> => ({
                    contextLimit: () => contextLimit,
                    userBytesAt: (index) => {
                        const { id = "", text = "" } = host.values[index] ?? {};
                        return id === "m9" || id.startsWith("a") ? null : text.length;
                    },
                });
                const request = gated(host, [RULES, RULES]);
                const first = await request(rows(latest > 5 ? 40_000 : 16_000));
                expect([first.outcome, first.branch]).toEqual([
                    { kind: "applied", boundary: null, grew: true },
                    "fits",
                ]);
                goOn(host, 1, tokens);
                const { branch } = await request(rows(limit), ends);
                expect([ends, latest, tokens, branch]).toEqual([ends, latest, tokens, expected]);
            }
        });

        /** Limits between the count and the charge of `japanese`, with a host that names its answers. */
        const below = { contextLimit: () => 16_000, userBytesAt: () => null };
        const foldedAt =
            (mid: string): Reply =>
            (body) => ({
                ...(withBlock(IDLE, RULES)(body) as Record<string, unknown>),
                boundary: { mid, sequence: 1 },
            });

        // Rejects a record of a request that never went out, which the next pass would take for one without an answer.
        it("lets a turn that the user stopped ahead of its request begin no hold", async () => {
            const host = japanese(COUNTED);
            const turn = new AbortController();
            const stopped: Reply = (body) => {
                turn.abort();
                return withBlock(IDLE, RULES)(body);
            };
            const request = gated(host, [stopped, RULES]);
            expect((await request({ ...below, turn: turn.signal })).outcome.kind).toBe("applied");
            expect((await request(below, [])).branch).toBe("fits");
        });

        // Rejects a hold that stands behind no known fold, so that no later one is another.
        it("ends the hold of an output that went out again at the first fold behind it", async () => {
            const host = japanese(COUNTED);
            const busy: Reply = () => ({ status: "session_busy" });
            const request = gated(host, [RULES, busy, foldedAt("m1"), RULES]);
            expect((await request()).branch).toBe("fits");
            goOn(host, 1, COUNTED);
            const again = await request(below);
            expect(again.outcome).toEqual({ kind: "declined", servedLastApplied: true });
            goOn(host, 2, COUNTED);
            expect((await request({}, [[false]])).branch).toBe("fits");
            goOn(host, 3, COUNTED);
            expect((await request(below)).branch).toBe("fits");
        });

        // Rejects an older answer whose error puts the hold back behind its own fold, so that the next fitting request ends it.
        it("keeps the hold of a request without a reported end from the late error of the answer before it", async () => {
            const host = japanese(COUNTED);
            const request = gated(host, [RULES, foldedAt("m1"), RULES, RULES, RULES]);
            expect((await request(below)).branch).toBe("fits");
            goOn(host, 1, COUNTED);
            expect((await request(below, [[true, "n1"]])).branch).toBe("fits");
            goOn(host, 2, COUNTED);
            expect((await request(below, [])).branch).toBe("declined");
            goOn(host, 3, COUNTED);
            expect((await request({}, [[false, "n1"]])).branch).toBe("fits");
            goOn(host, 4, COUNTED);
            expect((await request(below)).branch).toBe("declined");
        });

        // Rejects a plain read of the host's objects ahead of the check of what was captured.
        it("reads no message for the count that has changed since the last output or this window was taken", async () => {
            for (const changed of ["output", "window"] as const) {
                const host = english(COUNTED);
                let reads = 0;
                const busy: Reply = () => {
                    const value =
                        changed === "output" ? host.published[0]?.[0] : host.values.at(-1);
                    const get = () => {
                        reads += 1;
                        return "x";
                    };
                    Object.defineProperty(value, "text", { get, enumerable: true });
                    return { status: "session_busy" };
                };
                const own = (start: number, end: number) => host.values.slice(start, end);
                const plain = { readWindow: own, liveWindow: own };
                const request = gated(host, [RULES, busy]);
                expect((await request(plain)).branch).toBe("fits");
                goOn(host, 1, COUNTED);
                const { outcome } = await request(plain);
                expect([changed, outcome, reads]).toEqual([
                    changed,
                    { kind: "declined", servedLastApplied: false },
                    0,
                ]);
            }
        });

        // Rejects a search that ends at a count which is none.
        it("goes by the last whole count behind an answer whose count is endless", async () => {
            const host = english(COUNTED);
            goOn(host, 1);
            const requestTokensAt = (index: number) =>
                host.values[index]?.id === "a1"
                    ? Number.POSITIVE_INFINITY
                    : host.values[index]?.tokens;
            expect((await gated(host, [RULES])({ requestTokensAt })).branch).toBe("fits");
        });

        // Rejects two divisions, whose sum is a little over 27,904: 14,339 bytes of text and 151 beside them are 4,140 tokens.
        it("adds the text and what stands beside the window ahead of the one division", async () => {
            const beside = { besideBytes: () => 151 };
            for (const [tokens, branch] of [
                [23_764, "fits"],
                [23_765, "declined"],
            ] as const) {
                const host = japanese(tokens);
                const { branch: read } = await gated(host, ["r".repeat(14_332)])(beside);
                expect([tokens, read]).toEqual([tokens, branch]);
            }
        });

        // Its count is under the limit and its charge is over it, and by the charge alone it goes out as one that shrinks.
        // Rejects a record of growth for it, which would hold memory back once its request got no answer.
        it("takes no fold that makes the request shorter for a growth", async () => {
            const host = talk(ENGLISH, 100_000, COUNTED);
            const fold = foldedWith(IDLE, "m1");
            const { outcome, branch, charged } = await gated(host, [fold])();
            expect(charged).toBeGreaterThan(USABLE);
            expect([outcome, branch]).toEqual([
                { kind: "applied", boundary: { mid: "m1", sequence: 1 } },
                "fits",
            ]);

            // Behind a later fold what it takes away stands ahead of the window.
            const later = talk(ENGLISH, 120_000, COUNTED);
            later.values[1] = { id: "m2", text: "hi" };
            const again = foldedWith(IDLE, "m2");
            const request = gated(later, [again, again], [{ mid: "m2", sequence: 1 }]);
            expect((await request()).branch).toBe("shrinks");
            goOn(later, 1, COUNTED);
            const next = await request();
            expect([next.outcome, next.branch]).toEqual([
                { kind: "applied", boundary: { mid: "m2", sequence: 1 } },
                "fits",
            ]);
        });

        // Rejects a count that leaves out what another plugin puts beside the window: 350 bytes are 100 tokens.
        it("counts what goes out beside the window", async () => {
            for (const [tokens, kind] of [
                [27_302, "applied"],
                [27_303, "declined"],
            ] as const) {
                const request = gated(japanese(tokens, 44_000), [RULES]);
                const { outcome } = await request({ besideBytes: () => 350 });
                expect([tokens, outcome.kind]).toEqual([tokens, kind]);
            }
        });

        // Rejects a gate that lets everything in without a count, and one that takes a count that it cannot compare.
        it.each<[string, number | undefined, Partial<TransformPassSource>, unknown[]]>([
            ["before a first answer", undefined, {}, []],
            ["where the harness states no count", COUNTED, { requestTokensAt: undefined }, []],
            ["behind a change of the model", COUNTED, { requestTokensAt: () => undefined }, []],
            ["for a summary call", COUNTED, { summarizes: true }, []],
            ["behind a compaction of the harness", COUNTED, { isCompacted: () => true }, []],
            [
                "in a session with summaries behind a restart",
                COUNTED,
                {},
                [{ mid: "m1", sequence: 1 }],
            ],
        ])("decides by the charge as before: %s", async (_, tokens, changes, anchors) => {
            for (const [host, isOver] of [
                [english(tokens), true],
                [japanese(tokens), false],
            ] as const) {
                const charge = chargeOf(host, RULES);
                const { outcome, branch, charged, decline } = await gated(
                    host,
                    [RULES],
                    anchors,
                )(changes);
                expect(charged).toBe(charge);
                expect([outcome.kind, branch]).toEqual(
                    isOver ? ["declined", "declined"] : ["applied", "fits"],
                );
                if (!isOver) continue;
                expect(decline).toContain(`(${charge} charged tokens over ${USABLE}, growing from`);
                expect(decline).toContain("under pi-heuristic utf8-bytes-div-3.5-v1");
                expect(outcome).toEqual(
                    changes.summarizes
                        ? { kind: "declined", servedLastApplied: false }
                        : over(charge),
                );
            }
        });

        /** The first two rows of a session that OpenCode compacted, and the first one of a session that Pi did. */
        const compactedBy = {
            opencode: [
                { id: "msg_c1", text: "What did we do so far?" },
                { id: "msg_s1", text: "The pier is painted." },
            ],
            pi: [{ id: "eidnara:compactionSummary:c1", text: "The pier is painted." }],
        };
        const compacted = { isCompacted: () => true };
        /** A session behind a compaction whose first pass the charge declines, and the pass behind its answer of `tokens`. */
        async function behindDeclined(
            by: keyof typeof compactedBy,
            tokens: number,
            anchors: unknown[] = [],
        ) {
            const host = english();
            host.values.unshift(...compactedBy[by]);
            const request = gated(host, [RULES, RULES], anchors);
            const first = await request(compacted);
            expect(first.outcome).toEqual(over(chargeOf(host, RULES)));
            goOn(host, 1, tokens);
            const next = await request(compacted);
            expect(next.charged).toBe(chargeOf(host, RULES));
            expect(next.charged).toBeGreaterThan(USABLE);
            return { host, ...next };
        }

        // Rejects a gate that sets each count aside behind a compaction, by which the rules stay out until the next one.
        it.each([
            "opencode",
            "pi",
        ] as const)("goes by the count behind a compaction where the harness's own array went out behind the same one: %s", async (by) => {
            const { host, outcome, branch } = await behindDeclined(by, 16_227);
            expect([outcome.kind, branch]).toEqual(["applied", "fits"]);
            expect(ids(host.published.at(-1))).toEqual(["eidnara:synthetic:memory", ...all(host)]);
        });

        // Rejects a gate that lets everything in behind a compaction. The total is the count, 2 tokens since, and the block.
        it("declines by a count over the limit behind a compaction too", async () => {
            expect((await behindDeclined("pi", 27_402)).branch).toBe("fits");
            expect((await behindDeclined("pi", 27_403)).outcome).toEqual(over(27_905));

            // The charge alone would let this one in.
            const host = japanese();
            host.values.unshift(...compactedBy.pi);
            const request = gated(host, [RULES, RULES]);
            const first = await request({ ...compacted, contextLimit: () => 14_000 });
            expect(first.outcome.kind).toBe("declined");
            goOn(host, 1, 27_403);
            const { charged, outcome } = await request(compacted);
            expect(charged).toBeLessThan(USABLE);
            expect(outcome).toEqual(over(27_905));
        });

        // Rejects a record of a bare request that brings the count in though the session has summaries of Eidnara's.
        it("decides by the charge behind a compaction in a session with summaries, also where a bare request is on record", async () => {
            const anchor = { mid: "eidnara:compactionSummary:c1", sequence: 1 };
            const { charged, outcome } = await behindDeclined("pi", 16_227, [anchor]);
            expect(outcome).toEqual(over(charged));

            // One that had them, whose compaction took the message away that they reach to.
            const host = talk(ENGLISH, 100_000);
            const request = gated(host, [foldedWith(IDLE, "m1"), RULES, RULES]);
            expect((await request()).outcome.kind).toBe("applied");
            host.values.splice(0, 1, ...compactedBy.pi);
            goOn(host, 1);
            expect((await request(compacted)).outcome.kind).toBe("declined");
            goOn(host, 2, 16_227);
            expect((await request(compacted)).outcome).toEqual(over(chargeOf(host, RULES)));
        });

        // Rejects a gate that takes two first rows without an id for the same one, and one whose pass fails by the row.
        it("decides by the charge behind a compaction whose first row has no id or cannot be read", async () => {
            const id = () => "eidnara:compactionSummary:c1";
            const none = () => undefined;
            const broken = () => {
                throw new Error("the row cannot be read");
            };
            for (const [before, now] of [
                [none, none],
                [id, broken],
            ] as const) {
                const host = english();
                host.values.unshift(...compactedBy.pi);
                const request = gated(host, [RULES, RULES]);
                const send = (first: () => string | undefined) =>
                    request({
                        ...compacted,
                        // A session that the harness folds is not measured, so nothing else asks for the first id.
                        measure: undefined,
                        host: {
                            length: host.values.length,
                            idAt: (index) => (index === 0 ? first() : host.values[index]?.id),
                        },
                    });
                expect((await send(before)).outcome.kind).toBe("declined");
                goOn(host, 1, 16_227);
                expect((await send(now)).outcome).toEqual(over(chargeOf(host, RULES)));
            }
        });

        // Rejects a gate that takes the record of an earlier request for the counted one's. That one went out with the block and
        // left no record, since its newest message has no id, or a message came in between that the count can lack.
        it("takes no count behind a compaction where no record stands right ahead of the answer", async () => {
            for (const isUnnamed of [true, false]) {
                const host = japanese();
                host.values.unshift(...compactedBy.pi);
                const request = gated(host, [RULES, RULES, RULES]);
                const first = await request({ ...compacted, contextLimit: () => 14_000 });
                expect(first.outcome.kind).toBe("declined");
                if (isUnnamed) {
                    goOn(host, 1);
                    const newest = host.values.at(-1);
                    const named = (value?: { id: string }) =>
                        value?.id === newest?.id ? undefined : value?.id;
                    const { outcome } = await request({
                        ...compacted,
                        host: {
                            length: host.values.length,
                            idAt: (index) => named(host.values[index]),
                        },
                        idOf: (value) => named(value as { id: string }),
                    });
                    expect(outcome.kind).toBe("applied");
                } else host.values.push({ id: "n1", text: "a note" });
                goOn(host, 2, 27_500);
                const { outcome, branch } = await request(compacted);
                expect([isUnnamed, outcome.kind, branch]).toEqual([isUnnamed, "applied", "fits"]);
            }
        });

        // Rejects a pass that tells of a request which another call has sent in its place.
        it("takes no count behind a compaction of a request that another call sent while the pass had its place", async () => {
            const host = japanese();
            host.values.unshift(...compactedBy.pi);
            const admission = new TransformCaptureAdmission();
            const overtaken: Reply = (body) => {
                bed.client.sentUnchanged("ses", host.values.at(-1)?.id);
                admission.requestCancel("ses", "another call");
                return withBlock(IDLE, RULES)(body);
            };
            const replies = [overtaken, withBlock(IDLE, RULES)];
            const bed = edge(host, replies, [], NOW, "ses", admission);
            bed.discoveries.push(() => ({ anchors: [] }));
            const pass: Partial<TransformPassSource> = {
                ...stays,
                ...compacted,
                contextLimit: () => USABLE,
                longestInput: () => undefined,
                prepare: async () => ({ fields: {} }),
            };
            expect((await bed.send(pass)).kind).toBe("declined");
            goOn(host, 1, 27_500);
            expect((await bed.send(pass)).kind).toBe("applied");
        });

        // Rejects a gate that takes the count of each request that went out bare: this one is of before the compaction that the
        // session begins with now, and by it the block would be over the limit. Rejects one too that asks the newest record, or
        // any, for the row: behind a request without an answer the count is still the old one.
        it("takes no count from before the compaction, though its answer was kept", async () => {
            for (const isSecond of [false, true]) {
                const host = japanese();
                if (isSecond) host.values.unshift(...compactedBy.pi);
                const request = gated(host, [RULES, RULES, RULES, RULES]);
                const tight = { contextLimit: () => 14_000, isCompacted: () => isSecond };
                expect((await request(tight)).outcome.kind).toBe("declined");
                goOn(host, 1, 27_500);
                const kept = host.values.slice(-3);
                host.values = [{ id: "eidnara:compactionSummary:c2", text: "Painted." }, ...kept];
                const { outcome, branch } = await request(compacted);
                expect([isSecond, outcome.kind, branch]).toEqual([isSecond, "applied", "fits"]);
                const bare = await request({ ...compacted, contextLimit: () => 600 });
                expect(bare.outcome).toMatchObject({ kind: "declined", servedLastApplied: false });
                host.values.push({ id: "u2", text: "go on" });
                expect((await request(compacted, [[false]])).branch).toBe("fits");
            }
        });

        // Rejects a gate that takes each record without a window for one of the harness's own array. The count holds the block
        // already, and with it once more the request would be over the limit.
        it("takes no count behind a compaction where Eidnara's output went out and its window could not be named", async () => {
            const busy: Reply = () => ({ status: "session_busy" });
            for (const [answer, sent] of [
                [RULES, { kind: "applied" }],
                [busy, { kind: "declined", servedLastApplied: true }],
            ] as const) {
                const host = japanese();
                host.values.unshift(...compactedBy.pi);
                const request = gated(host, [RULES, answer, RULES]);
                expect((await request(compacted)).outcome.kind).toBe("applied");
                goOn(host, 1);
                const newest = host.values.at(-1)?.id;
                const idOf = (value: unknown) => {
                    const { id } = value as { id: string };
                    return id === newest ? undefined : id;
                };
                expect((await request({ ...compacted, idOf })).outcome).toMatchObject(sent);
                goOn(host, 2, 27_500);
                const next = await request(compacted);
                expect([sent, next.outcome.kind, next.branch]).toEqual([sent, "applied", "fits"]);
            }
        });

        const noticeOf = (outcome: TransformPassOutcome): string | undefined =>
            outcome.kind === "declined" && outcome.overLimit
                ? overLimitNotice(outcome.overLimit)
                : undefined;

        // Rejects a text without figures, and a promise that the session's room cannot keep. The document's 100,000 bytes
        // are 28,571 tokens, and 35,740 charged with the message.
        it("names what a declined request takes and what the model can use, and says that they come back only where they can", async () => {
            const long = await gated(japanese(27_500, 70_000), [RULES])();
            expect(noticeOf(long.outcome)).toBe(
                "Eidnara's memory and project documents do not fit this model's context window beside this session: with them the request is about 28,002 tokens, and the model can use 27,904, so its requests go out without them. They come back with a later message that leaves room, or once a summary or a compaction has made room. A smaller memory.injection_budget_tokens, or fewer or shorter files in project_docs.files, makes them take less of it.",
            );

            const host: CountedHost = plainHost(0);
            host.values.push({ id: "m1", text: "go on" });
            const request = gated(host, ["d".repeat(100_000), "d".repeat(100_000)]);
            expect(noticeOf((await request()).outcome)).toBe(
                "Eidnara's memory and project documents do not fit this model's context window beside this session: with them the request is about 35,740 tokens, and the model can use 27,904, so its requests go out without them. They cannot come back while they are this large. A smaller memory.injection_budget_tokens, or fewer or shorter files in project_docs.files, makes them take less of it.",
            );
            goOn(host, 1, 100);
            expect((await request()).outcome).toEqual(over(28_674, true));

            // Two messages of 49,500 bytes and 16,500 characters each: 28,286 tokens together, and 14,143 for one.
            const rules = "港".repeat(16_500);
            const two: Reply = (body) => {
                const reply = withBlock(IDLE, rules)(body) as { operations: unknown[] };
                const value = { id: "eidnara:synthetic:m1", text: rules };
                return {
                    ...reply,
                    operations: [{ op: "insert", values: [value] }, ...reply.operations],
                };
            };
            const short: CountedHost = plainHost(1);
            expect((await gated(short, [two])()).outcome).toMatchObject({
                overLimit: { isAloneOver: true },
            });
            expect((await gated(short, [rules])()).branch).toBe("fits");
        });

        // Rejects a judgment by the charge of what is added: 96,775 bytes are 27,650 tokens, and over the usable ones with
        // the headroom.
        it("lets a document come back that fits beside the session's first answer", async () => {
            const document = "d".repeat(96_775);
            const host: CountedHost = plainHost(0);
            host.values.push({ id: "m1", text: "go on" });
            const request = gated(host, [document, document]);
            const { outcome } = await request();
            expect(outcome).toEqual(over(34_588));
            expect(noticeOf(outcome)).toContain(
                "They come back with a later message that leaves room,",
            );
            goOn(host, 1, 100);
            const next = await request();
            expect([next.outcome.kind, next.branch]).toEqual(["applied", "fits"]);
        });

        // Rejects a document that is measured without the headroom where the charge has it for good: 90,000 bytes are 25,715
        // tokens, and 32,144 charged.
        it("promises no document back that the charge alone keeps out, where no request is ever counted", async () => {
            const host: CountedHost = plainHost(0);
            host.values.push({ id: "m1", text: "go on" });
            const request = gated(host, ["d".repeat(90_000), "d".repeat(90_000)]);
            const uncounted = { requestTokensAt: undefined };
            for (const { outcome } of [await request(uncounted), await request(uncounted)])
                expect(outcome).toEqual(over(32_168, true));
        });

        // Rejects the measure without the headroom while the charge decides: the document's own charge never fits.
        it("promises no document back that a hold keeps out", async () => {
            const document = "d".repeat(96_775);
            const host: CountedHost = plainHost(0);
            goOn(host, 1, 100);
            const request = gated(host, [document, document]);
            expect((await request()).outcome).toMatchObject({ kind: "applied", grew: true });
            goOn(host, 2, 27_752);
            const { outcome } = await request({}, [[false]]);
            expect(outcome).toEqual(over(chargeOf(host, document), true));
        });
    });

    describe("where other sessions fill the pool behind the daemon's answer", () => {
        /** Sends `host` once for each of `replies`. Behind the last one `free` bytes of the pool are left. */
        async function sendAll(
            host: CountedHost,
            replies: Reply[],
            changes: Partial<TransformPassSource>,
            free = 2_000,
        ): Promise<{ outcome: TransformPassOutcome | undefined; asked: number }> {
            const admission = new TransformCaptureAdmission();
            const other = admission.admit("other");
            if (!("lease" in other)) throw new Error("admission declined");
            const last = replies.length - 1;
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: replies.map((reply, index) => (body) => {
                    if (index === last) other.lease.reserve(admission.remainingBytes - free);
                    return reply(body);
                }),
            });
            const client = createTransformSessionClient({ moduleClient: transport.client });
            const fields = { geometry: { usable_soft: LIMIT, usable_hard: LIMIT } };
            let outcome: TransformPassOutcome | undefined;
            for (let sent = 0; sent <= last; sent += 1) {
                if (sent > 0) {
                    const answer = { id: `a${sent}`, text: "an answer", tokens: LIMIT - 1_500 };
                    host.values.push(answer, { id: `u${sent}`, text: THOUSAND });
                }
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                outcome = await client.run("ses", admitted.lease, {
                    ...source(host, fields),
                    requestTokensAt: (index) => host.values[index]?.tokens,
                    ...changes,
                });
            }
            const asked = transport.calls.filter(({ method }) => method === "transform").length;
            return { outcome, asked };
        }

        it("sends the answer without a count", async () => {
            const host = edgeHost(LIMIT - 200);
            // The window ends ahead of the newest messages, so the count has to read them from the host.
            const measure = () => () => ({ blocks: CAP_BLOCKS / 4, bytes: 10 });
            const { outcome, asked } = await sendAll(host, [withBlock(IDLE, "a rule")], {
                measure,
            });
            expect([outcome?.kind, asked]).toEqual(["applied", 1]);
            expect(ids(host.published.at(-1))).toEqual(["eidnara:synthetic:memory", ...all(host)]);
        });

        it("says of an answer over the limit that it is, and sends the harness's own array", async () => {
            const host = edgeHost(LIMIT - 5_000);
            const large = withBlock(IDLE, THOUSAND.repeat(20));
            // The second answer is one that could go out again in the place of the third.
            const { outcome, asked } = await sendAll(host, [folded, folded, large], {
                contextLimit: () => LIMIT,
            });
            expect(asked).toBe(3);
            expect(outcome).toEqual({
                kind: "declined",
                servedLastApplied: false,
                overLimit: expect.anything(),
            });
            expect(host.published).toHaveLength(2);
        });
    });

    it("waits for a daemon that is lost between the answer that asked for the count and the one that has it", async () => {
        const longest = {
            measure: () => () => ({ bytes: 1, blocks: 1 }),
            longestInput: () => LIMIT,
        };
        for (const isLostFirst of [false, true]) {
            const host = edgeHost(LIMIT - 200);
            // At five bytes a token the text alone is over the limit as well.
            for (const value of host.values.slice(0, 8)) value.text = "word ".repeat(1_400);
            const { send, told, discoveries } = edge(host, [whole(IDLE), lost, folded], [over]);
            const page = discoveries.shift() as Reply;
            discoveries.push(...(isLostFirst ? [lost] : []), page, page, page);
            expect((await send(longest)).kind).toBe("applied");
            expect(host.published).toHaveLength(1);
            expect(told).toEqual(["absent"]);
        }
        // The time runs out behind that answer.
        const host = edgeHost(LIMIT - 200);
        for (const value of host.values.slice(0, 8)) value.text = "word ".repeat(1_400);
        const many = Array.from({ length: 1_000 }, () => lost);
        const wait = { forMs: 60, everyMs: 5, lastMs: 0 };
        const { send, told, discoveries } = edge(host, [whole(IDLE), lost], many, wait);
        const page = discoveries[0] as Reply;
        discoveries.unshift(lost);
        discoveries.push(...many.map(() => page));
        expect((await send(longest)).kind).toBe("declined");
        expect(told).toEqual(["absent", "unanswered"]);
    });

    it("waits by the count for a daemon that is lost behind it, where the text alone could fit", async () => {
        // 9,800 counted and 1,000 since, and by the text alone some 2,300.
        const host = edgeHost(LIMIT - 200);
        const { send, told, discoveries } = edge(host, [whole(IDLE), lost, folded], [over]);
        discoveries.push(discoveries[0] as Reply);
        const outcome = await send({
            measure: () => () => ({ bytes: 1, blocks: 1 }),
            longestInput: () => LIMIT,
        });
        expect(outcome.kind).toBe("applied");
        expect(host.published.map(ids)).toEqual([FOLDED]);
        expect(told).toEqual(["absent"]);
    });

    it("waits for the daemon and for its summary no longer than for one of them", async () => {
        const startedAt = performance.now();
        const { send, told, discoveries } = edge(
            edgeHost(LIMIT - 200, 13),
            [whole(BUSY)],
            Array.from({ length: 1_000 }, () => alive),
            { forMs: 1_000, everyMs: 5, lastMs: 0 },
        );
        const page = discoveries.shift() as Reply;
        const look: Reply = (body) => {
            discoveries.push(look);
            if (performance.now() - startedAt > 800) return page(body);
            throw Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
        };
        discoveries.push(look);
        await send({ measure: () => () => ({ bytes: 1, blocks: 1 }), longestInput: () => LIMIT });
        expect(told).toEqual(["absent", "begins", "without"]);
        expect(performance.now() - startedAt).toBeLessThan(1_700);
    });

    it("counts no picture by its length, and nothing where the provider took more than the limit", async () => {
        const image = `data:image/png;base64,${"A".repeat(400_000)}`;
        const picture = edgeHost(LIMIT - 200, 0);
        picture.values.push({ id: "m12", text: "look", parts: [{ type: "file", url: image }] });
        for (const [host, changes] of [
            [picture, {}],
            [edgeHost(LIMIT + 1), {}],
            // An answer that stands behind a summary of the harness was given to a longer request.
            [edgeHost(LIMIT - 200), { isCompacted: () => true }],
            [edgeHost(LIMIT - 200), { requestTokensAt: () => undefined }],
            [edgeHost(LIMIT - 200), { summarizes: true }],
        ] as const) {
            const { send, told, asked } = edge(host, [whole(BUSY)]);
            expect((await send(changes)).kind).toBe("applied");
            expect(ids(host.published.at(-1))).toEqual(all(host));
            expect(asked()).toEqual(["pass"]);
            expect(told).toEqual([]);
        }
    });

    // Rejects a wait that goes by the count which the gate takes. The same session without a compaction does wait.
    it("waits for no summary behind a compaction, though the harness's own array is known to have gone out behind it", async () => {
        const busy: Reply = () => ({ status: "session_busy" });
        for (const isCompacted of [true, false]) {
            const host = edgeHost(LIMIT - 200);
            const { send, told } = edge(host, [busy, whole(BUSY), folded], [over]);
            const since = host.values.splice(9);
            expect((await send({ isCompacted: () => isCompacted })).kind).toBe("declined");
            host.values.push(...since);
            expect((await send({ isCompacted: () => isCompacted })).kind).toBe("applied");
            expect([isCompacted, told]).toEqual([isCompacted, isCompacted ? [] : ["begins"]]);
        }
    });

    it("counts no answer behind the counted one that ended in an error", async () => {
        for (const [stopReason, told] of [
            ["error", []],
            ["stop", ["begins"]],
        ] as const) {
            const host = edgeHost(LIMIT - 2_000, 0);
            const content = [{ type: "text", text: THOUSAND.repeat(3) }];
            host.values.push(
                { id: "m12", text: "", ...{ role: "assistant", content, stopReason } },
                { id: "m13", text: "go on" },
            );
            const bed = edge(host, [whole(BUSY), foldedWith(IDLE, "m12")], [over]);
            expect((await bed.send()).kind).toBe("applied");
            expect(bed.told).toEqual([...told]);
        }
    });

    it("counts a text that looks like the data of a picture", async () => {
        // As long as `THOUSAND`.
        for (const text of ["7".repeat(3_500), `data:text/plain;base64,${"QUJD".repeat(1_000)}`]) {
            const host = edgeHost(LIMIT - 200, 0);
            for (const value of host.values)
                if (value.id === "m11") value.text = text.slice(0, 3_500);
            const { send, told, asked } = edge(host, [whole(BUSY), folded], [over]);
            expect((await send()).kind).toBe("applied");
            expect(asked()).toEqual(["pass", "look", AHEAD]);
            expect(told).toEqual(["begins"]);
            expect(host.published.map(ids)).toEqual([FOLDED]);
        }
    });

    it("counts what the daemon puts into the request, once", async () => {
        // The answer and the new message take 1,003 tokens, so both fit, and a block of 1,000 does not.
        for (const [text, waits] of [
            [THOUSAND, true],
            ["x y ".repeat(100), false],
        ] as const) {
            const host = edgeHost(LIMIT - 5_000);
            const { send, told, asked } = edge(
                host,
                [whole(IDLE), withBlock(BUSY, text), folded],
                [over],
            );
            await send();
            host.values.push(
                { id: "m12", text: "an answer", tokens: LIMIT - 1_500 },
                { id: "m13", text: THOUSAND },
            );
            expect((await send()).kind).toBe("applied");
            expect(asked()).toEqual(["pass", "pass", ...(waits ? ["look", LIMIT + 503] : [])]);
            expect(told).toEqual(waits ? ["begins"] : []);
            expect(ids(host.published.at(-1))[0]).toBe(
                waits ? "eidnara:synthetic:m0" : "eidnara:synthetic:memory",
            );
        }

        // The harness was started anew: the request that was counted can have held the block.
        const resumed = edge(edgeHost(LIMIT - 1_500), [withBlock(BUSY, THOUSAND)]);
        expect((await resumed.send()).kind).toBe("applied");
        expect(resumed.asked()).toEqual(["pass"]);

        const again = edgeHost(LIMIT - 5_000);
        const same = edge(again, [withBlock(IDLE, THOUSAND), withBlock(BUSY, THOUSAND)]);
        await same.send();
        again.values.push(
            { id: "m12", text: "an answer", tokens: LIMIT - 500 },
            { id: "m13", text: "ok" },
        );
        await same.send();
        expect(same.asked()).toEqual(["pass", "pass"]);
        expect([...resumed.told, ...same.told]).toEqual([]);
    });

    it("counts the array of the harness where the answer that it has is too large to go out", async () => {
        // A block of 20,000 tokens is refused by the gate, and the harness then sends its own array.
        const [large, largeBusy] = [IDLE, BUSY].map((summarizer) =>
            withBlock(summarizer, THOUSAND.repeat(20)),
        ) as [Reply, Reply];
        const changes = { contextLimit: () => LIMIT };
        const past = LIMIT + 503;
        for (const { added, answers, asks, tells, kind } of [
            // Its own array fits, so there is nothing to wait for and nothing to ask again.
            { added: 1, answers: [large], asks: [], tells: [], kind: "declined" },
            { added: 1, answers: [largeBusy], asks: [], tells: [], kind: "declined" },
            // With a message of 2,000 tokens it does not. By the count the daemon can make room.
            { added: 2, answers: [large, folded], asks: [past], tells: [], kind: "applied" },
            { added: 2, answers: [large, large], asks: [past], tells: [], kind: "declined" },
            {
                added: 2,
                answers: [largeBusy, folded],
                asks: ["look", past],
                tells: ["begins"],
                kind: "applied",
            },
        ]) {
            const host = edgeHost(LIMIT - 5_000);
            const { send, told, asked } = edge(host, [whole(IDLE), ...answers], [over]);
            await send(changes);
            host.values.push(
                { id: "m12", text: "an answer", tokens: LIMIT - 1_500 },
                { id: "m13", text: THOUSAND.repeat(added) },
            );
            expect((await send(changes)).kind).toBe(kind as TransformPassOutcome["kind"]);
            expect(asked()).toEqual(["pass", "pass", ...asks]);
            expect(told).toEqual(tells);
            expect(host.published.slice(1).map(ids)).toEqual(
                kind === "applied" ? [[...FOLDED, "m12", "m13"]] : [],
            );
        }
    });

    it("counts the messages ahead of the window too where the answer is too large to go out", async () => {
        const large = withBlock(IDLE, THOUSAND.repeat(20));
        const host = edgeHost(LIMIT - 5_000);
        const { send, asked } = edge(host, [folded, large, folded]);
        const changes = { contextLimit: () => LIMIT };
        await send(changes);
        host.values.push(
            { id: "m12", text: "an answer", tokens: LIMIT - 1_500 },
            { id: "m13", text: THOUSAND },
        );
        expect((await send(changes)).kind).toBe("applied");
        // The counted request held a summary of 7 bytes in the place of eight messages of 1,003.
        const own = 8 * 1_003 - 7 + "an answer".length + THOUSAND.length;
        expect(asked()).toEqual(["pass", "pass", Math.ceil(LIMIT - 1_500 + own / 3.5)]);
    });

    it("counts what an interrupted tool had put out, which goes out in the place of its error", async () => {
        for (const [output, waits] of [
            ["half", false],
            [THOUSAND, true],
        ] as const) {
            const host = edgeHost(LIMIT - 5_000);
            const { send, told, asked } = edge(host, [whole(IDLE), whole(BUSY), folded], [over]);
            await send();
            const state = {
                status: "error",
                error: "Tool execution aborted",
                input: { command: "make" },
                metadata: { interrupted: true, output },
            };
            host.values.push(
                { id: "m12", text: "an answer", tokens: LIMIT - 500 },
                { id: "m13", text: "", parts: [{ type: "tool", state }] },
            );
            expect((await send()).kind).toBe("applied");
            expect(asked().slice(2)).toEqual(waits ? ["look", expect.any(Number)] : []);
            expect(told).toEqual(waits ? ["begins"] : []);
        }
    });

    it("compares with the request that was answered, where the ones behind it brought no count", async () => {
        // 1,200 bytes that the answered request did not hold, and the one behind it did.
        const block = "x y ".repeat(300);
        for (const [cut, count] of [
            // The harness keeps what had come of an answer that was stopped, or nothing of it.
            [[{ id: "m14", text: "half an an" }], LIMIT + 150],
            [[], LIMIT + 147],
        ] as const) {
            const host = edgeHost(LIMIT - 5_000);
            const { send, told, asked } = edge(
                host,
                [whole(IDLE), withBlock(IDLE, block), withBlock(BUSY, block), folded],
                [over],
            );
            await send();
            host.values.push(
                { id: "m12", text: "an answer", tokens: LIMIT - 1_200 },
                { id: "m13", text: "go on" },
            );
            await send();
            host.values.push(...cut, { id: "m15", text: THOUSAND });
            expect((await send()).kind).toBe("applied");
            expect(asked()).toEqual(["pass", "pass", "pass", "look", count]);
            expect(told).toEqual(["begins"]);
            expect(ids(host.published.at(-1))[0]).toBe("eidnara:synthetic:m0");
        }
    });

    it("keeps the count behind turns that were stopped ahead of their requests, however many", async () => {
        for (const [tokens, typed, last, kind, count] of [
            // Each of them passes the limit and is stopped ahead of its second question.
            [LIMIT - 200, THOUSAND, "now", "declined", LIMIT + 804],
            // Each fits, and its answer comes behind the stop.
            [LIMIT - 1_000, "go on", THOUSAND, "applied", LIMIT + 4],
        ] as const) {
            const host = edgeHost(LIMIT - 5_000);
            let turn = new AbortController();
            const stopping: Reply = (body) => {
                turn.abort();
                return foldedWith(IDLE)(body);
            };
            const stops = Array.from({ length: 40 }, () => stopping);
            const { send, told, asked } = edge(
                host,
                [folded, ...stops, foldedWith(BUSY), folded],
                [over],
            );
            await send();
            host.values.push({ id: "m12", text: "an answer", tokens }, { id: "m13", text: typed });
            for (const n of stops.keys()) {
                turn = new AbortController();
                host.values.push({ id: `stopped-${n}`, text: "" });
                expect((await send({ turn: turn.signal })).kind).toBe(kind);
            }
            host.values.push({ id: "m14", text: last });
            expect((await send()).kind).toBe("applied");
            expect(asked().slice(-3)).toEqual(["pass", "look", count]);
            expect(told).toEqual(["begins", "without"]);
        }
    });

    it("counts nothing against a request whose content it does not know", async () => {
        const admission = new TransformCaptureAdmission();
        const others: unknown[] = [];
        for (const [reply, changes] of [
            // The harness sends its own array in the place of what this pass has.
            [folded, { publicationRejection: () => "no room" }],
            // Another call takes its place. Its own turn is not over, so its request goes out as it is.
            [
                (body) => {
                    others.push(admission.admit("ses"));
                    return folded(body);
                },
                {},
            ],
        ] as [Reply, Partial<TransformPassSource>][]) {
            const host = edgeHost(LIMIT - 5_000);
            const { send, told, asked } = edge(
                host,
                [folded, reply, foldedWith(BUSY)],
                [],
                NOW,
                "ses",
                admission,
            );
            await send();
            host.values.push(
                { id: "m12", text: "an answer", tokens: LIMIT - 4_000 },
                { id: "m13", text: "go on" },
            );
            expect((await send(changes)).kind).toBe("declined");
            host.values.push(
                { id: "m14", text: "an answer", tokens: LIMIT - 200 },
                { id: "m15", text: THOUSAND },
            );
            expect((await send()).kind).toBe("applied");
            expect(asked()).toEqual(["pass", "pass", "pass"]);
            expect(told).toEqual([]);
        }
        expect(others).toEqual([{ declined: "session_busy" }]);
    });

    it("compares with the request that it sent last, less what the daemon takes out", async () => {
        const host = edgeHost(LIMIT - 5_000);
        const { send, told, asked } = edge(host, [whole(IDLE), whole(BUSY), folded], [over]);
        await send();
        expect(asked()).toEqual(["pass"]);
        host.values.push(
            { id: "m12", text: "an answer", tokens: LIMIT - 200 },
            { id: "m13", text: THOUSAND },
        );
        await send();
        expect(asked()).toEqual(["pass", "pass", "look", AHEAD]);
        expect(told).toEqual(["begins"]);
        expect(ids(host.published.at(-1))).toEqual([...FOLDED, "m12", "m13"]);
    });
});

describe("a request that the daemon does not answer", () => {
    const LIMIT = 1_000;
    /** Text of 100 tokens at five bytes each. */
    const HUNDRED = "abcd ".repeat(100);
    const lost: Reply = () => {
        throw Object.assign(new Error("connect ECONNREFUSED"), { code: "ECONNREFUSED" });
    };
    const refused =
        (code: string): Reply =>
        () => {
            throw Object.assign(new Error(code), { code });
        };
    const page: Reply = () => ({ anchors: [] });
    const NOW = { forMs: 60_000, everyMs: 0, lastMs: 0 };

    interface Row {
        id: string;
        text?: string;
        tokens?: number;
        parts?: unknown[];
    }

    /** `hundreds` messages of 100 tokens each. */
    function longHost(hundreds: number): PlainHost & { values: Row[] } {
        const host = plainHost(hundreds);
        for (const value of host.values) value.text = HUNDRED;
        return host;
    }

    function lone(host: PlainHost & { values: Row[] }, wait = NOW, isServed?: boolean) {
        const looks: Reply[] = [];
        const passes: Reply[] = [];
        const times: (number | undefined)[] = [];
        const told: string[] = [];
        let backoffs = 0;
        const { client: transport, calls } = fakeTransport({
            "transform.boundary": looks,
            transform: passes,
        });
        const client = createTransformSessionClient({
            moduleClient: {
                call(args) {
                    if (args.method === "transform.boundary") times.push(args.timeoutMs);
                    return transport.call(args);
                },
                endBackoff() {
                    backoffs += 1;
                },
                ...(isServed === undefined ? {} : { hasSessionRoute: () => isServed }),
            },
            summaryWait: wait,
        });
        const admission = new TransformCaptureAdmission();
        const turn = new AbortController();
        return {
            looks,
            passes,
            told,
            times,
            backoffs: () => backoffs,
            asked: () => calls.map(({ method }) => method),
            turn,
            client,
            async send(changes: Partial<TransformPassSource> = {}): Promise<TransformPassOutcome> {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const outcome = await client.run("ses", admitted.lease, {
                    ...source(host),
                    measure: () => () => ({ bytes: 1, blocks: 1 }),
                    requestTokensAt: (index) => (host.values[index] as Row | undefined)?.tokens,
                    longestInput: () => LIMIT,
                    waits: (wait) => told.push(wait),
                    turn: turn.signal,
                    ...changes,
                });
                expect(admission.activePasses).toBe(0);
                expect(admission.chargedBytes).toBe(0);
                return outcome;
            },
        };
    }

    it("waits where the array is longer than the model takes, and goes out with the daemon's answer", async () => {
        const host = longHost(11);
        const { send, told, looks, passes, asked, backoffs } = lone(host);
        // No connection at the look, none at the pass, and a daemon that is busy.
        looks.push(lost, lost, page, page, page);
        passes.push(
            lost,
            () => ({ status: "session_busy" }),
            foldReply({ mid: "m8", sequence: 1 }),
        );
        expect((await send()).kind).toBe("applied");
        expect(host.published).toHaveLength(1);
        expect(told).toEqual(["absent"]);
        expect(asked().filter((method) => method === "transform")).toHaveLength(3);
        expect(backoffs()).toBe(4);
    });

    it("says that the daemon is starting where the start check says so", async () => {
        const { send, told, looks, passes } = lone(longHost(11));
        looks.push(refused("storage_starting"), page);
        passes.push(foldReply({ mid: "m8", sequence: 1 }));
        expect((await send()).kind).toBe("applied");
        expect(told).toEqual(["starting"]);
    });

    it("ends as cleared where the session is cleared during the wait, and places no other call", async () => {
        const facts = spyOn(logger, "logFact");
        try {
            const { send, looks, client, backoffs, asked } = lone(longHost(11), {
                forMs: 60_000,
                everyMs: 200,
                lastMs: 0,
            });
            looks.push(lost);
            const sending = send();
            await Bun.sleep(15);
            client.clear("ses");
            expect((await sending).kind).toBe("declined");
            const [, fields] = facts.mock.calls.find(([kind]) => kind === "pass") ?? [];
            expect(fields?.declined).toBe("cleared");
            expect(backoffs()).toBe(0);
            expect(asked().filter((method) => method === "transform")).toHaveLength(0);
        } finally {
            facts.mockRestore();
        }
    });

    it("ends the wait for a note with the ninety seconds, and the receipt was sent", async () => {
        const host = longHost(11);
        const looks: Reply[] = [lost, page];
        const passes: Reply[] = [
            (body) => ({
                ...(foldReply({ mid: "m8", sequence: 1 })(body) as Record<string, unknown>),
                note_deliveries: [{ transform_pass_id: "pass-1" }, { transform_pass_id: "pass-2" }],
            }),
        ];
        let ackStarted = false;
        const held = Promise.withResolvers<unknown>();
        const {
            client: transport,
            calls,
            confirmations,
        } = fakeTransport({
            "transform.boundary": looks,
            transform: passes,
            "transform.ack": [
                () => {
                    ackStarted = true;
                    return held.promise;
                },
                () => ({ ok: true }),
            ],
        });
        const session = createTransformSessionClient({
            moduleClient: transport,
            summaryWait: { forMs: 80, everyMs: 5, lastMs: 0 },
        });
        const admission = new TransformCaptureAdmission();
        const admitted = admission.admit("ses");
        if (!("lease" in admitted)) throw new Error("admission declined");
        const started = performance.now();
        const outcome = await session.run("ses", admitted.lease, {
            ...source(host),
            measure: () => () => ({ bytes: 1, blocks: 1 }),
            requestTokensAt: (index) => (host.values[index] as Row | undefined)?.tokens,
            longestInput: () => LIMIT,
            turn: new AbortController().signal,
        });
        expect(outcome.kind).toBe("applied");
        expect(ackStarted).toBe(true);
        expect(performance.now() - started).toBeLessThan(1_000);
        const acked = () =>
            calls
                .filter((call) => call.method === "transform.ack")
                .map((call) => call.body.transform_pass_id);
        expect(acked()).toEqual(["pass-1"]);
        expect(admission.activePasses).toBe(0);
        // The word that the answer was applied waits behind the notes' receipts, and the request for neither.
        expect(confirmations).toEqual([]);
        // The request went out with both notes, so the daemon hears of the other one as well.
        held.resolve({ ok: true });
        await Bun.sleep(5);
        expect(acked()).toEqual(["pass-1", "pass-2"]);
        // The receipts came behind the request's wait, where the pass stands for its turn no longer: no word goes
        // out, and the next request's declaration says it.
        expect(confirmations).toEqual([]);
    });

    it("places no other call where the turn ends during the wait", async () => {
        const { send, looks, turn, backoffs, asked } = lone(longHost(11), {
            forMs: 60_000,
            everyMs: 30_000,
            lastMs: 0,
        });
        looks.push(lost);
        const sending = send();
        await Bun.sleep(15);
        turn.abort();
        expect((await sending).kind).toBe("declined");
        expect(backoffs()).toBe(0);
        expect(asked().filter((method) => method === "transform")).toHaveLength(0);
    });

    it("goes out at once where the array can fit", async () => {
        const { send, told, looks, asked } = lone(longHost(9));
        looks.push(lost);
        expect((await send()).kind).toBe("declined");
        expect(told).toEqual([]);
        expect(asked()).toHaveLength(1);
    });

    it("goes out at once where no waiting mends it", async () => {
        const reasons = ["storage_unavailable", "incompatible_daemon", "store_load_failed"];
        for (const reply of [...reasons.map(refused), () => ({ anchors: "none" })]) {
            const { send, told, looks, asked } = lone(longHost(11));
            looks.push(reply);
            expect((await send()).kind).toBe("declined");
            expect(told).toEqual([]);
            expect(asked()).toHaveLength(1);
        }
        const { send, told, looks, passes, asked } = lone(longHost(11));
        looks.push(page);
        passes.push(refused("store_load_failed"));
        expect((await send()).kind).toBe("declined");
        expect(told).toEqual([]);
        expect(asked()).toHaveLength(2);
    });

    it("ends the wait at once where the daemon cannot start, and says that", async () => {
        for (const [code, end] of [
            ["incompatible_daemon", "failed"],
            ["data_dir_insecure", "failed"],
            ["storage_unavailable", "failed"],
            ["connections_full", "full"],
        ] as const) {
            const { send, told, looks, asked } = lone(longHost(11));
            looks.push(refused("starting"), refused(code));
            expect((await send()).kind).toBe("declined");
            expect(told).toEqual(["starting", end]);
            expect(asked()).toHaveLength(2);
        }
        // Not a start that failed, but an answer that no waiting changes.
        const { send, told, looks } = lone(longHost(11));
        looks.push(lost, refused("store_load_failed"));
        await send();
        expect(told).toEqual(["absent", "unanswered"]);
    });

    it("never waits for a summary call of the harness, nor where Eidnara folds nothing, as in a subagent's session", async () => {
        const sessionFlags = () => ({ is_subagent: true, terse_text_compression_enabled: false });
        for (const changes of [
            { summarizes: true },
            { measure: () => undefined },
            // Its window is measured, but nothing of it is folded.
            { sessionFlags },
        ]) {
            const { send, told, looks, asked } = lone(longHost(11));
            looks.push(lost);
            expect((await send(changes)).kind).toBe("declined");
            expect(told).toEqual([]);
            expect(asked()).toHaveLength(1);
        }
    });

    it("never waits where the daemon leaves the folds to another binding of the session", async () => {
        const host = longHost(11);
        const { send, told, looks, passes, asked } = lone(host);
        looks.push(page);
        passes.push((body) => ({
            ...(foldReply({ mid: "m8", sequence: 1 })(body) as Record<string, unknown>),
            history_summarizer: { fired: false, no_fire: "native_authority" },
        }));
        expect((await send()).kind).toBe("applied");
        host.values.push({ id: "m12", text: "go on" });
        passes.push(lost);
        expect((await send()).kind).toBe("declined");
        expect(told).toEqual([]);
        expect(asked()).toEqual(["transform.boundary", "transform", "transform"]);
    });

    it("lays no lost time to the daemon that it has not asked yet, and asks again", async () => {
        const { send, told, looks, passes, asked } = lone(longHost(11));
        let wasLate = false;
        const preflight = async () => {
            if (!wasLate) await Bun.sleep(3_100);
            wasLate = true;
            return "/project";
        };
        looks.push(page);
        passes.push(foldReply({ mid: "m8", sequence: 1 }));
        expect((await send({ preflight })).kind).toBe("applied");
        expect(told).toEqual([]);
        expect(asked()).toEqual(["transform.boundary", "transform"]);
    });

    it("sends its pass again behind one whose answer it does not know, though a run is alive", async () => {
        for (const first of [
            () => {
                throw new HostCallError("outcome_unknown", "the time ran out", "request_deadline");
            },
            () => ({ status: "session_busy" }),
        ]) {
            const { send, told, looks, passes, asked } = lone(longHost(11));
            looks.push(page);
            passes.push(first, (body) => ({
                ...(foldReply({ mid: "m8", sequence: 1 })(body) as Record<string, unknown>),
                history_summarizer: { fired: false, no_fire: "busy" },
            }));
            expect((await send()).kind).toBe("applied");
            expect(told).toEqual(["absent"]);
            expect(asked()).toEqual(["transform.boundary", "transform", "transform"]);
        }
    });

    it("goes on with the wait where a try finds a place taken that comes free by itself", async () => {
        const host = longHost(11);
        const { send, told, looks, passes } = lone(host);
        looks.push(lost, page, page, page);
        passes.push(
            () => {
                throw new HostCallError(
                    "terminal",
                    "pages",
                    "authority_transform_page_in_progress",
                );
            },
            () => {
                throw new HostCallError("not_sent", "full", "ring_full");
            },
            foldReply({ mid: "m8", sequence: 1 }),
        );
        expect((await send()).kind).toBe("applied");
        expect(told).toEqual(["absent"]);
    });

    it("waits once in vain, and again only behind an answer of the daemon", async () => {
        const host = longHost(11);
        const { send, told, looks, passes, asked } = lone(host, {
            forMs: 40,
            everyMs: 5,
            lastMs: 0,
        });
        const absent = (): void => {
            for (const replies of [looks, passes])
                replies.splice(0, replies.length, ...Array.from({ length: 100 }, () => lost));
        };
        absent();
        const outcome = await send();
        expect(outcome).toMatchObject({ kind: "declined", servedLastApplied: false });
        expect(host.published).toEqual([]);
        expect(told).toEqual(["absent", "unanswered"]);
        const tries = asked().length;
        expect(tries).toBeGreaterThan(1);
        await send();
        expect(asked()).toHaveLength(tries + 1);
        expect(told).toHaveLength(2);
        // An answer that has no summary yet, so that nothing stands in for the array.
        looks.splice(0, looks.length, page);
        passes.splice(0, passes.length, foldReply(null));
        expect((await send()).kind).toBe("applied");
        // Another branch, on which the last answer of the daemon does not stand in.
        host.values.splice(0, 1, { id: "n1", text: HUNDRED });
        absent();
        await send();
        expect(told).toEqual(["absent", "unanswered", "absent", "unanswered"]);
    });

    it("says of a daemon that is not up by the outcome, also behind a wait that told of no answer", async () => {
        const bare = { kind: "declined", servedLastApplied: false } as const;
        for (const isServed of [false, true]) {
            const host = longHost(11);
            // The second try is the last one, and begins well ahead of the end of the wait, which would cut it off.
            const wait = { forMs: 500, everyMs: 300, lastMs: 0 };
            const { send, told, looks } = lone(host, wait, isServed);
            looks.push(lost, lost, lost, lost);
            const said = isServed ? bare : { ...bare, isNotUp: true };
            expect(await send()).toEqual(said);
            expect(told).toEqual(["absent", "unanswered"]);
            // The next request waits no more, and the harness's own summary is no request of the session.
            expect(await send()).toEqual(said);
            expect(await send({ summarizes: true })).toEqual(bare);
            // A look that the daemon had, and that was lost behind it, says nothing of a start.
            looks.push(() => {
                throw new HostCallError("outcome_unknown", "lost", "connection_dropped");
            });
            expect(await send()).toEqual({ ...bare, noAnswer: true });
            expect(told).toHaveLength(2);
            // A last try that is under way when the wait ends says what the try ahead of it said.
            const cut = lone(longHost(11), { forMs: 40, everyMs: 0, lastMs: 0 }, isServed);
            cut.looks.push(lost, () => new Promise(() => {}));
            expect(await cut.send()).toEqual(said);
            expect(cut.told).toEqual(["absent", "unanswered"]);
        }
        // A request that has the daemon's last answer once more can hold the memory block.
        const warm = lone(longHost(9), NOW, false);
        warm.looks.push(page);
        warm.passes.push(foldReply(null), lost);
        expect((await warm.send()).kind).toBe("applied");
        expect(await warm.send()).toEqual({ ...bare, servedLastApplied: true, isNotUp: true });
    });

    // Rejects a wait that goes by the daemon's failure where the look at what was served last failed behind it.
    it("lets a request go out whole where what was served last cannot be looked at, also while the daemon starts", async () => {
        const host = longHost(11);
        const { send, told, looks, passes, asked } = lone(host, NOW, false);
        looks.push(page);
        passes.push(foldReply({ mid: "m0", sequence: 1 }));
        expect((await send()).kind).toBe("applied");
        const before = asked().length;
        // Two messages of one id.
        host.values[1] = { id: "m1", text: HUNDRED };
        looks.push(() => {
            throw new WaiterDetachedError("deadline");
        });
        expect(await send()).toEqual({ kind: "declined", servedLastApplied: false, isNotUp: true });
        expect([asked().slice(before), told]).toEqual([["transform.boundary"], []]);
    });

    const unanswered: Reply = () => {
        throw new HostCallError("outcome_unknown", "no answer", "request_deadline");
    };
    const refuses: Reply = () => {
        throw new HostCallError("terminal", "no", "internal_error");
    };

    // Rejects a mark that a run leaves for the ones behind it, and one that the last form takes away.
    it("says that the daemon gave no answer by the last run of the pass alone, whatever went out", async () => {
        const said = { kind: "declined", servedLastApplied: false, noAnswer: true } as const;
        const bare = { kind: "declined", servedLastApplied: false } as const;
        for (const [last, outcome] of [
            [foldReply({ mid: "m8", sequence: 1 }), undefined],
            [refuses, bare],
        ] as const) {
            const { send, looks, passes } = lone(longHost(11), NOW, true);
            looks.push(page);
            passes.push(unanswered, last);
            const { kind, ...rest } = await send();
            expect(passes).toEqual([]);
            if (outcome) expect({ kind, ...rest }).toEqual(outcome);
            else expect([kind, "noAnswer" in rest]).toEqual(["applied", false]);
        }
        // The walk of the anchors is asked of the daemon as well, and the harness's own summary is no request of the session.
        const { send, looks } = lone(longHost(1), NOW, true);
        looks.push(unanswered, unanswered);
        expect(await send()).toEqual(said);
        expect(await send({ summarizes: true })).toEqual(bare);
        // So is a question that the adapter asks ahead of the pass, as on the folder of a session.
        const preflight = async () => unanswered({}) as never;
        expect(await send({ preflight })).toEqual(said);
        const warm = lone(longHost(9), NOW, true);
        warm.looks.push(page);
        warm.passes.push(foldReply(null), unanswered);
        expect((await warm.send()).kind).toBe("applied");
        expect(await warm.send()).toEqual({ ...said, servedLastApplied: true });
    });

    // Rejects a mark for every wait that ends, and none for a call that the daemon has.
    it.each([
        ["that the daemon has", "outcome_unknown", "aborted", true],
        ["whose time ran out with it", "outcome_unknown", "request_deadline", true],
        ["whose time the client's own timer ended", "outcome_unknown", "deadline_expired", true],
        ["whose connection was lost", "outcome_unknown", "generation_retired", true],
        ["whose connection was lost as it was written", "outcome_unknown", "write_failed", true],
        ["whose route the daemon closed", "outcome_unknown", "route_gone", undefined],
        ["whose start was refused for good", "refused", "native_payload_missing", undefined],
        ["that the daemon refused", "terminal", "internal_error", undefined],
        ["that a busy daemon refused", "terminal", "server_busy", undefined],
        ["that was not sent yet", "not_sent", "aborted", undefined],
        ["whose time ran out ahead of its sending", "not_sent", "deadline_expired", undefined],
        [
            "whose connection was lost ahead of its sending",
            "not_sent",
            "generation_retired",
            undefined,
        ],
    ] as const)("the end of a wait cuts off a call %s", async (_call, kind, code, noAnswer) => {
        await onStoppedClock({ jest, spyOn }, async (advance) => {
            const cutOff: Reply = () => {
                advance(40);
                if (kind === "refused") throw Object.assign(new Error("start"), { code });
                throw new HostCallError(kind, "cut off", code);
            };
            const queued = () => {
                throw new WaiterDetachedError("deadline", "while queued");
            };
            for (const isServed of [true, false]) {
                const isNotUp = (kind === "not_sent" || code === "server_busy") && !isServed;
                for (const [look, passes] of [
                    [cutOff, []],
                    [page, [cutOff]],
                ] as const) {
                    const wait = { forMs: 40, everyMs: 0, lastMs: 0 };
                    const cut = lone(longHost(11), wait, isServed);
                    cut.looks.push(queued, look);
                    cut.passes.push(...passes);
                    expect([isServed, await cut.send()] as unknown).toEqual([
                        isServed,
                        {
                            kind: "declined",
                            servedLastApplied: false,
                            ...(noAnswer ? { noAnswer } : {}),
                            ...(isNotUp ? { isNotUp } : {}),
                        },
                    ]);
                    expect(cut.asked()).toHaveLength(2 + passes.length);
                }
            }
        });
    });

    it("says of the memory block only for a request of the session that has it", async () => {
        const block =
            "<session-history>\nIt began.\n</session-history>\n\n<project-memory>\nA rule.\n</project-memory>";
        const withBlock =
            (more: object = {}): Reply =>
            (body) => ({
                ...(foldReply({ mid: "m8", sequence: 1 }, block)(body) as object),
                ...more,
            });
        const textAhead = (value: unknown) => {
            const { id, text } = value as { id: string; text?: string };
            return id.startsWith("eidnara:") ? text : undefined;
        };
        const refusedStore = {
            project_memory: { kind: "withheld", state: "unavailable:store_unavailable" },
        };
        for (const [name, reply, changes, waits, expected] of [
            ["a request", withBlock(), {}, false, true],
            ["the harness's own summary", withBlock(), { summarizes: true }, false, undefined],
            ["a store that the daemon refused", withBlock(refusedStore), {}, false, undefined],
            ["a request that waited for the daemon", withBlock(), {}, true, true],
            // Its request is never sent.
            ["a turn that was stopped while the daemon answered", "stops", {}, false, undefined],
        ] as const) {
            const { send, looks, passes, told, turn } = lone(longHost(waits ? 11 : 9));
            looks.push(...(waits ? [lost, page] : [page]));
            passes.push((body) => {
                if (reply !== "stops") return reply(body);
                turn.abort();
                return withBlock()(body);
            });
            const outcome = await send({ textAhead, ...changes });
            expect([name, outcome.kind]).toEqual([name, "applied"]);
            const { hasMemoryBlock } = outcome as { hasMemoryBlock?: true };
            expect([name, hasMemoryBlock, told.length]).toEqual([name, expected, waits ? 1 : 0]);
        }
    });

    it("ends a try that gets no answer when the time is over", async () => {
        const { send, told, looks } = lone(longHost(11), { forMs: 40, everyMs: 0, lastMs: 0 });
        looks.push(lost, () => new Promise(() => {}));
        expect((await send()).kind).toBe("declined");
        expect(told).toEqual(["absent", "unanswered"]);
    });

    it("ends with the turn that the user stops, publishes nothing, and waits at the next request", async () => {
        for (const everyMs of [0, 30_000]) {
            const host = longHost(11);
            const { send, told, looks, turn, asked } = lone(host, { ...NOW, everyMs });
            looks.push(lost, () => new Promise(() => {}));
            const sending = send();
            await Bun.sleep(5);
            const stoppedAt = performance.now();
            turn.abort();
            expect((await sending).kind).toBe("declined");
            expect(performance.now() - stoppedAt).toBeLessThan(5_000);
            expect(host.published).toEqual([]);
            expect(told).toEqual(["absent"]);
            const tries = asked().length;
            looks.splice(0, looks.length, lost, refused("storage_unavailable"));
            await send({
                turn: undefined,
                ...(everyMs > 0 ? { turn: AbortSignal.timeout(5) } : {}),
            });
            expect(asked().length).toBeGreaterThan(tries);
            expect(told.slice(0, 2)).toEqual(["absent", "absent"]);
        }
    });

    it("gives the look for the boundary the time of a call while it waits, and a second otherwise", async () => {
        const host = longHost(11);
        const { send, times, looks, passes } = lone(host);
        looks.push(page, lost, page);
        passes.push(foldReply({ mid: "m8", sequence: 1 }), foldReply(null));
        await send();
        // Another branch, which does not hold the message that the fold ends on.
        for (const value of host.values) value.id = `n${value.id}`;
        await send();
        const [, rest = 0, waiting = 0] = times;
        expect(rest).toBeLessThanOrEqual(1_000);
        expect(waiting).toBeGreaterThan(4_000);
        expect(waiting).toBeLessThanOrEqual(5_000);
    });

    it("counts text alone: no picture, no thinking, no signature, and a run of blanks or signs as one", async () => {
        const data = "iVBORw0KGgo".repeat(2_000);
        const rows: Omit<Row, "id">[] = [
            { parts: [{ type: "image", data, mimeType: "image/png" }] },
            { parts: [{ type: "file", mime: "image/png", url: `data:image/png;base64,${data}` }] },
            { parts: [{ type: "file", mime: "application/pdf", url: data }] },
            { parts: [{ type: "reasoning", text: HUNDRED.repeat(20) }] },
            {
                parts: [
                    { type: "thinking", thinking: HUNDRED.repeat(20), thinkingSignature: data },
                ],
            },
            { parts: [{ type: "text", text: "yes", textSignature: data }] },
            { parts: [{ type: "subtask", prompt: HUNDRED.repeat(20) }] },
            { parts: [{ type: "tool", state: { status: "pending", raw: HUNDRED.repeat(20) } }] },
            { text: `${" ".repeat(400)}ok\n${"=".repeat(400)}\n`.repeat(20) },
            { text: "0".repeat(20_000) },
            {
                parts: [
                    { type: "tool", state: { output: HUNDRED.repeat(20), time: { compacted: 1 } } },
                ],
            },
        ];
        for (const row of rows) {
            const host = longHost(9);
            host.values.push({ id: "m10", ...row });
            const { send, told, looks } = lone(host);
            looks.push(lost);
            await send();
            expect(told).toEqual([]);
        }
        const host = longHost(9);
        host.values.push({ id: "m10", parts: [{ type: "text", text: HUNDRED.repeat(2) }] });
        const { send, told, looks } = lone(host);
        looks.push(lost, refused("storage_unavailable"));
        await send();
        expect(told).toEqual(["absent", "failed"]);
    });

    describe("a second time in a row, though it fits", () => {
        const bare = { kind: "declined", servedLastApplied: false } as const;
        const again = { ...bare, isBareAgain: true } as const;
        /** A session of nine messages, whose first pass is answered with a history up to the fourth. */
        const known = async () => {
            const host = longHost(9);
            const bed = lone(host);
            bed.looks.push(page);
            bed.passes.push(foldReply({ mid: "m4", sequence: 1 }));
            expect((await bed.send()).kind).toBe("applied");
            /** One request more, which gets no answer. */
            const goesOut = async (changes: Partial<TransformPassSource> = {}) => {
                host.values.push({ id: `n${host.values.length}`, text: "go on" });
                bed.passes.splice(0, bed.passes.length, lost);
                return await bed.send(changes);
            };
            return { ...bed, host, goesOut };
        };

        it("says so of the second one, whatever the reason, and begins anew behind an answer", async () => {
            const { goesOut, send, passes, host } = await known();
            expect(await goesOut()).toEqual(bare);
            // The harness sends the same request once more.
            passes.push(refused("store_load_failed"));
            expect(await send()).toEqual(bare);
            expect(await goesOut()).toEqual(again);
            expect(await goesOut()).toEqual(again);
            passes.push(foldReply({ mid: "m5", sequence: 2 }));
            expect((await send()).kind).toBe("applied");
            // The retained answer is of another basis than the one that the next pass begins from.
            expect(host.published.length).toBe(2);
            expect(await goesOut()).toEqual(bare);
            expect(await goesOut()).toEqual(again);
        });

        it("says nothing more of a session whose stored state the daemon does not know", async () => {
            const { goesOut, host, passes, send } = await known();
            for (let request = 0; request < 2; request += 1) {
                host.values.push({ id: `u${request}`, text: "go on" });
                passes.push(() => {
                    throw new HostCallError("terminal", "refused", "session_state_unsupported");
                });
                expect(await send()).toEqual({ ...bare, sessionStateUnsupported: true });
            }
            expect(await goesOut()).toEqual(bare);
        });

        // Rejects a client that goes by the words of the message, and one that names each terminal refusal so.
        it("says with the daemon's own message, and nothing more, that the session is not open on this route", async () => {
            const { goesOut, host, passes, send } = await known();
            const told = "not open on this route";
            for (const [code, outcome] of [
                ["session_unresolved", { ...bare, sessionUnresolved: told }],
                ["session_unresolved", { ...bare, sessionUnresolved: told }],
                ["store_load_failed", bare],
            ] as const) {
                host.values.push({ id: `u${host.values.length}`, text: "go on" });
                passes.push(() => {
                    throw new HostCallError("terminal", told, code);
                });
                expect(await send()).toEqual(outcome);
            }
            expect(await goesOut()).toEqual(again);
        });

        it("says nothing where no summary is missing", async () => {
            // The daemon has named no summary of this session yet.
            const host = longHost(9);
            const { send, looks, passes } = lone(host);
            for (let request = 0; request < 3; request += 1) {
                host.values.push({ id: `n${request}`, text: "go on" });
                looks.push(page);
                passes.push(lost);
                expect(await send()).toEqual(bare);
            }
            for (const changes of [
                { summarizes: true },
                { measure: () => undefined },
                { isCompacted: () => true },
            ]) {
                const { goesOut } = await known();
                for (let request = 0; request < 3; request += 1)
                    expect(await goesOut(changes)).toEqual(bare);
            }
        });

        it("counts no request that is told of as too long, and begins the row anew behind one", async () => {
            const { goesOut, host, passes, send } = await known();
            const long = { id: "long", text: HUNDRED.repeat(3) };
            for (const id of ["x1", "x2"]) {
                if (id === "x1") host.values.push(long);
                host.values.push({ id, text: "go on" });
                passes.splice(0, passes.length, refused("store_load_failed"));
                expect(await send()).toEqual(bare);
            }
            host.values.splice(host.values.indexOf(long), 1);
            expect(await goesOut()).toEqual(bare);
            expect(await goesOut()).toEqual(again);
        });

        it("begins the row anew behind a request in which the harness's own row tells the history", async () => {
            const { goesOut } = await known();
            expect(await goesOut()).toEqual(bare);
            expect(await goesOut({ isCompacted: () => true })).toEqual(bare);
            expect(await goesOut()).toEqual(bare);
            // A summary call of the harness is no request of the conversation.
            expect(await goesOut({ summarizes: true })).toEqual(bare);
            expect(await goesOut()).toEqual(again);
        });

        it("says nothing more behind a wait that was in vain", async () => {
            const { goesOut, host, passes, send, told } = await known();
            host.values.push({ id: "long", text: HUNDRED.repeat(3) });
            passes.push(lost, refused("storage_unavailable"));
            expect(await send()).toEqual(bare);
            expect(told).toEqual(["absent", "failed"]);
            // The next ones fit.
            host.values.pop();
            expect(await goesOut()).toEqual(bare);
            expect(await goesOut()).toEqual(bare);
        });
    });

    it("counts no answer that ended in an error, where the harness does not send it again", async () => {
        const text = HUNDRED.repeat(3);
        const pi = (stopReason: string) => ({
            role: "assistant",
            content: [{ type: "text", text }],
            stopReason,
        });
        const opencode = (error?: { name: string }) => ({
            info: { role: "assistant", ...(error ? { error } : {}) },
            parts: [{ type: "text", text }],
        });
        const call = { role: "assistant", stopReason: "error", text };
        for (const [row, told] of [
            [pi("error"), []],
            [pi("aborted"), []],
            [{ message: pi("error") }, []],
            [opencode({ name: "APIError" }), []],
            [pi("stop"), ["absent", "failed"]],
            [pi("length"), ["absent", "failed"]],
            [opencode(), ["absent", "failed"]],
            // OpenCode sends the text of an answer that the user stopped.
            [opencode({ name: "MessageAbortedError" }), ["absent", "failed"]],
            // The arguments of a call are the model's own, whatever they are named.
            [{ parts: [{ type: "toolCall", arguments: call }] }, ["absent", "failed"]],
        ] as const) {
            const host = longHost(9);
            host.values.push({ id: "m10", ...row } as Row);
            const bed = lone(host);
            bed.looks.push(lost, refused("storage_unavailable"));
            await bed.send();
            expect([row, bed.told]).toEqual([row, [...told]]);
        }
    });

    it("starts from the provider's count of the request before, where it has one", async () => {
        /** A session of eight messages, folded up to `m4`, whose next request the provider counted as `tokens`. */
        const behindFold = async (tokens: number) => {
            const host = longHost(8);
            const bed = lone(host);
            bed.looks.push(page);
            bed.passes.push((body) => ({
                status: "ok",
                action: "HARD",
                boundary: { mid: "m4", sequence: 1 },
                base_revision: body.base_revision,
                output_revision: "counted",
                operations: [
                    {
                        op: "insert",
                        values: [{ id: "eidnara:synthetic:m0", text: "x".repeat(35) }],
                    },
                    { op: "keep", source: "input", start: 4, count: 4 },
                ],
            }));
            expect((await bed.send()).kind).toBe("applied");
            host.values.push({ id: "m9", text: "ok", tokens }, { id: "m10", text: "go on" });
            // Right behind a fold the last answer of the daemon does not stand in.
            bed.passes.push(lost, refused("storage_unavailable"));
            await bed.send();
            return bed.told;
        };
        // Of 800 tokens the array has 400 that the request before had not, and lacks ten.
        expect(await behindFold(620)).toEqual(["absent", "failed"]);
        expect(await behindFold(580)).toEqual([]);
        // The provider has taken more than the limit, so that is no measure.
        expect(await behindFold(LIMIT + 1)).toEqual([]);
    });

    it("takes no count of one request for the size of another one behind it", async () => {
        const host = longHost(8);
        const { send, told, looks, passes } = lone(host);
        const upTo =
            (mid: string, start: number): Reply =>
            (body) => ({
                ...(foldReply({ mid, sequence: start })(body) as Record<string, unknown>),
                operations: [
                    { op: "insert", values: [{ id: "eidnara:synthetic:m0", text: "summary" }] },
                    {
                        op: "keep",
                        source: "input",
                        start,
                        count: ids(body.native_messages).length - start,
                    },
                ],
            });
        looks.push(page);
        passes.push(upTo("m4", 4), upTo("m8", 4));
        await send();
        // This one is counted, and the one behind it holds 400 tokens less and is stopped.
        host.values.push({ id: "m9", text: "ok", tokens: 500 }, { id: "m10", text: "go on" });
        expect((await send()).kind).toBe("applied");
        host.values.push({ id: "m11", text: "go on" });
        passes.push(lost, refused("storage_unavailable"));
        await send();
        expect(told).toEqual([]);
    });
});

describe("an answer with a placeholder in the place of the history", () => {
    const PLACEHOLDER = "<REDACTED:secret>";
    const ESCAPED = "&lt;REDACTED:secret&gt;";
    const LIMIT = 1_000;
    const FIRST = { mid: "m2", sequence: 1 };
    const AT = { mid: "m4", sequence: 2 };
    /** The history with the summaries since, in the place of all messages ahead of `boundary`. */
    const answer =
        (texts: string[], boundary: { mid: string; sequence: number } | null = AT): Reply =>
        (body) => {
            const window = body.native_messages as { id: string }[];
            const start = Math.max(
                0,
                window.findIndex(({ id }) => id === boundary?.mid),
            );
            const reply = foldReply(boundary)(body) as { operations: Record<string, unknown>[] };
            const values = texts.map((text, at) => ({ id: `eidnara:synthetic:m${at}`, text }));
            reply.operations = [
                { op: "insert", values },
                { op: "keep", source: "input", start, count: window.length - start },
            ];
            return reply;
        };
    const unread = answer([PLACEHOLDER]);
    /** The same with other members beside it. */
    const unreadWith =
        (members: Record<string, unknown>, texts = [PLACEHOLDER]): Reply =>
        (body) => ({ ...(answer(texts)(body) as Record<string, unknown>), ...members });
    const gone: Reply = () => {
        throw new Error("the daemon is gone");
    };
    /** What a harness has that makes no room behind a refusal. */
    const stays = { isRefused: () => false };

    /** A host of messages of 100 tokens each, and the passes that go out for it. */
    function talk(count: number, answers: Reply[]) {
        const host = plainHost(count);
        /** The last one has `last` times the length of the others. */
        const say = (upTo: number, last = 1): void => {
            host.values = Array.from({ length: upTo }, (_, at) => ({
                id: `m${at + 1}`,
                text: "abcd ".repeat(at === upTo - 1 ? 100 * last : 100),
            }));
        };
        say(count);
        const {
            client: moduleClient,
            calls,
            confirmations,
        } = fakeTransport({
            "transform.boundary": Array.from({ length: 9 }, () => () => ({ anchors: [] })),
            transform: answers,
            "transform.ack": Array.from({ length: 9 }, () => () => ({ ok: true })),
            "transform.nack": Array.from({ length: 9 }, () => () => ({ ok: true })),
        });
        const client = createTransformSessionClient({ moduleClient });
        const admission = new TransformCaptureAdmission();
        return {
            say,
            /** The boundary of each word that an answer was applied. */
            confirmations,
            passes: () => calls.filter(({ method }) => method === "transform").length,
            /** What the daemon was told of its notes. */
            receipts: () =>
                calls.flatMap(({ method, body }) =>
                    /ack$/.test(method) ? [[method, body.transform_pass_id]] : [],
                ),
            sent: () => ids(host.published.at(-1) ?? []),
            /** The texts of what went out last. */
            texts: () =>
                (host.published.at(-1) ?? []).map((value) => (value as { text: string }).text),
            published: () => host.published.length,
            async send(changes: Partial<TransformPassSource> = {}): Promise<TransformPassOutcome> {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const outcome = await client.run("ses", admitted.lease, {
                    ...source(host),
                    measure: () => () => ({ bytes: 1, blocks: 1 }),
                    requestTokensAt: () => undefined,
                    longestInput: () => LIMIT,
                    textAhead: (value) => {
                        const { id, text } = value as { id: string; text: string };
                        return id.startsWith("eidnara:") ? text : undefined;
                    },
                    ...stays,
                    ...changes,
                });
                expect(admission.chargedBytes).toBe(0);
                return outcome;
            },
        };
    }

    it("leaves the array of the harness as it is, and says so of the second one in a row", async () => {
        const row = (range: string, text: string) => `## ${range} · A title\n${text}`;
        const unreadRows = [row("1-2", ESCAPED), row("3-3", ESCAPED)].join("\n\n");
        for (const reply of [
            unread,
            answer(["summary", PLACEHOLDER]),
            answer([`<session-history>\n${unreadRows}\n</session-history>\n\nthe memory`]),
        ]) {
            const { send, say, published, passes } = talk(6, [reply, reply]);
            const declined = { kind: "declined", servedLastApplied: false } as const;
            expect(await send()).toEqual(declined);
            say(7);
            expect(await send()).toEqual({ ...declined, isBareAgain: true });
            expect(published()).toBe(0);
            expect(passes()).toBe(2);
        }
    });

    it("takes the word for a history in no other place", async () => {
        const { send, say, published } = talk(6, [
            // Without a fold every message of the session goes out.
            answer([PLACEHOLDER], null),
            // Another program folds the session, so Eidnara's summaries are none that it misses.
            unreadWith({ history_summarizer: { fired: false, no_fire: "native_authority" } }),
        ]);
        for (const count of [6, 7]) {
            say(count);
            const outcome = await send();
            expect(outcome.kind).toBe("applied");
            expect(outcome).not.toHaveProperty("isWithoutHistory");
        }
        expect(published()).toBe(2);
    });

    it("gives nothing of it behind a refusal that stays where its first message cannot be read or cut", async () => {
        const HISTORY = "<session-history>\nsummary\n</session-history>";
        const MEMORY = "<project-memory>\nmem_1: Tag it.\n</project-memory>";
        const told = answer([HISTORY], FIRST);
        // A message that is none of the daemon's stands ahead of the history, which has the memory behind it.
        const behind: Reply = (body) => {
            const reply = answer([`${HISTORY}\n\n${MEMORY}`], FIRST)(body);
            const [{ values }] = (reply as { operations: [{ values: unknown[] }] }).operations;
            values.unshift({ id: "system", text: "Be brief." });
            return reply;
        };
        const refused: Reply = () => {
            throw Object.assign(new Error("refused"), { code: "native_payload_invalid" });
        };
        const withTextAhead = (value: unknown, text: string) => ({ ...(value as object), text });
        for (const [reply, first, cut] of [
            [told, [HISTORY], [HISTORY]],
            [behind, ["Be brief.", `${HISTORY}\n\n${MEMORY}`], ["Be brief.", HISTORY]],
        ] as const)
            for (const [changes, servedLastApplied] of [
                [{ withTextAhead }, true],
                [{ withTextAhead, textAhead: undefined }, false],
                [{ withTextAhead: () => undefined }, false],
                [{}, false],
            ] as const) {
                const { send, say, texts } = talk(6, [reply, reply, refused]);
                for (const count of [6, 7]) {
                    say(count);
                    expect((await send(changes)).kind).toBe("applied");
                }
                expect(texts().slice(0, first.length)).toEqual([...first]);
                say(8);
                expect(await send(changes)).toMatchObject({ kind: "declined", servedLastApplied });
                // The copy stands in the place of the message that it was cut from.
                if (servedLastApplied) expect(texts().slice(0, cut.length)).toEqual([...cut]);
            }
    });

    it("puts what it served last there, while the model takes that", async () => {
        const told = answer(
            ["summary\n\n<project-memory>\nmem_1: Tag it.\n</project-memory>"],
            FIRST,
        );
        const { send, say, sent, passes } = talk(6, [told, told, unread, unread]);
        expect((await send()).kind).toBe("applied");
        say(7);
        expect((await send()).kind).toBe("applied");
        say(12);
        const again = { kind: "declined", servedLastApplied: true, hasMemoryBlock: true } as const;
        expect(await send()).toEqual(again);
        expect(sent().slice(0, 3)).toEqual(["eidnara:synthetic:m0", "m2", "m3"]);
        say(13);
        // The request that the model refused is the one with the older summaries.
        const refused = await send({ isRefused: () => true });
        expect(refused).toMatchObject({ kind: "applied", isWithoutHistory: true });
        expect(sent().slice(0, 2)).toEqual(["eidnara:synthetic:m0", "m4"]);
        expect(passes()).toBe(4);
    });

    it("goes out without the history where the whole is too long, until it is shorter or the history is back", async () => {
        const { send, say, sent, passes } = talk(11, [
            // Another pass would take away the summary of the run that the daemon follows.
            unreadWith({ history_summarizer: { fired: false, no_fire: "reattaching" } }),
            ...Array.from({ length: 3 }, () => unread),
            gone,
            ...Array.from({ length: 6 }, () => unread),
            answer(["summary"]),
            unread,
        ]);
        const without = { kind: "applied", isWithoutHistory: true };
        expect(await send()).toMatchObject(without);
        expect(sent().slice(0, 2)).toEqual(["eidnara:synthetic:m0", "m4"]);
        expect(passes()).toBe(1);
        // Nothing says of the next one that it is too long.
        say(12);
        expect(await send({ longestInput: () => undefined })).toMatchObject(without);
        say(13);
        expect(await send({ longestInput: () => undefined })).toMatchObject(without);
        // The harness keeps what comes of its own summary, so that gets the whole, also from a lost daemon.
        const own = { kind: "declined", servedLastApplied: false };
        // It has fewer messages, and that says nothing of the next request.
        say(9);
        expect(await send({ summarizes: true })).toEqual(own);
        say(13);
        expect(await send({ summarizes: true })).toEqual(own);
        expect(await send({ longestInput: () => undefined })).toMatchObject(without);
        // Another model takes more.
        expect(await send({ longestInput: () => 100 * LIMIT })).toEqual(own);
        expect(await send()).toMatchObject(without);
        // The user has gone back.
        say(6);
        expect((await send()).kind).toBe("declined");
        say(12);
        const again = await send({ longestInput: () => undefined });
        expect(again).toEqual({ ...own, isBareAgain: true });
        expect(await send()).toMatchObject(without);
        expect(passes()).toBe(11);
        say(13);
        expect(await send()).not.toHaveProperty("isWithoutHistory");
        say(14);
        expect(await send({ longestInput: () => undefined })).toEqual({
            kind: "declined",
            servedLastApplied: true,
        });
    });

    it("keeps the harness's own summary from it also behind a history that came back and did not go out", async () => {
        const { send, say } = talk(11, [unread, unread, answer(["summary"]), gone]);
        const longest = { longestInput: () => undefined };
        expect(await send()).toMatchObject({ isWithoutHistory: true });
        say(12);
        expect(await send(longest)).toMatchObject({ isWithoutHistory: true });
        say(13);
        const refused = { ...longest, publicationRejection: () => "the array is sealed" };
        expect((await send(refused)).kind).toBe("declined");
        // What went out last is still the one with the placeholder.
        expect(await send({ summarizes: true })).toEqual({
            kind: "declined",
            servedLastApplied: false,
        });
    });

    it("goes out without it where the model has refused the whole", async () => {
        const { send, say, passes } = talk(6, [unread, unread]);
        expect((await send()).kind).toBe("declined");
        say(7);
        expect(await send({ isRefused: () => true })).toMatchObject({ isWithoutHistory: true });
        expect(passes()).toBe(2);
    });

    it("judges the whole anew for another model, and once the limit of the same one is known", async () => {
        const without = { kind: "applied", isWithoutHistory: true };
        const own = { kind: "declined", servedLastApplied: false };
        for (const [other, isLong] of [
            [{ askedModel: () => "one/large", longestInput: () => 100 * LIMIT }, false],
            [{ askedModel: () => "one/large", longestInput: () => undefined }, false],
            [{ longestInput: () => 100 * LIMIT }, false],
            [{ longestInput: () => LIMIT }, true],
            [{}, true],
        ] as [Partial<TransformPassSource>, boolean][]) {
            // The refusal alone says of the first one that it is too long.
            const small = { askedModel: () => "one/small", longestInput: () => undefined };
            const { send, say, published } = talk(11, [unread, unread, unread, gone, unread]);
            expect(await send({ ...small, isRefused: () => true })).toMatchObject(without);
            say(12);
            expect(await send(small)).toMatchObject(without);
            say(13);
            if (isLong) expect(await send({ ...small, ...other })).toMatchObject(without);
            else expect(await send({ ...small, ...other })).toEqual(own);
            // What went out without the history stands in for a lost daemon only where that is so still.
            say(14);
            expect(await send({ ...small, ...other })).toEqual({
                kind: "declined",
                servedLastApplied: isLong,
                ...(isLong ? { isWithoutHistory: true } : { isBareAgain: true }),
            });
            // The first model has not refused the whole since.
            say(15);
            const back = await send(small);
            expect(back).toMatchObject(isLong ? without : { ...own, isBareAgain: true });
            expect(published()).toBe(isLong ? 5 : 2);
        }
    });

    it("measures a conversation anew that was shorter in between, however many messages it has again", async () => {
        // The shorter one is met by an answer, and by a daemon that is lost.
        for (const between of [unread, gone]) {
            const { send, say, published } = talk(8, [unread, between, unread, unread]);
            say(8, 9);
            expect(await send()).toMatchObject({ kind: "applied", isWithoutHistory: true });
            for (const count of [7, 8]) {
                say(count);
                const outcome = await send();
                expect(outcome).toMatchObject({ kind: "declined", servedLastApplied: false });
            }
            expect(published()).toBe(1);
            say(8, 9);
            expect(await send()).toMatchObject({ kind: "applied", isWithoutHistory: true });
        }
    });

    it("leaves what went out last to the harness's own summary where the answer without the history did not go out", async () => {
        const told = answer(["summary"], FIRST);
        const { send, say } = talk(6, [told, told, unread, gone]);
        expect((await send()).kind).toBe("applied");
        say(7);
        expect((await send()).kind).toBe("applied");
        say(8);
        const refused = {
            isRefused: () => true,
            publicationRejection: () => "the array is sealed",
        };
        expect((await send(refused)).kind).toBe("declined");
        expect(await send({ summarizes: true })).toEqual({
            kind: "declined",
            servedLastApplied: true,
        });
    });

    it("says nothing to the daemon of the notes in a message that the placeholder stands for", async () => {
        const notes = { note_deliveries: [{ transform_pass_id: "pass-1" }] };
        const refused = { isRefused: () => true };
        for (const [texts, changes, receipts] of [
            [["summary", PLACEHOLDER], refused, []],
            [["summary", PLACEHOLDER], {}, []],
            [[PLACEHOLDER, "the notes"], refused, [["transform.ack", "pass-1"]]],
            [[PLACEHOLDER, "the notes"], {}, [["transform.nack", "pass-1"]]],
            [["summary", "the notes"], {}, [["transform.ack", "pass-1"]]],
        ] as [string[], Partial<TransformPassSource>, string[][]][]) {
            const told = talk(6, [unreadWith(notes, texts)]);
            await told.send(changes);
            expect([texts, told.receipts()]).toEqual([texts, receipts]);
        }
    });

    // Rejects a word for an answer whose newest summary the model was not given: the boundary is that summary's end,
    // and an older one that could be read tells nothing of it.
    it("tells the daemon of no applied answer whose newest summary is a placeholder", async () => {
        const row = (range: string, text: string) => `## ${range} · A title\n${text}`;
        const block = (tag: string, rows: string[]) => `<${tag}>\n${rows.join("\n\n")}\n</${tag}>`;
        const history = (...rows: string[]) => block("session-history", rows);
        const since = (...rows: string[]) =>
            block("session-history-since", [block("new-history_segments", rows)]);
        for (const [texts, words] of [
            [[history(row("1-2", "told"), row("3-4", ESCAPED))], 0],
            [[history(row("1-2", ESCAPED), row("3-4", "told"))], 1],
            [[history(row("1-2", "told")), since(row("3-3", "told"), row("4-4", ESCAPED))], 0],
            [[history(row("1-2", "told"), row("3-3", ESCAPED)), since(row("4-4", "told"))], 1],
        ] as [string[], number][]) {
            const told = talk(6, [answer(texts)]);
            expect(await told.send()).toEqual({ kind: "applied", boundary: AT });
            await Bun.sleep(0);
            expect([texts, told.confirmations]).toEqual([texts, Array(words).fill(AT)]);
        }
    });

    it("never goes out so for a summary of the harness, nor where the harness makes room itself", async () => {
        for (const changes of [
            { summarizes: true, isRefused: () => true },
            { isRefused: undefined, failOpen: false },
            { measure: () => undefined, isRefused: () => true },
        ]) {
            const { send, published, passes } = talk(11, [unread]);
            expect((await send(changes)).kind).toBe("declined");
            expect(published()).toBe(0);
            expect(passes()).toBe(1);
        }
    });
});

describe("transform session client over a host longer than the window cap", () => {
    /** A source whose every slot is one CK block. */
    function sizedSource(host: PlainHost): TransformPassSource {
        return { ...source(host), measure: () => () => ({ blocks: 1, bytes: 10 }) };
    }

    type Answered = { mid: string; sequence: number } | null | "unknown" | "lost";

    function keepReply(boundary: Answered): Reply {
        if (boundary === "lost")
            return () => {
                throw new Error("the answer was lost");
            };
        if (boundary === "unknown")
            return () => ({ status: "boundary_unknown", action: "BOUNDARY_UNKNOWN" });
        return (body) => ({
            status: "ok",
            action: "SOFT",
            boundary,
            base_revision: body.base_revision,
            output_revision: `walk-${outputCounter++}`,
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

    /** A client whose passes answer `boundaries` in order, and the transform bodies it sent. */
    function walk(boundaries: Answered[]) {
        const transport = fakeTransport({
            "transform.boundary": boundaries.map(() => () => ({ anchors: [] })),
            transform: boundaries.map(keepReply),
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission();
        return {
            client,
            transport,
            admission,
            async send(from: TransformPassSource) {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const outcome = await client.run("ses", admitted.lease, from);
                expect(outcome.kind).toBe("applied");
                const sent = transport.calls.filter((call) => call.method === "transform").at(-1);
                return sent?.body ?? {};
            },
        };
    }

    it("sends the host from its first message to the cap and leaves the rest behind it, fold by fold", async () => {
        const host = plainHost(CAP_BLOCKS + HALF_CAP_BLOCKS + 10);
        const first = { mid: `m${HALF_CAP_BLOCKS}`, sequence: 1 };
        const second = { mid: `m${CAP_BLOCKS}`, sequence: 2 };
        const { send } = walk([null, first, second, second]);
        for (const [boundary, from, to] of [
            [null, 0, CAP_BLOCKS],
            [null, 0, CAP_BLOCKS],
            // The message that a boundary names is folded, so it stands beside a whole cap of others.
            [first, HALF_CAP_BLOCKS - 1, HALF_CAP_BLOCKS + CAP_BLOCKS],
            [second, CAP_BLOCKS - 1, host.values.length],
        ] as const) {
            const sent = await send(sizedSource(host));
            expect(sent.boundary).toEqual(boundary);
            expect(ids(sent.native_messages)).toEqual(ids(host.values.slice(from, to)));
            expect(sent.suffix_follows).toBe(to < host.values.length ? true : undefined);
            // This daemon folds nothing away, so each message from the window on is in the request.
            expect(ids(host.published.at(-1))).toEqual(ids(host.values.slice(from)));
        }
    });

    it("holds no room for what it has only measured behind the window", async () => {
        const host = plainHost(CAP_BLOCKS + HALF_CAP_BLOCKS);
        const charged = [];
        // Without a limit nothing is measured there.
        for (const limit of [undefined, 1_000_000]) {
            const { send, admission } = walk([null]);
            await send({
                ...sizedSource(host),
                contextLimit: () => limit,
                prepare: async () => {
                    charged.push(admission.chargedBytes);
                    return { fields: { model_key: "test/model" } };
                },
            });
        }
        expect(charged[0]).toBeGreaterThan(0);
        expect(charged[1]).toBe(charged[0]);
    });

    it("sends a host at the cap whole", async () => {
        const host = plainHost(CAP_BLOCKS);
        const sent = await walk([null]).send(sizedSource(host));
        expect(sent.native_messages).toHaveLength(CAP_BLOCKS);
        expect(sent.suffix_follows).toBeUndefined();
    });

    it("goes on behind a message that reaches the cap alone, once that one is folded", async () => {
        const host = plainHost(5);
        const boundary = { mid: "m1", sequence: 1 };
        const { send } = walk([null, boundary, boundary]);
        const heavy = {
            ...source(host),
            measure: () => (index: number) => ({
                blocks: index === 0 ? CAP_BLOCKS : 1,
                bytes: 10,
            }),
        };
        for (const [through, suffixFollows] of [
            [1, true],
            [1, true],
            [5, undefined],
        ] as const) {
            const sent = await send(heavy);
            expect(ids(sent.native_messages)).toEqual(ids(host.values.slice(0, through)));
            expect(sent.suffix_follows).toBe(suffixFollows);
        }
    });

    it("ends the window at the cap in bytes as well", async () => {
        const host = plainHost(10);
        const heavy = {
            ...source(host),
            measure: () => () => ({ blocks: 1, bytes: Math.ceil(HALF_CAP_BYTES / 2) }),
        };
        const sent = await walk([null]).send(heavy);
        expect(ids(sent.native_messages)).toEqual(["m1", "m2", "m3", "m4"]);
        expect(ids(host.published[0])).toEqual(ids(host.values));
    });

    it("ends the window behind the answers of its tool calls", async () => {
        const host = plainHost(CAP_BLOCKS + 10);
        const asked: number[] = [];
        const calling = {
            ...sizedSource(host),
            restStart: (index: number) => {
                asked.push(index);
                return CAP_BLOCKS + 2;
            },
        };
        const sent = await walk([null]).send(calling);
        expect(sent.native_messages).toHaveLength(CAP_BLOCKS + 2);
        expect(asked).toEqual([CAP_BLOCKS]);
        expect(ids(host.published[0])).toEqual(ids(host.values));
    });

    it("sends the host whole where it cannot be measured, or where Eidnara does not fold", async () => {
        const host = plainHost(CAP_BLOCKS * 2);
        const gap = {
            ...source(host),
            measure: () => (index: number) => (index === 5 ? undefined : { blocks: 1, bytes: 10 }),
        };
        for (const whole of [gap, source(host)]) {
            const sent = await walk([null]).send(whole);
            expect(sent.native_messages).toHaveLength(host.values.length);
            expect(sent.suffix_follows).toBeUndefined();
        }
        const native = walk([null, null]);
        native.transport.client.call = ((call) => async (args) => ({
            ...((await call(args)) as Record<string, unknown>),
            history_summarizer: { no_fire: "native_authority" },
        }))(native.transport.client.call.bind(native.transport.client));
        // The daemon's answer says who folds. The first request is out by then, and loses nothing.
        expect((await native.send(sizedSource(host))).native_messages).toHaveLength(CAP_BLOCKS);
        expect(ids(host.published.at(-1))).toEqual(ids(host.values));
        expect((await native.send(sizedSource(host))).native_messages).toHaveLength(
            host.values.length,
        );
    });

    it("sends the host to its end where the daemon cannot tell from the window what is gone", async () => {
        const host = plainHost(CAP_BLOCKS * 2);
        const { send, transport } = walk(["unknown", null, null]);
        const sent = () =>
            transport.calls
                .filter(({ method }) => method === "transform")
                .map(({ body }) => [ids(body.native_messages).length, body.suffix_follows]);
        await send(sizedSource(host));
        expect(sent()).toEqual([
            [CAP_BLOCKS, true],
            [CAP_BLOCKS * 2, undefined],
        ]);
        expect(ids(host.published.at(-1))).toEqual(ids(host.values));
        await send(sizedSource(host));
        expect(sent().at(-1)).toEqual([CAP_BLOCKS, true]);
        // The daemon finds the fold in the whole array, and with it a message that came in ahead of its end.
        const asked = transport.calls.filter(({ method }) => method === "transform.boundary");
        expect(asked).toHaveLength(1);
    });

    it("measures a message once while the window starts at the same one", async () => {
        const host = plainHost(20);
        const measured: number[] = [];
        const counting = {
            ...source(host),
            measure: () => (index: number) => {
                measured.push(index);
                return { blocks: 1, bytes: 10 };
            },
        };
        const { send } = walk([null, null]);
        await send(counting);
        // The newest message can still grow, so its size is not taken.
        expect(measured).toEqual(Array.from({ length: 19 }, (_, index) => index));
        measured.length = 0;
        host.values.push({ id: "m21", text: "new" }, { id: "m22", text: "newer" });
        await send(counting);
        expect(measured).toEqual([19, 20]);
    });

    /** A source whose slots have as many CK blocks as their text says, and the slots that were measured. */
    function weighed(host: PlainHost, measured: number[] = []): TransformPassSource {
        return {
            ...source(host),
            measure: () => (index) => {
                measured.push(index);
                return { blocks: Number(host.values[index]?.text), bytes: 10 };
            },
        };
    }

    /** Twenty messages, of which the first eight fill the window to its cap. */
    function cappedHost(): PlainHost {
        const host = plainHost(20);
        for (const [index, value] of host.values.entries())
            value.text = String(index < 8 ? CAP_BLOCKS / 8 : 1);
        return host;
    }

    const edit = (host: PlainHost, index: number, blocks: number): void => {
        host.values[index] = { id: `m${index + 1}`, text: String(blocks) };
    };

    it("measures a window anew where a message was edited under its id", async () => {
        for (const [index, blocks, count] of [
            // The window reaches the end of the host where a message shrinks, be it the last one measured.
            [3, 1, 20],
            [7, 1, 20],
            [0, 1, 20],
            // And ends earlier where one grows.
            [3, CAP_BLOCKS, 4],
            // Behind the window, or not at all.
            [12, 5, 8],
            [12, 1, 8],
        ] as const) {
            const host = cappedHost();
            const { send, transport } = walk([null, null, null]);
            const sent = await send(weighed(host));
            expect(sent.native_messages).toHaveLength(8);
            edit(host, index, blocks);
            for (let pass = 0; pass < 2; pass += 1) {
                const measured: number[] = [];
                const next = await send(weighed(host, measured));
                expect({ index, blocks, ids: ids(next.native_messages) }).toEqual({
                    index,
                    blocks,
                    ids: ids(host.values.slice(0, count)),
                });
                expect(next.suffix_follows).toBe(count < 20 ? true : undefined);
                // What the pass before has measured holds again.
                if (pass > 0 || index > 7) expect(measured).toEqual([]);
            }
            expect(transport.calls.filter(({ method }) => method === "transform")).toHaveLength(3);
        }
    });

    it("measures a window anew also where the pass that measured it brought no answer", async () => {
        for (const boundaries of [
            ["lost", null],
            [null, "lost", null],
        ] as const) {
            const host = cappedHost();
            const { client, admission, send } = walk([...boundaries]);
            for (const boundary of boundaries.slice(0, -1)) {
                const admitted = admission.admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const outcome = await client.run("ses", admitted.lease, weighed(host));
                expect(outcome.kind).toBe(boundary === "lost" ? "declined" : "applied");
            }
            edit(host, 7, 1);
            const sent = await send(weighed(host));
            expect(ids(sent.native_messages)).toEqual(ids(host.values));
        }
    });

    it("measures a window anew where its messages have grown past what a pass may reserve", async () => {
        const host = plainHost(15);
        const grow = (length: number): void => {
            for (let index = 0; index < 14; index += 1)
                host.values[index] = { id: `m${index + 1}`, text: "x".repeat(length) };
        };
        // Two of the long messages fill the window to its cap.
        const sized: TransformPassSource = {
            ...source(host),
            measure: () => (index) => {
                const isLong = (host.values[index]?.text.length ?? 0) > 1_000;
                return { blocks: 1, bytes: isLong ? HALF_CAP_BYTES : 10 };
            },
        };
        grow(10);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [keepReply(null), keepReply(null)],
        });
        const client = createTransformSessionClient({ moduleClient: transport.client });
        const admission = new TransformCaptureAdmission({ maxPasses: 1, maxBytes: 1_230_000 });
        const send = async (): Promise<unknown> => {
            const admitted = admission.admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            expect((await client.run("ses", admitted.lease, sized)).kind).toBe("applied");
            expect(admission.chargedBytes).toBe(0);
            const sent = transport.calls.filter(({ method }) => method === "transform").at(-1);
            return sent?.body.native_messages;
        };
        expect(ids(await send())).toEqual(ids(host.values));
        // Two of them fit together. A look at the thirteen behind these fits, and the capture of all fourteen does not.
        grow(45_000);
        expect(ids(await send())).toEqual(["m1", "m2"]);
        expect(ids(host.published.at(-1))).toEqual(ids(host.values));
    });

    it("sends what a compaction of the harness puts ahead of the messages that it keeps", async () => {
        const host = plainHost(HALF_CAP_BLOCKS - 100);
        const { send } = walk([null, null, null]);
        await send(sizedSource(host));
        host.values = [
            { id: "compaction", text: "what did we do" },
            { id: "summary", text: "the harness's own summary" },
            ...host.values.slice(-100),
        ];
        for (const more of [0, CAP_BLOCKS]) {
            host.values.push(...plainHost(more, 2_000).values);
            const sent = await send(sizedSource(host));
            expect(ids(sent.native_messages).slice(0, 3)).toEqual([
                "compaction",
                "summary",
                "m201",
            ]);
            expect(ids(host.published.at(-1))).toEqual(ids(host.values));
        }
    });

    it("sends a compaction of the harness and its summary also where the array was past half the cap before", async () => {
        const [blocksBefore, count] = [2, (3 * HALF_CAP_BLOCKS) / 4];
        // The newest half cap of that array begins with this message, and so does the tail that the
        // compaction keeps. Behind it each message has its size of before, or half of it, and then
        // the whole array is within half the cap.
        const kept = count - HALF_CAP_BLOCKS / blocksBefore;
        for (const blocks of [blocksBefore, 1]) {
            const host = plainHost(count);
            const { send } = walk([null, null, null]);
            await send({
                ...source(host),
                measure: () => () => ({ blocks: blocksBefore, bytes: 10 }),
            });
            host.values = [
                { id: "compaction", text: "what did we do" },
                { id: "summary", text: "the harness's own summary" },
                ...host.values.slice(kept),
            ];
            for (const prompt of ["next", "one more"]) {
                host.values.push({ id: prompt, text: prompt });
                const sent = await send({
                    ...source(host),
                    measure: () => () => ({ blocks, bytes: 10 }),
                });
                expect(ids(sent.native_messages)).toEqual(ids(host.values));
                expect(ids(host.published.at(-1))).toEqual(ids(host.values));
            }
        }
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
    "hooks/context/history-blocks.ts",
    "hooks/context/invocation-budget.ts",
    "hooks/context/module-transport.ts",
    "hooks/context/module-wire.ts",
    "hooks/context/request-ahead.ts",
    "hooks/context/transform-capture.ts",
    "hooks/context/transform-session-client.ts",
    "hooks/context/transform-stage-logger.ts",
    "hooks/context/window-cap.ts",
    "shared/atomic-file.ts",
    "shared/bedrock.ts",
    "shared/bounded-session-map.ts",
    "shared/capture-queue.ts",
    "shared/context-limit-provenance.ts",
    "shared/data-path.ts",
    "shared/error-message.ts",
    "shared/guarded-read.ts",
    "shared/harness-closure-fit.ts",
    "shared/harness-provider-map.ts",
    "shared/harness.ts",
    "shared/host-client/aws-source.ts",
    "shared/host-client/bytes.ts",
    "shared/host-client/client.ts",
    "shared/host-client/connection-file.ts",
    "shared/host-client/connection.ts",
    "shared/host-client/credential-differences.ts",
    "shared/host-client/credential-fingerprint.ts",
    "shared/host-client/deadline.ts",
    "shared/host-client/errors.ts",
    "shared/host-client/exact-json.ts",
    "shared/host-client/frame-channel.ts",
    "shared/host-client/index.ts",
    "shared/host-client/owner.ts",
    "shared/host-client/protocol.ts",
    "shared/host-client/provider-address-form.ts",
    "shared/host-client/route-answer.ts",
    "shared/host-client/route-handle.ts",
    "shared/host-client/serialized-json-body.ts",
    "shared/host-client/shm-frame-channel.ts",
    "shared/host-client/source-claim.ts",
    "shared/host-client/types.ts",
    "shared/host-lifecycle/bootstrap.ts",
    "shared/host-lifecycle/compatibility.ts",
    "shared/host-lifecycle/contract.ts",
    "shared/host-lifecycle/daemon-reasons.ts",
    "shared/host-lifecycle/index.ts",
    "shared/host-lifecycle/managed-policy.ts",
    "shared/host-lifecycle/native-launcher.ts",
    "shared/host-lifecycle/network-settings.ts",
    "shared/host-lifecycle/owner.ts",
    "shared/host-lifecycle/ownership.ts",
    "shared/host-lifecycle/paths.ts",
    "shared/host-lifecycle/policy.ts",
    "shared/host-lifecycle/starting-environment.ts",
    "shared/host-lifecycle/unconfirmed-daemon.ts",
    "shared/host-release-layout.ts",
    "shared/log-facts.ts",
    "shared/logger.ts",
    "shared/moved-address.ts",
    "shared/network-report.ts",
    "shared/open-files.ts",
    "shared/path-spelling.ts",
    "shared/provider-address.ts",
    "shared/record-type-guard.ts",
    "shared/redaction.ts",
    "shared/regular-file.ts",
    "shared/runner-offer.ts",
    "shared/safe-ancestor.ts",
    "shared/setup-answers.ts",
    "shared/shell-quote.ts",
    "shared/source-health.ts",
    "shared/stable-json.ts",
    "shared/summarizer-failure.ts",
    "shared/with-timeout.ts",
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
