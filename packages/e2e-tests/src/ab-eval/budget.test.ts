/** One budget behind the two gateways of an arm, over requests that the test sends itself. No call leaves the process. */
import { describe, expect, it } from "bun:test";
import { tmpdir } from "node:os";
import { TaskBudget } from "./budget";
import { BedrockGateway, estimateTokens, type Upstream } from "./gateway";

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
/** What the user typed in the open task, behind one whose budget held messages back, and a read for memory. */
const PROMPT = "The open prompt.";
const capture = (text: string) => ({
    system: [{ text: "Extract durable project memory." }],
    messages: [
        { role: "user", content: [{ text: JSON.stringify({ text, existing_memories: [] }) }] },
    ],
});
const ESTIMATE = estimateTokens(Buffer.byteLength(JSON.stringify(AGENT)));

/** Both gateways of an arm while a task is open under `limits`, and what the model was sent. */
function opened(limits: Partial<typeof LIMITS>, upstream: Upstream) {
    const budget = new TaskBudget({ ...LIMITS, ...limits });
    const sent: { maxTokens?: number }[] = [];
    const gateway = (role: "main" | "closure") => {
        const made = new BedrockGateway({
            ...{ arm: "test", role, workdir: tmpdir(), dumpDir: tmpdir(), stripTemperature: false },
            onCall: () => undefined,
            upstream: (command, options) => {
                sent.push({ ...command.input.inferenceConfig });
                return upstream(command, options);
            },
        });
        const held = { by: "0:-1", prompt: PROMPT, left: 2 };
        made.scope = { key: "0:0", turn: null, probe: null, deadlineAt: Infinity, budget, held };
        return made;
    };
    const gateways = { main: gateway("main"), closure: gateway("closure") };
    /** Sends a request and returns the status and the text that came back. */
    const send = async (to: keyof typeof gateways, body: object) => {
        const back = { status: 0, text: "" };
        const sink = {
            status: (code: number) => void (back.status = code),
            write: (chunk: Buffer) => void (back.text += chunk.toString()),
            end: () => undefined,
            signal: new AbortController().signal,
        };
        const received = { path: "/model/x/converse", body: Buffer.from(JSON.stringify(body)) };
        const { handle } = gateways[to] as unknown as {
            handle: (r: unknown, s: unknown) => Promise<void>;
        };
        await handle.call(gateways[to], received, sink);
        return back;
    };
    return { budget, sent, send };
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
        const refused = await send("closure", DAEMON);
        expect(refused).toMatchObject({
            status: 400,
            text: expect.stringContaining("max_model_calls"),
        });
        // The row ended there: what comes behind is refused too, and the first word stands.
        expect((await send("main", AGENT)).status).toBe(400);
        expect(budget.spent).toEqual({ limit: "max_model_calls", refused: "product" });
        expect(sent.length).toBe(2);
    });

    it("charges a task with no message that an earlier one's budget held back, and with its own all the same", async () => {
        const { budget, sent, send } = opened(
            { max_model_calls: 1 },
            using({ inputTokens: 9_000 }),
        );
        expect((await send("closure", capture("An earlier prompt."))).status).toBe(200);
        expect((await send("closure", capture(PROMPT))).status).toBe(200);
        expect(budget.spent).toBeUndefined();
        expect((await send("closure", capture(PROMPT))).status).toBe(400);
        expect(budget.spent).toEqual({ limit: "max_model_calls", refused: "product" });
        expect((await send("closure", capture("An earlier prompt."))).status).toBe(200);
        expect(sent.length).toBe(3);
    });

    it("takes no answer to the daemon for progress of the harness", async () => {
        const call = { toolUse: { toolUseId: "t", name: "bash", input: { command: "ls" } } };
        const asking: Upstream = async ({ input }) => ({
            stopReason: "end_turn",
            output: { message: { content: "toolConfig" in input ? [call] : [] } },
            usage: {},
        });
        const { budget, send } = opened({ max_no_progress_iterations: 2 }, asking);
        // The daemon sorts statements in a call that no caller's mark names.
        const sorting = {
            messages: [{ role: "user", content: [{ text: "You sort statements." }] }],
        };
        for (const [to, body] of [
            ["main", AGENT],
            ["main", AGENT],
            ["closure", sorting],
            ["main", AGENT],
        ] as const)
            await send(to, body);
        expect((await send("main", AGENT)).status).toBe(400);
        expect(budget.spent).toEqual({ limit: "max_no_progress_iterations", refused: "harness" });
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
        expect(budget.spent).toEqual({ limit: "max_tokens_in", refused: "harness" });
        expect(sent.length).toBe(2);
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
        const upstream: Upstream = async () => ({ stopReason, usage: { outputTokens: 60 } });
        const { budget, sent, send } = opened({ max_tokens_out: 100 }, upstream);
        const asked = { ...AGENT, inferenceConfig: { maxTokens: 80 } };
        await send("main", asked);
        stopReason = "max_tokens";
        // An answer that is cut at the request's own limit has passed nothing.
        const own = opened({ max_tokens_out: 100 }, upstream);
        await own.send("main", asked);
        expect(own.budget.spent).toBeUndefined();
        await send("main", asked);
        expect(sent).toEqual([{ maxTokens: 80 }, { maxTokens: 40 }]);
        expect(budget.spent).toEqual({ limit: "max_tokens_out", refused: "harness" });
    });
});
