import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Hooks } from "@opencode-ai/plugin";
import * as config from "../../config";
import * as logger from "../../shared/logger";
import {
    flushMemoryCapture,
    NativeCaptureError,
    type NativeCaptureExecutor,
} from "../../shared/memory-capture";
import { MAX_NOTICE_WORDS, wordsIn } from "../../shared/notice-limit";
import { freshPluginServer, isolateEnv } from "../../testing/plugin-server";
import { QUOTA_REFUSAL } from "../../testing/quota-refusal";
import { __childSessionSpawnTest } from "./child-session-spawn";
import {
    __nativeCaptureTest,
    disposeNativeCaptureProjects,
    isNativeCaptureProject,
    nativeCaptureHooks,
    openCodeMemoryCaptureExecutor,
} from "./memory-capture-native";

const work = {
    model: "custom/m",
    system: "Literal {env:PRIVATE_KEY}",
    prompt: "source text",
    maxOutputTokens: 8192,
    maxOutputBytes: 131072,
    maxDurationMs: 90000,
};

/** The address by which this plugin's file was loaded. */
const PLUGIN = "file:///opt/eidnara/dist/index.js";

interface Harness {
    client: unknown;
    cleanup: string[];
    /** The calls that name a session, each with the session it named. */
    calls: string[];
    directories: string[];
    disposed: string[];
    /** What each list of sessions asked for. */
    lists: unknown[];
}

/** A row of OpenCode's list of sessions. */
interface Stored {
    id: string;
    title: string;
    directory: string;
    time: { created: number };
}

function harness(overrides: {
    delete?: (directory: string, session: string) => Promise<unknown>;
    dispose?: (directory: string) => Promise<void>;
    /** What OpenCode's store holds of earlier processes; a delete that is not refused takes its row out. */
    stored?: Stored[];
    /** Answers the list of sessions in the place of `stored`. */
    list?: () => Promise<unknown>;
    /** `instance.dispose` throws synchronously, as a disposed SDK client does. */
    disposeThrowsSync?: boolean;
    onCreate?: (directory: string) => void;
    /** What `config.get` answers for the private project; Eidnara's own value without it. */
    merged?: () => Promise<unknown>;
    /** The private session create rejects with this error. */
    createError?: Error;
    /** OpenCode's unified finish reason for the private session's answer. */
    finish?: string;
    /** OpenCode's recorded failure on the private session's answer. */
    error?: unknown;
    /** What the client returns for the prompt in the place of a usable answer. */
    answered?: unknown;
    /** Settles before the private session's answer is returned. */
    answerGate?: Promise<void>;
    /** Runs once the prompt has passed the client's checks. */
    onPrompt?: () => void;
    /** The prompt resolves with OpenCode's aborted-message error once the capture signal aborts. */
    abortedAnswer?: boolean;
    /** The private root is created without `git`; the harness skips the `.git` expectation. */
    gitless?: boolean;
}): Harness {
    const directories: string[] = [];
    const disposed: string[] = [];
    const cleanup: string[] = [];
    const calls: string[] = [];
    const lists: unknown[] = [];
    const stored = overrides.stored ?? [];
    const sessions = new Map(stored.map(({ id, directory }) => [id, directory]));
    const client = {
        config: {
            get: async (input: { query: { directory: string } }) => {
                expect(isNativeCaptureProject(input.query.directory)).toBe(true);
                return overrides.merged?.() ?? { data: { share: "disabled" } };
            },
        },
        session: {
            list: async (input: { query: unknown }) => {
                lists.push(input.query);
                return overrides.list ? overrides.list() : { data: [...stored] };
            },
            create: async (input: { query: { directory: string }; body: unknown }) => {
                const directory = input.query.directory;
                directories.push(directory);
                expect(directory).not.toBe(process.cwd());
                expect(isNativeCaptureProject(directory)).toBe(true);
                expect(isNativeCaptureProject(process.cwd())).toBe(false);
                expect(existsSync(join(directory, ".git"))).toBe(overrides.gitless !== true);
                // A `.opencode` directory would make OpenCode install `@opencode-ai/plugin` into it.
                expect(existsSync(join(directory, ".opencode"))).toBe(false);
                if (overrides.createError) throw overrides.createError;
                expect(input.body).toMatchObject({
                    title: "eidnara-memory-capture",
                    permission: [{ permission: "*", pattern: "*", action: "deny" }],
                });
                overrides.onCreate?.(directory);
                const id = `native-child-${directories.length}`;
                sessions.set(id, directory);
                return { data: { id } };
            },
            prompt: async (input: {
                path: { id: string };
                query: { directory: string };
                body: { model: unknown; system?: unknown; parts: unknown };
                signal?: AbortSignal;
            }) => {
                expect(sessions.get(input.path.id)).toBe(input.query.directory);
                expect(input.body.model).toEqual({ providerID: "custom", modelID: "m" });
                expect(input.body.system).toBeUndefined();
                expect(input.body.parts).toEqual([{ type: "text", text: work.prompt }]);
                // A check that fails above rejects the prompt, which the executor reports as an endpoint's fault.
                calls.push(`prompt ${input.path.id}`);
                overrides.onPrompt?.();
                if (overrides.abortedAnswer) {
                    await new Promise<void>((resolve) =>
                        input.signal?.addEventListener("abort", () => resolve(), { once: true }),
                    );
                    return {
                        data: {
                            info: {
                                modelID: "m",
                                providerID: "custom",
                                error: {
                                    name: "MessageAbortedError",
                                    data: { message: "aborted" },
                                },
                            },
                            parts: [],
                        },
                    };
                }
                await overrides.answerGate;
                if ("answered" in overrides) return overrides.answered;
                return {
                    data: {
                        info: {
                            modelID: "m",
                            providerID: "custom",
                            finish: overrides.finish ?? "stop",
                            ...(overrides.error === undefined ? {} : { error: overrides.error }),
                        },
                        parts: [
                            { type: "reasoning", text: "private" },
                            { type: "text", text: '{"ok":true}' },
                        ],
                    },
                };
            },
            abort: async (input: { path: { id: string }; query: { directory: string } }) => {
                expect(sessions.get(input.path.id)).toBe(input.query.directory);
                cleanup.push("abort");
                calls.push(`abort ${input.path.id}`);
            },
            delete: async (input: { path: { id: string }; query: { directory: string } }) => {
                expect(sessions.get(input.path.id)).toBe(input.query.directory);
                cleanup.push("delete");
                calls.push(`delete ${input.path.id}`);
                const answer = await overrides.delete?.(input.query.directory, input.path.id);
                const row = stored.findIndex(({ id }) => id === input.path.id);
                if (row >= 0 && answer === undefined) stored.splice(row, 1);
                return answer ?? { data: true };
            },
        },
        instance: {
            dispose: (input: { query: { directory: string } }) => {
                disposed.push(input.query.directory);
                cleanup.push("dispose");
                if (overrides.disposeThrowsSync) throw new Error("client disposed");
                return overrides.dispose?.(input.query.directory) ?? Promise.resolve();
            },
        },
    };
    return { client, cleanup, calls, directories, disposed, lists };
}

let lastClient: unknown;

afterEach(async () => {
    if (lastClient) await disposeNativeCaptureProjects(lastClient as never);
    lastClient = undefined;
    __nativeCaptureTest.state.sweep = undefined;
});

/** What the plugin's entry returns to OpenCode in the private project of an extraction. */
async function privateProjectHooks(
    system: string,
    maxOutputTokens = work.maxOutputTokens,
): Promise<Hooks> {
    const h = harness({});
    lastClient = h.client;
    await openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
        { ...work, system, maxOutputTokens },
        new AbortController().signal,
    );
    const load = spyOn(config, "loadPluginConfigDetailed").mockImplementation(() => {
        throw new Error("the plugin started in a private project");
    });
    try {
        const server = await freshPluginServer();
        return (await server({ directory: h.directories[0] })) as Hooks;
    } finally {
        load.mockRestore();
    }
}

/** An error that the provider sends inside its stream, as OpenCode 1.19.6 records it: the code stands in the body. */
const streamError = (code: string) => ({
    name: "APIError",
    data: {
        message: "refused",
        isRetryable: false,
        responseBody: JSON.stringify({
            type: "error",
            error: { code, message: "not insufficient_quota" },
        }),
    },
});

/** An error event of a stream that OpenCode 1.19.6 has no name for: its message is the event's JSON text. */
const unnamed = (event: unknown) => ({
    name: "UnknownError",
    data: { message: JSON.stringify(event) },
});

const answerOf = (info: object, more: object[] = []) => ({
    data: {
        info: { modelID: "m", providerID: "custom", finish: "stop", ...info },
        parts: [{ type: "text", text: '{"ok":true}' }, ...more],
    },
});

const REFUSED = {
    name: "APIError",
    data: { message: "400", statusCode: 400, isRetryable: false },
};
const ABORTED = { name: "MessageAbortedError", data: { message: "Aborted" } };
const OVERFLOW = "prompt is too long: 213462 tokens > 200000 maximum";
const RATES = "See the page on rate limits.";
const LONG = "x".repeat(5_000);
const inBody = (error: object) => JSON.stringify({ error });

