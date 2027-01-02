import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { PI_COMPACTED } from "../whole-history";
import { TaskBudget } from "./budget";
import {
    BedrockGateway,
    type CallRecord,
    type ConverseBody,
    classify,
    deliveredToken,
    requestText,
    sendWithRetry,
    type TurnScope,
} from "./gateway";
import type { Turn } from "./world";

const SUMMARIZER_SYSTEM_PROMPT = readFileSync(
    resolve(
        import.meta.dir,
        "../../../../crates/daemon/testdata/history_summarizer-system-prompt.txt",
    ),
    "utf8",
);

const text = (value: string) => [{ text: value }];

// A proxy of the environment would else be asked for the loopback too. Bun keeps the direct route for the rest of
// the process, whatever the hook behind the tests puts back.
const proxied = new Map<string, string | undefined>();
beforeAll(() => {
    for (const name of ["NO_PROXY", "no_proxy"]) {
        proxied.set(name, process.env[name]);
        process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
    }
});
afterAll(() => {
    for (const [name, value] of proxied) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
});

function throttled(): Error {
    return Object.assign(new Error("Too many requests"), {
        name: "ThrottlingException",
        $metadata: { httpStatusCode: 429 },
    });
}

describe("gateway caller classification", () => {
    it("labels a tool-free history summarizer request by its Eidnara identity", () => {
        const body: ConverseBody = {
            system: text(SUMMARIZER_SYSTEM_PROMPT),
            messages: [
                { role: "user", content: text("<new_messages>\n[1] U: hello\n</new_messages>") },
            ],
        };
        expect(classify(body)).toBe("history_summarizer");
    });

    it("labels a tool-free harness summary request as native compaction", () => {
        const body: ConverseBody = {
            system: text("You are a helpful AI assistant tasked with summarizing conversations."),
            messages: [{ role: "user", content: text("Summarize the conversation above.") }],
        };
        expect(classify(body)).toBe("native_compaction");
    });

    it("labels a memory capture request by its system prompt and payload", () => {
        const body: ConverseBody = {
            system: text("Extract durable project memory from the new messages."),
            messages: [{ role: "user", content: text('{"messages":[],"existing_memories":[]}') }],
        };
        expect(classify(body)).toBe("memory_capture");
    });

    it("labels a request that offers the bash tool as the main agent", () => {
        const body: ConverseBody = {
            system: text("You are a coding agent."),
            messages: [{ role: "user", content: text("Run the tests.") }],
            toolConfig: { tools: [{ toolSpec: { name: "bash" } }] },
        };
        expect(classify(body)).toBe("main");
    });
});

describe("gateway upstream retries", () => {
    it("retries throttling until the call succeeds and reports each retry", async () => {
        let calls = 0;
        let retries = 0;
        const value = await sendWithRetry(
            async () => {
                calls++;
                if (calls < 3) throw throttled();
                return "ok";
            },
            {
                deadlineAt: Date.now() + 10_000,
                signal: new AbortController().signal,
                onRetry: () => retries++,
                backoffMs: () => 1,
            },
        );
        expect(value).toBe("ok");
        expect(calls).toBe(3);
        expect(retries).toBe(2);
    });

    it("does not retry a validation error", async () => {
        let calls = 0;
        const validation = Object.assign(new Error("bad"), { $metadata: { httpStatusCode: 400 } });
        await expect(
            sendWithRetry(
                async () => {
                    calls++;
                    throw validation;
                },
                {
                    deadlineAt: Date.now() + 10_000,
                    signal: new AbortController().signal,
                    onRetry: () => undefined,
                    backoffMs: () => 1,
                },
            ),
        ).rejects.toBe(validation);
        expect(calls).toBe(1);
    });

    it("stops retrying once the next backoff would end past the deadline", async () => {
        let calls = 0;
        const started = Date.now();
        await expect(
            sendWithRetry(
                async () => {
                    calls++;
                    throw throttled();
                },
                {
                    deadlineAt: started + 100,
                    signal: new AbortController().signal,
                    onRetry: () => undefined,
                    backoffMs: () => 40,
                },
            ),
        ).rejects.toMatchObject({ name: "ThrottlingException" });
        expect(calls).toBeLessThanOrEqual(3);
        expect(Date.now() - started).toBeLessThan(150);
    });

    it("abandons a pending backoff when the caller disconnects", async () => {
        const controller = new AbortController();
        const started = Date.now();
        setTimeout(() => controller.abort(), 20);
        await expect(
            sendWithRetry(
                async () => {
                    throw throttled();
                },
                {
                    deadlineAt: started + 60_000,
                    signal: controller.signal,
                    onRetry: () => undefined,
                    backoffMs: () => 30_000,
                },
            ),
        ).rejects.toThrow();
        expect(Date.now() - started).toBeLessThan(1_000);
    });
});

