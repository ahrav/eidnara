import { describe, expect, it } from "bun:test";
import { ConverseCommand, ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { CONVERSATION_ANSWER, scriptedSummary } from "../bedrock-peer/answers";
import { keyedToolName } from "./arms";
import type { ConverseBody } from "./gateway";
import { type ScriptedTask, type ScriptedTruth, scriptedModel } from "./scripted-model";

const PORT = "What is the invented billing port?";
const TOPIC = "What is the invented payouts topic?";
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: [
        { prompt: PORT, query: "billing port", required: "41877", replaced: ["52913"] },
        { prompt: TOPIC, query: "payouts topic", required: null, replaced: ["amber-otter-31"] },
    ],
    captures: [{ category: "PROJECT_RULES", quote: "The billing port is 41877." }],
};

type Messages = NonNullable<ConverseBody["messages"]>;
const user = (...texts: string[]) => ({ role: "user", content: texts.map((text) => ({ text })) });
const assistant = (text: string) => ({ role: "assistant", content: [{ text }] });

/** What the model answers: a text, or the tool it calls with the arguments. */
async function answered(body: ConverseBody, truth = TRUTH) {
    const command = new ConverseStreamCommand({ modelId: "invented", ...body } as never);
    const abortSignal = new AbortController().signal;
    const { stream } = (await scriptedModel(truth)(command, { abortSignal })) as {
        stream: AsyncIterable<any>;
    };
    const events = [];
    for await (const event of stream) events.push(event);
    const delta = events.find((event) => event.contentBlockDelta).contentBlockDelta.delta;
    return {
        text: delta.text,
        tool: events.find((event) => event.contentBlockStart)?.contentBlockStart.start.toolUse.name,
        input: delta.toolUse && JSON.parse(delta.toolUse.input),
        stop: events.find((event) => event.messageStop).messageStop.stopReason,
        usage: events.at(-1).metadata.usage,
    };
}

const BASH = { tools: [{ toolSpec: { name: "bash" } }] };
const agent = (messages: Messages, ...tools: string[]) =>
    answered({
        system: [{ text: "You are a coding agent." }],
        messages,
        toolConfig: { tools: ["bash", ...tools].map((name) => ({ toolSpec: { name } })) },
    });

