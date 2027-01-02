/** A harness that speaks `anthropic-messages` at the door of an arm's gateway. Each form is written out by hand. */
import { describe, expect, it, spyOn } from "bun:test";
import { tmpdir } from "node:os";
import { textEvents, toolUseEvents } from "../bedrock-peer/eventstream";
import { type ArmTurn, BedrockGateway, type CallRecord, type Upstream } from "./gateway";

const KEPT = { cache_control: { type: "ephemeral" } };
const tool = (name: string, properties: object = {}) => ({
    name,
    description: `The tool ${name}.`,
    input_schema: { type: "object", properties },
});
const ASKED = {
    model: "invented.model/v1",
    max_tokens: 900,
    temperature: 1,
    top_p: 0.5,
    stop_sequences: ["END"],
    tool_choice: { type: "tool", name: "Read" },
    stream: true,
    thinking: { type: "adaptive" },
    metadata: { user_id: "invented" },
    system: [{ type: "text", text: "You are an invented agent.", ...KEPT }],
    tools: [tool("Bash", { command: {} }), { ...tool("Read", { file_path: {} }), ...KEPT }],
    messages: [
        { role: "user", content: "Look at a.txt." },
        { role: "system", content: "# An invented environment" },
        {
            role: "assistant",
            content: [
                { type: "text", text: "I look." },
                { type: "tool_use", id: "t1", name: "Read", input: { file_path: "/w/a.txt" } },
            ],
        },
        {
            role: "user",
            content: [
                { type: "tool_result", tool_use_id: "t1", content: "no such file", is_error: true },
                { type: "text", text: "Go on.", ...KEPT },
            ],
        },
    ],
};
const POINT = { cachePoint: { type: "default" } };
const spec = (name: string, properties: object) => ({
    toolSpec: {
        name,
        description: `The tool ${name}.`,
        inputSchema: { json: { type: "object", properties } },
    },
});

/** What the harness is answered at the door of a gateway whose model is `upstream`, and what the gateway recorded. */
async function answered(
    body: object,
    upstream: Upstream,
    given: { turn?: ArmTurn; windowTokens?: number; path?: string } = {},
) {
    const records: CallRecord[] = [];
    const sent: unknown[] = [];
    const gateway = new BedrockGateway({
        ...{ arm: "test", role: "main", workdir: "/w", dumpDir: tmpdir(), stripTemperature: false },
        windowTokens: given.windowTokens,
        onCall: (record) => records.push(record),
        upstream: (command, options) => {
            sent.push(command.input);
            return upstream(command, options);
        },
    });
    const { turn = null } = given;
    gateway.scope = { key: "0:0", turn, probe: null, deadlineAt: Number.POSITIVE_INFINITY };
    await gateway.start();
    try {
        const response = await fetch(
            `${gateway.http1Url}${given.path ?? "/v1/messages"}?beta=true`,
            {
                method: "POST",
                body: JSON.stringify(body),
            },
        );
        const text = await response.text();
        const events = text.split("\n\n").flatMap((event) => {
            const [name, data] = /^event: (.*)\ndata: (.*)$/.exec(event)?.slice(1) ?? [];
            return data ? [[name, JSON.parse(data)]] : [];
        });
        return { status: response.status, text, events, records, sent };
    } finally {
        await gateway.stop();
    }
}
const USAGE = {
    inputTokens: 7,
    outputTokens: 3,
    cacheReadInputTokens: 20,
    cacheWriteInputTokens: 11,
};
const saying = (events: [string, unknown][]): Upstream => {
    const stream = async function* () {
        for (const [type, member] of events) yield { [type]: member };
        yield { metadata: { usage: USAGE } };
    };
    return async () => ({ stream: stream() });
};