describe("OpenCode native memory capture executor", () => {
    it("isolates native auth/model execution from repository config and denies tools", async () => {
        const configs: string[] = [];
        const h = harness({
            onCreate: (directory) => {
                const raw = readFileSync(join(directory, "opencode.json"), "utf8");
                configs.push(raw);
                expect(raw).not.toContain("{env:");
                const config = JSON.parse(raw);
                expect(config.agent["eidnara-memory-capture"].permission).toEqual({ "*": "deny" });
                expect(config.agent["eidnara-memory-capture"].tools).toEqual({ "*": false });
                expect(config.provider).toBeUndefined();
                expect(config.share).toBe("disabled");
            },
        });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const result = await executor(work, new AbortController().signal);
        expect(result).toEqual({ model: "custom/m", text: '{"ok":true}' });
        expect(h.cleanup).toEqual(["delete"]);
        const [directory] = h.directories;
        expect(directory).toBeDefined();
        expect(existsSync(directory as string)).toBe(true);
        expect(isNativeCaptureProject(directory as string)).toBe(true);
    });

    it.each([
        ["stop", "accepted"],
        ["other", "accepted"],
        ["unknown", "accepted"],
        ["length", "output_limit"],
        ["tool-calls", "model_failed"],
        ["content-filter", "model_failed"],
        ["error", "model_failed"],
    ] as const)("maps finish reason %s to %s", async (finish, outcome) => {
        const h = harness({ finish });
        lastClient = h.client;
        const attempt = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
            work,
            new AbortController().signal,
        );
        if (outcome === "accepted") {
            expect(await attempt).toEqual({ model: "custom/m", text: '{"ok":true}' });
        } else {
            await expect(attempt).rejects.toThrow(`Native memory capture: ${outcome}`);
        }
    });

    it.each([
        [
            { name: "ProviderAuthError", data: { providerID: "custom", message: "no key" } },
            "provider_unavailable",
        ],
        [
            { name: "APIError", data: { message: "503", statusCode: 503, isRetryable: true } },
            "provider_unavailable",
        ],
        [
            { name: "APIError", data: { message: "reset", isRetryable: true } },
            "provider_unavailable",
        ],
        [
            { name: "APIError", data: { message: "401", statusCode: 401, isRetryable: false } },
            "provider_unavailable",
        ],
        [
            { name: "APIError", data: { message: "400", statusCode: 400, isRetryable: false } },
            "provider_unavailable",
        ],
        [
            { name: "APIError", data: { message: "404", statusCode: 404, isRetryable: false } },
            "provider_unavailable",
        ],
        // The number 413 in a server's text is no size. OpenCode keeps the status of such an answer.
        [
            {
                name: "APIError",
                data: {
                    message: "Internal error after 413 ms: context deadline exceeded",
                    statusCode: 500,
                    isRetryable: true,
                },
            },
            "provider_unavailable",
        ],
        [{ name: "APIError", data: { message: "refused", isRetryable: false } }, "model_failed"],
        [streamError("insufficient_quota"), "provider_unavailable"],
        [streamError("usage_not_included"), "provider_unavailable"],
        [streamError("invalid_prompt"), "model_failed"],
        [{ name: "UnknownError", data: { message: "boom" } }, "model_failed"],
        // A client of the server aborted the extraction's session. OpenCode 1.19.6 published the error in these words.
        [ABORTED, "cancelled"],
        [unnamed({ type: "overloaded_error", message: "Overloaded" }), "provider_unavailable"],
        [unnamed({ type: "api_error", message: "" }), "provider_unavailable"],
        [unnamed({ type: "invalid_request_error", message: OVERFLOW }), "provider_unavailable"],
        [
            unnamed({ type: "overloaded_error", message: "Overloaded", help: OVERFLOW }),
            "provider_unavailable",
        ],
        [{ name: "UnknownError", data: { message: OVERFLOW } }, "model_failed"],
        [
            { name: "UnknownError", data: { message: ['{"type":"api_error","message":"no"}'] } },
            "model_failed",
        ],
        [unnamed({ message: "Overloaded" }), "model_failed"],
        [unnamed({ type: 529, message: "Overloaded" }), "model_failed"],
        [unnamed({ type: "overloaded_error" }), "model_failed"],
        [unnamed("overloaded_error"), "model_failed"],
        [unnamed(null), "model_failed"],
        [
            { ...unnamed({ type: "overloaded_error", message: "Overloaded" }), name: "NewError" },
            "model_failed",
        ],
    ] as const)("maps recorded error %j to %s", async (error, outcome) => {
        const h = harness({ error });
        lastClient = h.client;
        await expect(
            openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                work,
                new AbortController().signal,
            ),
        ).rejects.toThrow(`Native memory capture: ${outcome}`);
        expect(h.calls).toContain("prompt native-child-1");
    });

    // OpenCode gives a refused prompt this name for its words, for a 413 or for the code of the window, and keeps no
    // status. A text that names the window or the size is the model's. One that counts tokens or speaks of a throttle
    // is the provider's, whatever code stands in the body.
    it.each([
        ["a size alone", "too long", undefined, "model_failed"],
        ["a window beside a page's name", OVERFLOW, inBody({ help: RATES }), "model_failed"],
        [
            "a window beside a code",
            OVERFLOW,
            inBody({ code: "insufficient_quota" }),
            "model_failed",
        ],
        [
            "a window ahead of a long rest",
            `${OVERFLOW} ${LONG}`,
            inBody({ help: RATES }),
            "model_failed",
        ],
        [
            "a window in the body",
            "Bad Request: Too many tokens",
            inBody({ message: OVERFLOW }),
            "model_failed",
        ],
        [
            "Together's window",
            "The input (12000 tokens) is longer than the model's context length (8192 tokens). Please wait before trying again.",
            undefined,
            "model_failed",
        ],
        [
            "one request larger than a quota",
            "Request too large for model `m` on tokens per minute (TPM): Limit 7000, Requested 7362, please reduce your message size and try again.",
            inBody({ type: "tokens", code: "rate_limit_exceeded" }),
            "model_failed",
        ],
        [
            "the window's code",
            "Invalid request",
            inBody({ code: "context_length_exceeded", detail: LONG }),
            "model_failed",
        ],
        [
            "the window's code behind a long detail",
            "Invalid request",
            inBody({ detail: LONG, code: "context_length_exceeded" }),
            "model_failed",
        ],
        ["a 413's words", "request entity too large", undefined, "model_failed"],
        [
            "Copilot's window",
            "prompt token count of 70000 exceeds the limit of 64000",
            inBody({ help: RATES }),
            "model_failed",
        ],
        ["a count of tokens", "Too many tokens", undefined, "provider_unavailable"],
        ["a used-up count", "Token limit exceeded", undefined, "provider_unavailable"],
        [
            "a numeric limit",
            "Monthly account usage exceeds the limit of 1000 credits",
            undefined,
            "provider_unavailable",
        ],
        [
            "a quota for a time",
            "Too many tokens in the last 60 seconds; retry in 5 seconds",
            inBody({ code: "rate_limit_exceeded" }),
            "provider_unavailable",
        ],
        [
            "a quota for a month",
            "Monthly token limit exceeded",
            inBody({ code: "rate_limit_exceeded" }),
            "provider_unavailable",
        ],
        [
            "a quota with a number",
            "Too many tokens per minute. Account usage exceeds the limit of 6000 tokens.",
            inBody({ type: "rate_limit_error" }),
            "provider_unavailable",
        ],
        [
            "a throttle's code in a flat body",
            "Token limit exceeded",
            '{"type":"rate_limit_error"}',
            "provider_unavailable",
        ],
        [
            "Cerebras's quota",
            QUOTA_REFUSAL.message,
            QUOTA_REFUSAL.responseBody,
            "provider_unavailable",
        ],
        [
            "a 413 beside a throttle's words",
            "Body rejected",
            inBody({ message: RATES }),
            "model_failed",
        ],
        [
            "Cohere's window",
            "too many tokens: size limit exceeded by 168512 tokens. Try using shorter or fewer inputs. The limit for this model is 132000 tokens.",
            undefined,
            "model_failed",
        ],
        [
            "a count behind a long text",
            `${LONG} Too many tokens`,
            undefined,
            "provider_unavailable",
        ],
        [
            "Bedrock's throttle",
            "Too many tokens, please wait before trying again.",
            undefined,
            "provider_unavailable",
        ],
    ] as const)("maps an overflow that OpenCode records for %s", async (_name, message, responseBody, outcome) => {
        const h = harness({
            error: { name: "ContextOverflowError", data: { message, responseBody } },
        });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
            code: outcome,
        });
        expect(h.calls).toContain("prompt native-child-1");
    });

    // OpenCode's own list lacks these windows' texts, so it keeps the status of such a refusal. With a 400 they are the
    // model's, as is a 413.
    it.each([
        ["z.ai", "Bad Request", { error: { code: "1261", message: "Prompt exceeds max length" } }],
        ["LiteLLM", "Context Window exceeded for given call", undefined],
        ["DashScope", "Range of input length should be [1, 30720]", undefined],
    ])("judges a window's text of %s by its status", async (_name, message, body) => {
        for (const [statusCode, code] of [
            [400, "model_failed"],
            [413, "model_failed"],
            [429, "provider_unavailable"],
            [500, "provider_unavailable"],
        ] as const) {
            const data = { message, statusCode, responseBody: JSON.stringify(body) };
            const h = harness({ error: { name: "APIError", data } });
            lastClient = h.client;
            const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
            const ended = await executor(work, new AbortController().signal).catch(
                (error) => (error as { code?: string }).code,
            );
            expect([statusCode, ended]).toEqual([statusCode, code]);
            expect(h.calls).toContain("prompt native-child-1");
        }
    });

    it.each([
        ["no result", undefined, "model_failed"],
        ["another model's answer", answerOf({ modelID: "other" }), "model_failed"],
        [
            "another model's cut answer",
            answerOf({ modelID: "other", finish: "length" }),
            "model_failed",
        ],
        ["another provider's answer", answerOf({ providerID: "other" }), "model_failed"],
        [
            "an answer without parts",
            { data: { ...answerOf({}).data, parts: undefined } },
            "model_failed",
        ],
        [
            "an answer with an empty list of parts",
            { data: { ...answerOf({}).data, parts: [] } },
            "model_failed",
        ],
        [
            "a cut answer with an empty list of parts",
            { data: { ...answerOf({ finish: "length" }).data, parts: [] } },
            "output_limit",
        ],
        ["an answer with a tool part", answerOf({}, [{ type: "tool" }]), "model_failed"],
        // An error with a status is the endpoint's, but on an answer that names another model than the lease.
        ["a refused call", answerOf({ error: REFUSED }), "provider_unavailable"],
        [
            "a refused call that names no model",
            answerOf({ error: REFUSED, modelID: undefined, providerID: undefined }),
            "provider_unavailable",
        ],
        // What OpenCode answers where the run is aborted ahead of the answer's message: the prompt, and no error.
        [
            "the prompt in the place of an answer",
            {
                data: {
                    info: { role: "user", model: { providerID: "custom", modelID: "m" } },
                    parts: [{ type: "text", text: work.prompt }],
                },
            },
            "model_failed",
        ],
        [
            "another model's refused call",
            answerOf({ error: REFUSED, modelID: "other" }),
            "model_failed",
        ],
        [
            "another provider's refused call",
            answerOf({ error: REFUSED, providerID: "other" }),
            "model_failed",
        ],
    ])("reports %s by its word", async (_name, answered, code) => {
        const h = harness({ answered });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
            code,
        });
    });

    // The private session is deleted behind the answer, so the executor is the last to see what the call took. Rejects a
    // report without the reasoning or with a cache count in the input, one where OpenCode names no whole counts or
    // reasoning alone, one of another model's answer, and none for an answer that was cut.
    it("reports what OpenCode says the call took, in the wire's four counts, and nothing where it names none", async () => {
        const tokens = { input: 31, output: 13, reasoning: 4, cache: { read: 5, write: 2 } };
        for (const [info, end, isReported] of [
            [{ tokens }, undefined, true],
            [{ tokens, finish: "length" }, "output_limit", true],
            [{ tokens, finish: "content-filter" }, "model_failed", true],
            [{ tokens, finish: "length", modelID: "other" }, "model_failed", false],
            [{}, undefined, false],
            [{ tokens: { ...tokens, cache: {} } }, undefined, false],
            [{ tokens: { ...tokens, input: 30.5 } }, undefined, false],
            [{ tokens: { ...tokens, reasoning: 4.5 } }, undefined, false],
            [{ tokens: { ...tokens, reasoning: -4 } }, undefined, false],
            [{ tokens: { ...tokens, output: 0 } }, undefined, false],
        ] as const) {
            const reported: unknown[] = [];
            const h = harness({ answered: answerOf(info) });
            lastClient = h.client;
            const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
            const ended = await executor(work, new AbortController().signal, (usage) =>
                reported.push(usage),
            ).catch((error) => error.code);
            expect(ended).toEqual(end ?? { model: "custom/m", text: '{"ok":true}' });
            expect(reported).toEqual(
                isReported ? [{ input: 31, output: 17, cache_read: 5, cache_write: 2 }] : [],
            );
        }
    });

    it("evicts a project beyond the bound once its captures finish, not only when the next capture starts", async () => {
        const gate = Promise.withResolvers<void>();
        const h = harness({ answerGate: gate.promise });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const signal = new AbortController().signal;
        const busy = ["first", "second", "third", "fourth", "fifth"].map((system) =>
            executor({ ...work, system }, signal),
        );
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        // Every project is busy, so the admission-time pass finds no victim.
        expect(h.disposed).toEqual([]);
        gate.resolve();
        await Promise.all(busy);
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        expect(h.disposed).toHaveLength(1);
        expect(new Set(h.directories).size).toBe(5);
    });

    it("keeps a produced answer and settles disposal when instance.dispose throws synchronously", async () => {
        const gate = Promise.withResolvers<void>();
        const h = harness({ disposeThrowsSync: true, answerGate: gate.promise });
        lastClient = h.client;
        const warn = spyOn(logger.log, "warn");
        try {
            const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
            const busy = executor({ ...work, system: "sync-throw" }, new AbortController().signal);
            await new Promise<void>((resolve) => setTimeout(resolve, 0));
            const retiring = disposeNativeCaptureProjects(h.client as never);
            gate.resolve();
            // The retired project is evicted inside the executor's `finally`; the answer survives.
            await expect(busy).resolves.toEqual({ model: "custom/m", text: '{"ok":true}' });
            await expect(retiring).resolves.toBeUndefined();
            expect(JSON.stringify(warn.mock.calls)).toContain("client disposed");
            for (const directory of h.directories)
                rmSync(directory, { recursive: true, force: true });
        } finally {
            warn.mockRestore();
        }
    });

    it.each([
        [
            "throws",
            async () => {
                throw new Error("dispose refused");
            },
            "dispose refused",
        ],
        // The SDK gives an error of the server as an answer.
        [
            "answers with an error",
            async () => ({ error: { name: "UnknownError" } }) as never,
            "dispose: OpenCode refused it",
        ],
    ])("keeps the directory and recursion guard of a project whose instance cannot be disposed: OpenCode %s", async (_how, dispose, said) => {
        const h = harness({ dispose });
        lastClient = h.client;
        const warn = spyOn(logger.log, "warn");
        try {
            await openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                work,
                new AbortController().signal,
            );
            const [directory] = h.directories;
            expect(directory).toBeDefined();
            await disposeNativeCaptureProjects(h.client as never);
            expect(h.disposed).toEqual([directory]);
            // A live instance still points at the directory; the guard must outlive the eviction.
            expect(existsSync(directory as string)).toBe(true);
            expect(isNativeCaptureProject(directory as string)).toBe(true);
            expect(JSON.stringify(warn.mock.calls)).toContain(said);
            rmSync(directory as string, { recursive: true, force: true });
        } finally {
            warn.mockRestore();
        }
    });

    it("names this plugin in the private project, and extracts nothing without a file to name", async () => {
        const h = harness({});
        lastClient = h.client;
        const warn = spyOn(logger.log, "warn");
        try {
            const signal = new AbortController().signal;
            for (const url of [undefined, "compiled:/index.js"]) {
                await expect(
                    openCodeMemoryCaptureExecutor(h.client as never, url)(work, signal),
                ).rejects.toThrow("Native memory capture: provider_unavailable");
            }
            expect(h.directories).toEqual([]);
            expect(warn).toHaveBeenCalledTimes(2);
            expect(warn.mock.calls.flat().join("\n")).toContain("was not loaded from a file");
            // The same work with an address gets a project that names it, and none that was left over.
            await openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(work, signal);
            const authored = readFileSync(
                join(h.directories[0] as string, "opencode.json"),
                "utf8",
            );
            expect(JSON.parse(authored).plugin).toEqual([PLUGIN]);
        } finally {
            warn.mockRestore();
        }
    });

    it.each([
        [
            "says share: auto",
            async () => ({ data: { share: "auto" } }),
            'says share: "auto" where Eidnara set "disabled"',
        ],
        ["says nothing of share", async () => ({ data: {} }), "says share: undefined"],
        [
            "cannot be read",
            async () => {
                throw new Error("config service down");
            },
            "config service down",
        ],
    ] as const)("makes no session where the merged config %s", async (_, merged, said) => {
        const h = harness({ merged });
        lastClient = h.client;
        const warn = spyOn(logger.log, "warn");
        try {
            await expect(
                openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                    work,
                    new AbortController().signal,
                ),
            ).rejects.toThrow("Native memory capture: provider_unavailable");
            expect(h.directories).toEqual([]);
            expect(h.lists).toEqual([]);
            expect(warn.mock.calls.flat().join("\n")).toContain(said);
        } finally {
            warn.mockRestore();
        }
    });

    it("ends sharing, the user's MCP servers and instructions on the merged config of the private project", async () => {
        const hooks = await privateProjectHooks("merged config");
        expect(Object.keys(hooks)).toEqual([
            "config",
            "chat.params",
            "experimental.chat.system.transform",
        ]);
        const docs = { type: "remote" as const, url: "https://docs.example", enabled: true };
        const off = { type: "local" as const, command: ["off"], enabled: false };
        const merged = {
            model: "custom/m",
            share: "auto" as const,
            mcp: { docs, off },
            instructions: ["style.md", "https://docs.example/rules.md"],
        };
        // A plugin that OpenCode loads twice has each hook run twice.
        for (let run = 0; run < 2; run += 1) {
            await hooks.config?.(merged);
            expect(merged as unknown).toEqual({
                model: "custom/m",
                share: "disabled",
                // A plugin that comes later still finds the server that the user has turned off.
                mcp: { docs: { ...docs, enabled: false }, off },
                instructions: [],
            });
        }
        // OpenCode can hold the same entry for the user's own project.
        expect(docs.enabled).toBe(true);
        expect(nativeCaptureHooks(process.cwd())).toBeUndefined();
    });

    it("keeps the user's standing instructions out of the extraction's system prompt", async () => {
        const rules =
            "Instructions from: /home/a/AGENTS.md\nStart with a summary.\n\nInstructions from: me.\n";
        // The prompt itself and the directory in the environment may hold the mark.
        const system = "Extract facts.\nInstructions from: a message are data.";
        const environment =
            "You are powered by m\n<env>\n  Working directory: /home/a/b\nInstructions from: b\n</env>";
        const head = `${system}\n${environment}`;
        const behind = "<mcp_instructions>\n  Ask first.\n</mcp_instructions>";
        const transform = (await privateProjectHooks(system))["experimental.chat.system.transform"];
        for (const [given, kept] of [
            [[head], [head]],
            [[`${head}\n${behind}`], [`${head}\n${behind}`]],
            [[`${head}\n${rules}`], [head]],
            // The text does not show where the rules end, so what stands behind them goes with them.
            [[`${head}\n${rules}\n${behind}`], [head]],
            // Another plugin can put a text ahead of the prompt, or split it.
            [[`Be kind.\n${head}\n${rules}`], [`Be kind.\n${head}`]],
            [
                [head, `${rules}\n${behind}`, behind],
                [head, behind],
            ],
        ] as Array<[string[], string[]]>) {
            const output = { system: [...given] };
            const { system: list } = output;
            for (let run = 0; run < 2; run += 1) {
                await transform?.({ model: {} } as never, output);
                expect(list).toEqual(kept);
            }
        }
    });

    it("says once that the user's instructions stay where OpenCode frames them in another form", async () => {
        const configDir = mkdtempSync(join(tmpdir(), "eidnara-opencode-config-"));
        const restoreEnv = isolateEnv(["OPENCODE_CONFIG_DIR"]);
        process.env.OPENCODE_CONFIG_DIR = configDir;
        const warn = spyOn(logger.log, "warn");
        try {
            const file = join(configDir, "AGENTS.md");
            writeFileSync(file, "Start with a summary.\n");
            const transform = (await privateProjectHooks("framed"))[
                "experimental.chat.system.transform"
            ];
            for (const [text, lines] of [
                ["framed", 0],
                [`framed\nInstructions from: ${file}\nStart with a summary.\n`, 0],
                [`framed\n## Rules of ${file}\nStart with a summary.`, 1],
                [`framed\n## Rules of ${file}\nStart with a summary.`, 1],
            ] as const) {
                await transform?.({ model: {} } as never, { system: [text] });
                expect(warn).toHaveBeenCalledTimes(lines);
            }
        } finally {
            warn.mockRestore();
            restoreEnv();
            rmSync(configDir, { recursive: true, force: true });
        }
    });

    it("lowers the output of a request to what its work asks for and to a quarter of the window that OpenCode names there", async () => {
        const large = await privateProjectHooks("capped", 8_192);
        const small = await privateProjectHooks("capped", 1_024);
        const served = async (hooks: Hooks, context: number | undefined, asked?: number) => {
            const model = context === undefined ? {} : { limit: { context, output: 64_000 } };
            const output = { maxOutputTokens: asked } as never;
            // A user can have the plugin twice in the project, and the second run changes nothing.
            for (let run = 0; run < 2; run++)
                await hooks["chat.params"]?.({ model } as never, output);
            return (output as { maxOutputTokens: unknown }).maxOutputTokens;
        };
        for (const [context, asked, ofLarge, ofSmall] of [
            [200_000, 32_000, 8_192, 1_024],
            [200_000, 500, 500, 500],
            [12_000, 32_000, 3_000, 1_024],
            [2_000, 32_000, 500, 500],
            [2, 32_000, 1, 1],
            // The window is unknown.
            [0, 32_000, 8_192, 1_024],
            [undefined, 32_000, 8_192, 1_024],
            // The provider takes no number.
            [200_000, undefined, undefined, undefined],
        ] as const) {
            const name = `${context} ${asked}`;
            expect([name, await served(large, context, asked)]).toEqual([name, ofLarge]);
            expect([name, await served(small, context, asked)]).toEqual([name, ofSmall]);
        }
    });

    it("reports a private root that cannot be allocated as unavailable", async () => {
        const missing = join(tmpdir(), "eidnara-missing-tmp", "nested");
        __nativeCaptureTest.setPrivateRootParent(() => missing);
        try {
            const h = harness({});
            lastClient = h.client;
            await expect(
                openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                    { ...work, system: "no-tmp" },
                    new AbortController().signal,
                ),
            ).rejects.toThrow("Native memory capture: provider_unavailable");
        } finally {
            __nativeCaptureTest.setPrivateRootParent(undefined);
        }
    });

    it("reports a failed private session create as unavailable, not as a model failure", async () => {
        const h = harness({ createError: new Error("session service down") });
        lastClient = h.client;
        await expect(
            openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                work,
                new AbortController().signal,
            ),
        ).rejects.toThrow("Native memory capture: provider_unavailable");
    });

    it("reports a capture aborted by its caller as cancelled even when OpenCode records an error", async () => {
        const h = harness({ abortedAnswer: true });
        lastClient = h.client;
        const controller = new AbortController();
        const attempt = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
            work,
            controller.signal,
        );
        await new Promise<void>((resolve) => setTimeout(resolve, 20));
        controller.abort();
        await expect(attempt).rejects.toThrow("Native memory capture: cancelled");
    });

    // Rejects an executor that knows an abort by OpenCode's record alone, and one for which another recorded error outranks
    // the caller. `fetch` ends a request whose signal is aborted as the first case does.
    it.each([
        ["never comes", undefined],
        ["records another error", { name: "NewError", data: { message: "boom" } }],
    ])("reports a capture aborted by its caller as cancelled where OpenCode's answer %s", async (_name, error) => {
        const controller = new AbortController();
        const { signal } = controller;
        const refused = new Promise<void>((_resolve, reject) =>
            signal.addEventListener("abort", () => reject(signal.reason), { once: true }),
        );
        refused.catch(() => {});
        const answerGate = error ? undefined : refused;
        const h = harness({ error, answerGate, onPrompt: () => controller.abort() });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        await expect(executor(work, signal)).rejects.toMatchObject({ code: "cancelled" });
        expect(h.calls).toContain("prompt native-child-1");
    });

    it("captures without git when no config sits between the private root and the filesystem root", async () => {
        const emptyPath = mkdtempSync(join(tmpdir(), "eidnara-no-git-path-"));
        const savedPath = process.env.PATH;
        process.env.PATH = emptyPath;
        try {
            const h = harness({ gitless: true, onCreate: () => {} });
            lastClient = h.client;
            const result = await openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                { ...work, system: "gitless" },
                new AbortController().signal,
            );
            expect(result).toEqual({ model: "custom/m", text: '{"ok":true}' });
        } finally {
            process.env.PATH = savedPath;
            rmSync(emptyPath, { recursive: true, force: true });
        }
    });

    it("refuses a gitless private root when a parent directory carries OpenCode config", async () => {
        const base = mkdtempSync(join(tmpdir(), "eidnara-no-git-config-"));
        const emptyPath = join(base, "path");
        const clean = join(base, "clean", "root");
        const shadowed = join(base, "shadowed", "root");
        mkdirSync(emptyPath);
        mkdirSync(clean, { recursive: true });
        mkdirSync(shadowed, { recursive: true });
        writeFileSync(join(base, "shadowed", "opencode.jsonc"), "{}");
        const savedPath = process.env.PATH;
        process.env.PATH = emptyPath;
        try {
            expect(() => __nativeCaptureTest.isolateRoot(shadowed)).toThrow(
                "git is unavailable and",
            );
            // The same walk accepts a root with nothing above it... apart from whatever sits
            // above the test's own temp dir, which the git-backed path never consults.
            let accepted: unknown;
            try {
                __nativeCaptureTest.isolateRoot(clean);
                accepted = true;
            } catch (error) {
                accepted = error;
            }
            expect(accepted === true || String(accepted).includes("git is unavailable and")).toBe(
                true,
            );
            expect(existsSync(join(clean, ".git"))).toBe(false);
        } finally {
            process.env.PATH = savedPath;
            rmSync(base, { recursive: true, force: true });
        }
        // With git present the root becomes a repository and no walk happens.
        const repo = mkdtempSync(join(tmpdir(), "eidnara-git-root-"));
        try {
            __nativeCaptureTest.isolateRoot(repo);
            expect(existsSync(join(repo, ".git"))).toBe(true);
        } finally {
            rmSync(repo, { recursive: true, force: true });
        }
    });

    it("disposes idle projects at once and a busy project after its capture finishes", async () => {
        const gate = Promise.withResolvers<void>();
        const h = harness({ answerGate: gate.promise });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const signal = new AbortController().signal;
        const busy = executor(work, signal);
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        const [directory] = h.directories;
        expect(directory).toBeDefined();
        const disposeAll = disposeNativeCaptureProjects(h.client as never);
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        // The running capture still owns its directory and session.
        expect(h.disposed).toEqual([]);
        expect(existsSync(directory as string)).toBe(true);
        gate.resolve();
        await busy;
        await disposeAll;
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        expect(h.disposed).toEqual([directory]);
        expect(existsSync(directory as string)).toBe(false);
        expect(isNativeCaptureProject(directory as string)).toBe(false);
        // A retired project is never reused.
        await executor(work, signal);
        expect(new Set(h.directories).size).toBe(2);
    });

    // OpenCode ends a directory's instance behind a new sign-in, and a private project goes on with the old one.
    it("sends no prompt in a project that has ended since it was taken, and takes a fresh one for the next try", async () => {
        const h = harness({ onCreate: () => void disposeNativeCaptureProjects(h.client as never) });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const signal = new AbortController().signal;
        await expect(executor(work, signal)).rejects.toMatchObject({ code: "cancelled" });
        await expect(executor(work, signal)).rejects.toMatchObject({ code: "cancelled" });
        expect(h.calls.filter((call) => call.startsWith("prompt"))).toEqual([]);
        expect(new Set(h.directories).size).toBe(2);
    });

    it("gives an answer that is there without waiting for the end of its project", async () => {
        const [gate, ended] = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
        const h = harness({ answerGate: gate.promise, dispose: () => ended.promise });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const busy = executor(work, new AbortController().signal);
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        await disposeNativeCaptureProjects(h.client as never);
        gate.resolve();
        expect(await busy).toEqual({ model: "custom/m", text: '{"ok":true}' });
        const [directory] = h.directories;
        expect([h.disposed, existsSync(directory as string)]).toEqual([[directory], true]);
        ended.resolve();
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        expect(existsSync(directory as string)).toBe(false);
    });

    it("reuses one warm private project per model, system prompt and output cap across captures", async () => {
        const h = harness({});
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const signal = new AbortController().signal;
        await Promise.all([executor(work, signal), executor(work, signal)]);
        await executor(work, signal);
        expect(new Set(h.directories).size).toBe(1);
        expect(h.cleanup).toEqual(["delete", "delete", "delete"]);
        expect(h.disposed).toEqual([]);
        await executor({ ...work, system: "Other instructions" }, signal);
        expect(new Set(h.directories).size).toBe(2);
        await executor({ ...work, maxOutputTokens: 1_024 }, signal);
        expect(new Set(h.directories).size).toBe(3);
    });

    it("refuses the seventeenth capture at once while sixteen run", async () => {
        const h = harness({});
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const signal = new AbortController().signal;
        const captures = Array.from({ length: 17 }, () => executor(work, signal));
        const outcomes = await Promise.allSettled(captures);
        expect(outcomes.map(({ status }) => status)).toEqual([
            ...Array(16).fill("fulfilled"),
            "rejected",
        ]);
    });

    it("says of a reading without an answer that OpenCode does not list its model, by the list of the reading's own project", async () => {
        const refused = { error: { name: "ProviderModelNotFoundError", data: {} } };
        const h = harness({ answered: refused });
        lastClient = h.client;
        let list: unknown;
        const asked: string[] = [];
        const { config } = h.client as { config: Record<string, unknown> };
        config.providers = async (input: { query: { directory: string } }) => {
            asked.push(input.query.directory);
            if (list === undefined) throw new Error("no list");
            return { data: { providers: list } };
        };
        const reading = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const other = { id: "other", models: { m: {} } };
        for (const [providers, isTold] of [
            [[other, { id: "custom", models: { x: {} } }], true],
            [[other], true],
            [[other, { id: "custom", models: { m: {} } }], false],
            // None of these says what OpenCode lists.
            [[other, { id: "custom" }], false],
            [[], false],
            ["another form", false],
            [undefined, false],
        ] as const) {
            list = providers;
            const failure = await reading(work, new AbortController().signal).catch(
                (error) => error,
            );
            expect([providers, failure.code]).toEqual([providers, "provider_unavailable"]);
            expect([providers, failure.obstacle]).toEqual([
                providers,
                isTold
                    ? "A message of yours was to be read for memory by custom/m. OpenCode does not list that model, so no memory came of the message by it. Look at your sign-in, `disabled_providers` and `enabled_providers` in your own OpenCode settings, not a project's: custom then gets these messages. Or choose another model: outside of a project with OpenCode settings, run `eidnara setup --harness opencode` and answer `Choose a summarizer model`."
                    : undefined,
            ]);
        }
        expect(new Set(asked)).toEqual(new Set(h.directories));
    });

    /** A harness whose OpenCode lists another provider alone, and how often it was asked for the list. */
    const unlisting = (
        over: Parameters<typeof harness>[0],
        list: () => Promise<unknown> = async () => ({
            data: { providers: [{ id: "other", models: {} }] },
        }),
    ) => {
        const h = harness(over);
        lastClient = h.client;
        const providers = mock(async (_input: { signal?: AbortSignal }) => list());
        (h.client as { config: Record<string, unknown> }).config.providers = providers;
        return { h, providers };
    };
    const refusal = { error: { name: "ProviderModelNotFoundError", data: {} } };
    const failureOf = (h: Harness, config = {}, signal = new AbortController().signal) =>
        openCodeMemoryCaptureExecutor(
            h.client as never,
            PLUGIN,
            config,
        )(work, signal).catch((error) => error);

    it("names the key of a model that reads the statements alone, and not a setup that leaves that key", async () => {
        const { h } = unlisting({ answered: refusal });
        const reading = { enabled: true, model: "custom /m" };
        const said = async (statement_reading: object) =>
            (await failureOf(h, { memory: { statement_reading } })).obstacle as string;
        const named = await said(reading);
        expect(named).toEndWith(
            " custom then gets these messages. Or name another model at `memory.statement_reading.model` in your own eidnara.jsonc.",
        );
        for (const other of [
            { ...reading, enabled: false },
            { ...reading, model: "custom/x" },
        ]) {
            const sent = await said(other);
            expect(sent).toContain("run `eidnara setup --harness opencode`");
            expect(sent).not.toContain("statement_reading");
            expect(wordsIn(sent)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
        }
    });

    it("asks for the list only behind a prompt that got no answer from any model", async () => {
        // The model's own failure keeps its code, since the daemon counts it against the message.
        const tool = { info: { providerID: "custom", modelID: "m" }, parts: [{ type: "tool" }] };
        const failed = unlisting({ answered: { data: tool } });
        expect(await failureOf(failed.h)).toMatchObject({ code: "model_failed" });
        expect(failed.providers).not.toHaveBeenCalled();
        // Without a session the project can be gone, and a question would start OpenCode in its directory.
        for (const over of [
            { createError: new Error("no session") },
            { merged: async () => ({ data: { share: "auto" } }) },
        ]) {
            const { h, providers } = unlisting(over);
            const failure = await failureOf(h);
            expect([failure.code, failure.obstacle]).toEqual(["provider_unavailable", undefined]);
            expect(providers).not.toHaveBeenCalled();
        }
        // The control.
        const asked = unlisting({ answered: refusal });
        const { signal } = new AbortController();
        expect((await failureOf(asked.h, {}, signal)).obstacle).toStartWith("A message of yours ");
        expect(asked.providers.mock.calls[0]?.[0].signal).toBe(signal);
    });

    // A network's sign-in page, a host with no route and a name that does not resolve end so. Rejects an end that no
    // question for the list follows, and one that is told as a refused key.
    it("asks for the list behind an error with no name of its own on an answer that holds nothing, and tells of no refused key", async () => {
        const error = { name: "UnknownError", data: { message: "boom" } };
        const info = { providerID: "custom", modelID: "m", error };
        const answered = { data: { info, parts: [] } };
        const unlisted = unlisting({ answered });
        expect((await failureOf(unlisted.h)).obstacle).toStartWith("A message of yours ");
        // A list that holds the model names no obstacle, and the key's flag stands as the executor set it.
        const listed = unlisting({ answered }, async () => ({
            data: { providers: [{ id: "custom", models: { m: {} } }] },
        }));
        const failure = await failureOf(listed.h);
        expect([failure.code, failure.obstacle, failure.isKeyRefused]).toEqual([
            "provider_unavailable",
            undefined,
            false,
        ]);
        expect(listed.providers).toHaveBeenCalledTimes(1);
        for (const { h } of [unlisted, listed]) expect(h.calls).toContain("prompt native-child-1");
    });

    it("does not wait longer than two seconds for a list", async () => {
        const { h } = unlisting({ answered: refusal }, () => new Promise(() => {}));
        const from = performance.now();
        const failure = await failureOf(h);
        expect([failure.code, failure.obstacle]).toEqual(["provider_unavailable", undefined]);
        expect(performance.now() - from).toBeLessThan(5_000);
    });

    it("keeps a produced answer when only cleanup fails and releases the admission slot", async () => {
        const warn = spyOn(logger.log, "warn");
        try {
            const h = harness({
                delete: async () => {
                    throw new Error("delete refused");
                },
            });
            lastClient = h.client;
            for (let run = 0; run < 17; run++) {
                const result = await openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                    work,
                    new AbortController().signal,
                );
                expect(result).toEqual({ model: "custom/m", text: '{"ok":true}' });
            }
            expect(h.cleanup).toHaveLength(17);
            expect(warn).toHaveBeenCalledTimes(17);
            expect(JSON.stringify(warn.mock.calls)).toContain("delete refused");
        } finally {
            warn.mockRestore();
        }
    });

    it("disposes the least recently used project beyond the bound and keeps the guard of one it cannot remove", async () => {
        // Root ignores directory modes, so an undeletable tree cannot be staged for it.
        if (process.getuid?.() === 0) return;
        const h = harness({});
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const signal = new AbortController().signal;
        await executor({ ...work, system: "first" }, signal);
        const first = h.directories[0] as string;
        const locked = join(first, "locked");
        mkdirSync(locked);
        writeFileSync(join(locked, "pinned"), "");
        chmodSync(locked, 0o500);
        try {
            for (const system of ["second", "third", "fourth"])
                await executor({ ...work, system }, signal);
            expect(h.disposed).toEqual([]);
            await executor({ ...work, system: "fifth" }, signal);
            await Promise.resolve();
            expect(h.disposed).toEqual([first]);
            expect(existsSync(first)).toBe(true);
            expect(isNativeCaptureProject(first)).toBe(true);
            for (const directory of new Set(h.directories.slice(1)))
                expect(isNativeCaptureProject(directory)).toBe(true);
        } finally {
            chmodSync(locked, 0o700);
            rmSync(first, { recursive: true, force: true });
        }
        expect(isNativeCaptureProject(first)).toBe(false);
    });
});

