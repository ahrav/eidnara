// Outside seat h379 (explore, fields), prototype: what Pi's capture executor and the shared pump do with an
// extraction answer that was cut behind some of its text.
//
// At the tip the executor holds the text as far as it came and drops it: an answer cut at the output limit is
// `output_limit`, one cut by the time limit or by a broken stream is `provider_unavailable`, each with no text.
// Under `EIDNARA_CAPTURE_KEEP_CUT=1` the word carries that text, and the pump submits it beside the word (`cut`),
// for a daemon that keeps the decisions that closed ahead of the cut. Each test runs the executor over pi-ai's
// Anthropic adapter against a local peer.
import { afterEach, describe, expect, it } from "bun:test";
import net from "node:net";
import { flushMemoryCapture } from "@eidnara/opencode/shared/memory-capture";
import { piMemoryCaptureExecutor } from "./memory-capture-native";

/** An extraction answer cut inside its second decision: one decision closed ahead of the cut. */
const CUT_ANSWER =
    '{"version":1,"decisions":[{"message_id":"m1","memories":[]},{"message_id":"m2","memories":[{"categ';

const http200 =
    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncache-control: no-cache\r\nconnection: close\r\n\r\n";

const data = (event: string, body: unknown) => `event: ${event}\ndata: ${JSON.stringify(body)}\n\n`;

/** The events of an Anthropic stream up to the text `text`, with nothing behind it. */
const opening = (text: string) =>
    data("message_start", {
        type: "message_start",
        message: {
            id: "msg_1",
            type: "message",
            role: "assistant",
            model: "m",
            content: [],
            stop_reason: null,
            stop_sequence: null,
            usage: { input_tokens: 5, output_tokens: 1 },
        },
    }) +
    data("content_block_start", {
        type: "content_block_start",
        index: 0,
        content_block: { type: "text", text: "" },
    }) +
    data("content_block_delta", {
        type: "content_block_delta",
        index: 0,
        delta: { type: "text_delta", text },
    });

/** The events that end such a stream with the stop reason `stop`. */
const closing = (stop: string) =>
    data("content_block_stop", { type: "content_block_stop", index: 0 }) +
    data("message_delta", {
        type: "message_delta",
        delta: { stop_reason: stop, stop_sequence: null },
        usage: { output_tokens: 9 },
    }) +
    data("message_stop", { type: "message_stop" });

const servers: net.Server[] = [];
const sockets: net.Socket[] = [];
const keeps = process.env.EIDNARA_CAPTURE_KEEP_CUT;

afterEach(async () => {
    if (keeps === undefined) delete process.env.EIDNARA_CAPTURE_KEEP_CUT;
    else process.env.EIDNARA_CAPTURE_KEEP_CUT = keeps;
    for (const socket of sockets.splice(0)) socket.destroy();
    await Promise.all(
        servers.splice(0).map((server) => new Promise((resolve) => server.close(resolve))),
    );
});