describe("forwarding a call", () => {
    it("records a stream with metadata but no messageStop as an incomplete call", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        (gateway as unknown as { upstream: unknown }).upstream = async () => ({
            stream: (async function* () {
                yield { messageStart: { role: "assistant" } };
                yield { metadata: { usage: { inputTokens: 1, outputTokens: 1 } } };
            })(),
        });
        const sink = {
            status: () => {},
            write: () => {},
            end: () => {},
            signal: new AbortController().signal,
        };
        const base = {
            ts: Date.now(),
            arm: "test",
            role: "main" as const,
            caller: "main" as const,
            turn: null,
            estimatedInputTokens: 0,
            requestBytes: 0,
        };
        try {
            await (
                gateway as unknown as { forward: (...args: unknown[]) => Promise<void> }
            ).forward(
                "model",
                true,
                { messages: [] },
                sink,
                base,
                performance.now(),
                Date.now() + 10_000,
            );
            expect(records[0]?.status).toBe(502);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it.each([
        [true, "enabled", { maxTokens: 64 }, {}],
        [true, "adaptive", { maxTokens: 64 }, { thinking: { type: "adaptive", kept: 1 } }],
        [false, "enabled", { maxTokens: 64, temperature: 0.1 }, {}],
        [
            false,
            "adaptive",
            { maxTokens: 64, temperature: 0.1 },
            { thinking: { type: "adaptive", kept: 1 } },
        ],
    ])("with strip %p removes a temperature by the option and thinking by its type, here %s", async (stripTemperature, type, inference, extra) => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const sent: { input: Record<string, unknown> }[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature,
            onCall: () => {},
        });
        (gateway as unknown as { upstream: unknown }).upstream = async (
            command: (typeof sent)[number],
        ) => {
            sent.push(structuredClone({ input: command.input }));
            return { usage: {} };
        };
        try {
            await (
                gateway as unknown as { forward: (...args: unknown[]) => Promise<void> }
            ).forward(
                "model",
                false,
                {
                    messages: [],
                    inferenceConfig: { maxTokens: 64, temperature: 0.1 },
                    additionalModelRequestFields: { thinking: { type, kept: 1 } },
                },
                {
                    status: () => {},
                    write: () => {},
                    end: () => {},
                    signal: new AbortController().signal,
                },
                {
                    ts: Date.now(),
                    arm: "test",
                    role: "main",
                    caller: "main",
                    turn: null,
                    estimatedInputTokens: 0,
                    requestBytes: 0,
                },
                performance.now(),
                Date.now() + 10_000,
            );
            expect(sent).toHaveLength(1);
            expect(sent[0]?.input.inferenceConfig).toEqual(inference);
            expect(sent[0]?.input.additionalModelRequestFields).toEqual(extra);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("records a stream that ends before its metadata as an incomplete call", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        (gateway as unknown as { upstream: unknown }).upstream = async () => ({
            stream: (async function* () {
                yield { messageStart: { role: "assistant" } };
                yield { messageStop: { stopReason: "end_turn" } };
            })(),
        });
        const sink = {
            status: () => {},
            write: () => {},
            end: () => {},
            signal: new AbortController().signal,
        };
        const base = {
            ts: Date.now(),
            arm: "test",
            role: "main" as const,
            caller: "main" as const,
            turn: null,
            estimatedInputTokens: 0,
            requestBytes: 0,
        };
        try {
            await (
                gateway as unknown as { forward: (...args: unknown[]) => Promise<void> }
            ).forward(
                "model",
                true,
                { messages: [] },
                sink,
                base,
                performance.now(),
                Date.now() + 10_000,
            );
            expect(records[0]?.status).toBe(502);
            expect(records[0]?.error).toContain("metadata");
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("records a stream that ends without messageStop as an incomplete call", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        (gateway as unknown as { upstream: unknown }).upstream = async () => ({
            stream: (async function* () {
                yield { messageStart: { role: "assistant" } };
                yield { contentBlockDelta: { contentBlockIndex: 0, delta: { text: "partial" } } };
            })(),
        });
        const sink = {
            status: () => {},
            write: () => {},
            end: () => {},
            signal: new AbortController().signal,
        };
        const base = {
            ts: Date.now(),
            arm: "test",
            role: "main" as const,
            caller: "main" as const,
            turn: null,
            estimatedInputTokens: 0,
            requestBytes: 0,
        };
        try {
            await (
                gateway as unknown as { forward: (...args: unknown[]) => Promise<void> }
            ).forward(
                "model",
                true,
                { messages: [] },
                sink,
                base,
                performance.now(),
                Date.now() + 10_000,
            );
            expect(records[0]?.status).toBe(502);
            expect(records[0]?.error).toContain("messageStop and metadata");
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("records a disconnect that lands after the last event as a failed call", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        // The harness drops the connection after the only event, before the provider ends the
        // stream with messageStop.
        const disconnected = new AbortController();
        (gateway as unknown as { upstream: unknown }).upstream = async () => ({
            stream: (async function* () {
                yield { messageStart: { role: "assistant" } };
                disconnected.abort();
            })(),
        });
        const sink = {
            status: () => {},
            write: () => {},
            end: () => {},
            signal: disconnected.signal,
        };
        const base = {
            ts: Date.now(),
            arm: "test",
            role: "main" as const,
            caller: "main" as const,
            turn: null,
            estimatedInputTokens: 0,
            requestBytes: 0,
        };
        try {
            await (
                gateway as unknown as { forward: (...args: unknown[]) => Promise<void> }
            ).forward(
                "model",
                true,
                { messages: [] },
                sink,
                base,
                performance.now(),
                Date.now() + 10_000,
            );
            expect(records[0]?.status).toBe(499);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("records a stream the harness disconnected from as a failed call", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        // The harness drops the connection after the first event reaches it.
        const disconnected = new AbortController();
        (gateway as unknown as { upstream: unknown }).upstream = async () => ({
            stream: (async function* () {
                yield { messageStart: { role: "assistant" } };
                disconnected.abort();
                yield { contentBlockDelta: { contentBlockIndex: 0, delta: { text: "hi" } } };
            })(),
        });
        const sink = {
            status: () => {},
            write: () => {},
            end: () => {},
            signal: disconnected.signal,
        };
        const base = {
            ts: Date.now(),
            arm: "test",
            role: "main" as const,
            caller: "main" as const,
            turn: null,
            estimatedInputTokens: 0,
            requestBytes: 0,
        };
        try {
            await (
                gateway as unknown as { forward: (...args: unknown[]) => Promise<void> }
            ).forward(
                "model",
                true,
                { messages: [] },
                sink,
                base,
                performance.now(),
                Date.now() + 10_000,
            );
            expect(records[0]?.status).toBe(499);
            expect(records[0]?.error).toContain("disconnected");
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("records an exception event the stream carries as the call's failure", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        const events = [
            { messageStart: { role: "assistant" } },
            { throttlingException: { message: "Too many requests" } },
        ];
        (gateway as unknown as { upstream: unknown }).upstream = async () => ({
            stream: (async function* () {
                for (const event of events) yield event;
            })(),
        });
        const written: Buffer[] = [];
        const sink = {
            status: () => {},
            write: (chunk: Buffer) => written.push(chunk),
            end: () => {},
            signal: new AbortController().signal,
        };
        const base = {
            ts: Date.now(),
            arm: "test",
            role: "main" as const,
            caller: "main" as const,
            turn: null,
            estimatedInputTokens: 0,
            requestBytes: 0,
        };
        try {
            await (
                gateway as unknown as {
                    forward: (...args: unknown[]) => Promise<void>;
                }
            ).forward(
                "model",
                true,
                { messages: [] },
                sink,
                base,
                performance.now(),
                Date.now() + 10_000,
            );
            expect(records).toHaveLength(1);
            expect(records[0]?.status).toBe(429);
            expect(records[0]?.error).toContain("throttlingException");
            // The harness still receives the event the provider sent.
            expect(written.length).toBe(2);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });
});

describe("gateway upstream retries until the deadline", () => {
    it("keeps retrying a throttled call while the turn's deadline holds", async () => {
        let calls = 0;
        const value = await sendWithRetry(
            async () => {
                calls++;
                if (calls < 20) throw throttled();
                return "ok";
            },
            {
                deadlineAt: Date.now() + 10_000,
                signal: new AbortController().signal,
                onRetry: () => {},
                backoffMs: () => 1,
            },
        );
        expect(value).toBe("ok");
        expect(calls).toBe(20);
    });
});

describe("delivery detection", () => {
    it("uses the grader's token boundaries", () => {
        expect(deliveredToken("the value is 27196.", "27196")).toBe(true);
        // The same digits inside another fact's prefixed value are a different token.
        expect(deliveredToken("incident INC-27196 was closed", "27196")).toBe(false);
        expect(deliveredToken("anything", undefined)).toBe(false);
    });
});

describe("gateway rejections", () => {
    it("records a request on an unknown route and a malformed body as failed calls", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
        });
        const sink = () => ({
            status: () => {},
            write: () => {},
            end: () => {},
            signal: new AbortController().signal,
        });
        const handle = (path: string, body: string) =>
            (gateway as unknown as { handle: (r: unknown, s: unknown) => Promise<void> }).handle(
                { path, body: Buffer.from(body) },
                sink(),
            );
        try {
            await handle("/model/x/unknown-op", "{}");
            await handle("/model/x/converse", "{not json");
            expect(records.map((r) => [r.caller, r.status])).toEqual([
                ["rejected", 404],
                ["rejected", 400],
            ]);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });
});

describe("forwarded-call attribution", () => {
    it("counts forwarded calls by the turn they were recorded under", () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        try {
            const gateway = new BedrockGateway({
                arm: "test",
                role: "main",
                workdir: dumpDir,
                dumpDir,
                stripTemperature: false,
                onCall: () => {},
            });
            const record = (turn: string | null, caller: "main" | "main_scripted") =>
                (gateway as unknown as { record: (r: Partial<CallRecord>) => void }).record({
                    ts: 0,
                    arm: "test",
                    role: "main",
                    caller,
                    turn,
                    status: 200,
                    ms: 1,
                    firstByteMs: null,
                    inputTokens: 0,
                    outputTokens: 0,
                    cacheReadTokens: 0,
                    cacheWriteTokens: 0,
                    estimatedInputTokens: 0,
                    requestBytes: 0,
                });
            record("0:1", "main");
            record("0:1", "main_scripted");
            // A call that began under turn 0:1 and finished during 0:2 still belongs to 0:1.
            record("0:1", "main");
            expect(gateway.forwardedCallsFor("0:1")).toBe(2);
            expect(gateway.forwardedCallsFor("0:2")).toBe(0);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });
});

describe("what a request offers and what its turn did", () => {
    const turn = (user: string): Turn => ({
        index: 0,
        kind: "filler",
        user,
        steps: [],
        factIds: [],
    });
    const use = (toolUseId: string, name: string, input: unknown) => ({
        toolUse: { toolUseId, name, input },
    });
    const result = (toolUseId: string, ...parts: string[]) => ({
        toolResult: { toolUseId, content: parts.map((part) => ({ text: part })) },
    });

    it("records the offered names, and keeps the exchanges of a turn's last main request", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const forwarded: unknown[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
            upstream: async (command) => {
                forwarded.push(command.input.messages);
                return { usage: { inputTokens: 3 } };
            },
        });
        const send = (route: string, body: unknown) =>
            (gateway as unknown as { handle: (r: unknown, s: unknown) => Promise<void> }).handle(
                { path: `/model/x/${route}`, body: Buffer.from(JSON.stringify(body)) },
                {
                    status: () => {},
                    write: () => {},
                    end: () => {},
                    signal: new AbortController().signal,
                },
            );
        const main = (messages: unknown[]) =>
            send("converse-stream", {
                system: text("You are a coding agent."),
                messages,
                toolConfig: {
                    tools: [
                        { toolSpec: { name: "bash" } },
                        { cachePoint: { type: "default" } },
                        { toolSpec: { name: "keyed_lookup" } },
                    ],
                },
            });
        const earlier = [
            { role: "user", content: text("An invented first turn.") },
            { role: "assistant", content: [use("t1", "read", { path: "a.ts" })] },
            { role: "user", content: [result("t1", "the file")] },
            { role: "assistant", content: text("Read.") },
            { role: "user", content: text("An invented second turn.") },
        ];
        try {
            gateway.scope = {
                key: "0:1",
                turn: turn("An invented second turn."),
                probe: null,
                deadlineAt: Date.now() + 10_000,
            };
            await main(earlier);
            expect(gateway.mainTurn("0:1")?.exchanges).toEqual([]);
            const last = [
                ...earlier,
                {
                    role: "assistant",
                    content: [use("t2", "bash", { command: "ls" }), use("t3", "read", {})],
                },
                { role: "user", content: [result("t3", "third"), result("t2", "one", "two")] },
            ];
            await main(last);
            await main(last);
            const exchanges = [
                { name: "bash", input: { command: "ls" }, output: "one\ntwo" },
                { name: "read", input: {}, output: "third" },
            ];
            // Two requests that hold the same exchanges say them once.
            const lived = { turn: "0:1", offered: ["bash", "keyed_lookup"], exchanges };
            const title = [{ role: "user", content: text("An invented second turn.") }];
            await send("converse", { system: text("You are a title generator."), messages: title });
            // The title call goes to the upstream, offers nothing and leaves the turn's exchanges.
            expect(forwarded).toEqual([title]);
            expect(gateway.mainTurn("0:1")).toEqual(lived);
            expect(records.map((r) => [r.caller, r.status, r.toolsOffered, r.inputTokens])).toEqual(
                [
                    ["main_scripted", 200, ["bash", "keyed_lookup"], 0],
                    ["main_scripted", 200, ["bash", "keyed_lookup"], 0],
                    ["main_scripted", 200, ["bash", "keyed_lookup"], 0],
                    ["title", 200, [], 3],
                ],
            );
            // So does a compaction, whose request holds the prompt and nothing the turn did behind it.
            const summarizer = text("You are a context summarization assistant.");
            await send("converse", { system: summarizer, messages: earlier });
            expect(gateway.mainTurn("0:1")).toEqual(lived);
            // And so does the product's reading of the user's message, which quotes it.
            const quoted = `{"messages":["An invented second turn."],"existing_memories":[]}`;
            await send("converse", {
                system: text("Extract durable project memory from the new messages."),
                messages: [{ role: "user", content: text(quoted) }],
            });
            expect(records.at(-1)?.caller).toBe("memory_capture");
            expect(gateway.mainTurn("0:1")).toEqual(lived);
            expect(gateway.mainRequest("0:1")?.messages as unknown).toEqual(last);
            expect(gateway.mainRequest("0:2")).toBeUndefined();
            const asked = "An invented second turn.";
            const go = { role: "user", content: text("Continue if you have next steps.") };
            const child = [
                { role: "user", content: text("An invented task of a subagent.") },
                { role: "assistant", content: [use("c1", "bash", { command: "pwd" })] },
                { role: "user", content: [result("c1", "of the subagent")] },
            ];
            // A subagent's request, a late one of the turn ahead, one behind a compaction that cut the
            // prompt and one that goes on behind it: each leaves the turn's record as it was.
            for (const messages of [child, earlier.slice(0, 3), [go], [...last, go]]) {
                await main(messages);
                expect(gateway.mainTurn("0:1")).toEqual(lived);
            }
            // A turn that made no request has nothing, whatever the turn ahead of it did.
            expect(gateway.mainTurn("0:2")).toBeUndefined();
            // A probe's record names the tools its turn has used by then, and its own turn starts anew.
            gateway.scope = {
                key: "0:2",
                turn: { ...turn(asked), kind: "probe" },
                probe: { answer: "41000" },
                deadlineAt: Date.now() + 10_000,
            };
            // A user message whose only text is empty starts no turn, so the tools ahead of it are the turn's.
            await send("converse", {
                system: text("You are a coding agent."),
                messages: [...last, { role: "user", content: text("") }],
                toolConfig: { tools: [{ toolSpec: { name: "bash" } }] },
            });
            expect(records.at(-1)?.toolsUsed).toEqual(["bash", "read"]);
            expect(gateway.mainTurn("0:2")).toEqual({
                turn: "0:2",
                offered: ["bash"],
                exchanges,
            });
            expect(gateway.mainTurn("0:1")).toBeUndefined();
            // The result of the turn ahead can share a message with the prompt, and is not of this turn.
            gateway.scope = {
                key: "0:3",
                turn: turn("An invented third turn."),
                probe: null,
                deadlineAt: Date.now() + 10_000,
            };
            const shared = {
                role: "user",
                content: [result("t2", "one"), { text: "An invented third turn." }],
            };
            const json = {
                toolUseId: "t4",
                content: [{ text: "seen" }, { json: { code: "E-1" } }],
            };
            await main([
                ...last.slice(0, -1),
                shared,
                { role: "assistant", content: [use("t4", "read", {})] },
                { role: "user", content: [{ toolResult: json }] },
            ]);
            expect(gateway.mainTurn("0:3")?.exchanges).toEqual([
                { name: "read", input: {}, output: 'seen\n{"code":"E-1"}' },
            ]);
            // A prompt that an earlier turn had word for word starts its turn at its newest place, and a call
            // whose result has not come back has an empty output.
            gateway.scope = {
                key: "0:4",
                turn: turn("An invented first turn."),
                probe: null,
                deadlineAt: Date.now() + 10_000,
            };
            await main([
                ...last,
                { role: "user", content: text("An invented first turn.") },
                { role: "assistant", content: [use("t5", "bash", { command: "pwd" })] },
            ]);
            expect(gateway.mainTurn("0:4")?.exchanges).toEqual([
                { name: "bash", input: { command: "pwd" }, output: "" },
            ]);
        } finally {
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("ends the harness's open calls when asked, records them, and leaves the product's own", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        let finish = () => {};
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
            // A provider that answers when told to, and gives a call up when it is aborted.
            upstream: (_, { abortSignal }) =>
                new Promise((resolve, reject) => {
                    const answered = finish;
                    finish = () => {
                        answered();
                        resolve({ usage: { inputTokens: 3 } });
                    };
                    abortSignal.addEventListener("abort", () => reject(abortSignal.reason));
                }),
        });
        const capture = {
            system: text("Extract durable project memory from the new messages."),
            messages: [{ role: "user", content: text('{"messages":[],"existing_memories":[]}') }],
        };
        const agent = {
            messages: [{ role: "user", content: text("An invented prompt.") }],
            toolConfig: { tools: [{ toolSpec: { name: "bash" } }] },
        };
        try {
            await gateway.start();
            const post = (body: unknown) =>
                fetch(`${gateway.http1Url}/model/x/converse`, {
                    method: "POST",
                    body: JSON.stringify(body),
                }).then(({ status }) => status);
            const statuses = [post(agent), post(capture)];
            const until = Date.now() + 2_000;
            while (gateway.inFlight < 2 && Date.now() < until) await Bun.sleep(5);
            expect(gateway.inFlight).toBe(2);
            gateway.abandonCalls();
            expect(await statuses[0]).toBe(500);
            expect(records.map(({ caller, status }) => [caller, status])).toEqual([["main", 500]]);
            expect(gateway.inFlight).toBe(1);
            finish();
            expect(await statuses[1]).toBe(200);
            expect(records.at(-1)).toMatchObject({ caller: "memory_capture", status: 200 });
            expect(gateway.inFlight).toBe(0);
        } finally {
            await gateway.stop();
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("answers a scripted turn whose message holds a block of memory ahead of the prompt", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const callers: string[] = [];
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: ({ caller }) => callers.push(caller),
            upstream: async () => ({ usage: {} }),
        });
        try {
            await gateway.start();
            const prompt = "An invented prompt.";
            gateway.scope = {
                key: "0:0",
                turn: turn(prompt),
                probe: null,
                deadlineAt: Date.now() + 10_000,
            };
            const send = (...texts: string[]) =>
                fetch(`${gateway.http1Url}/model/x/converse`, {
                    method: "POST",
                    body: JSON.stringify({
                        messages: [{ role: "user", content: texts.flatMap(text) }],
                        toolConfig: { tools: [{ toolSpec: { name: "bash" } }] },
                    }),
                });
            await send(`${prompt} ${"m".repeat(20_000)}`, prompt);
            expect([callers, gateway.scriptMismatches]).toEqual([["main_scripted"], 0]);
            await send(`${prompt} ${"m".repeat(20_000)}`);
            expect([callers, gateway.scriptMismatches]).toEqual([["main_scripted", "main"], 1]);
        } finally {
            await gateway.stop();
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    it("notes the tool calls of an abandoned stream, and none of one that fails and is asked again", async () => {
        const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
        const records: CallRecord[] = [];
        const held = Promise.withResolvers<void>();
        const piece = (input: string) => ({
            contentBlockDelta: { contentBlockIndex: 1, delta: { toolUse: { input } } },
        });
        const gateway = new BedrockGateway({
            arm: "test",
            role: "main",
            workdir: dumpDir,
            dumpDir,
            stripTemperature: false,
            onCall: (record) => records.push(record),
            upstream: async (_, { abortSignal }) => ({
                stream: (async function* () {
                    const start = { toolUse: { toolUseId: "t1", name: "bash" } };
                    yield { contentBlockStart: { contentBlockIndex: 1, start } };
                    yield piece('{"command":');
                    yield piece('"sleep 9"}');
                    yield { contentBlockStop: { contentBlockIndex: 1 } };
                    if (records.length === 0) {
                        yield { modelStreamErrorException: { message: "invented" } };
                        return;
                    }
                    held.resolve();
                    await new Promise((resolve) => abortSignal.addEventListener("abort", resolve));
                    yield { messageStop: { stopReason: "tool_use" } };
                    yield { metadata: { usage: { inputTokens: 3 } } };
                })(),
            }),
        });
        try {
            await gateway.start();
            gateway.scope = {
                key: "0:1",
                turn: { ...turn("An invented prompt."), kind: "probe" },
                probe: null,
                deadlineAt: Date.now() + 10_000,
            };
            const ask = () =>
                fetch(`${gateway.http1Url}/model/x/converse-stream`, {
                    method: "POST",
                    body: JSON.stringify({
                        messages: [{ role: "user", content: text("An invented prompt.") }],
                        toolConfig: { tools: [{ toolSpec: { name: "bash" } }] },
                    }),
                }).then((response) => response.arrayBuffer());
            await ask();
            expect(gateway.toolCalls).toEqual([]);
            const answered = ask();
            await held.promise;
            gateway.abandonCalls();
            await answered;
            expect(gateway.toolCalls).toEqual([
                { turn: "0:1", name: "bash", input: { command: "sleep 9" } },
            ]);
            expect(gateway.mainTurn("0:1")?.exchanges).toEqual([]);
            expect(records.map(({ status }) => status)).toEqual([500, 499]);
        } finally {
            await gateway.stop();
            rmSync(dumpDir, { recursive: true, force: true });
        }
    });

    describe("what the gateway says of a turn", () => {
        const bash = { tools: [{ toolSpec: { name: "bash" } }] };
        const prompt = "An invented prompt.";
        const ask = { role: "user", content: text(prompt) };

        async function withGateway(
            upstream: (command: unknown) => Promise<unknown>,
            use: (
                gateway: BedrockGateway,
                send: (body: object, route?: string) => Promise<number>,
                heard: { record: CallRecord; usage: unknown }[],
            ) => Promise<void>,
        ): Promise<void> {
            const dumpDir = mkdtempSync(join(tmpdir(), "ab-gateway-"));
            const heard: { record: CallRecord; usage: unknown }[] = [];
            const gateway = new BedrockGateway({
                arm: "test",
                role: "main",
                workdir: dumpDir,
                dumpDir,
                stripTemperature: false,
                windowTokens: 1_000,
                onCall: (record, usage) => heard.push({ record, usage }),
                upstream,
            });
            await gateway.start();
            gateway.scope = {
                key: "0:1",
                turn: { ...turn(prompt), kind: "probe" },
                probe: null,
                deadlineAt: Date.now() + 10_000,
            };
            const send = async (body: object, route = "converse") => {
                const url = `${gateway.http1Url}/model/x/${route}`;
                const sent = await fetch(url, { method: "POST", body: JSON.stringify(body) });
                await sent.arrayBuffer();
                return sent.status;
            };
            try {
                await use(gateway, send, heard);
            } finally {
                await gateway.stop();
                rmSync(dumpDir, { recursive: true, force: true });
            }
        }

        it("says of a summary which turn it is of, where that is not the open one", () =>
            withGateway(
                async () => ({ output: { message: { content: [] } }, usage: {} }),
                async (gateway, send, heard) => {
                    const ends = "Answer with just the value.";
                    const [port, host] = [
                        `Set the port to 7.\n${ends}`,
                        `Set the host to b.\n${ends}`,
                    ];
                    for (const [key, of] of Object.entries({
                        "0:0": port,
                        "0:2": host,
                        "0:1": prompt,
                    }))
                        gateway.typing(key, of);
                    const summary = (of: string, ahead = "") => ({
                        messages: [
                            {
                                role: "user",
                                content: text(`${ahead}<new_messages>\n${of}\n</new_messages>`),
                            },
                        ],
                    });
                    await send(summary("[1] A: An answer with no message ahead of it."));
                    // The newest message that a summary holds tells its turn.
                    await send(summary(`[1] U: ${port}\n[2] A: 7`));
                    await send(summary("[3] A: The same turn, in a part of its own."));
                    await send(summary(`[1] U: ${port}\n[4] U: ${host}`));
                    // One that was shortened is known by its longest line, which here is that of two.
                    await send(summary(`[4] U: … ${ends}`));
                    await send(summary(`[4] U: ${host}\n[5] U: ${prompt}`));
                    // A memory ahead of the messages quotes an earlier turn, and the part is of the open one's.
                    const memory = `<project-memory>\n${host}\n</project-memory>\n`;
                    await send(summary("[6] A: The open turn, in a part of its own.", memory));
                    // The agent's own request holds all of its history, and is for its turn all the same.
                    await send({
                        messages: [{ role: "user", content: text(port) }, ask],
                        toolConfig: bash,
                    });
                    const made = heard.map(({ record: of }) => [of.caller, of.madeFor]);
                    expect(made).toEqual([
                        ["history_summarizer", undefined],
                        ["history_summarizer", "0:0"],
                        ["history_summarizer", "0:0"],
                        ["history_summarizer", "0:2"],
                        ["history_summarizer", "0:2"],
                        ["history_summarizer", undefined],
                        ["history_summarizer", undefined],
                        ["main", undefined],
                    ]);
                },
            ));

        it("says of a compaction of the harness's own which turn it is of, and charges the open task with no other", () =>
            withGateway(
                async () => ({ output: { message: { content: [] } }, usage: {} }),
                async (gateway, send, heard) => {
                    const [first, second] = ["Set the port to 7.", "Set the host to b."];
                    for (const [key, of] of Object.entries({
                        "0:0": first,
                        "0:2": second,
                        "0:1": prompt,
                    }))
                        gateway.typing(key, of);
                    const budget = new TaskBudget({
                        ...{ max_model_calls: 1, max_tool_calls: 9, max_tokens_in: 9_999 },
                        ...{ max_tokens_out: 9_999, max_no_progress_iterations: 9 },
                    });
                    gateway.scope = { ...(gateway.scope as TurnScope), budget };
                    const compaction = (...of: string[]) => ({
                        system: text("You are a context summarization assistant."),
                        messages: of.map((typed) => ({ role: "user", content: text(typed) })),
                    });
                    /** In Pi's form: the messages that it sums up, and behind them the summary before this one. */
                    const again = (of: string, before: string) =>
                        compaction(
                            `<conversation>\n${of}\n</conversation>\n<previous-summary>\n${before}\n</previous-summary>`,
                        );
                    const agent = { messages: [ask], toolConfig: bash };
                    // Ahead of the agent's first request all that the harness sums up stood there before, its new prompt aside.
                    await send(compaction(first, second, prompt));
                    await send(compaction("[Assistant]: a part with no typed message"));
                    expect(budget.spent).toBeUndefined();
                    await send(agent);
                    await send(compaction(first, second));
                    expect(budget.spent).toBeUndefined();
                    // Behind it, one that holds the task's own prompt is the task's, and a charge of it.
                    await send(compaction(first, second, prompt));
                    expect(budget.spent).toMatchObject({ limit: "max_model_calls", by: "harness" });
                    // A second one is of the turn of the one before it, whatever that one's summary quotes.
                    await send(again("[Assistant]: more of the task", first));
                    await send(again(`[User]: ${second}`, first));
                    await send(again("[Assistant]: more of that turn", first));
                    // One that takes the new prompt with it ahead of the agent's first request is where the turn begins: the
                    // agent asks without its prompt, and what it compacts from there on is of this turn.
                    gateway.typing("0:3", "Which port and host?");
                    gateway.scope = {
                        ...(gateway.scope as TurnScope),
                        key: "0:3",
                        budget: undefined,
                    };
                    await send(compaction(second, "Which port and host?"));
                    await send({
                        messages: [{ role: "user", content: text("Go on.") }],
                        toolConfig: bash,
                    });
                    // The driver asks for it behind each turn.
                    expect(gateway.mainTurn("0:3")).toMatchObject({
                        offered: ["bash"],
                        exchanges: [],
                    });
                    await send(again("[Assistant]: the work of this turn", first));
                    expect(heard.map(({ record: of }) => [of.caller, of.madeFor])).toEqual([
                        ["native_compaction", "0:2"],
                        ["native_compaction", "0:2"],
                        ["main", undefined],
                        ["native_compaction", "0:2"],
                        ["native_compaction", undefined],
                        ["native_compaction", undefined],
                        ["native_compaction", "0:2"],
                        ["native_compaction", "0:2"],
                        ["native_compaction", "0:2"],
                        ["main", undefined],
                        ["native_compaction", undefined],
                    ]);
                },
            ));

        it("tells two turns with one text apart by where the message stands and by the summary before", () =>
            withGateway(
                async () => ({ output: { message: { content: [] } }, usage: {} }),
                async (gateway, send, heard) => {
                    const [run, task] = ["Run the auth tests.", "Which port holds?"];
                    for (const [key, of] of [
                        ["0:0", run],
                        ["0:4", task],
                        ["0:5", run],
                        ["0:1", prompt],
                    ] as const)
                        gateway.typing(key, of);
                    const summary = (...of: string[]) => ({
                        messages: [
                            {
                                role: "user",
                                content: text(`<new_messages>\n${of.join("\n")}\n</new_messages>`),
                            },
                        ],
                    });
                    await send(summary(`[1] U: ${run}`));
                    await send(summary(`[1] U: ${run}`, `[3] U: ${task}`));
                    await send(summary("[4] A: An answer.", `[5] U: ${run}`));
                    expect(heard.map(({ record: of }) => of.madeFor)).toEqual([
                        "0:0",
                        "0:4",
                        "0:5",
                    ]);
                },
            ));

        it("takes for the user's only what stands under the user's name, and a short message only where it is all of it", () =>
            withGateway(
                async () => ({ output: { message: { content: [] } }, usage: {} }),
                async (gateway, send, heard) => {
                    const long = "Set the invented host to b, and the port to 7.";
                    for (const [key, of] of [
                        ["0:0", "ok"],
                        ["0:2", long],
                        ["0:1", prompt],
                    ] as const)
                        gateway.typing(key, of);
                    const user = (of: string) => ({
                        messages: [{ role: "user", content: text(of) }],
                    });
                    const listed = (...of: string[]) =>
                        user(`<new_messages>\n${of.join("\n")}\n</new_messages>`);
                    const pi = (...of: string[]) => ({
                        system: text("You are a context summarization assistant."),
                        ...user(`<conversation>\n${of.join("\n\n")}\n</conversation>\n\nIs it ok?`),
                    });
                    const claude = (...of: string[]) => ({
                        messages: [
                            ...of,
                            "CRITICAL: Respond with TEXT ONLY. Do NOT call any tools.\nok",
                        ].map((one) => ({ role: "user", content: text(one) })),
                        toolConfig: bash,
                    });
                    await send({ messages: [ask], toolConfig: bash });
                    // A tool of the task's own found what was typed earlier, or an answer holds a short message's letters.
                    await send(
                        listed(
                            `[1] U: «s1»${prompt}`,
                            `[2] A: «s2»The token is set. / «s3»TC: ${long}`,
                        ),
                    );
                    await send(
                        pi(`[User]: ${prompt}`, `[Tool result]: ${long}`, "[Assistant]: It is ok."),
                    );
                    await send(claude(prompt, "# Environment\nIs it ok to go on?"));
                    // Under the user's name each of them counts, the last of two in one line too.
                    await send(listed(`[1-2] U: «s1»${long} / «s2»ok`));
                    await send(pi(`[User]: ${prompt}`, `[User]: ${long}`));
                    await send(claude(prompt, "ok"));
                    // A summary that Claude Code goes on from quotes what was typed, and is none of it.
                    const before =
                        "This session is being continued from a previous conversation that ran out.";
                    await send(claude(prompt));
                    await send(claude(`${before}\n${long}`));
                    expect(heard.slice(1).map(({ record: of }) => [of.caller, of.madeFor])).toEqual(
                        [
                            ["history_summarizer", undefined],
                            ["native_compaction", undefined],
                            ["native_compaction", undefined],
                            ["history_summarizer", "0:0"],
                            ["native_compaction", "0:2"],
                            ["native_compaction", "0:0"],
                            ["native_compaction", undefined],
                            ["native_compaction", undefined],
                        ],
                    );
                },
            ));

        it("gives the last request that the model was shown, where that one holds the prompt", () =>
            withGateway(
                async () => ({ usage: {} }),
                async (gateway, send) => {
                    const shown = () => gateway.mainRequest("0:1")?.messages as unknown;
                    const long = { role: "user", content: text("x".repeat(9_000)) };
                    expect(await send({ messages: [ask, long], toolConfig: bash })).toBe(400);
                    expect(shown()).toBeUndefined();
                    await send({ messages: [ask], toolConfig: bash });
                    expect(await send({ messages: [ask, long], toolConfig: bash })).toBe(400);
                    expect(shown()).toEqual([ask]);
                    const other = { tools: [{ toolSpec: { name: "glob" } }] };
                    await send({ messages: [ask, ask], toolConfig: other });
                    expect(shown()).toEqual([ask]);
                    const cut = { role: "user", content: text("A summary in its place.") };
                    await send({ messages: [cut], toolConfig: bash });
                    expect(shown()).toBeUndefined();
                    expect(gateway.mainTurn("0:1")?.offered).toEqual(["bash"]);
                    await send({ messages: [ask], toolConfig: bash });
                    const child = { tools: [...bash.tools, ...other.tools] };
                    await send({ messages: [cut], toolConfig: child });
                    expect(shown()).toEqual([ask]);
                    gateway.abandonCalls();
                    await send({ messages: [ask, ask], toolConfig: bash });
                    expect(shown()).toEqual([ask]);
                },
            ));

        it("reads a request block by block, and a result in JSON with its figures as they stand", () => {
            const json = '[{"version": 1.10, "text": "It\\u0020is\\n41877 of \\"C:\\\\n\\""}]';
            const blocks = [
                { toolUse: { toolUseId: "t1", name: "bash", input: { command: "ls" } } },
                { toolResult: { toolUseId: "t1", content: [{ text: json }, { text: "a\\nb" }] } },
                { reasoningContent: { reasoningText: { text: "A thought." } } },
                { cachePoint: { type: "default" } },
            ];
            const shown = requestText({
                system: text("Be brief."),
                messages: [{ role: "user", content: blocks }],
            });
            const lines =
                'Be brief.|bash|command|ls|[{"version": 1.10, "text": "It is|41877 of "C:\\n""}]|a\\nb|A thought.';
            expect(shown.split("\n").join("|")).toBe(lines);
        });

        it("takes an agent that quotes the summarizer's marker for the agent", () => {
            const quoting = [{ role: "user", content: text("What does <new_messages> mean?") }];
            expect(classify({ messages: quoting, toolConfig: bash })).toBe("main");
            expect(classify({ messages: quoting })).toBe("history_summarizer");
        });

        it("hands on the usage that arrived, and none in the place of what did not", () => {
            const usages = [{ inputTokens: 3, outputTokens: 0 }, undefined];
            return withGateway(
                async () => ({ usage: usages.shift() }),
                async (_, send, heard) => {
                    await send({ messages: [ask], toolConfig: bash });
                    await send({ messages: [ask], toolConfig: bash });
                    expect(heard.map(({ usage }) => usage)).toEqual([
                        { inputTokens: 3, outputTokens: 0 },
                        undefined,
                    ]);
                },
            );
        });

        it("notes a tool call of an answer in one piece, and one that a stream ends twice once", () => {
            const use = { toolUseId: "t1", name: "bash", input: { command: "ls" } };
            const stop = { contentBlockStop: { contentBlockIndex: 0 } };
            const start = { toolUse: { toolUseId: "t2", name: "read" } };
            const answers = [
                { output: { message: { content: [{ toolUse: use }] } }, usage: {} },
                {
                    stream: (async function* () {
                        yield { contentBlockStart: { contentBlockIndex: 0, start } };
                        yield stop;
                        yield stop;
                        yield { messageStop: { stopReason: "tool_use" } };
                        yield { metadata: { usage: {} } };
                    })(),
                },
            ];
            return withGateway(
                async () => answers.shift(),
                async (gateway, send) => {
                    await send({ messages: [ask], toolConfig: bash });
                    await send({ messages: [ask], toolConfig: bash }, "converse-stream");
                    expect(gateway.toolCalls).toEqual([
                        { turn: "0:1", name: "bash", input: { command: "ls" } },
                        { turn: "0:1", name: "read", input: {} },
                    ]);
                },
            );
        });

        it("ends a call of a turn that was abandoned ahead of the call", () => {
            let asked = 0;
            return withGateway(
                async () => ({ usage: {}, asked: ++asked }),
                async (gateway, send) => {
                    gateway.abandonCalls();
                    expect(await send({ messages: [ask], toolConfig: bash })).toBe(500);
                    expect(asked).toBe(0);
                    gateway.scope = { ...(gateway.scope as TurnScope), key: "0:2" };
                    expect(await send({ messages: [ask], toolConfig: bash })).toBe(200);
                },
            );
        });

        it("answers a history turn whose prompt arrives in one message with a tool's result", () =>
            withGateway(
                async () => ({ usage: {} }),
                async (gateway, _, heard) => {
                    const steps = [{ kind: "text" as const, text: "Going on." }];
                    const behind = { ...turn("Thanks, go on."), steps };
                    gateway.scope = { ...(gateway.scope as TurnScope), turn: behind };
                    // A task that was stopped behind a tool's result leaves that result to the next prompt's message.
                    const messages = [
                        ask,
                        { role: "assistant", content: [use("t1", "eidnara_search", {})] },
                        { role: "user", content: [result("t1", "found"), ...text(behind.user)] },
                    ];
                    const sent = await fetch(`${gateway.http1Url}/model/x/converse`, {
                        method: "POST",
                        body: JSON.stringify({ messages, toolConfig: bash }),
                    });
                    expect(await sent.text()).toContain('"text":"Going on."');
                    expect(heard.map(({ record }) => record.caller)).toEqual(["main_scripted"]);
                    expect(gateway.scriptMismatches).toBe(0);
                },
            ));

        describe("behind a compaction of the harness's own", () => {
            const says = (role: string, value: string) => ({ role, content: text(value) });
            const summary = [
                says("user", "An invented question."),
                says("assistant", "An invented summary."),
            ];
            const followUp = says("user", "An invented word to go on.");
            const called = (id: string) => [
                { role: "assistant", content: [use(id, "bash", { command: "ls one" })] },
                { role: "user", content: [result(id, "one")] },
            ];
            const listed = called("t1");
            const bashStep = (command: string) => ({
                kind: "tool" as const,
                tool: "bash" as const,
                command,
                description: "Lists.",
            });
            const twoLists = [
                bashStep("ls one"),
                bashStep("ls two"),
                { kind: "text" as const, text: "Two files." },
            ];

            /** The answer to `messages` in a turn of history with `steps`, who asked, and what was counted and forwarded. */
            async function answered(steps: Turn["steps"], messages: object[], user = prompt) {
                let forwarded = 0;
                let met = {};
                await withGateway(
                    async () => ({ usage: {}, forwarded: ++forwarded }),
                    async (gateway, _, heard) => {
                        const lived = { ...turn(user), steps };
                        gateway.scope = { ...(gateway.scope as TurnScope), turn: lived };
                        const sent = await fetch(`${gateway.http1Url}/model/x/converse`, {
                            method: "POST",
                            body: JSON.stringify({ messages, toolConfig: bash }),
                        });
                        const events = await sent.text();
                        const callers = heard.map(({ record }) => record.caller);
                        met = { events, callers, count: gateway.scriptMismatches, forwarded };
                    },
                );
                return met;
            }

            it("goes on with the next step where the harness sums up a turn with its prompt and asks on", () =>
                withGateway(
                    async () => ({ usage: {} }),
                    async (gateway) => {
                        const ask = says("user", prompt);
                        const lived = { ...turn(prompt), steps: twoLists };
                        gateway.scope = { ...(gateway.scope as TurnScope), turn: lived };
                        const gone = [...summary, followUp];
                        const served: string[] = [];
                        const asking = async (messages: object[]) => {
                            const sent = await fetch(`${gateway.http1Url}/model/x/converse`, {
                                method: "POST",
                                body: JSON.stringify({ messages, toolConfig: bash }),
                            });
                            const text = await sent.text();
                            served.push(/ls one|ls two|Two files/.exec(text)?.[0] ?? "nothing");
                        };
                        await asking([ask]);
                        await asking([ask, ...listed]);
                        // The prompt is gone ahead of the turn's last step, and once more behind it.
                        await asking(gone);
                        await asking(gone);
                        expect(served).toEqual(["ls one", "ls two", "Two files", "Two files"]);
                        // And with a tool still to call.
                        gateway.scope = { ...(gateway.scope as TurnScope), key: "0:2" };
                        await asking([ask]);
                        await asking(gone);
                        await asking([...gone, ...listed]);
                        expect(served.slice(4)).toEqual(["ls one", "ls two", "Two files"]);
                        expect(gateway.scriptMismatches).toBe(0);
                        // Pi keeps its summary in a message of the user's, which can quote the prompt that it took away.
                        gateway.scope = { ...(gateway.scope as TurnScope), key: "0:4" };
                        await asking([ask]);
                        await asking([
                            says("user", `${PI_COMPACTED}\n\n<summary>\n${prompt}\n</summary>`),
                            ...listed,
                        ]);
                        await asking([
                            says("user", `${PI_COMPACTED}\n\n<summary>\n${prompt}\n</summary>`),
                        ]);
                        expect(served.slice(7)).toEqual(["ls one", "ls two", "Two files"]);
                        // Such a request lacks the turn's prompt, whatever its summary quotes.
                        expect(gateway.mainRequest("0:4")).toBeUndefined();
                        expect(gateway.scriptMismatches).toBe(0);
                        // A turn of which nothing was served holds its prompt, or the request is none of it.
                        gateway.scope = { ...(gateway.scope as TurnScope), key: "0:3" };
                        await asking(gone);
                        expect([served.at(-1), gateway.scriptMismatches]).toEqual(["nothing", 1]);
                    },
                ));

            it("serves the last text again to a turn whose steps are done", async () => {
                const steps = [bashStep("ls one"), { kind: "text" as const, text: "One file." }];
                const messages = [
                    ...summary,
                    says("user", "An earlier prompt."),
                    says("assistant", "An earlier answer."),
                    ask,
                    ...listed,
                    says("assistant", "One file."),
                    followUp,
                ];
                expect(await answered(steps, messages)).toEqual({
                    events: expect.stringContaining('"text":"One file."'),
                    callers: ["main_scripted"],
                    count: 0,
                    forwarded: 0,
                });
            });

            it("serves its text again to a turn with no tool step, also where the prompt stands among other text", async () => {
                const steps = [{ kind: "text" as const, text: "Noted." }];
                const among = text(`An invented lead. ${prompt} An invented aside.`);
                const beside = {
                    role: "user",
                    content: [...text("An invented memory."), ...among],
                };
                for (const asked of [ask, beside]) {
                    const messages = [...summary, asked, says("assistant", "Noted."), followUp];
                    expect(await answered(steps, messages)).toEqual({
                        events: expect.stringContaining('"text":"Noted."'),
                        callers: ["main_scripted"],
                        count: 0,
                        forwarded: 0,
                    });
                }
            });

            it("answers a turn that is done as ended where its last step is a tool call or it has none", async () => {
                for (const steps of [[bashStep("ls one")], []]) {
                    const behind = steps.length > 0 ? listed : [];
                    const messages = [...summary, ask, ...behind, followUp];
                    expect(await answered(steps, messages)).toEqual({
                        events: expect.stringContaining('"text":"Done."'),
                        callers: ["main_scripted"],
                        count: 0,
                        forwarded: 0,
                    });
                }
            });

            it("goes on with the next step of a turn that it stands in", async () => {
                // A workflow may ask one prompt twice: the call of the earlier turn is no step of this one.
                const earlier = [ask, ...called("t0"), says("assistant", "An earlier answer.")];
                // Where the compaction falls inside a turn, the harness's message comes in one message with the tool's result.
                const joined = {
                    role: "user",
                    content: [result("t1", "one"), ...followUp.content],
                };
                for (const behind of [
                    [...listed, followUp],
                    [listed[0], joined],
                ]) {
                    const messages = [...summary, ...earlier, ask, ...behind];
                    expect(await answered(twoLists, messages)).toEqual({
                        events: expect.stringContaining("ls two"),
                        callers: ["main_scripted"],
                        count: 0,
                        forwarded: 0,
                    });
                }
                const second = [
                    { role: "assistant", content: [use("t2", "bash", { command: "ls two" })] },
                    { role: "user", content: [result("t2", "two")] },
                ];
                const grouped = [
                    {
                        role: "assistant",
                        content: ["ls one", "ls two"].map((command, i) =>
                            use(`t${i}`, "bash", { command }),
                        ),
                    },
                    { role: "user", content: [result("t0", "one"), result("t1", "two")] },
                ];
                for (const behind of [
                    [...listed, followUp, ...second],
                    [...grouped, followUp],
                ]) {
                    expect(await answered(twoLists, [...summary, ask, ...behind])).toEqual({
                        events: expect.stringContaining('"text":"Two files."'),
                        callers: ["main_scripted"],
                        count: 0,
                        forwarded: 0,
                    });
                }
            });

            it("counts a summary behind the turn's prompt for no step", async () => {
                const messages = [ask, ...listed, ...summary, followUp];
                expect(await answered(twoLists, messages)).toEqual({
                    events: expect.stringContaining("ls two"),
                    callers: ["main_scripted"],
                    count: 0,
                    forwarded: 0,
                });
            });

            it("reads the user's last text where no message of the user holds a long prompt whole", async () => {
                const opening = "An invented prompt of many words. ".repeat(3);
                const steps = [{ kind: "text" as const, text: "Going on." }];
                const messages = [...summary, says("user", `${opening}One tail.`)];
                expect(await answered(steps, messages, `${opening}Another tail.`)).toEqual({
                    events: expect.stringContaining('"text":"Going on."'),
                    callers: ["main_scripted"],
                    count: 0,
                    forwarded: 0,
                });
                const older = [...messages, followUp];
                expect(await answered(steps, older, `${opening}Another tail.`)).toMatchObject({
                    callers: ["main"],
                    count: 1,
                    forwarded: 1,
                });
            });

            it("forwards and counts a request in which no message of the user holds the turn's prompt", async () => {
                const steps = [{ kind: "text" as const, text: "Going on." }];
                const quoting = [says("user", "An invented question."), says("assistant", prompt)];
                for (const opening of [summary, quoting]) {
                    expect(await answered(steps, [...opening, followUp])).toEqual({
                        events: expect.not.stringContaining("Going on."),
                        callers: ["main"],
                        count: 1,
                        forwarded: 1,
                    });
                }
            });
        });
    });
});