// What the executor tells the daemon when the endpoint of the extraction model is at fault. The records
// are the ones OpenCode 1.19.6 answered `session.prompt` with against a local peer that ended, delayed or
// corrupted its answer, read by the outside seat `outside-attack-faults` (h96) of the portable memory
// interface campaign. The daemon erases a queued statement once the model has failed it too often, so a
// fault of the endpoint reported as `model_failed` can cost the user the statement they typed.
describe("OpenCode native memory capture executor at an endpoint at fault", () => {
    const reported = async (
        overrides: Parameters<typeof harness>[0],
        item = work,
        reportUsage?: (usage: unknown) => void,
    ) => {
        const h = harness(overrides);
        lastClient = h.client;
        try {
            await openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
                item,
                new AbortController().signal,
                reportUsage,
            );
        } catch (error) {
            expect(h.calls).toContain("prompt native-child-1");
            return (error as { code?: string }).code;
        }
        return "answered";
    };
    const apiError = (statusCode: number, message: string, isRetryable: boolean) => ({
        name: "APIError",
        data: { message, statusCode, isRetryable, metadata: { url: "http://127.0.0.1/messages" } },
    });

    it.each([
        [apiError(401, "invalid x-api-key", false), true],
        [apiError(403, "forbidden", false), true],
        [{ name: "ProviderAuthError", data: { providerID: "custom", message: "no key" } }, true],
        [apiError(529, "overloaded", true), false],
        [unnamed({ type: "authentication_error", message: "invalid x-api-key" }), false],
    ])("reports %j as provider_unavailable, and as a refused key: %p", async (error, isKeyRefused) => {
        const h = harness({ error });
        lastClient = h.client;
        const capture = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        await expect(capture(work, new AbortController().signal)).rejects.toMatchObject({
            code: "provider_unavailable",
            isKeyRefused,
        });
        expect(h.calls).toContain("prompt native-child-1");
    });

    // OpenCode records a 400 as not retryable, whatever it says.
    it("reports a 400 that names an expired credential as provider_unavailable", async () => {
        const expired = "The security token included in the request is expired";
        expect(await reported({ error: apiError(400, expired, false) })).toBe(
            "provider_unavailable",
        );
    });

    // OpenCode asks a throttled, overloaded, closed or cut endpoint again by itself and answers the prompt
    // with nothing while it does, as it answers nothing for a stream that stalls: no answer of the model's
    // was seen when the executor's own bound ends the call. Its timer is the first one behind the prompt.
    it("reports a prompt that OpenCode does not answer inside the time limit as provider_unavailable", async () => {
        const timers = spyOn(globalThis, "setTimeout");
        let earlier = 0;
        const h = harness({
            answerGate: new Promise(() => {}),
            onPrompt: () => {
                earlier = timers.mock.calls.length;
            },
        });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        try {
            await expect(
                executor({ ...work, maxDurationMs: 1_017 }, new AbortController().signal),
            ).rejects.toMatchObject({ code: "provider_unavailable" });
            expect(timers.mock.calls[earlier]?.[1]).toBe(1_017);
        } finally {
            timers.mockRestore();
        }
        expect(h.calls).toEqual([
            "prompt native-child-1",
            "abort native-child-1",
            "delete native-child-1",
        ]);
    });

    // Without `throwOnError` the SDK's client returns the error of a status and throws nothing.
    it("reports a status of OpenCode's own server as provider_unavailable", async () => {
        const error = { name: "UnknownError", data: { message: "Internal server error" } };
        expect(await reported({ answered: { error, response: {} } })).toBe("provider_unavailable");
    });

    it("reports a prompt whose call throws as provider_unavailable", async () => {
        const answerGate = Promise.reject(new Error("The socket connection was closed"));
        answerGate.catch(() => {});
        expect(await reported({ answerGate })).toBe("provider_unavailable");
    });

    const plainUnknown = (message: string) => ({ name: "UnknownError", data: { message } });
    const endOf = (
        error: object,
        parts: unknown,
        info: object = {},
        ...rest: [typeof work?, ((usage: unknown) => void)?]
    ) => {
        const { data } = answerOf({ error, ...info });
        return reported({ answered: { data: { ...data, parts } } }, ...rest);
    };
    const TEXT = { type: "text", text: "a" };

    // As OpenCode 1.19.6 recorded each, all three with an empty list of parts. Rejects a rule that asks for the JSON of an
    // error event alone, and one that goes by these texts.
    it.each([
        [
            "a page in the place of Amazon Bedrock",
            "Incomplete Amazon Bedrock event-stream frame: 121 buffered bytes remain at end of stream.",
        ],
        ["a host with no route", "ENETUNREACH: Was there a typo in the url or port?"],
        ["a name that does not resolve", "getaddrinfo ENOTFOUND no-such-host.invalid"],
    ])("reports %s as provider_unavailable, and as model_failed behind content", async (_name, message) => {
        expect(await endOf(plainUnknown(message), [])).toBe("provider_unavailable");
        expect(await endOf(plainUnknown(message), [TEXT])).toBe("model_failed");
    });

    // Rejects a test for an empty list of parts, one for `step-start` alone and a judge that goes by the window's text.
    it.each([
        [undefined],
        [[{ type: "step-start" }]],
        [[{ type: "step-start" }, { type: "step-finish" }]],
        [[{ type: "patch" }]],
        [[{ type: "text", text: 1 }]],
        [[{ type: "text", text: "" }]],
        [[{ type: "reasoning", text: "" }]],
    ])("reports an error with no name of its own on an answer that holds nothing, %j, as provider_unavailable", async (parts) => {
        expect(await endOf(plainUnknown(OVERFLOW), parts)).toBe("provider_unavailable");
    });

    // Rejects a rule on the error's name alone, and one that looks at the first or the last part, that looks at one type of
    // part, that ends at an entry that is no part or that takes a text of blanks for none.
    it.each([
        [[{ type: "step-start" }, TEXT, { type: "step-finish" }]],
        [[{ type: "reasoning", text: "a" }]],
        [[null, TEXT]],
        [[{ type: "tool" }]],
        [[{ type: "text", text: " " }]],
    ])("reports an error with no name of its own on an answer with content, %j, as model_failed", async (parts) => {
        expect(await endOf(plainUnknown("boom"), parts)).toBe("model_failed");
    });

    // Rejects "no content" as the whole rule.
    it.each([
        ["a refused prompt's code", streamError("invalid_prompt"), {}],
        [
            "a refusal with no code",
            { name: "APIError", data: { message: "refused", isRetryable: false } },
            {},
        ],
        ["a window", { name: "ContextOverflowError", data: { message: OVERFLOW } }, {}],
        ["a name that is not known", { name: "NewError", data: { message: "boom" } }, {}],
        ["another model's answer", plainUnknown("boom"), { modelID: "other" }],
        ["another provider's answer", plainUnknown("boom"), { providerID: "other" }],
        ["another model's aborted answer", ABORTED, { modelID: "other" }],
        ["another provider's aborted answer", ABORTED, { providerID: "other" }],
        ["an abort's text under another name", { ...ABORTED, name: "NewError" }, {}],
    ])("reports %s as model_failed without content too", async (_name, error, info) => {
        for (const parts of [[TEXT], []])
            expect([parts, await endOf(error, parts, info)]).toEqual([parts, "model_failed"]);
    });

    // Rejects a rule that asks for content, as an abort ahead of the first word leaves none, and one that reads the text.
    it("reports an abort by OpenCode on an answer with no parts as cancelled, whatever its text", async () => {
        for (const message of ["", "The run was stopped."])
            for (const parts of [undefined, []])
                expect([parts, await endOf({ ...ABORTED, data: { message } }, parts)]).toEqual([
                    parts,
                    "cancelled",
                ]);
    });

    // The daemon spends a try of the message at `model_failed`, and none at `cancelled`. Rejects a pump or an executor that
    // reports the abort as a failure.
    it("submits no failure for three aborts by OpenCode, and then the message's answer", async () => {
        const answers = [ABORTED, ABORTED, ABORTED, undefined].map((error, i) => {
            const { data } = answerOf({ error });
            return { data: { ...data, parts: [{ type: "text", text: `answer ${i + 1}` }] } };
        });
        const h = harness({
            get answered() {
                return answers.shift();
            },
        });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        const submitted: Array<Record<string, unknown>> = [];
        let isStored = false;
        const daemon = {
            call: async ({ body }: { body: unknown }) => {
                const { method, lease, error, model, output } = body as Record<string, unknown>;
                if (method === "memory.capture.submit") {
                    submitted.push({ lease, error, model, output });
                    isStored = output !== undefined;
                    return { state: isStored ? "processed" : "pending" };
                }
                if (isStored) return { state: "ready" };
                return {
                    state: "work",
                    lease: String(submitted.length + 1).repeat(32),
                    model: work.model,
                    system: work.system,
                    prompt: work.prompt,
                    max_output_tokens: work.maxOutputTokens,
                    max_output_bytes: work.maxOutputBytes,
                    max_duration_ms: work.maxDurationMs,
                };
            },
        };
        const scope = { sessionId: "s", projectRoot: "/project", model: work.model };
        const drain = () => flushMemoryCapture(daemon, scope, executor);
        for (let abort = 1; abort <= 3; abort++)
            await expect(drain()).rejects.toMatchObject({ code: "cancelled" });
        expect(await drain()).toBe("ready");
        const cancelled = { error: "cancelled", model: undefined, output: undefined };
        expect(submitted).toEqual([
            { lease: "1".repeat(32), ...cancelled },
            { lease: "2".repeat(32), ...cancelled },
            { lease: "3".repeat(32), ...cancelled },
            { lease: "4".repeat(32), error: undefined, model: "custom/m", output: "answer 4" },
        ]);
        // No session of an extraction stays in OpenCode's store.
        expect(h.calls.filter((call) => !call.startsWith("abort"))).toEqual(
            [1, 2, 3, 4].flatMap((n) => [`prompt native-child-${n}`, `delete native-child-${n}`]),
        );
    });

    /** A daemon with `works` pieces of work, what each call asked of it, and the deletions that the drain goes by. */
    function daemonWithWork(onCall: (method: unknown) => void = () => {}, works = 1) {
        const noted = { open: [] as string[], met: [] as string[], onLook: () => {} };
        const asked: unknown[] = [];
        let claims = 0;
        const call = async ({ body }: { body: unknown }) => {
            const { method, error, output, ...rest } = body as Record<string, unknown>;
            const isClaim = method === "memory.capture.next";
            asked.push(isClaim ? rest.without_sessions : { error, output });
            onCall(method);
            if (!isClaim) return { state: output === undefined ? "pending" : "processed" };
            if (++claims > works) return { state: "ready" };
            return {
                state: "work",
                lease: String(claims).repeat(32),
                model: work.model,
                system: work.system,
                prompt: work.prompt,
                max_output_tokens: work.maxOutputTokens,
                max_output_bytes: work.maxOutputBytes,
                max_duration_ms: work.maxDurationMs,
            };
        };
        const scope = {
            sessionId: "s",
            projectRoot: "/project",
            leftOut: () => {
                const named = [...noted.open];
                noted.onLook();
                return named;
            },
            metDeletions: () => {
                for (const id of noted.open) if (!noted.met.includes(id)) noted.met.push(id);
                const met = [...noted.met];
                noted.onLook();
                return met;
            },
        };
        const flush = (run: NativeCaptureExecutor) => flushMemoryCapture({ call }, scope, run);
        return { noted, asked, flush };
    }
    const CANCELLED = { error: "cancelled", output: undefined };
    const ANSWERED = { error: undefined, output: "{}" };

    // The work of a claim can hold what a session said whose deletion comes behind it. Rejects a list that is read once for the
    // drain, one of the open deletions alone, which a deletion that was confirmed meanwhile has left, a prompt that goes out all
    // the same, an answer that is stored, and a drain that ends there.
    it.each(
        [
            ["while the claim is out", "memory.capture.next", []],
            ["as the model's session is made", "create", []],
            ["while the model runs", "prompt", ["prompt native-child-1"]],
        ].flatMap(([when, at, prompts]) =>
            [["gone"], undefined].map((named) => {
                const and = named ? "stays open" : "is confirmed at once";
                return [`${when}, and ${and}`, at, prompts, named] as const;
            }),
        ),
    )("gives work back and asks again where a session's deletion comes %s", async (_, at, prompts, named) => {
        const reach = (place: unknown) => {
            if (place !== at || daemon.noted.met.length > 0) return;
            daemon.noted.met.push("gone");
            daemon.noted.open = named ?? [];
        };
        const daemon = daemonWithWork(reach);
        const h = harness({ onCreate: () => reach("create"), onPrompt: () => reach("prompt") });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        expect(await daemon.flush(executor)).toBe("ready");
        expect(daemon.asked).toEqual([undefined, CANCELLED, named]);
        expect(h.calls.filter((call) => call.startsWith("prompt"))).toEqual(prompts as string[]);
    });

    // Rejects a claim that goes by a list which was read ahead of the deletions that count as known to it.
    it("names a session whose deletion is noted as the claim is made", async () => {
        const daemon = daemonWithWork();
        const read = async () => ({ model: work.model, text: "{}" });
        daemon.noted.onLook = () => {
            daemon.noted.open = ["gone"];
            daemon.noted.onLook = () => {};
        };
        expect(await daemon.flush(read)).toBe("ready");
        expect(daemon.asked).toEqual([["gone"], ANSWERED, ["gone"]]);
    });

    // Another process notes it, and has it confirmed while the model's session is made. Rejects a drain that looks no more
    // until the prompt.
    it("looks for deletions as the work arrives", async () => {
        const daemon = daemonWithWork((method) => {
            if (method === "memory.capture.next" && daemon.noted.met.length === 0)
                daemon.noted.open = ["gone"];
        });
        const h = harness({ onCreate: () => void (daemon.noted.open = []) });
        lastClient = h.client;
        const executor = openCodeMemoryCaptureExecutor(h.client as never, PLUGIN);
        expect(await daemon.flush(executor)).toBe("ready");
        expect(daemon.asked).toEqual([undefined, CANCELLED, ["gone"]]);
        expect(h.calls.filter((call) => call.startsWith("prompt"))).toEqual([]);
    });

    // Rejects an executor that is asked for nothing, a failure that counts against the model and ends the drain, and a verdict
    // that outlasts its lease.
    it("gives work back as cancelled where its model fails behind a deletion, and reads what comes next", async () => {
        const daemon = daemonWithWork(undefined, 2);
        const reads = async () => {
            if (daemon.noted.met.length > 0) return { model: work.model, text: "{}" };
            daemon.noted.met.push("gone");
            throw new NativeCaptureError("output_limit");
        };
        expect(await daemon.flush(reads)).toBe("ready");
        expect(daemon.asked).toEqual([undefined, CANCELLED, undefined, ANSWERED, undefined]);
    });

    // Rejects a drain that goes on behind a failure of its model, since a deletion came as that was told.
    it("ends a drain by its model's failure where a deletion comes behind that", async () => {
        const daemon = daemonWithWork(
            (method) => void (method === "memory.capture.submit" && daemon.noted.met.push("gone")),
        );
        const fails = async () => {
            throw new NativeCaptureError("output_limit");
        };
        await expect(daemon.flush(fails)).rejects.toMatchObject({ code: "output_limit" });
        expect(daemon.asked).toEqual([undefined, { error: "output_limit", output: undefined }]);
    });

    // Rejects a claim whose work goes back for any deletion, also of a session that it has named.
    it("keeps the work of a claim that has named the session of each later deletion", async () => {
        const daemon = daemonWithWork();
        daemon.noted.open = ["one", "two"];
        const reads = async () => {
            daemon.noted.met.push("two");
            daemon.noted.open = ["two"];
            return { model: work.model, text: "{}" };
        };
        expect(await daemon.flush(reads)).toBe("ready");
        expect(daemon.asked).toEqual([["one", "two"], ANSWERED, ["two"]]);
    });

    // Rejects a judge that goes by the name of an `UnknownError` wherever the answer has no content.
    it.each([
        ["a status", apiError(500, "no", false)],
        [
            "a retryable error with no status",
            { name: "APIError", data: { message: "reset", isRetryable: true } },
        ],
        ["a fault of the account", streamError("insufficient_quota")],
        ["a missing key", { name: "ProviderAuthError", data: { message: "no key" } }],
        ["a throttle", { name: "ContextOverflowError", data: { message: "Too many tokens" } }],
    ])("reports %s as provider_unavailable with and without content", async (_name, error) => {
        for (const parts of [[TEXT], []])
            expect([parts, await endOf(error, parts)]).toEqual([parts, "provider_unavailable"]);
    });

    // Behind `provider_unavailable` the daemon counts a call by its tally alone. Rejects an end that drops the tally, and
    // one that reports the zeros of a call that reached nobody or the tally of an answer that names no model. Rejects as well
    // a judge behind the finish reason.
    it("reports what a call took that ended without content", async () => {
        const tokens = { input: 31, output: 13, reasoning: 4, cache: { read: 5, write: 2 } };
        const tally = [{ input: 31, output: 17, cache_read: 5, cache_write: 2 }];
        const marks = [{ type: "step-start" }, { type: "step-finish" }];
        for (const [info, usage] of [
            [{ tokens, finish: "error" }, tally],
            [{ tokens, error: REFUSED }, tally],
            [{ tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } } }, []],
            [{ finish: "length" }, []],
            [{ tokens, modelID: undefined }, []],
            [{ tokens, providerID: undefined }, []],
        ] as const) {
            const said: unknown[] = [];
            const end = await endOf(plainUnknown("boom"), marks, info, work, (u) => said.push(u));
            expect([end, said]).toStrictEqual(["provider_unavailable", [...usage]]);
        }
    });

    // The daemon settles a reading behind `model_failed`, and can hand it out once more behind the other word. Rejects a
    // rule for extractions alone, as by the cap of their output.
    it("reports a reading that met no provider as provider_unavailable", async () => {
        const reading = { ...work, maxOutputTokens: 2048 };
        expect(await endOf(plainUnknown("boom"), [], {}, reading)).toBe("provider_unavailable");
    });
});