/** A local peer that reads one whole request and then does what `answer` does with its socket. */
async function peer(answer: (socket: net.Socket) => void): Promise<string> {
    const server = net.createServer((socket) => {
        sockets.push(socket);
        socket.on("error", () => {});
        let request = "";
        let served = false;
        socket.on("data", (chunk) => {
            request += chunk.toString("latin1");
            const head = request.indexOf("\r\n\r\n");
            if (head < 0 || served) return;
            const length = Number(/content-length: (\d+)/i.exec(request)?.[1] ?? 0);
            if (request.length - head - 4 < length) return;
            served = true;
            answer(socket);
        });
    });
    servers.push(server);
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    return `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
}

/** Pi's executor over the Anthropic adapter at `baseUrl`. */
function executorAt(baseUrl: string) {
    const model = {
        id: "m",
        name: "m",
        provider: "anthropic",
        api: "anthropic-messages",
        baseUrl,
        reasoning: false,
        input: ["text"],
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
        contextWindow: 200_000,
        maxTokens: 16_000,
    };
    return piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => model,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
        },
    } as never);
}

/** The word that the executor reports for one call to `baseUrl`, and the text that the word carries. */
async function reported(baseUrl: string, maxDurationMs = 60_000) {
    const call = executorAt(baseUrl)(
        {
            model: "anthropic/m",
            system: "system",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs,
        },
        new AbortController().signal,
    );
    return call.then(
        (output) => ({ code: "output", partial: output.text }),
        (error: { code?: string; partial?: string }) => ({
            code: error.code ?? String(error),
            partial: error.partial,
        }),
    );
}

const atOutputLimit = (socket: net.Socket) =>
    socket.end(http200 + opening(CUT_ANSWER) + closing("max_tokens"));
/** The stream stays open behind its text, so the call's own time limit ends it. */
const heldOpen = (socket: net.Socket) => void socket.write(http200 + opening(CUT_ANSWER));
/** The peer goes away behind its text, with no stop event. */
const broken = (socket: net.Socket) => socket.end(http200 + opening(CUT_ANSWER));

describe("the capture executor at an answer that was cut behind some of its text", () => {
    it("drops the text at the tip, at each of the three cuts", async () => {
        delete process.env.EIDNARA_CAPTURE_KEEP_CUT;
        expect(await reported(await peer(atOutputLimit))).toEqual({
            code: "output_limit",
            partial: undefined,
        });
        expect(await reported(await peer(heldOpen), 1_000)).toEqual({
            code: "provider_unavailable",
            partial: undefined,
        });
        expect(await reported(await peer(broken))).toEqual({
            code: "provider_unavailable",
            partial: undefined,
        });
    });

    it("carries the text with the word for the cut under the switch", async () => {
        process.env.EIDNARA_CAPTURE_KEEP_CUT = "1";
        expect(await reported(await peer(atOutputLimit))).toEqual({
            code: "output_limit",
            partial: CUT_ANSWER,
        });
        expect(await reported(await peer(heldOpen), 1_000)).toEqual({
            code: "provider_unavailable",
            partial: CUT_ANSWER,
        });
        expect(await reported(await peer(broken))).toEqual({
            code: "provider_unavailable",
            partial: CUT_ANSWER,
        });
    });

    it("carries no text where the peer refuses the request", async () => {
        process.env.EIDNARA_CAPTURE_KEEP_CUT = "1";
        const refused = await peer((socket) =>
            socket.end(
                'HTTP/1.1 529 Overloaded\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}',
            ),
        );
        expect(await reported(refused)).toEqual({
            code: "provider_unavailable",
            partial: undefined,
        });
    });
});

/** One drain of the pump over a daemon that leases one piece and answers `told` to its submit. */
async function drained(baseUrl: string, told: string) {
    const sent: Array<Record<string, unknown>> = [];
    const work = {
        state: "work",
        lease: "a".repeat(32),
        model: "anthropic/m",
        system: "Extract facts.",
        prompt: "A fact.",
        max_output_tokens: 8192,
        max_output_bytes: 131072,
        max_duration_ms: 60_000,
    };
    let leased = false;
    const outcome = await flushMemoryCapture(
        {
            call: async ({ body }) => {
                const request = body as Record<string, unknown>;
                sent.push(request);
                if (request.method === "memory.capture.submit") return { state: told };
                if (leased) return { state: "ready" };
                leased = true;
                return work;
            },
        },
        { sessionId: "s", projectRoot: "/project", model: "anthropic/m" },
        executorAt(baseUrl),
    ).then(
        (state) => `ended ${state}`,
        (error: { code?: string }) => `threw ${error.code ?? String(error)}`,
    );
    const methods = sent.map((request) => request.method);
    const submit = sent.find((request) => request.method === "memory.capture.submit");
    return { outcome, methods, submit };
}

describe("the capture pump behind an answer cut at the output limit", () => {
    it("names the cut and ends its drain at the tip", async () => {
        delete process.env.EIDNARA_CAPTURE_KEEP_CUT;
        const { outcome, methods, submit } = await drained(await peer(atOutputLimit), "pending");
        expect(outcome).toBe("threw output_limit");
        expect(methods).toEqual(["memory.capture.next", "memory.capture.submit"]);
        expect(submit).toMatchObject({ lease: "a".repeat(32), error: "output_limit" });
        expect(submit?.output).toBeUndefined();
    });

    it("hands the text back beside the word under the switch, and goes on where the daemon took it", async () => {
        process.env.EIDNARA_CAPTURE_KEEP_CUT = "1";
        const { outcome, methods, submit } = await drained(await peer(atOutputLimit), "processed");
        expect(outcome).toBe("ended ready");
        expect(methods).toEqual([
            "memory.capture.next",
            "memory.capture.submit",
            "memory.capture.next",
        ]);
        expect(submit).toMatchObject({
            lease: "a".repeat(32),
            model: "anthropic/m",
            output: CUT_ANSWER,
            cut: "output_limit",
        });
        expect(submit?.error).toBeUndefined();
    });

    it("ends its drain under the switch where the daemon kept nothing", async () => {
        process.env.EIDNARA_CAPTURE_KEEP_CUT = "1";
        const { outcome, methods } = await drained(await peer(atOutputLimit), "pending");
        expect(outcome).toBe("threw output_limit");
        expect(methods).toEqual(["memory.capture.next", "memory.capture.submit"]);
    });
});

describe("the capture pump at a close that ends a call behind some of its text", () => {
    /** One drain whose caller closes 300 ms behind its start, over a peer that holds its stream open. */
    async function closed() {
        const sent: Array<Record<string, unknown>> = [];
        const caller = new AbortController();
        let leased = false;
        const drain = flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const request = body as Record<string, unknown>;
                    sent.push(request);
                    if (request.method === "memory.capture.submit") return { state: "processed" };
                    if (leased) return { state: "ready" };
                    leased = true;
                    return {
                        state: "work",
                        lease: "a".repeat(32),
                        model: "anthropic/m",
                        system: "Extract facts.",
                        prompt: "A fact.",
                        max_output_tokens: 8192,
                        max_output_bytes: 131072,
                        max_duration_ms: 60_000,
                    };
                },
            },
            { sessionId: "s", projectRoot: "/project", model: "anthropic/m" },
            executorAt(await peer(heldOpen)),
            caller.signal,
        ).then(
            (state) => `ended ${state}`,
            (error: { code?: string }) => `threw ${error.code ?? String(error)}`,
        );
        setTimeout(() => caller.abort(), 300);
        const outcome = await drain;
        return {
            outcome,
            submit: sent.find((request) => request.method === "memory.capture.submit"),
        };
    }

    it("names the call cancelled and drops its text at the tip", async () => {
        delete process.env.EIDNARA_CAPTURE_KEEP_CUT;
        const { outcome, submit } = await closed();
        expect(outcome).toBe("threw cancelled");
        expect(submit).toMatchObject({ lease: "a".repeat(32), error: "cancelled" });
        expect(submit?.output).toBeUndefined();
    });

    it("hands the text back beside `cancelled` under the switch, and ends its drain", async () => {
        process.env.EIDNARA_CAPTURE_KEEP_CUT = "1";
        const { outcome, submit } = await closed();
        expect(outcome).toBe("threw cancelled");
        expect(submit).toMatchObject({
            lease: "a".repeat(32),
            model: "anthropic/m",
            output: CUT_ANSWER,
            cut: "cancelled",
        });
    });
});

describe("the report of a cut call's tokens", () => {
    /** The submit of one drain over `answer`, whose work may take `maxDurationMs`. */
    async function submitOf(answer: (socket: net.Socket) => void, maxDurationMs: number) {
        const sent: Array<Record<string, unknown>> = [];
        let leased = false;
        await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const request = body as Record<string, unknown>;
                    sent.push(request);
                    if (request.method === "memory.capture.submit") return { state: "pending" };
                    if (leased) return { state: "ready" };
                    leased = true;
                    return {
                        state: "work",
                        lease: "a".repeat(32),
                        model: "anthropic/m",
                        system: "Extract facts.",
                        prompt: "A fact.",
                        max_output_tokens: 8192,
                        max_output_bytes: 131072,
                        max_duration_ms: maxDurationMs,
                    };
                },
            },
            { sessionId: "s", projectRoot: "/project", model: "anthropic/m" },
            executorAt(await peer(answer)),
        ).catch(() => {});
        return sent.find((request) => request.method === "memory.capture.submit");
    }

    it("is absent at the tip where the time limit or a broken stream ends the call", async () => {
        delete process.env.EIDNARA_CAPTURE_KEEP_CUT;
        expect((await submitOf(heldOpen, 1_000))?.usage).toBeUndefined();
        expect((await submitOf(broken, 60_000))?.usage).toBeUndefined();
        expect((await submitOf(atOutputLimit, 60_000))?.usage).toEqual({
            input: 5,
            output: 9,
            cache_read: 0,
            cache_write: 0,
        });
    });

    it("holds the counts of the call's opening under the switch, and those of its stop where it has one", async () => {
        process.env.EIDNARA_CAPTURE_KEEP_CUT = "1";
        const opening = { input: 5, output: 1, cache_read: 0, cache_write: 0 };
        expect((await submitOf(heldOpen, 1_000))?.usage).toEqual(opening);
        expect((await submitOf(broken, 60_000))?.usage).toEqual(opening);
        expect((await submitOf(atOutputLimit, 60_000))?.usage).toEqual({
            input: 5,
            output: 9,
            cache_read: 0,
            cache_write: 0,
        });
    });
});