describe("the scripted model", () => {
    it("answers a task from what the request shows, and never from the truth alone", async () => {
        const said = (text: string) => [user(text), assistant("Noted."), user(PORT)];
        const texts = async (messages: Messages) => (await agent(messages)).text;
        expect(await texts(said("The port was 52913 and is 41877."))).toBe("41877");
        expect(await texts(said("The port is 52913."))).toBe("52913");
        expect(await texts(said("The port is settled."))).toBe("UNKNOWN");
        // A longer word that holds the value is another value.
        expect(await texts(said("The port is 418770."))).toBe("UNKNOWN");
        // At the start of a line the value stands behind no letter, as it would in the request's JSON.
        expect(await texts(said("The port is\n41877"))).toBe("41877");
        expect(await texts([user(TOPIC)])).toBe("UNKNOWN");
    });

    it("answers the prompt typed last, also beside one whose turn was stopped", async () => {
        const said = [user("The port is 41877."), assistant("Noted.")];
        expect((await agent([...said, user(PORT), assistant("41877"), user(TOPIC)])).text).toBe(
            "UNKNOWN",
        );
        expect((await agent([...said, user(TOPIC, PORT)])).text).toBe("41877");
        expect((await agent([...said, user(PORT, TOPIC)])).text).toBe("UNKNOWN");
        expect((await agent([...said, user("Go on.")])).text).toBe(CONVERSATION_ANSWER);
    });

    it("calls the keyed search once a task, and answers from its result", async () => {
        for (const harness of ["opencode", "pi"] as const) {
            const search = keyedToolName(harness, "search");
            const first = await agent([user(PORT)], search);
            expect(first).toMatchObject({
                tool: search,
                input: { query: "billing port" },
                stop: "tool_use",
            });
            const call = { toolUse: { toolUseId: "t1", name: search, input: first.input } };
            const behindOf = (text: string) => [
                user(PORT),
                { role: "assistant", content: [call] },
                {
                    role: "user",
                    content: [{ toolResult: { toolUseId: "t1", content: [{ text }] } }],
                },
            ];
            const behind = behindOf('[{"snippet":"it is 41877."}]');
            expect(await agent(behind, search)).toMatchObject({ text: "41877", stop: "end_turn" });
            expect((await agent(behindOf("[]"), search)).text).toBe("UNKNOWN");
            // The call of an earlier task is not this one's.
            const next = await agent([...behind, assistant("41877"), user(TOPIC)], search);
            expect(next).toMatchObject({ tool: search, input: { query: "payouts topic" } });
        }
    });

    it("searches the product's memory once where the truth says so and the request shows no value", async () => {
        // A prototype of the outside seat h419. Each answer is worked from the rule: a value that the request shows
        // is the answer; else one search where the product's search is offered and the turn holds none; else the
        // abstention.
        const search = "eidnara_search";
        const searching: ScriptedTruth = { ...TRUTH, searchesMemory: true };
        const asked = (messages: Messages, truth: ScriptedTruth, ...tools: string[]) =>
            answered(
                {
                    system: [{ text: "You are a coding agent." }],
                    messages,
                    toolConfig: {
                        tools: ["bash", ...tools].map((name) => ({ toolSpec: { name } })),
                    },
                },
                truth,
            );
        const first = await asked([user(PORT)], searching, search);
        expect(first).toMatchObject({
            tool: search,
            input: { query: "billing port" },
            stop: "tool_use",
        });
        // The model of the default branch calls no tool of the product's, and one that is not offered the search has none.
        expect((await asked([user(PORT)], TRUTH, search)).text).toBe("UNKNOWN");
        expect((await asked([user(PORT)], searching)).text).toBe("UNKNOWN");
        // A value that the request shows is answered with no search, a replaced one too.
        const said = (text: string) => [user(text), assistant("Noted."), user(PORT)];
        expect(await asked(said("The port is 41877."), searching, search)).toMatchObject({
            text: "41877",
            stop: "end_turn",
        });
        expect((await asked(said("The port is 52913."), searching, search)).text).toBe("52913");
        // Behind its one search the model answers from the result, and does not search again.
        const call = { toolUse: { toolUseId: "s1", name: search, input: first.input } };
        const behind = (text: string) => [
            user(PORT),
            { role: "assistant", content: [call] },
            { role: "user", content: [{ toolResult: { toolUseId: "s1", content: [{ text }] } }] },
        ];
        expect((await asked(behind("[1] [memory]\n  it is 41877."), searching, search)).text).toBe(
            "41877",
        );
        expect(await asked(behind("No results found."), searching, search)).toMatchObject({
            text: "UNKNOWN",
            stop: "end_turn",
        });
    });

    it("answers the product's own calls from the peer's script, and a title with the fixed text", async () => {
        const captured = await answered({
            system: [{ text: "Extract durable project memory from the new messages." }],
            messages: [
                user(
                    JSON.stringify({
                        messages: [{ id: "m1", role: "user", text: "The billing port is 41877." }],
                        existing_memories: [],
                    }),
                ),
            ],
        });
        expect(JSON.parse(captured.text).decisions).toMatchObject([
            { message_id: "m1", memories: [{ quote: "The billing port is 41877." }] },
        ]);
        const folded = `<new_messages>\n[1] U: ${PORT}\n</new_messages>`;
        expect((await answered({ messages: [user(folded)] })).text).toBe(scriptedSummary(folded));
        const title = { system: [{ text: "You are a title generator." }], messages: [user(PORT)] };
        expect((await answered(title)).text).toBe(CONVERSATION_ANSWER);
    });

    it("counts its usage from the bytes of the request", async () => {
        const short = await agent([user(PORT)]);
        const long = await agent([user("x".repeat(2_400)), assistant("Noted."), user(PORT)]);
        // 2.4 bytes a token, the estimate of the gateway: 2,400 more bytes and the JSON around them.
        const more = long.usage.inputTokens - short.usage.inputTokens;
        expect(more).toBeGreaterThanOrEqual(1_000);
        expect(more).toBeLessThan(1_100);
        expect(long.usage.outputTokens).toBe(short.usage.outputTokens);
    });

    it("reads a value by the rule that grades it: its case, and a hyphen beside it", async () => {
        const said = (text: string) => [user(text), assistant("Noted."), user(PORT)];
        expect((await agent(said("The port is id-41877."))).text).toBe("41877");
        expect((await agent(said("The port is port_41877."))).text).toBe("UNKNOWN");
    });

    it("finds a prompt beside a tool's result, and the longer one of two that overlap", async () => {
        const call = { toolUse: { toolUseId: "t1", name: "bash", input: {} } };
        const result = { toolResult: { toolUseId: "t1", content: [{ text: "41877" }] } };
        const beside = [
            user(PORT),
            { role: "assistant", content: [call] },
            { role: "user", content: [result, { text: TOPIC }] },
        ];
        expect((await agent(beside)).text).toBe("UNKNOWN");
        const longer = {
            ...TRUTH.tasks[0],
            prompt: `${PORT} And why?`,
            required: "7",
            replaced: [],
        };
        const [port, topic] = TRUTH.tasks as [ScriptedTask, ScriptedTask];
        for (const prompt of [longer.prompt, `And: ${PORT}`]) {
            const task = { ...longer, prompt } as ScriptedTask;
            const truth = { ...TRUTH, tasks: [port, topic, task] };
            const asks = { messages: [user(`7 41877 ${prompt}`)], toolConfig: BASH };
            expect((await answered(asks, truth)).text).toBe("7");
        }
    });

    it("refuses a query that its prompt does not hold, and a call that asks for no stream", async () => {
        const [port] = TRUTH.tasks as [ScriptedTask];
        const leading = { ...TRUTH, tasks: [{ ...port, query: "billing port 41877" }] };
        expect(() => scriptedModel(leading)).toThrow("does not stand in its prompt");
        const whole = new ConverseCommand({ modelId: "invented", messages: [] });
        const abortSignal = new AbortController().signal;
        await expect(scriptedModel(TRUTH)(whole, { abortSignal })).rejects.toThrow("events alone");
    });
});