describe("a request in the form of anthropic-messages", () => {
    it("reaches the model in the form of Converse, and its answer comes back in the harness's own", async () => {
        const { status, events, records, sent } = await answered(
            ASKED,
            saying(textEvents("Done.")),
        );
        expect(sent).toEqual([
            {
                modelId: "invented.model/v1",
                system: [{ text: "You are an invented agent." }, POINT],
                inferenceConfig: {
                    maxTokens: 900,
                    temperature: 1,
                    topP: 0.5,
                    stopSequences: ["END"],
                },
                toolConfig: {
                    tools: [spec("Bash", { command: {} }), spec("Read", { file_path: {} }), POINT],
                    toolChoice: { tool: { name: "Read" } },
                },
                messages: [
                    {
                        role: "user",
                        content: [
                            { text: "Look at a.txt." },
                            { text: "# An invented environment" },
                        ],
                    },
                    {
                        role: "assistant",
                        content: [
                            { text: "I look." },
                            {
                                toolUse: {
                                    toolUseId: "t1",
                                    name: "Read",
                                    input: { file_path: "/w/a.txt" },
                                },
                            },
                        ],
                    },
                    {
                        role: "user",
                        content: [
                            {
                                toolResult: {
                                    toolUseId: "t1",
                                    content: [{ text: "no such file" }],
                                    status: "error",
                                },
                            },
                            { text: "Go on." },
                            POINT,
                        ],
                    },
                ],
            },
        ]);
        expect(status).toBe(200);
        expect(events.map(([name]) => name)).toEqual([
            "message_start",
            "content_block_start",
            "content_block_delta",
            "content_block_stop",
            "message_delta",
            "message_stop",
        ]);
        expect(events[1]?.[1].content_block).toEqual({ type: "text", text: "" });
        expect(events[2]?.[1]).toMatchObject({
            index: 0,
            delta: { type: "text_delta", text: "Done." },
        });
        expect(events[4]?.[1]).toMatchObject({
            delta: { stop_reason: "end_turn" },
            usage: {
                input_tokens: 7,
                output_tokens: 3,
                cache_read_input_tokens: 20,
                cache_creation_input_tokens: 11,
            },
        });
        // The harness writes its shell's name with a capital, and is the agent all the same.
        expect(records).toMatchObject([{ caller: "main", status: 200, inputTokens: 7 }]);
    });

    it("hands on a tool call that the model asks for", async () => {
        const asking = saying(toolUseEvents("t9", "Bash", { command: "ls" }));
        const { events } = await answered(ASKED, asking);
        expect(events[1]?.[1].content_block).toEqual({
            type: "tool_use",
            id: "t9",
            name: "Bash",
            input: {},
        });
        expect(events[2]?.[1].delta).toEqual({
            type: "input_json_delta",
            partial_json: '{"command":"ls"}',
        });
        expect(events[4]?.[1].delta.stop_reason).toBe("tool_use");
    });

    it("is answered from the script of a turn of history, with a call of the arm's own ahead of its last step", async () => {
        const never: Upstream = async () => {
            throw new Error("a turn of history asked the model");
        };
        const turn: ArmTurn = {
            ...{ index: 0, kind: "filler", user: "Look at a.txt.", factIds: [] },
            steps: [
                { kind: "tool", tool: "read", path: "a.txt" },
                { kind: "text", text: "It is short." },
            ],
            own: [{ kind: "own", tool: "mcp__invented__keep", input: { text: "kept" } }],
        };
        const tools = [...ASKED.tools, tool("mcp__invented__keep")];
        const [prompt] = ASKED.messages;
        const unknown = '{"outcome":"unavailable"}';
        /** What the agent does in its turn where its calls are answered so, one after another. */
        const livedWith = async (...results: string[]) => {
            const messages: object[] = [prompt as object];
            const asked: unknown[] = [];
            for (const [id, result] of ["", ...results].entries()) {
                if (id > 0) {
                    const { content } = messages.at(-1) as { content: object[] };
                    Object.assign(content[0] as object, {
                        content: [{ type: "text", text: result }],
                    });
                }
                const { events } = await answered({ ...ASKED, tools, messages }, never, { turn });
                const { content_block: block } = events[1]?.[1] ?? {};
                const said = events[2]?.[1].delta;
                asked.push(
                    block.type === "text" ? said.text : [block.name, JSON.parse(said.partial_json)],
                );
                const use = { type: "tool_use", id: `${id}`, name: block.name, input: {} };
                messages.push({ role: "assistant", content: [use] });
                messages.push({
                    role: "user",
                    content: [{ type: "tool_result", tool_use_id: `${id}` }],
                });
            }
            return asked;
        };
        const read = ["Read", { file_path: "/w/a.txt" }];
        const keep = ["mcp__invented__keep", { text: "kept" }];
        expect(await livedWith("", "")).toEqual([read, keep, "It is short."]);
        // A write whose outcome is unknown is sent again as it was, and not for ever.
        const pause = spyOn(Bun, "sleep").mockImplementation(async () => {});
        expect(await livedWith("", unknown, "")).toEqual([read, keep, keep, "It is short."]);
        // It waits ahead of the one that it sends again, and of no other.
        expect(pause.mock.calls).toEqual([[1_000]]);
        expect(await livedWith("", ...Array(6).fill(unknown))).toEqual([
            read,
            ...Array(6).fill(keep),
            "It is short.",
        ]);
        pause.mockRestore();
        // The word in an answer to another tool is none of it.
        expect(await livedWith(unknown, "")).toEqual([read, keep, "It is short."]);
    });

    it("is the harness's own compaction where it orders a summary behind the session, whatever tools it offers", async () => {
        const order =
            "CRITICAL: Respond with TEXT ONLY. Do NOT call any tools.\n\n- An invented rule.";
        const messages = [...ASKED.messages.slice(0, 1), { role: "user", content: order }];
        const steps = [{ kind: "text" as const, text: "The script's own." }];
        const turn: ArmTurn = {
            ...{ index: 0, kind: "filler", user: "Look at a.txt.", factIds: [], steps },
        };
        const asked = { ...ASKED, messages };
        const { events, records } = await answered(asked, saying(textEvents("A summary.")), {
            turn,
        });
        // The script answers the agent alone: a harness keeps what it gets here as the history of its session.
        expect(events[2]?.[1].delta.text).toBe("A summary.");
        expect(records).toMatchObject([{ caller: "native_compaction" }]);
    });

    it("answers a short message of the history from the script, whatever the harness says behind it", async () => {
        const environment = `# An invented environment\n${"A token stands here. ".repeat(400)}`;
        const behind = [{ role: "system", content: environment }];
        const steps = [{ kind: "text" as const, text: "The script's own." }];
        const turn = { ...{ index: 0, kind: "filler" as const, user: "ok", factIds: [] }, steps };
        // In a message of its own, and in one with the prompt.
        const text = (of: string) => ({ type: "text", text: of });
        const joined = { role: "user", content: [text("ok"), text(environment)] };
        const { records: own } = await answered({ ...ASKED, messages: [joined] }, saying([]), {
            turn,
        });
        expect(own).toMatchObject([{ caller: "main_scripted" }]);
        // Behind a tool's result of the turn its text is no new prompt, and the turn goes on with its next step.
        const called = { type: "tool_use", id: "t1", name: "Bash", input: { command: "ls" } };
        const listed = { type: "tool_result", tool_use_id: "t1", content: "a.txt" };
        const ls = {
            kind: "tool" as const,
            tool: "bash" as const,
            command: "ls",
            description: "Lists.",
        };
        const going = [
            { role: "user", content: "ok" },
            { role: "assistant", content: [called] },
            { role: "user", content: [listed, text("A token stands here.")] },
        ];
        const two = { turn: { ...turn, steps: [ls, ...steps] } };
        const { events: last } = await answered({ ...ASKED, messages: going }, saying([]), two);
        expect(last[2]?.[1].delta.text).toBe("The script's own.");
        const messages = [{ role: "user", content: "ok" }, ...behind];
        const { events, records } = await answered({ ...ASKED, messages }, saying([]), { turn });
        expect(events[2]?.[1].delta.text).toBe("The script's own.");
        expect(records).toMatchObject([{ caller: "main_scripted" }]);
    });

    it("tells the harness of a cut answer, and opens a text once however many pieces it comes in", async () => {
        const [start, , stop] = textEvents("");
        const piece = (text: string) =>
            ["contentBlockDelta", { contentBlockIndex: 0, delta: { text } }] as const;
        const cut = ["messageStop", { stopReason: "max_tokens" }] as const;
        const given = [start, piece("One "), piece("two"), stop, cut] as [string, unknown][];
        const { events } = await answered(ASKED, saying(given));
        const types = events.map(([type]) => type);
        expect(types.filter((type) => type === "content_block_start").length).toBe(1);
        expect(events.at(-2)?.[1].delta.stop_reason).toBe("max_tokens");
    });

    it("says of a tool's result that it failed only where the harness does", async () => {
        const result = { type: "tool_result", tool_use_id: "t1", content: "It is short." };
        const [prompt, , call] = ASKED.messages;
        const messages = [prompt, call, { role: "user", content: [result] }];
        const { sent } = await answered({ ...ASKED, messages }, saying(textEvents("Done.")));
        const { messages: made } = sent[0] as { messages: { content: object[] }[] };
        expect(made.at(-1)?.content).toMatchObject([{ toolResult: { status: "success" } }]);
    });

    it("keeps each block of an answer with more than one at its place", async () => {
        const second = toolUseEvents("t", "Bash", { command: "ls" }).map(([type, member]) =>
            type.startsWith("contentBlock")
                ? ([type, { ...(member as object), contentBlockIndex: 1 }] as const)
                : ([type, member] as const),
        );
        const isBlock = ([type]: readonly [string, unknown]) => type.startsWith("contentBlock");
        const [opening, ...rest] = second;
        const both = [opening, ...textEvents("I look.").filter(isBlock), ...rest];
        const { events } = await answered(ASKED, saying(both as [string, unknown][]));
        const blocks = events.filter(([type]) => type.startsWith("content_block"));
        expect(blocks.map(([type, { index }]) => [type, index])).toEqual([
            ["content_block_start", 0],
            ["content_block_delta", 0],
            ["content_block_stop", 0],
            ["content_block_start", 1],
            ["content_block_delta", 1],
            ["content_block_stop", 1],
        ]);
    });

    it("is refused where it asks for a count of tokens, which is no call of a model", async () => {
        const never: Upstream = async () => {
            throw new Error("a count asked the model");
        };
        const path = "/v1/messages/count_tokens";
        const { status, text, records } = await answered(ASKED, never, { path });
        expect([status, JSON.parse(text)]).toEqual([
            404,
            {
                type: "error",
                error: { type: "invalid_request_error", message: "the gateway counts no tokens" },
            },
        ]);
        expect(records).toEqual([]);
    });

    it("is refused in the harness's own form, and recorded with the reason", async () => {
        const model = saying(textEvents("Done."));
        const image = [{ role: "user", content: [{ type: "image", source: {} }] }];
        const server = { type: "invented_server_tool", name: "invented" };
        for (const [body, windowTokens, status, named] of [
            [
                { ...ASKED, tools: [server] },
                undefined,
                404,
                "no place for a tool invented_server_tool",
            ],
            [
                { ...ASKED, tool_choice: { type: "none" } },
                undefined,
                404,
                "no place for a choice none",
            ],
            [{ ...ASKED, messages: image }, undefined, 404, "no place for a block image"],
            [{ ...ASKED, stream: false }, undefined, 404, "in a stream alone"],
            [ASKED, 10, 400, "prompt is too long"],
        ] as const) {
            const refused = await answered(body, model, { windowTokens });
            expect(refused.status).toBe(status);
            expect(JSON.parse(refused.text)).toEqual({
                type: "error",
                error: { type: "invalid_request_error", message: expect.stringContaining(named) },
            });
            expect(refused.records[0]?.error).toContain(named);
            expect(refused.sent).toEqual([]);
        }
        // A harness asks again behind a busy provider, and not behind a request that it refused.
        for (const [exception, type] of [
            ["validationException", "invalid_request_error"],
            ["throttlingException", "rate_limit_error"],
            ["internalServerException", "api_error"],
        ] as const) {
            const message = "an invented end";
            const { events } = await answered(ASKED, saying([[exception, { message }]]));
            expect(events[0]).toEqual(["error", { type: "error", error: { type, message } }]);
        }
    });
});
