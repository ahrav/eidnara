/** One budget behind the two gateways of an arm, over requests that the test sends itself. No call leaves the process. */
import { afterAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { TaskBudget } from "./budget";
import { BedrockGateway, type CallRecord, estimateTokens, type Upstream } from "./gateway";

// A gateway keeps the first requests that failed there.
const dir = mkdtempSync(join(tmpdir(), "budget-"));
afterAll(() => rmSync(dir, { recursive: true, force: true }));

const LIMITS = {
    max_model_calls: 9,
    max_tool_calls: 9,
    max_tokens_in: 100_000,
    max_tokens_out: 100_000,
    max_no_progress_iterations: 9,
};
/** A request of the agent, and one of the daemon's own, which comes to the closure gateway. */
const AGENT = { messages: [], toolConfig: { tools: [{ toolSpec: { name: "bash" } }] } };
const DAEMON = { messages: [{ role: "user", content: [{ text: "<new_messages>" }] }] };
const ESTIMATE = estimateTokens(Buffer.byteLength(JSON.stringify(AGENT)));

/** Both gateways of an arm while a task is open under `limits`, and what the model was sent. */
function opened(limits: Partial<typeof LIMITS>, upstream: Upstream, outputTokens?: number) {
    const budget = new TaskBudget({ ...LIMITS, ...limits });
    const sent: { maxTokens?: number }[] = [];
    const records: CallRecord[] = [];
    const gateway = (role: "main" | "closure") => {
        const made = new BedrockGateway({
            ...{ arm: "test", role, workdir: dir, dumpDir: dir, stripTemperature: false },
            outputTokens,
            onCall: (record) => void records.push(record),
            upstream: (command, options) => {
                sent.push({ ...command.input.inferenceConfig });
                return upstream(command, options);
            },
        });
        made.scope = { key: "0:0", turn: null, probe: null, deadlineAt: Infinity, budget };
        return made;
    };
    const gateways = { main: gateway("main"), closure: gateway("closure") };
    /** Sends a request and returns the status and the text that came back. */
    const send = async (to: keyof typeof gateways, body: object, route = "converse") => {
        const back = { status: 0, text: "", type: "" };
        const sink = {
            status: (code: number, headers: Record<string, string>) => {
                back.status = code;
                back.type = headers["x-amzn-errortype"] ?? "";
            },
            write: (chunk: Buffer) => void (back.text += chunk.toString()),
            end: () => undefined,
            signal: new AbortController().signal,
        };
        const received = { path: `/model/x/${route}`, body: Buffer.from(JSON.stringify(body)) };
        const { handle } = gateways[to] as unknown as {
            handle: (r: unknown, s: unknown) => Promise<void>;
        };
        await handle.call(gateways[to], received, sink);
        return back;
    };
    return { budget, sent, send, records, ...gateways };
}

const using =
    (usage: object): Upstream =>
    async () => ({ stopReason: "end_turn", usage });

describe("the budget of a task", () => {
    it("holds the calls of the harness and of the product under one count, and names whose call it refused", async () => {
        const { budget, sent, send } = opened({ max_model_calls: 2 }, using({ inputTokens: 1 }));
        expect((await send("main", AGENT)).status).toBe(200);
        expect((await send("closure", DAEMON)).status).toBe(200);
        expect(budget.spent).toBeUndefined();
        // The product's own call ends the row, and goes out: refused, it would come again in a later task.
        expect((await send("closure", DAEMON)).status).toBe(200);
        expect(budget.spent).toMatchObject({ limit: "max_model_calls", by: "product" });
        // The harness's calls are refused from there on, and the first word stands.
        expect(await send("main", AGENT)).toMatchObject({
            status: 400,
            text: expect.stringContaining("max_model_calls"),
        });
        expect((await send("closure", DAEMON)).status).toBe(200);
        expect(budget.spent).toMatchObject({ limit: "max_model_calls", by: "product" });
        expect(sent.length).toBe(4);
    });

    it("sends and lists the compaction of the harness's that ends a task, at the limit it came with", async () => {
        const limits = { max_model_calls: 1, max_tokens_out: 50 };
        const { budget, records, sent, send } = opened(limits, using({ outputTokens: 60 }));
        const compaction = {
            system: [{ text: "You are a context summarization assistant." }],
            messages: [],
            inferenceConfig: { maxTokens: 900 },
        };
        expect((await send("main", AGENT)).status).toBe(200);
        expect(budget.spent).toMatchObject({ limit: "max_tokens_out", by: "harness" });
        // Refused, it would begin the next prompt of the session, and be a charge of the task behind that.
        expect((await send("main", compaction)).status).toBe(200);
        expect((await send("main", AGENT)).status).toBe(400);
        expect(sent).toEqual([{ maxTokens: 50 }, { maxTokens: 900 }]);
        expect(records.map(({ caller }) => caller)).toEqual(["main", "native_compaction"]);
        const ending = opened({ max_model_calls: 1 }, using({}));
        await ending.send("main", AGENT);
        expect((await ending.send("main", compaction)).status).toBe(200);
        expect(ending.budget.spent).toMatchObject({ limit: "max_model_calls", by: "harness" });
    });

    it("writes no less for the product where little is left, and counts what it wrote", async () => {
        const { budget, sent, send } = opened({ max_tokens_out: 50 }, using({ outputTokens: 60 }));
        const body = { ...DAEMON, inferenceConfig: { maxTokens: 900 } };
        expect((await send("closure", body)).status).toBe(200);
        expect(sent).toEqual([{ maxTokens: 900 }]);
        expect(budget.spent).toMatchObject({ limit: "max_tokens_out", by: "product" });
    });

    it("takes no answer to the daemon for progress of the harness", async () => {
        const call = { toolUse: { toolUseId: "t", name: "bash", input: { command: "ls" } } };
        const asking: Upstream = async ({ input }) => ({
            stopReason: "end_turn",
            output: { message: { content: input.toolConfig?.tools?.length ? [call] : [] } },
            usage: {},
        });
        const { budget, send } = opened({ max_no_progress_iterations: 2 }, asking);
        // The harness names its session beside the agent's own requests, which is no step of the task.
        const title = { system: [{ text: "You are a title generator." }], messages: [] };
        // The daemon sorts statements in a call that no caller's mark names.
        const sorting = {
            messages: [{ role: "user", content: [{ text: "You sort statements." }] }],
        };
        for (const [to, body] of [
            ["main", AGENT],
            ["main", AGENT],
            ["closure", sorting],
            ["main", title],
            ["main", AGENT],
            // Nor does the daemon's own call end a task in which the harness stands still.
            ["closure", sorting],
        ] as const)
            expect((await send(to, body)).status).toBe(200);
        expect((await send("main", AGENT)).status).toBe(400);
        expect(budget.spent).toMatchObject({ limit: "max_no_progress_iterations", by: "harness" });
    });

    it("takes a new call beside an old one for progress, and an answer with none", () => {
        const call = (command: string) => ({ name: "bash", input: { command, in: "here" } });
        const [a, b] = [call("a"), call("b")];
        // The same call, whose members stand in another order.
        const turned = { name: "bash", input: { in: "here", command: "a" } };
        const isOver = (...answers: object[][]) => {
            const budget = new TaskBudget({ ...LIMITS, max_no_progress_iterations: 1 });
            for (const answer of answers) budget.answered(answer as (typeof a)[]);
            return !budget.takes(1, "harness");
        };
        expect([isOver([a], [a]), isOver([a], [turned]), isOver([a, b], [b, a])]).toEqual([
            true,
            true,
            true,
        ]);
        expect([isOver([a], [a, b]), isOver([a], [a], []), isOver([a], [b])]).toEqual([
            false,
            false,
            false,
        ]);
    });

    it("ends at what a usage shows, at a call behind a limit that was used whole, and at the tool past the count of all answers", () => {
        const open = (limits: Partial<typeof LIMITS>) => new TaskBudget({ ...LIMITS, ...limits });
        const took = (budget: TaskBudget, usage: object) =>
            budget.took({ estimated: 4, arrived: 0 }, { ...usage }, false, "harness");
        const read = open({ max_tokens_in: 10 });
        expect(read.takes(4, "harness")).toBe(true);
        took(read, { inputTokens: 11 });
        expect(read.spent).toMatchObject({ limit: "max_tokens_in", by: "harness" });
        const wrote = open({ max_tokens_out: 5 });
        expect(wrote.takes(4, "harness")).toBe(true);
        took(wrote, { outputTokens: 5 });
        expect(wrote.spent).toBeUndefined();
        expect(wrote.takes(4, "product")).toBe(false);
        expect(wrote.spent).toMatchObject({ limit: "max_tokens_out", by: "product" });
        const asked = open({ max_tool_calls: 2 });
        for (const fits of [true, true, false]) {
            asked.takes(1, "harness");
            expect(asked.takesTool("harness")).toBe(fits);
        }
    });

    it("refuses the answer in one piece that asks for a tool past the limit, with what it took", async () => {
        const content = [{ toolUse: { toolUseId: "t", name: "bash", input: {} } }];
        const asking: Upstream = async () => ({
            ...{ stopReason: "tool_use", output: { message: { content } } },
            usage: { inputTokens: 3, outputTokens: 4 },
        });
        const { budget, send, records, main } = opened({ max_tool_calls: 0 }, asking);
        expect(await send("main", AGENT)).toEqual({
            ...{ status: 400, type: "ValidationException" },
            text: '{"message":"the comparison ended this task at its max_tool_calls"}',
        });
        expect(budget.spent).toMatchObject({ limit: "max_tool_calls", by: "harness" });
        expect(records).toMatchObject([{ status: 400, inputTokens: 3, outputTokens: 4 }]);
        expect(main.toolCalls).toEqual([]);
    });

    it("hands on and lists the tools ahead of the one past the limit, and reads the rest for its usage when the harness has gone", async () => {
        const refused = Promise.withResolvers<void>();
        const gone = Promise.withResolvers<void>();
        const tool = (at: number) => [
            {
                contentBlockStart: {
                    contentBlockIndex: at,
                    start: { toolUse: { toolUseId: `t${at}`, name: "bash" } },
                },
            },
            {
                contentBlockDelta: {
                    contentBlockIndex: at,
                    delta: { toolUse: { input: `{"at":${at}}` } },
                },
            },
            { contentBlockStop: { contentBlockIndex: at } },
        ];
        const upstream: Upstream = async () => ({
            stream: (async function* () {
                yield* tool(1);
                yield (tool(2) as object[])[0];
                refused.resolve();
                await gone.promise;
                yield* tool(2).slice(1);
                yield* tool(3);
                yield { messageStop: { stopReason: "tool_use" } };
                yield { metadata: { usage: { inputTokens: 3, outputTokens: 4 } } };
            })(),
        });
        const { send, records, main } = opened({ max_tool_calls: 1 }, upstream);
        const answer = send("main", AGENT, "converse-stream");
        await refused.promise;
        main.abandonCalls();
        gone.resolve();
        const { text } = await answer;
        expect([
            text.includes('{"at":1}'.replaceAll('"', '\\"')),
            text.includes('at\\":2'),
        ]).toEqual([true, false]);
        expect(main.toolCalls).toEqual([{ turn: "0:0", name: "bash", input: { at: 1 } }]);
        expect(records).toMatchObject([{ status: 400, inputTokens: 3, outputTokens: 4 }]);
        expect(records[0]?.error).toContain("max_tool_calls");
    });

    it("keeps a call whose arguments are nested too deep for a key", async () => {
        const input = "[".repeat(200_000) + "]".repeat(200_000);
        const upstream: Upstream = async () => ({
            stream: (async function* () {
                yield {
                    contentBlockStart: {
                        contentBlockIndex: 1,
                        start: { toolUse: { toolUseId: "t", name: "bash" } },
                    },
                };
                yield {
                    contentBlockDelta: { contentBlockIndex: 1, delta: { toolUse: { input } } },
                };
                yield { contentBlockStop: { contentBlockIndex: 1 } };
                yield { messageStop: { stopReason: "tool_use" } };
                yield { metadata: { usage: { inputTokens: 3, outputTokens: 4 } } };
            })(),
        });
        const { send, records, main } = opened({}, upstream);
        await send("main", AGENT, "converse-stream");
        expect(records).toMatchObject([{ status: 200, outputTokens: 4 }]);
        expect(main.toolCalls.map(({ input }) => typeof input)).toEqual(["string"]);
    });

    it("sums what each call read, the cached tokens with it, and refuses the one whose estimate would pass the sum", async () => {
        const usage = { inputTokens: 10, cacheReadInputTokens: 200, cacheWriteInputTokens: 30 };
        // The product's 240 tokens leave room for one estimate, and behind the agent's 240 there is none.
        const most = 240 + 240 + ESTIMATE - 1;
        const { budget, sent, send } = opened({ max_tokens_in: most }, using(usage));
        for (const [to, body] of [
            ["closure", DAEMON],
            ["main", AGENT],
        ] as const)
            expect((await send(to, body)).status).toBe(200);
        expect((await send("main", AGENT)).status).toBe(400);
        expect(budget.spent).toMatchObject({ limit: "max_tokens_in", by: "harness" });
        expect(sent.length).toBe(2);
        // One token more, and the third call is sent.
        const fitting = opened({ max_tokens_in: most + 1 }, using(usage));
        await fitting.send("closure", DAEMON);
        await fitting.send("main", AGENT);
        expect((await fitting.send("main", AGENT)).status).toBe(200);
        expect(fitting.sent.length).toBe(3);
    });

    it("counts by what arrived where a stream ends ahead of its usage, and reads no figure that is no count", async () => {
        // A hundred small pieces of a thought, a text and a tool's input, whose frames take many times what they hold.
        const pieces = [
            { reasoningContent: { text: "word " } },
            { text: "word " },
            { toolUse: { input: "word " } },
            { reasoningContent: { signature: "a mark and no text" } },
        ];
        let usage: object | undefined;
        const upstream: Upstream = async () => ({
            stream: (async function* () {
                for (let piece = 0; piece < 100; piece++)
                    yield { contentBlockDelta: { contentBlockIndex: 0, delta: pieces[piece % 4] } };
                if (usage) yield { metadata: { usage } };
            })(),
        });
        // Three pieces of four, at five bytes each and 2.4 bytes to a token.
        const wrote = 156;
        for (const [given, took] of [
            [undefined, wrote],
            [{ inputTokens: 1 }, wrote],
            [{ inputTokens: 1, outputTokens: -500 }, wrote],
            [{ inputTokens: 1, outputTokens: "9" }, wrote],
            [{ inputTokens: 1, outputTokens: 0 }, 0],
            [{ inputTokens: 1, outputTokens: 7 }, 7],
        ] as const) {
            usage = given;
            const { send, sent } = opened({ max_tokens_out: 1_000 }, upstream);
            await send("main", AGENT, "converse-stream");
            await send("main", AGENT, "converse-stream");
            expect(sent[1], JSON.stringify(given)).toEqual({ maxTokens: 1_000 - took });
        }
        // A call that failed ahead of an answer wrote nothing.
        const failing = opened({ max_tokens_out: 1_000 }, async () => {
            throw new Error("an invented end");
        });
        await failing.send("main", AGENT, "converse-stream");
        await failing.send("main", AGENT, "converse-stream");
        expect(failing.sent[1]).toEqual({ maxTokens: 1_000 });
    });

    it("states no limit for a request that states none until less is left than the model writes", async () => {
        const { sent, send } = opened({ max_tokens_out: 130 }, using({ outputTokens: 20 }), 100);
        for (let call = 0; call < 3; call++) await send("main", AGENT);
        // 130 and 110 are left, and then 90.
        expect(sent).toEqual([{}, {}, { maxTokens: 90 }]);
    });

    it("counts a call that is still open by its estimate, and one whose usage never came", async () => {
        let end: (error?: Error) => void = () => undefined;
        const upstream: Upstream = () =>
            new Promise((_, reject) => {
                end = () => reject(new Error("an invented end"));
            });
        const { budget, send } = opened({ max_tokens_in: 2 * ESTIMATE - 1 }, upstream);
        const first = send("main", AGENT);
        expect((await send("main", AGENT)).status).toBe(400);
        expect(budget.spent?.limit).toBe("max_tokens_in");
        end();
        await first;
        const other = opened({ max_tokens_in: 2 * ESTIMATE - 1 }, async () => {
            throw new Error("an invented end");
        });
        await other.send("main", AGENT);
        await other.send("main", AGENT);
        expect(other.budget.spent?.limit).toBe("max_tokens_in");
        expect(other.sent.length).toBe(1);
    });

    it("lets a call write what is left and no more, and ends at an answer that was cut there", async () => {
        let stopReason = "end_turn";
        let outputTokens = 60;
        const upstream: Upstream = async () => ({ stopReason, usage: { outputTokens } });
        const { budget, sent, send } = opened({ max_tokens_out: 100 }, upstream);
        const asked = { ...AGENT, inferenceConfig: { maxTokens: 80 } };
        await send("main", asked);
        stopReason = "max_tokens";
        // An answer that is cut at the request's own limit has passed nothing.
        const own = opened({ max_tokens_out: 100 }, upstream);
        await own.send("main", asked);
        expect(own.budget.spent).toBeUndefined();
        // It writes all of the 40 that are left and no more, so the cut alone says that it would have passed them.
        outputTokens = 40;
        await send("main", asked);
        expect(sent).toEqual([{ maxTokens: 80 }, { maxTokens: 40 }]);
        expect(budget.spent).toMatchObject({ limit: "max_tokens_out", by: "harness" });
    });
});