describe("the sessions that an earlier process left in OpenCode's store", () => {
    const TITLE = "eidnara-memory-capture";
    const INCOMPLETE = "[eidnara] native memory capture cleanup incomplete";
    const REFUSAL = { error: { name: "UnknownError" } };
    const NOW = 1_800_000_000_000;
    const minutesOld = (minutes: number) => ({ created: NOW - minutes * 60_000 });
    let root = "";
    let warn: ReturnType<typeof spyOn>;

    beforeEach(() => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-leftover-")));
        // The temporary directory can be a link, and OpenCode stores the real path.
        symlinkSync(root, join(root, "link"));
        __nativeCaptureTest.setPrivateRootParent(
            () => join(root, "link"),
            () => NOW,
        );
        warn = spyOn(logger.log, "warn");
    });

    afterEach(() => {
        mock.restore();
        __childSessionSpawnTest.reset();
        __nativeCaptureTest.setPrivateRootParent(undefined);
        rmSync(root, { recursive: true, force: true });
    });

    const leftover = (id: string, over: Partial<Stored> = {}): Stored => ({
        id,
        title: TITLE,
        directory: join(root, "eidnara-capture-left"),
        time: minutesOld(11),
        ...over,
    });
    const found = (name: string) => {
        const directory = join(root, name);
        mkdirSync(directory, { recursive: true, mode: 0o700 });
        writeFileSync(join(directory, "kept"), "");
        return directory;
    };
    const extract = (h: Harness, system = work.system, signal = new AbortController().signal) => {
        lastClient = h.client;
        return openCodeMemoryCaptureExecutor(h.client as never, PLUGIN)(
            { ...work, system },
            signal,
        );
    };
    const sweep = () => __nativeCaptureTest.state.sweep;

    it("deletes one older than ten minutes once, in a directory that this process knows for that time and leaves", async () => {
        const directory = found("eidnara-capture-left");
        const stored = [leftover("ses_old")];
        const known: boolean[] = [];
        const h = harness({
            stored,
            delete: async (asked) => {
                // Without a repository of its own OpenCode would read the configuration of the directories above.
                expect(existsSync(join(asked, ".git"))).toBe(true);
                known.push(isNativeCaptureProject(asked));
            },
            dispose: async (asked) => void known.push(isNativeCaptureProject(asked)),
        });
        await extract(h);
        await sweep();
        await extract(h, "another project");
        await sweep();
        expect(stored).toEqual([]);
        expect(h.calls.filter((call) => call === "delete ses_old")).toHaveLength(1);
        expect(h.lists).toEqual([{ directory: h.directories[0], scope: "project", search: TITLE }]);
        expect(known).not.toContain(false);
        expect(h.disposed).toEqual([directory]);
        expect(isNativeCaptureProject(directory)).toBe(false);
        expect(readdirSync(directory).sort()).toEqual([".git", "kept"]);
        expect(warn).not.toHaveBeenCalled();
    });

    it.each<[string, () => Partial<Stored>]>([
        ["is nine minutes old", () => ({ time: minutesOld(9) })],
        ["is ten minutes old and no more", () => ({ time: minutesOld(10) })],
        ["has another title", () => ({ title: `${TITLE} of mine` })],
        ["stands in a project", () => ({ directory: found("project") })],
        [
            "stands in a directory whose name only holds the private one's",
            () => ({ directory: found("my-eidnara-capture-notes") }),
        ],
        [
            "stands in a directory that is open to its group",
            () => {
                const directory = found("eidnara-capture-open");
                chmodSync(directory, 0o750);
                return { directory };
            },
        ],
        [
            "stands in a directory that is open to others",
            () => {
                const directory = found("eidnara-capture-open");
                chmodSync(directory, 0o705);
                return { directory };
            },
        ],
        [
            "stands in a directory of that name elsewhere",
            () => ({ directory: found("project/eidnara-capture-mine") }),
        ],
        [
            "has a file in the place of its directory",
            () => {
                const directory = join(root, "eidnara-capture-file");
                writeFileSync(directory, "", { mode: 0o600 });
                return { directory };
            },
        ],
        [
            "has a link in the place of its directory",
            () => {
                symlinkSync(found("project"), join(root, "eidnara-capture-link"));
                return { directory: join(root, "eidnara-capture-link") };
            },
        ],
    ])("keeps one that %s", async (_which, over) => {
        const kept = leftover("ses_kept", { directory: found("eidnara-capture-kept"), ...over() });
        const stored = [kept, leftover("ses_old", { time: { created: NOW - 600_001 } })];
        const h = harness({ stored });
        await extract(h);
        await sweep();
        expect(stored).toEqual([kept]);
        expect(h.disposed).not.toContain(kept.directory);
        expect(existsSync(join(kept.directory, ".git"))).toBe(false);
        expect(warn).not.toHaveBeenCalled();
    });

    it("takes the old session alone where a directory holds others", async () => {
        found("eidnara-capture-left");
        const young = leftover("ses_young", { time: minutesOld(9) });
        const other = leftover("ses_other", { title: `${TITLE} of mine` });
        const stored = [young, leftover("ses_old"), other];
        const h = harness({ stored });
        await extract(h);
        await sweep();
        expect(stored).toEqual([young, other]);
        expect(h.disposed).toEqual([young.directory]);
        expect(warn).not.toHaveBeenCalled();
    });

    it("reads the age by the wall clock", async () => {
        __nativeCaptureTest.setPrivateRootParent(() => join(root, "link"));
        const at = (minutes: number) => ({ created: Date.now() - minutes * 60_000 });
        const young = leftover("ses_young", { time: at(9) });
        const stored = [young, leftover("ses_old", { time: at(11) })];
        await extract(harness({ stored }));
        await sweep();
        expect(stored).toEqual([young]);
    });

    // Such a session can be of a copy of this plugin from an earlier release, which keeps no mark of a sweep.
    it("keeps one in a private project that this process still uses", async () => {
        const earlier = harness({});
        await extract(earlier);
        await sweep();
        __nativeCaptureTest.state.sweep = undefined;
        const own = leftover("ses_own", { directory: earlier.directories[0] as string });
        const stored = [own, leftover("ses_old")];
        const h = harness({ stored });
        await extract(h, "another project");
        await sweep();
        expect(h.directories).not.toContain(own.directory);
        expect(stored).toEqual([own]);
        expect(h.disposed).toEqual([join(root, "eidnara-capture-left")]);
        expect(isNativeCaptureProject(own.directory)).toBe(true);
    });

    it("keeps one whose directory another user has made since", async () => {
        const taken = leftover("ses_taken", { directory: found("eidnara-capture-taken") });
        const stored = [taken, leftover("ses_old")];
        const user = spyOn(process, "getuid").mockReturnValue((process.getuid?.() ?? 0) + 1);
        try {
            const h = harness({ stored });
            await extract(h);
            await sweep();
            expect(stored).toEqual([taken]);
        } finally {
            user.mockRestore();
        }
    });

    it("makes a directory that is gone again for the deletes, and removes it behind the end of its instance", async () => {
        const directory = join(root, "eidnara-capture-left");
        const stored = [leftover("ses_one"), leftover("ses_two")];
        const seen: unknown[] = [];
        const look = (step: string) => {
            const { plugin } = JSON.parse(readFileSync(join(directory, "opencode.json"), "utf8"));
            const mode = statSync(directory).mode & 0o777;
            const isRoot = existsSync(join(directory, ".git"));
            seen.push([step, mode, isRoot, plugin, isNativeCaptureProject(directory)]);
        };
        const h = harness({
            stored,
            delete: async (_directory, id) => {
                if (id.startsWith("ses_")) look(id);
            },
            dispose: async (asked) => {
                if (asked === directory) look("dispose");
            },
        });
        await extract(h);
        await sweep();
        expect(seen).toEqual(
            ["ses_one", "ses_two", "dispose"].map((step) => [step, 0o700, true, [PLUGIN], true]),
        );
        expect(stored).toEqual([]);
        expect(existsSync(directory)).toBe(false);
        expect(__nativeCaptureTest.state.projects.has(directory)).toBe(false);
        expect(warn).not.toHaveBeenCalled();
    });

    it("keeps a directory that it made for the end of the process where its instance does not end", async () => {
        const there = found("eidnara-capture-found");
        const made = join(root, "eidnara-capture-left");
        const stored = [leftover("ses_found", { directory: there }), leftover("ses_gone")];
        const h = harness({ stored, dispose: async () => REFUSAL as never });
        await extract(h);
        await sweep();
        expect(stored).toEqual([]);
        expect([there, made].map((directory) => existsSync(directory))).toEqual([true, true]);
        // OpenCode can still load the plugin in either, so both stay under the guard.
        expect([there, made].map(isNativeCaptureProject)).toEqual([true, true]);
        const refused = "dispose: OpenCode refused it";
        expect(warn.mock.calls).toEqual([[INCOMPLETE, [refused, refused]]]);
        // The directory of the extraction itself is refused as well when the test ends.
        for (const directory of [made, h.directories[0] as string])
            __nativeCaptureTest.state.projects.delete(directory);
        __nativeCaptureTest.state.found?.delete(there);
    });

    it("leaves a directory that it found, and its files, where the process ends while a delete there is on its way", async () => {
        const directory = found("eidnara-capture-left");
        const asked = Promise.withResolvers<void>();
        const answered = Promise.withResolvers<void>();
        const h = harness({
            stored: [leftover("ses_old")],
            delete: async (_directory, id) => {
                if (id !== "ses_old") return;
                asked.resolve();
                await answered.promise;
            },
        });
        await extract(h);
        await asked.promise;
        const atExit = __nativeCaptureTest.state.atExit as () => void;
        // Emitting 'exit' would run the listeners of every other module as well.
        expect(process.listeners("exit")).toContain(atExit);
        atExit();
        // The handler took the extraction's own project, which this process made.
        expect(existsSync(h.directories[0] as string)).toBe(false);
        expect(readdirSync(directory).sort()).toEqual([".git", "kept"]);
        answered.resolve();
        await sweep();
        expect(warn).not.toHaveBeenCalled();
    });

    // OpenCode can still be at the start of the instance, and loads the plugin there behind the sweep.
    it("stays inert in a directory that it found where the end of its instance does not come back", async () => {
        const directory = found("eidnara-capture-left");
        // The limit of ten seconds ends at once; what answers here does so ahead of any timer.
        const timer = globalThis.setTimeout;
        const timers = spyOn(globalThis, "setTimeout").mockImplementation(((
            run: () => void,
            ms?: number,
        ) => timer(run, ms === 10_000 ? 0 : ms)) as never);
        const load = spyOn(config, "loadPluginConfigDetailed").mockImplementation(() => {
            throw new Error("the plugin started in a private project");
        });
        try {
            const h = harness({
                stored: [leftover("ses_old")],
                dispose: (asked) =>
                    asked === directory ? new Promise(() => {}) : Promise.resolve(),
            });
            await extract(h);
            await sweep();
            const entry = "dispose: capture instance cleanup timed out";
            expect(warn.mock.calls).toEqual([[INCOMPLETE, [entry]]]);
            const hooks = await (await freshPluginServer())({ directory });
            expect(Object.keys(hooks)).toEqual([
                "config",
                "chat.params",
                "experimental.chat.system.transform",
            ]);
            expect(readdirSync(directory).sort()).toEqual([".git", "kept"]);
        } finally {
            timers.mockRestore();
            load.mockRestore();
            __nativeCaptureTest.state.found?.delete(directory);
        }
    });

    it("deletes nothing in a directory that it cannot make a root of", async () => {
        const there = found("eidnara-capture-found");
        const made = join(root, "eidnara-capture-left");
        const stored = [leftover("ses_found", { directory: there }), leftover("ses_gone")];
        const savedPath = process.env.PATH;
        const h = harness({
            stored,
            // The extraction's own project stands by now. Without `git` this file would apply to the two directories.
            list: async () => {
                process.env.PATH = join(root, "nothing");
                writeFileSync(join(root, "opencode.json"), "{}");
                return { data: [...stored] };
            },
        });
        try {
            await extract(h);
            await sweep();
        } finally {
            process.env.PATH = savedPath;
        }
        expect(stored).toHaveLength(2);
        expect(h.calls).toEqual(["prompt native-child-1", "delete native-child-1"]);
        expect(h.disposed).toEqual([]);
        expect([there, made].map((directory) => existsSync(directory))).toEqual([true, false]);
        // A directory that it found stands in `state.found`, one that it made in `state.projects`.
        expect(isNativeCaptureProject(there)).toBe(false);
        expect(__nativeCaptureTest.state.projects.has(made)).toBe(false);
        const unmade = expect.stringMatching(/^delete: git is unavailable /);
        expect(warn.mock.calls).toEqual([[INCOMPLETE, [unmade, unmade]]]);
    });

    const isLeft = (id: string) => id === "ses_old";
    it.each<[string, Parameters<typeof harness>[0], string]>([
        [
            "a list that throws",
            {
                list: async () => {
                    throw new Error("no list");
                },
            },
            "list: no list",
        ],
        ["a list that is refused", { list: async () => REFUSAL }, "list: OpenCode refused it"],
        [
            "a delete that does not come back",
            { delete: async (_, id) => (isLeft(id) ? new Promise(() => {}) : undefined) },
            "delete: child session delete timed out",
        ],
        [
            "a delete that is refused",
            { delete: async (_, id) => (isLeft(id) ? REFUSAL : undefined) },
            "delete: OpenCode refused it",
        ],
    ])("answers an extraction ahead of %s, warns once and asks for no second list", async (_which, over, entry) => {
        __childSessionSpawnTest.setLifecycleTimeoutMs(50);
        const stored = [leftover("ses_old"), leftover("ses_next")];
        const h = harness({ stored, ...over });
        for (let run = 0; run < 2; run += 1)
            expect(await extract(h)).toEqual({ model: "custom/m", text: '{"ok":true}' });
        await sweep();
        expect(warn.mock.calls).toEqual([[INCOMPLETE, [entry]]]);
        expect(h.lists).toHaveLength(1);
        expect(stored.map(({ id }) => id)).toEqual(
            entry.startsWith("delete") ? ["ses_old"] : ["ses_old", "ses_next"],
        );
        const left = join(root, "eidnara-capture-left");
        expect(h.disposed).toEqual(entry.startsWith("delete") ? [left] : []);
        expect(existsSync(left)).toBe(false);
    });

    it.each<[string, Parameters<typeof harness>[0], string]>([
        ["list", { list: () => new Promise(() => {}) }, "list: capture session list timed out"],
        [
            "dispose",
            { dispose: () => new Promise(() => {}) },
            "dispose: capture instance cleanup timed out",
        ],
    ])("gives up a %s that does not come back", async (_which, over, entry) => {
        found("eidnara-capture-left");
        // The limit of ten seconds ends at once; what answers here does so ahead of any timer.
        const timer = globalThis.setTimeout;
        const timers = spyOn(globalThis, "setTimeout").mockImplementation(((
            run: () => void,
            ms?: number,
        ) => timer(run, ms === 10_000 ? 0 : ms)) as never);
        try {
            const h = harness({ stored: [leftover("ses_old")], ...over });
            expect(await extract(h)).toEqual({ model: "custom/m", text: '{"ok":true}' });
            await sweep();
            expect(warn.mock.calls).toEqual([[INCOMPLETE, [entry]]]);
        } finally {
            timers.mockRestore();
            __nativeCaptureTest.state.sweep = undefined;
            lastClient = harness({}).client;
        }
    });

    it("says that it cannot remove a directory that it made", async () => {
        if (process.getuid?.() === 0) return;
        const left = join(root, "eidnara-capture-left");
        const locked = join(left, "locked");
        const h = harness({
            stored: [leftover("ses_old")],
            dispose: async (asked) => {
                if (asked !== left) return;
                mkdirSync(locked);
                writeFileSync(join(locked, "pinned"), "");
                chmodSync(locked, 0o500);
            },
        });
        try {
            await extract(h);
            await sweep();
            expect(warn.mock.calls).toEqual([[INCOMPLETE, [expect.stringMatching(/^remove: /)]]]);
        } finally {
            chmodSync(locked, 0o700);
        }
    });

    it("does not wait for a sweep that is on its way", async () => {
        const gate = Promise.withResolvers<void>();
        const stored = [leftover("ses_old")];
        const h = harness({
            stored,
            list: () => gate.promise.then(() => ({ data: [...stored] })),
            onPrompt: () => expect(h.lists).toHaveLength(1),
        });
        for (let run = 0; run < 2; run += 1)
            expect(await extract(h)).toEqual({ model: "custom/m", text: '{"ok":true}' });
        expect(h.lists).toHaveLength(1);
        expect(stored).toHaveLength(1);
        gate.resolve();
        await sweep();
        expect(stored).toEqual([]);
    });

    // OpenCode starts the instance of the private project for its first question, which can take longer than a list has.
    it("asks for the list once OpenCode has answered in the private project", async () => {
        const started = Promise.withResolvers<void>();
        const stored = [leftover("ses_old")];
        const h = harness({
            stored,
            merged: () => started.promise.then(() => ({ data: { share: "disabled" } })),
        });
        const answer = extract(h);
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        expect(h.lists).toEqual([]);
        started.resolve();
        await answer;
        await sweep();
        expect(stored).toEqual([]);
    });

    // An instance that ends has the signal of its extractions end, and the process can go with it.
    it("begins no sweep for an extraction that is cancelled while OpenCode starts", async () => {
        const caller = new AbortController();
        const h = harness({
            stored: [leftover("ses_old")],
            merged: async () => {
                caller.abort();
                return { data: { share: "disabled" } };
            },
        });
        await expect(extract(h, work.system, caller.signal)).rejects.toMatchObject({
            code: "cancelled",
        });
        expect([h.lists, sweep()]).toEqual([[], undefined]);
    });

    it("leaves the sweep to the next extraction where OpenCode does not answer in the private project", async () => {
        const stored = [leftover("ses_old")];
        let isUp = false;
        const h = harness({
            stored,
            merged: async () => {
                if (!isUp) throw new Error("not up");
                return { data: { share: "disabled" } };
            },
        });
        await expect(extract(h)).rejects.toMatchObject({ code: "provider_unavailable" });
        expect(h.lists).toEqual([]);
        isUp = true;
        await extract(h);
        await sweep();
        expect(stored).toEqual([]);
    });

    it("warns where OpenCode refuses the delete of an extraction's own session", async () => {
        const h = harness({ delete: async () => REFUSAL });
        expect(await extract(h)).toEqual({ model: "custom/m", text: '{"ok":true}' });
        expect(warn.mock.calls).toEqual([[INCOMPLETE, ["delete: OpenCode refused it"]]]);
    });

    it("answers on a client that has no list of sessions", async () => {
        const h = harness({});
        (h.client as { session: { list?: unknown } }).session.list = undefined;
        expect(await extract(h)).toEqual({ model: "custom/m", text: '{"ok":true}' });
        await sweep();
        expect(warn.mock.calls).toEqual([[INCOMPLETE, [expect.stringMatching(/^list: /)]]]);
    });
});
