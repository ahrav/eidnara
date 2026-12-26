// What Pi's assistant message names as the model of its answer where the provider's own answer
// names another id than the request did.
//
// The host's Pi backend carries `responseModel`, and where that is absent `model`, to the daemon
// as the answering model (`answer_events`, `crates/host-runtime/src/model_execution/pi.rs`), and
// the memory reviewer releases an answer only where that id equals the model of the configured
// `provider/model` (`HostExecution::answered_by_requested`,
// `crates/daemon/src/memory_reviewer/host_execution.rs`); any other answer closes review for the
// rest of the daemon's process. This test runs pi-ai's own `anthropic-messages` provider, at the
// version the plugin pins, against a local peer that answers a request for the alias
// `claude-haiku-4-5` (the CLI's own example of a model id) as a provider answers it that resolves
// an alias to a snapshot: with the snapshot's id in `message.model`.
//
// Written by the outside seat h135 (`outside-attack-faults`).
import { afterEach, describe, expect, it } from "bun:test";
import net from "node:net";
import { streamSimple } from "@earendil-works/pi-ai/compat";

const REQUESTED = "claude-haiku-4-5";
const SNAPSHOT = "claude-haiku-4-5-20251001";

/** The events of one Anthropic stream whose `message_start` names `model` and that answers `text`. */
function events(model: string, text: string): string {
    const data = (event: string, body: unknown) =>
        `event: ${event}\ndata: ${JSON.stringify(body)}\n\n`;
    return [
        data("message_start", {
            type: "message_start",
            message: {
                id: "msg_1",
                type: "message",
                role: "assistant",
                model,
                content: [],
                stop_reason: null,
                stop_sequence: null,
                usage: { input_tokens: 5, output_tokens: 1 },
            },
        }),
        data("content_block_start", {
            type: "content_block_start",
            index: 0,
            content_block: { type: "text", text: "" },
        }),
        data("content_block_delta", {
            type: "content_block_delta",
            index: 0,
            delta: { type: "text_delta", text },
        }),
        data("content_block_stop", { type: "content_block_stop", index: 0 }),
        data("message_delta", {
            type: "message_delta",
            delta: { stop_reason: "end_turn", stop_sequence: null },
            usage: { output_tokens: 9 },
        }),
        data("message_stop", { type: "message_stop" }),
    ].join("");
}

const servers: net.Server[] = [];
afterEach(async () => {
    await Promise.all(
        servers.splice(0).map((server) => new Promise((resolve) => server.close(resolve))),
    );
});

/** A local peer that reads one request and answers it with a stream that names `model`; it keeps the request's body. */
async function peer(model: string, seen: { body?: string }): Promise<string> {
    const server = net.createServer((socket) => {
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
            seen.body = request.slice(head + 4);
            socket.end(
                `HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncache-control: no-cache\r\nconnection: close\r\n\r\n${events(model, "an answer")}`,
            );
        });
    });
    servers.push(server);
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    return `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
}

/** The assistant message pi-ai builds for one request of `REQUESTED` at a peer that names `answers`. */
async function answered(answers: string) {
    const seen: { body?: string } = {};
    const baseUrl = await peer(answers, seen);
    const model = {
        id: REQUESTED,
        name: REQUESTED,
        provider: "anthropic",
        api: "anthropic-messages",
        baseUrl,
        reasoning: false,
        input: ["text"],
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
        contextWindow: 200_000,
        maxTokens: 16_000,
    };
    const stream = streamSimple(
        model as never,
        {
            systemPrompt: "system",
            messages: [{ role: "user", content: "a question", timestamp: Date.now() }],
            tools: [],
        },
        { apiKey: "k", maxTokens: 64, maxRetries: 0 } as never,
    );
    for await (const _event of stream) {
        // The stream is read to its end.
    }
    const message = await stream.result();
    const requested = JSON.parse(seen.body ?? "{}").model;
    return { requested, model: message.model, responseModel: message.responseModel };
}

describe("the model id of a Pi answer", () => {
    it("is the requested id where the provider's answer names that id", async () => {
        const message = await answered(REQUESTED);
        console.log("ANSWERING same id:", JSON.stringify(message));
        expect(message).toEqual({
            requested: REQUESTED,
            model: REQUESTED,
            responseModel: undefined,
        });
    });

    // The host names an answer by `responseModel` first, so an answer of the requested model under
    // its snapshot's id reaches the reviewer as an answer of another model.
    it("carries the provider's other id in responseModel where the provider answers an alias under its snapshot's id", async () => {
        const message = await answered(SNAPSHOT);
        console.log("ANSWERING snapshot id:", JSON.stringify(message));
        expect(message).toEqual({
            requested: REQUESTED,
            model: REQUESTED,
            responseModel: SNAPSHOT,
        });
    });
});
