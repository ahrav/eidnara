import { beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { spawn } from "node:child_process";
import { EventEmitter } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, isAbsolute, join } from "node:path";
import { PassThrough } from "node:stream";
import { fileURLToPath } from "node:url";
import { CLIP_READS } from "@eidnara/opencode/shared/error-message";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import type { SubagentRunOptions } from "@eidnara/opencode/shared/subagent-runner";
import { plain } from "@eidnara/opencode/testing/plain";

import { STARTED_SETTINGS_ENV, settingsForSubagent } from "./network-environment";
import { __test, PiSubagentRunner, readAnswer } from "./subagent-runner";

const baseOptions: SubagentRunOptions = {
    agent: "context-researcher",
    systemPrompt: "system guidance",
    userMessage: "summarize this session",
};
/** The extension of a child as the source tree has it. The build puts it beside the runner as a `.js`. */
const OWN_EXTENSION = fileURLToPath(new URL("subagent-entry.ts", import.meta.url));
const TEST_SYSTEM_PROMPT_PATH = "/tmp/eidnara-pi-system-prompt.txt";
const TOKEN_PREFIX = ["ghp", "_"].join("");
const TOKEN = `${TOKEN_PREFIX}${"N".repeat(36)}`;
const COLLISION_STDERR =
    "Agent is already processing. Specify streamingBehavior ('steer' or 'followUp') to queue the message.";
const ISOLATED_RETRY_LOG_MESSAGE =
    "pi subagent: a loaded Pi extension started an agent turn before the child's prompt could run; retrying with an isolated extension set (user extensions disabled for this run)";
const ISOLATED_RETRY_MODEL_UNAVAILABLE_LOG_MESSAGE =
    "model unavailable in isolated retry: it is provided by a disabled extension; configure it through models.json or add a built-in/provider-configured fallback";
const ISOLATED_RETRY_SILENT_LOG_MESSAGE =
    "pi subagent: child exited successfully but emitted no protocol output (no agent_end, zero stdout); a loaded Pi extension likely broke print mode; retrying with an isolated extension set (user extensions disabled for this run)";

beforeEach(() => {
    __test.resetProviderFormCache();
});

type MockChild = ReturnType<typeof createMockChild>;

type Child = ReturnType<typeof createMockChild>;
function createMockChild({ stdout = true }: { stdout?: boolean } = {}) {
    const events = new EventEmitter();
    const stdinStream = new PassThrough();
    stdinStream.setEncoding("utf8");
    const stdoutStream = stdout ? new PassThrough() : null;
    const stderrStream = new PassThrough();
    let stdinText = "";
    const stdinEnded = new Promise<void>((resolve) => {
        stdinStream.on("data", (chunk) => {
            stdinText += chunk;
        });
        stdinStream.on("end", () => resolve());
    });
    let killed = false;
    let exitCode: number | null = null;
    let signalCode: NodeJS.Signals | null = null;
    const killSignals: Array<NodeJS.Signals | number | undefined> = [];

    const child = {
        pid: 42,
        stdin: stdinStream,
        stdout: stdoutStream,
        stderr: stderrStream,
        get killed() {
            return killed;
        },
        get exitCode() {
            return exitCode;
        },
        get signalCode() {
            return signalCode;
        },
        get stdinText() {
            return stdinText;
        },
        kill: mock((signal?: NodeJS.Signals | number) => {
            killSignals.push(signal);
            killed = true;
            return true;
        }),
        on: events.on.bind(events),
        once: events.once.bind(events),
        emitClose: (code: number | null = 0, signal: NodeJS.Signals | null = null) => {
            exitCode = code;
            signalCode = signal;
            stdoutStream?.end();
            stderrStream.end();
            if (!stdinStream.writableEnded) stdinStream.end();
            setTimeout(() => events.emit("close", code, signal), 0);
        },
        emitExit: (code: number | null = 0, signal: NodeJS.Signals | null = null) => {
            exitCode = code;
            signalCode = signal;
            if (!stdinStream.writableEnded) stdinStream.end();
            events.emit("exit", code, signal);
        },
        emitError: (error: Error) => events.emit("error", error),
        writeStdoutLine: (event: unknown) => {
            if (!stdoutStream) throw new Error("stdout disabled");
            stdoutStream.write(`${JSON.stringify(event)}\n`);
        },
        writeRawStdoutLine: (line: string) => {
            if (!stdoutStream) throw new Error("stdout disabled");
            stdoutStream.write(`${line}\n`);
        },
        writeStderr: (text: string) => {
            stderrStream.write(text);
        },
        waitForStdinEnd: () => stdinEnded,
        killSignals,
    };

    return child;
}

function runnerWith(
    childOrChildren: MockChild | MockChild[],
    {
        piBinary = "pi-test",
        extraArgs,
        subagentExtensions,
    }: {
        piBinary?: string;
        extraArgs?: readonly string[];
        subagentExtensions?: readonly string[];
    } = {},
) {
    const remainingChildren = Array.isArray(childOrChildren) ? [...childOrChildren] : null;
    const spawnImpl = mock(() => {
        if (remainingChildren === null) return childOrChildren as never;
        const nextChild = remainingChildren.shift();
        if (!nextChild) throw new Error("unexpected extra spawn");
        return nextChild as never;
    });
    const runner = new PiSubagentRunner({
        piBinary,
        extraArgs,
        subagentExtensions,
        spawnImpl: spawnImpl as never,
    });
    return { runner, spawnImpl };
}

function buildArgsForTest(
    options: SubagentRunOptions,
    opts?: Parameters<typeof __test.buildArgs>[1],
) {
    return __test.buildArgs(options, {
        systemPromptPath: TEST_SYSTEM_PROMPT_PATH,
        ...opts,
    });
}

function requirePromptPath(promptPath: string | undefined): string {
    if (!promptPath) throw new Error("expected system prompt path");
    return promptPath;
}

/** What Pi reports of a search of the memory that gave an answer. */
const SEARCHED = {
    role: "toolResult",
    toolCallId: "c0",
    toolName: "eidnara_search",
    content: [{ type: "text", text: "[1] [memory] id=mem_1 Use Bun." }],
    isError: false,
};
const answered = (text: string, more: object = {}) => ({
    role: "assistant",
    content: [{ type: "text", text }],
    stopReason: "stop",
    ...more,
});

/** The end of a run that searched the memory first. */
function agentEnd(messages: unknown[]) {
    return { type: "agent_end", messages: [SEARCHED, ...messages] };
}

function nextTick() {
    return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("subagent-runner pure helpers", () => {
    it("extracts the last assistant text and status from mixed messages", () => {
        const result = __test.extractFinalAssistant([
            { role: "assistant", content: [{ type: "text", text: "old" }] },
            { role: "user", content: [{ type: "text", text: "prompt" }] },
            {
                role: "assistant",
                content: [
                    { type: "toolCall", id: "ignored" },
                    { type: "text", text: "hello " },
                    { type: "text", text: "world" },
                ],
                stopReason: "stop",
                errorMessage: "ignored on success but preserved",
            },
        ]);

        expect(result).toEqual({
            text: "hello world",
            stopReason: "stop",
            callsTool: true,
            errorMessage: "ignored on success but preserved",
        });
    });

    it("returns null text when no assistant message exists", () => {
        expect(__test.extractFinalAssistant([{ role: "user", content: [] }, null])).toEqual({
            text: null,
            stopReason: null,
            errorMessage: null,
        });
    });

    it("builds argv with system prompt and primary model, and without the user's message", () => {
        // Exact argv for the stock Pi host: extension discovery stays enabled (no
        // `--no-extensions`), the child's own extension is the one beside the runner,
        // context_researcher gets its read-only `--tools` allow-list,
        // and `--no-context-files` precedes `--tools`.
        expect(
            buildArgsForTest({
                ...baseOptions,
                model: "anthropic/claude-sonnet",
            }),
        ).toEqual([
            "--print",
            "--mode",
            "json",
            // `--no-session` keeps context_researcher child sessions out of `pi resume` and Pi's session picker.
            "--no-session",
            "--no-skills",
            "--no-prompt-templates",
            "--no-context-files",
            "--append-system-prompt",
            "",
            "--no-mcp",
            "--extension",
            OWN_EXTENSION,
            "--tools",
            "eidnara_search",
            "--system-prompt",
            TEST_SYSTEM_PROMPT_PATH,
            "--provider",
            "anthropic",
            "--model",
            "anthropic/claude-sonnet",
            // `baseOptions` leaves `thinkingLevel` unset, so Pi resolves thinking for Anthropic.
        ]);
    });

    it("uses the configured extension allowlist in order and resolves relative paths from Pi settings", () => {
        const args = buildArgsForTest(
            { ...baseOptions, model: "anthropic/claude-sonnet" },
            {
                subagentExtensions: [
                    "provider-package",
                    "./extensions/provider.ts",
                    "../shared/provider.ts",
                ],
            },
        );

        const firstExtension = args.indexOf("--extension");
        expect(args.slice(firstExtension, firstExtension + 6)).toEqual([
            "--extension",
            join(homedir(), ".pi/agent/provider-package"),
            "--extension",
            join(homedir(), ".pi/agent/extensions/provider.ts"),
            "--extension",
            join(homedir(), ".pi/shared/provider.ts"),
        ]);
        expect(args).toContain("--no-extensions");
    });

    it("keeps plain Pi relative allowlist entries rooted at the stock agent dir", () => {
        const previous = process.env.PI_CODING_AGENT_DIR;
        process.env.PI_CODING_AGENT_DIR = "/tmp/plain-pi-custom-agent";
        try {
            const args = buildArgsForTest(
                { ...baseOptions, model: "anthropic/claude-sonnet" },
                { subagentExtensions: ["provider-package"] },
            );
            const firstExtension = args.indexOf("--extension");
            expect(args.slice(firstExtension, firstExtension + 2)).toEqual([
                "--extension",
                join(homedir(), ".pi/agent/provider-package"),
            ]);
        } finally {
            if (previous === undefined) delete process.env.PI_CODING_AGENT_DIR;
            else process.env.PI_CODING_AGENT_DIR = previous;
        }
    });

    it("translates the canonical (OpenCode) provider to Pi's form at --model", () => {
        // `--model` receives Pi provider IDs rather than canonical provider IDs.
        expect(buildArgsForTest({ ...baseOptions, model: "openai/gpt-5.5" })).toEqual(
            expect.arrayContaining(["--model", "openai-codex/gpt-5.5"]),
        );
        expect(
            buildArgsForTest({
                ...baseOptions,
                model: "google/gemini-2.5-flash",
            }),
        ).toEqual(expect.arrayContaining(["--model", "google/gemini-2.5-flash"]));
        expect(
            buildArgsForTest({
                ...baseOptions,
                model: "google-antigravity/gemini-2.5-flash",
            }),
        ).toEqual(expect.arrayContaining(["--model", "google-antigravity/gemini-2.5-flash"]));
        expect(buildArgsForTest({ ...baseOptions, model: "anthropic/claude-opus-4-8" })).toEqual(
            expect.arrayContaining(["--model", "anthropic/claude-opus-4-8"]),
        );
    });

    it("holds Pi to the provider that the model names, and to none where it names none", () => {
        // Pi reads a ref as an id of any provider that lists it whole, unless `--provider` names the one.
        const chosen = (model: string | undefined) => {
            const args = buildArgsForTest({ ...baseOptions, model });
            return args.slice(args.indexOf("--system-prompt") + 2);
        };
        for (const [model, provider, ref] of [
            ["openai/gpt-5.5", "openai-codex", "openai-codex/gpt-5.5"],
            ["google-antigravity/gemini-3", "google-antigravity", "google-antigravity/gemini-3"],
            ["openrouter/openai/gpt-5.5", "openrouter", "openrouter/openai/gpt-5.5"],
            ["openrouter/free", "openrouter", "openrouter/free"],
            ["anthropic /claude-sonnet", "anthropic", "anthropic /claude-sonnet"],
        ] as const)
            expect(chosen(model)).toEqual(["--provider", provider, "--model", ref]);
        expect(chosen("gpt-5.5")).toEqual(["--model", "gpt-5.5"]);
        expect(chosen(undefined)).toEqual([]);
    });

    it("emits an explicit tool gate for every known Pi subagent agent", () => {
        for (const agent of __test.KNOWN_PI_SUBAGENT_AGENTS) {
            const args = buildArgsForTest({ ...baseOptions, agent });
            const hasTools = args.includes("--tools");
            const hasNoTools = args.includes("--no-tools");
            expect(__test.STRICT_TOOL_ALLOWLIST.has(agent)).toBe(true);
            expect(hasTools || hasNoTools).toBe(true);
            expect(hasTools && hasNoTools).toBe(false);
        }
    });

    it("fails closed to --no-tools for unknown agent ids", () => {
        const args = buildArgsForTest({ ...baseOptions, agent: "future-agent" });
        expect(args).toContain("--no-tools");
        expect(args).not.toContain("--tools");
    });

    it("parses JSON event lines and normalizes parse errors", () => {
        expect(__test.parsePiEventLine('{"type":"agent_start"}')).toEqual({
            ok: true,
            event: { type: "agent_start" },
        });

        const parsed = __test.parsePiEventLine("{not-json");
        expect(parsed.ok).toBe(false);
        if (!parsed.ok && "error" in parsed) {
            expect(parsed.error).toContain("failed to parse event");
            expect(parsed.error).toContain("line={not-json");
        } else {
            throw new Error("malformed JSON must be an error, not noise");
        }
        // The line is redacted and then cut at 200 characters.
        for (const line of [
            `{not-json ${"y".repeat(180)} ${TOKEN}`,
            plain(`{not-json ${"y ".repeat(85)}"api_key¦":"hunter2 ${"b ".repeat(20)}"`),
        ]) {
            const cut = __test.parsePiEventLine(line);
            expect("error" in cut && cut.error).toContain("…");
            expect("error" in cut && cut.error).not.toContain("hunter2");
            expect("error" in cut && cut.error).not.toContain(TOKEN_PREFIX);
            expect("error" in cut && cut.rawError).toEndWith(` | line=${line.slice(0, 200)}`);
        }
        // Bun's parser names the word that it did not expect, without the key that tells what it is.
        const named = __test.parsePiEventLine(plain('{"password¦": hunter2}'));
        if (!("error" in named)) throw new Error("a bare word is no value");
        expect(named.rawError.split(" | line=")[0]).toContain("hunter2");
        expect(named.error).toBe(
            plain('failed to parse event | line={"password¦": <REDACTED:password>}'),
        );

        // Ignore non-event stdout only when an intact terminal `message_end` arrives.
        const noise = __test.parsePiEventLine("[Worker] Ready");
        expect(noise.ok).toBe(false);
        if (!noise.ok) expect("noise" in noise).toBe(true);
    });

    // Ignore non-event stdout when a terminal `message_end` arrives intact.
    it("ignores non-JSON stdout noise from co-loaded extensions", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeRawStdoutLine("[Worker] Ready");
        child.writeStdoutLine({ type: "message_end", message: SEARCHED });
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [{ type: "text", text: "done" }],
                stopReason: "stop",
            },
        });
        child.writeRawStdoutLine("[Worker] Shutting down");
        child.emitClose(0);

        const result = await resultPromise;
        expect(result.ok).toBe(true);
        if (result.ok) {
            expect(result.assistantText).toBe("done");
        }
    });
});

describe("PiSubagentRunner spawn lifecycle", () => {
    it("treats a terminal stop turn as success even when drain SIGTERM closes the child", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine({ type: "message_end", message: SEARCHED });
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [{ type: "text", text: "looks done" }],
                stopReason: "stop",
            },
        });
        child.emitClose(null, "SIGTERM");

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "looks done",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });
    it("replaces the hard timeout with the drain grace period after agent_end", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run({ ...baseOptions, timeoutMs: 30 });
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "answered" }],
                    stopReason: "stop",
                },
            ]),
        );
        // The child outlives `timeoutMs`; the captured answer must not become a timeout.
        const outcome = await Promise.race([
            resultPromise.then(() => "settled"),
            new Promise<string>((resolve) => setTimeout(() => resolve("pending"), 90)),
        ]);
        expect(outcome).toBe("pending");
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "answered",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });
    it("counts toolCall content parts from assistant message_end into toolCallCount (grounding gate)", async () => {
        // `toolCallCount` counts `toolCall` content parts on assistant `message_end` turns, not tool event names.
        // Pi emits `tool_execution_end`, not `tool_result_end`, so counting event names would miss calls.
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine({ type: "message_end", message: SEARCHED });
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [{ type: "toolCall", toolName: "read", toolCallId: "c1" }],
                stopReason: "toolUse",
            },
        });
        // A toolResult message_end (role: "tool") must NOT be counted.
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "tool",
                content: [{ type: "toolResult", text: "read ok" }],
            },
        });
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [{ type: "toolCall", toolName: "grep", toolCallId: "c2" }],
                stopReason: "toolUse",
            },
        });
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [{ type: "text", text: "grounded answer" }],
                stopReason: "stop",
            },
        });
        child.emitClose(0);

        const result = await resultPromise;
        expect(result.ok).toBe(true);
        if (result.ok) expect(result.toolCallCount).toBe(2);
    });

    it("spawns pi, parses stdout, trims assistant text, and captures stderr", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child, { piBinary: "custom-pi" });

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/claude-sonnet",
            cwd: "/tmp/project",
        });
        child.writeStderr("warning from pi");
        child.writeStdoutLine({ type: "session", id: "s1" });
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "  final answer  " }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);

        const result = await resultPromise;

        expect(spawnImpl).toHaveBeenCalledWith(
            "custom-pi",
            expect.arrayContaining(["--model", "anthropic/claude-sonnet"]),
            expect.objectContaining({
                cwd: "/tmp/project",
                env: expect.objectContaining({
                    EIDNARA_PI_SUBAGENT: "1",
                    PATH: process.env.PATH,
                }),
                stdio: ["pipe", "pipe", "pipe"],
            }),
        );
        expect(result).toEqual({
            ok: true,
            assistantText: "final answer",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: "warning from pi" },
        });
    });

    it("gives a subagent the network settings that this process was started with beside the environment of now", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);
        const { AWS_ENDPOINT_URL } = process.env;
        const later = "https://set-later.example";
        process.env.AWS_ENDPOINT_URL = later;
        try {
            const resultPromise = runner.run(baseOptions);
            child.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "ok" }],
                        stopReason: "stop",
                    },
                ]),
            );
            child.emitClose(0);
            await resultPromise;
        } finally {
            if (AWS_ENDPOINT_URL === undefined) delete process.env.AWS_ENDPOINT_URL;
            else process.env.AWS_ENDPOINT_URL = AWS_ENDPOINT_URL;
        }
        const [command, argv, { env }] = (spawnImpl.mock.calls as unknown[][])[0] as [
            string,
            string[],
            { env: Record<string, string> },
        ];
        // The subagent reaches its model as its parent does now.
        expect(env.AWS_ENDPOINT_URL).toBe(later);
        const settings = env[STARTED_SETTINGS_ENV] ?? "";
        expect(settings).toBe(settingsForSubagent());
        expect(settings).not.toContain(later);
        expect([command, ...argv].join(" ")).not.toContain(STARTED_SETTINGS_ENV);
    });

    it("with no piBinary override, spawns the host runtime + cli.js (Windows-safe, #177)", async () => {
        // Default resolution must not spawn bare `pi`, which ENOENTs on Windows.
        // npm installs a `pi.cmd` shim rather than a literal `pi` executable on Windows.
        const child = createMockChild();
        const spawnImpl = mock(() => child as never);
        const { PiSubagentRunner } = await import("./subagent-runner");
        const runner = new PiSubagentRunner({ spawnImpl: spawnImpl as never });

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine({ type: "session", id: "s1" });
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "ok" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);
        await resultPromise;

        expect(spawnImpl).toHaveBeenCalledTimes(1);
        const [command, spawnArgs, opts] = (spawnImpl.mock.calls as unknown[][])[0] as [
            string,
            string[],
            { shell?: boolean },
        ];
        expect(command).toBe(process.execPath);
        expect(spawnArgs[0]).toBe(process.argv[1]);
        expect(spawnArgs).toContain("--no-session");
        // `shell: false` prevents `cmd.exe` from interpreting prompt or task text.
        expect(opts.shell).toBeFalsy();
        expect(command).not.toBe("pi");
    });

    it("returns model_failed promptly for live terminal error stopReason", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run({ ...baseOptions, timeoutMs: 60_000 });
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [{ type: "text", text: "partial" }],
                stopReason: "error",
                errorMessage: "provider exploded",
            },
        });
        child.emitClose(null, "SIGTERM");

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "model_failed",
            error: "provider exploded",
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });

    it("returns model_failed when the final assistant stopReason is error", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStderr("provider failed");
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "error",
                    errorMessage: "model overloaded",
                },
            ]),
        );
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "model_failed",
            error: "model overloaded",
            durationMs: expect.any(Number),
            meta: { stderr: "provider failed" },
        });
    });

    it("returns model_failed when the final assistant stopReason is aborted", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "aborted",
                },
            ]),
        );
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "model_failed",
            error: 'pi assistant stopped with reason "aborted"',
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });

    it("returns model_failed with the errorMessage when an error turn has no text", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine({
            type: "message_end",
            message: {
                role: "assistant",
                content: [],
                stopReason: "error",
                errorMessage: "No API key found for anthropic",
            },
        });
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "model_failed",
            error: "No API key found for anthropic",
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });

    const PREAMBLE = "I will look for the prefix in the memory first.";
    const call = { type: "toolCall", id: "c1", name: "eidnara_search", arguments: {} };
    const calling = { content: [{ type: "text", text: PREAMBLE }, call] };

    describe("readAnswer", () => {
        it("takes the whole last message of a run that searched the memory", () => {
            expect(readAnswer([answered("old"), SEARCHED, answered(" new ")])).toEqual({
                said: "new",
            });
        });

        // Rejects a reading that knows bad reasons by a list. The second row is what Pi 1.10.0 writes where an extension
        // blocks each tool call and ends the run.
        it.each([
            ["no reason", { stopReason: undefined }, "model_failed", "undefined"],
            ["a call", { ...calling, stopReason: "toolUse" }, "model_failed", "toolUse"],
            ["a call beside stop", calling, "model_failed", "toolUse"],
            ["a reason that is none yet", { stopReason: "pending" }, "model_failed", "pending"],
            ["its limit", { stopReason: "length" }, "truncated", "length"],
            ["an error beside stop", { errorMessage: "cut" }, "model_failed", undefined],
        ])("refuses a last message with %s", (_what, more, refused, reason) => {
            const said = reason
                ? `pi assistant stopped with reason "${reason === "undefined" ? null : reason}"`
                : "cut";
            const last = answered(PREAMBLE, more);
            expect(readAnswer([SEARCHED, answered("old"), last])).toEqual({ refused, said });
        });

        it("takes the reply that there is no memory behind a search that did not fail, and no finding", () => {
            const text = 'No results found for "x" in the memories of /p.';
            const empty = { ...SEARCHED, content: [{ type: "text", text }] };
            const said = "No relevant memories found.";
            expect(readAnswer([empty, answered(said)])).toEqual({ said });
            expect(readAnswer([empty, answered("new")]).refused).toBe("unsearched");
            expect(readAnswer([answered(said)]).refused).toBe("unsearched");
        });

        it("takes no answer that is thinking alone", () => {
            const last = answered("<think>still looking</think>");
            expect(readAnswer([SEARCHED, last]).refused).toBe("no_assistant");
        });

        it.each([
            ["none", undefined],
            ["one that failed", { ...SEARCHED, isError: true }],
            ["one of another tool", { ...SEARCHED, toolName: "todowrite" }],
        ])("refuses a whole answer behind no search of the memory: %s", (_what, search) => {
            expect(readAnswer([search, answered("new")]).refused).toBe("unsearched");
        });
    });

    // A child that Pi gave another model exits with 86 ahead of its first request.
    it("starts each child for the model that the list names, tells of one in whose place Pi took another, and asks the next", async () => {
        const children = [1, 2, 3, 4].map(() => createMockChild());
        const [first, second, third, fourth] = children as [Child, Child, Child, Child];
        const { runner, spawnImpl } = runnerWith(children);
        const unknown: string[] = [];
        process.env.EIDNARA_PI_NAMED_MODEL = "anthropic/of-another-run";
        try {
            const result = runner.run({
                ...baseOptions,
                model: "anthropic/claude-opus",
                fallbackModels: ["openai/gpt-9", "no-provider", " anthropic / last "],
                onAnotherModel: (model) => unknown.push(model),
            });
            // What the child wrote before changes nothing: an answer that was whole, and a line that is none.
            first.writeStdoutLine(agentEnd([SEARCHED, answered("early")]));
            first.emitClose(86);
            await nextTick();
            // Another failure says nothing of the name.
            second.emitClose(1);
            await nextTick();
            third.writeRawStdoutLine("{not-json");
            third.emitClose(86);
            await nextTick();
            fourth.writeStdoutLine(agentEnd([answered("late")]));
            fourth.emitClose(0);
            expect(await result).toMatchObject({ ok: true, assistantText: "late" });
        } finally {
            delete process.env.EIDNARA_PI_NAMED_MODEL;
        }
        expect(unknown).toEqual(["anthropic/claude-opus", "no-provider"]);
        const environments = spawnImpl.mock.calls.map(
            (call) => (call as unknown as [string, string[], { env: NodeJS.ProcessEnv }])[2].env,
        );
        // Pi lists the models of an OpenAI login under `openai-codex`.
        expect(environments.map((env) => env.EIDNARA_PI_NAMED_MODEL)).toEqual([
            "anthropic/claude-opus",
            "openai-codex/gpt-9",
            "no-provider",
            "anthropic/last",
        ]);
    });

    it("takes back an answer behind which a message came that is none, and asks each further model", async () => {
        const children = [1, 2, 3, 4].map(() => createMockChild());
        const [first, fourth, second, third] = children as [Child, Child, Child, Child];
        const { runner, spawnImpl } = runnerWith(children);
        const fallbackModels = ["a/four", "a/two", "a/three"];
        const result = runner.run({ ...baseOptions, model: "a/one", fallbackModels });
        for (const message of [SEARCHED, answered("early"), answered(PREAMBLE, calling)])
            first.writeStdoutLine({ type: "message_end", message });
        first.emitClose(0);
        await nextTick();
        // The end of a run that says nothing takes back what came ahead of it.
        for (const message of [SEARCHED, answered("early")])
            fourth.writeStdoutLine({ type: "message_end", message });
        fourth.writeStdoutLine({ type: "agent_end", messages: [] });
        fourth.emitClose(0);
        await nextTick();
        // Without a search of its own, whatever the first child searched.
        second.writeStdoutLine({ type: "message_end", message: answered("unfounded") });
        second.emitClose(0);
        await nextTick();
        third.writeStdoutLine(agentEnd([answered("late")]));
        third.emitClose(0);
        expect(await result).toMatchObject({ ok: true, assistantText: "late" });
        expect(spawnImpl).toHaveBeenCalledTimes(4);
    });

    it("returns truncated when the final assistant stopReason is length", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "length",
                },
            ]),
        );
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "truncated",
            error: 'pi assistant stopped with reason "length"',
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });

    it("writes the system prompt to a temp file path and removes it after success", async () => {
        const child = createMockChild();
        let promptPath: string | undefined;
        const spawnImpl = mock((_command: string, args: string[]) => {
            const promptFlagIndex = args.indexOf("--system-prompt");
            expect(promptFlagIndex).toBeGreaterThan(-1);
            promptPath = args[promptFlagIndex + 1];
            const systemPromptPath = requirePromptPath(promptPath);
            expect(systemPromptPath).not.toBe(baseOptions.systemPrompt);
            expect(isAbsolute(systemPromptPath)).toBe(true);
            expect(existsSync(systemPromptPath)).toBe(true);
            expect(readFileSync(systemPromptPath, "utf8")).toBe(baseOptions.systemPrompt);
            return child as never;
        });
        const runner = new PiSubagentRunner({
            piBinary: "pi-test",
            spawnImpl: spawnImpl as never,
        });

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/claude-sonnet",
        });
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "ok" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "ok",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        const systemPromptPath = requirePromptPath(promptPath);
        expect(existsSync(systemPromptPath)).toBe(false);
    });

    it("removes the temp system prompt file when spawn throws", async () => {
        let promptPath: string | undefined;
        const spawnImpl = mock((_command: string, args: string[]) => {
            const promptFlagIndex = args.indexOf("--system-prompt");
            expect(promptFlagIndex).toBeGreaterThan(-1);
            promptPath = args[promptFlagIndex + 1];
            expect(existsSync(requirePromptPath(promptPath))).toBe(true);
            throw new Error("ENOENT pi");
        });
        const runner = new PiSubagentRunner({
            piBinary: "pi-test",
            spawnImpl: spawnImpl as never,
        });

        expect(await runner.run(baseOptions)).toEqual({
            ok: false,
            reason: "spawn_failed",
            error: "ENOENT pi",
            durationMs: expect.any(Number),
        });
        const systemPromptPath = requirePromptPath(promptPath);
        expect(existsSync(systemPromptPath)).toBe(false);
    });

    it("gives the user's message to the child by stdin and in no argument", async () => {
        // Pi takes an argument that begins with `@` for a file and one with `-` for an option.
        for (const userMessage of [
            "Miller is insolvent",
            "@src/a.ts why is it empty",
            "- fix it",
        ]) {
            const child = createMockChild();
            const { runner, spawnImpl } = runnerWith(child);
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/claude-sonnet",
                userMessage,
            });
            child.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "done" }],
                        stopReason: "stop",
                    },
                ]),
            );
            child.emitClose(0);
            await resultPromise;

            const [command, args, options] = spawnImpl.mock.calls[0] as unknown as [
                string,
                string[],
                { stdio?: string[] },
            ];
            expect([command, ...args].join("\n")).not.toContain(userMessage);
            expect(args.at(-1)).toBe("anthropic/claude-sonnet");
            expect(options.stdio).toEqual(["pipe", "pipe", "pipe"]);
            expect(child.stdinText).toBe(userMessage);
        }
    });

    it("keeps argv well under the CreateProcess limit of Windows with a large system prompt", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);
        const systemPrompt = "h".repeat(60 * 1024);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/claude-sonnet",
            systemPrompt,
            userMessage: "hi",
        });
        await child.waitForStdinEnd();

        const spawnArgs = spawnImpl.mock.calls[0]?.[1] as string[] | undefined;
        expect(spawnArgs).toBeDefined();
        expect(spawnArgs?.join(" ").length ?? 0).toBeLessThan(32_767);
        expect(spawnArgs).not.toContain(systemPrompt);
        expect(spawnArgs).not.toContain("hi");

        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "done" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);
        await resultPromise;
    });

    it("returns spawn_failed when the child emits an error", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.emitError(new Error("permission denied"));

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "spawn_failed",
            error: "permission denied",
            durationMs: expect.any(Number),
        });
    });

    it("shows a failure to start the child redacted", async () => {
        const refused = new Error(`no program for ${TOKEN}`);
        const child = createMockChild();
        const emitted = runnerWith(child).runner.run(baseOptions);
        child.emitError(refused);
        const spawnImpl = mock(() => {
            throw refused;
        });
        const runner = new PiSubagentRunner({ piBinary: "pi-test", spawnImpl: spawnImpl as never });
        const thrown = runner.run(baseOptions);
        const before = process.env.TMPDIR;
        // The prompt cannot be written to a file there, and the error names the directory.
        process.env.TMPDIR = join(tmpdir(), "absent", TOKEN);
        const unprepared = runner.run(baseOptions);
        if (before === undefined) delete process.env.TMPDIR;
        else process.env.TMPDIR = before;
        for (const result of await Promise.all([emitted, thrown, unprepared])) {
            if (result.ok) throw new Error("the child did not start");
            expect(result.reason).toBe("spawn_failed");
            expect(result.error).toContain("<GITHUB_TOKEN_REDACTED>");
            expect(result.error).not.toContain(TOKEN_PREFIX);
        }
        expect(spawnImpl).toHaveBeenCalledTimes(1);
    });

    it("returns parse_failed for malformed stdout without agent_end", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStderr("bad json emitted");
        child.writeRawStdoutLine("{not-json");
        child.emitClose(0);

        const result = await resultPromise;

        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("parse_failed");
            expect(result.error).toContain("failed to parse event");
            expect(result.meta).toEqual({
                stderr: "bad json emitted",
                exitCode: 0,
                signal: null,
            });
        }
    });

    it("ignores malformed lines if a later agent_end succeeds", async () => {
        // A line that starts with `{` but fails to parse is a deferred parse error, not
        // noise; a later terminal event still turns the run into a success.
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeRawStdoutLine("{not-json");
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "recovered" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "recovered",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });

    it("returns no_assistant for agent_end without assistant messages", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine(agentEnd([{ role: "user", content: [] }]));
        child.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: false,
            reason: "no_assistant",
            error: "pi assistant produced empty text",
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
    });

    it("returns no_assistant for empty stdout and successful exit", async () => {
        // An exit-0 primary with no stdout triggers one isolated retry. If that retry also exits 0 with no output, the run returns no_assistant with the no-protocol-output marker.
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);

        const resultPromise = runner.run(baseOptions);
        first.emitClose(0);
        await nextTick();
        second.emitClose(0);

        const result = await resultPromise;

        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("no_assistant");
            expect(result.error).toContain("without emitting agent_end");
            expect(result.meta).toEqual({
                stderr: undefined,
                exitCode: 0,
                signal: null,
                sawProtocolOutput: false,
            });
        }
        expect(spawnImpl).toHaveBeenCalledTimes(2);
        expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--no-extensions");
        expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
    });

    it("returns non_zero_exit with stderr and exit metadata", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStderr("auth missing");
        child.emitClose(7);

        const result = await resultPromise;

        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("non_zero_exit");
            expect(result.error).toContain("code=7");
            expect(result.error).toContain("auth missing");
            expect(result.meta).toEqual({
                stderr: "auth missing",
                exitCode: 7,
                signal: null,
            });
        }
    });

    const STDERR_ENDS: Array<[name: string, reason: string, end: (child: MockChild) => void]> = [
        ["a failed exit", "non_zero_exit", (child) => child.emitClose(7)],
        ["an exit without output", "no_assistant", (child) => child.emitClose(0)],
        [
            "a turn without an assistant message",
            "no_assistant",
            (child) => {
                child.writeStdoutLine(agentEnd([{ role: "user", content: [] }]));
                child.emitClose(0);
            },
        ],
        [
            "a failed model",
            "model_failed",
            (child) => {
                const said = { stopReason: "error", errorMessage: `refused for ${TOKEN}` };
                child.writeStdoutLine(agentEnd([{ role: "assistant", content: [], ...said }]));
                child.emitClose(0);
            },
        ],
        [
            "a malformed event",
            "parse_failed",
            (child) => {
                child.writeRawStdoutLine("{not-json");
                child.emitClose(0);
            },
        ],
        ["a timeout", "timeout", () => {}],
        [
            "an answer",
            "ok",
            (child) => {
                const content = [{ type: "text", text: "done" }];
                const answer = { role: "assistant", content, stopReason: "stop" };
                child.writeStdoutLine(agentEnd([answer]));
                child.emitClose(0);
            },
        ],
    ];
    for (const [name, reason, end] of STDERR_ENDS) {
        it(`shows a child's stderr redacted after ${name}`, async () => {
            const child = createMockChild();
            // Without user extensions an exit without output is not tried again.
            const { runner } = runnerWith(child, { subagentExtensions: [] });
            const resultPromise = runner.run({
                ...baseOptions,
                timeoutMs: reason === "timeout" ? 20 : 60_000,
            });
            child.writeStderr(`auth missing for ${TOKEN}`);
            end(child);

            const result = await resultPromise;
            expect(result.ok ? "ok" : result.reason).toBe(reason as never);
            expect(result.meta?.stderr).toBe("auth missing for <GITHUB_TOKEN_REDACTED>");
            expect(JSON.stringify(result)).not.toContain(TOKEN_PREFIX);
        });
    }

    for (const [reason, code] of [
        ["non_zero_exit", 7],
        ["no_assistant", 0],
        ["timeout", undefined],
    ] as const) {
        it(`redacts a child's stderr ahead of its cuts, in a ${reason}`, async () => {
            const words = (characters: number) => "y ".repeat(characters / 2);
            const quoted = plain(`password¦="ALPHA ${"b ".repeat(20)}"`);
            for (const [stderr, error, kept] of [
                // The token stands across the 500 characters of the error.
                [`${words(480)}${TOKEN}`, words(480), `${words(480)}<GITHUB_TOKEN_REDACTED>`],
                // It stands across the 16,000 characters of the result.
                [`${words(15_980)}${TOKEN}`, words(500), `${words(15_980)}…`],
                // So does a secret of several words, which is known by its last quote.
                [
                    `${words(480)}${quoted}`,
                    words(480),
                    plain(`${words(480)}password¦="<REDACTED:password>"`),
                ],
                [`${words(15_980)}${quoted}`, words(500), `${words(15_980)}…`],
                // No more than the first of so much is collected.
                [words(3 * CLIP_READS), words(500), `${words(16_000)}…`],
            ] as const) {
                const child = createMockChild();
                // Without user extensions an exit without output is not tried again.
                const { runner } = runnerWith(child, { subagentExtensions: [] });
                const resultPromise = runner.run({
                    ...baseOptions,
                    timeoutMs: code === undefined ? 20 : 60_000,
                });
                child.writeStderr(stderr);
                if (code !== undefined) child.emitClose(code);

                const result = await resultPromise;
                if (result.ok) throw new Error("the child gave no answer");
                expect(result.reason).toBe(reason);
                expect(result.error).toEndWith(`stderr: ${error}…`);
                expect(result.meta?.stderr).toBe(kept);
            }
        });
    }

    it("reads a character of a child's stderr that comes in two chunks", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);
        const resultPromise = runner.run(baseOptions);
        const bytes = Buffer.from("caf\u00e9 closed");
        child.stderr.write(bytes.subarray(0, 4));
        child.stderr.write(bytes.subarray(4));
        child.emitClose(7);
        expect((await resultPromise).meta?.stderr).toBe("caf\u00e9 closed");
    });

    it("retries by what a child wrote, where its result shows that redacted", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);
        const resultPromise = runner.run(baseOptions);
        first.writeStderr(`token: ${COLLISION_STDERR}`);
        first.emitClose(1);
        await nextTick();
        second.writeStderr(`token: ${COLLISION_STDERR}`);
        second.emitClose(1);

        const result = await resultPromise;
        expect(result.meta?.stderr).not.toContain("already processing");
        expect(spawnImpl).toHaveBeenCalledTimes(2);
        expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
    });

    it("knows an unavailable model by the words that its result shows redacted", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner } = runnerWith([first, second]);
        const resultPromise = runner.run(baseOptions);
        first.writeStderr(COLLISION_STDERR);
        first.emitClose(1);
        await nextTick();
        const said = { stopReason: "error", errorMessage: plain("token¦: Unknown model acme/one") };
        second.writeStdoutLine(agentEnd([{ role: "assistant", content: [], ...said }]));
        second.emitClose(0);

        const result = await resultPromise;
        if (result.ok) throw new Error("the model gave no answer");
        expect(result.error).toStartWith(ISOLATED_RETRY_MODEL_UNAVAILABLE_LOG_MESSAGE);
        expect(result.error).not.toContain("Unknown model");
    });

    it("retries a translated provider with the canonical form after a missing-key exit", async () => {
        for (const [model, translated] of [["openai/gpt-5.5", "openai-codex/gpt-5.5"]] as const) {
            __test.resetProviderFormCache();
            const first = createMockChild();
            const second = createMockChild();
            const { runner, spawnImpl } = runnerWith([first, second]);

            const resultPromise = runner.run({ ...baseOptions, model });
            first.writeStderr(
                `No API key found for ${translated.split("/")[0]}. Use /login to authenticate.`,
            );
            first.emitClose(1);
            await nextTick();
            second.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "direct API success" }],
                        stopReason: "stop",
                    },
                ]),
            );
            second.emitClose(0);

            expect(await resultPromise, model).toEqual({
                ok: true,
                assistantText: "direct API success",
                toolCallCount: 0,
                durationMs: expect.any(Number),
                meta: { stderr: undefined },
            });
            expect(spawnImpl, model).toHaveBeenCalledTimes(2);
            expect(spawnImpl.mock.calls[0]?.[1], model).toEqual(
                expect.arrayContaining(["--model", translated]),
            );
            expect(spawnImpl.mock.calls[1]?.[1], model).toEqual(
                expect.arrayContaining(["--model", model]),
            );
        }
    });

    it("runs each Google spelling once as the user wrote it", async () => {
        for (const model of ["google/gemini-2.5-pro", "google-antigravity/gemini-2.5-pro"]) {
            __test.resetProviderFormCache();
            const child = createMockChild();
            const { runner, spawnImpl } = runnerWith([child, createMockChild()]);

            const resultPromise = runner.run({ ...baseOptions, model });
            child.writeStderr(
                `No API key found for ${model.split("/")[0]}. Use /login to authenticate.`,
            );
            child.emitClose(1);

            const result = await resultPromise;
            expect(result.ok, model).toBe(false);
            expect(spawnImpl, model).toHaveBeenCalledTimes(1);
            expect(spawnImpl.mock.calls[0]?.[1], model).toEqual(
                expect.arrayContaining(["--model", model]),
            );
        }
    });

    it("caches the provider form that succeeds for later spawns", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);

        const firstRun = runner.run({ ...baseOptions, model: "openai/gpt-5.5" });
        first.writeStderr("No API key found for openai-codex. Use /login to authenticate.");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "first direct success" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);
        await firstRun;

        const secondRun = runner.run({ ...baseOptions, model: "openai/gpt-5.4" });
        third.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "cached direct success" }],
                    stopReason: "stop",
                },
            ]),
        );
        third.emitClose(0);
        await secondRun;

        expect(spawnImpl).toHaveBeenCalledTimes(3);
        expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai/gpt-5.4"]),
        );
    });

    it("retries the translated form when the cached canonical form loses its credentials", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const fourth = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third, fourth]);

        const firstRun = runner.run({ ...baseOptions, model: "openai/gpt-5.5" });
        first.writeStderr("No API key found for openai-codex. Use /login to authenticate.");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "direct" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);
        await firstRun;

        const secondRun = runner.run({ ...baseOptions, model: "openai/gpt-5.5" });
        third.writeStderr("No API key found for openai. Use /login to authenticate.");
        third.emitClose(1);
        await nextTick();
        fourth.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "codex success" }],
                    stopReason: "stop",
                },
            ]),
        );
        fourth.emitClose(0);

        const result = await secondRun;
        expect(result.ok).toBe(true);
        expect(spawnImpl).toHaveBeenCalledTimes(4);
        expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai/gpt-5.5"]),
        );
        expect(spawnImpl.mock.calls[3]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai-codex/gpt-5.5"]),
        );
    });

    it("does not provider-retry an unrelated stderr failure", async () => {
        const first = createMockChild();
        const { runner, spawnImpl } = runnerWith(first);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "openai/gpt-5.5",
        });
        first.writeStderr("No API key found for another-provider. Check configuration.");
        first.emitClose(1);

        const result = await resultPromise;
        expect(result.ok).toBe(false);
        expect(spawnImpl).toHaveBeenCalledTimes(1);
    });

    it("bounds provider and extension retries to three spawns", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "openai/gpt-5.5",
            });
            first.writeStderr("No API key found for openai-codex. Use /login to authenticate.");
            first.emitClose(1);
            await nextTick();
            second.writeStderr(COLLISION_STDERR);
            second.emitClose(1);
            await nextTick();
            third.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "bounded success" }],
                        stopReason: "stop",
                    },
                ]),
            );
            third.emitClose(0);

            expect(await resultPromise).toEqual({
                ok: true,
                assistantText: "bounded success",
                toolCallCount: 0,
                durationMs: expect.any(Number),
                meta: { stderr: undefined },
            });
            expect(spawnImpl).toHaveBeenCalledTimes(3);
            expect(spawnImpl.mock.calls[0]?.[1]).toEqual(
                expect.arrayContaining(["--model", "openai-codex/gpt-5.5"]),
            );
            expect(spawnImpl.mock.calls[1]?.[1]).toEqual(
                expect.arrayContaining(["--model", "openai/gpt-5.5"]),
            );
            expect(spawnImpl.mock.calls[1]?.[1]).not.toContain("--no-extensions");
            expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
                expect.arrayContaining(["--model", "openai/gpt-5.5"]),
            );
            // Each attempt is held to its own form of the provider.
            const providers = spawnImpl.mock.calls.map((call) => {
                const args = call[1] as string[];
                return args[args.indexOf("--provider") + 1];
            });
            expect(providers).toEqual(["openai-codex", "openai", "openai"]);
            expect(spawnImpl.mock.calls[2]?.[1]).toContain("--no-extensions");
        } finally {
            logSpy.mockRestore();
        }
    });

    it("retries the canonical primary before advancing to fallback models", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "openai/gpt-5.5",
            fallbackModels: ["anthropic/fallback"],
        });
        first.writeStderr("No API key found for openai-codex. Use /login to authenticate.");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "error",
                    errorMessage: "rate limited",
                },
            ]),
        );
        second.emitClose(0);
        await nextTick();
        third.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "fallback success" }],
                    stopReason: "stop",
                },
            ]),
        );
        third.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "fallback success",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        expect(spawnImpl).toHaveBeenCalledTimes(3);
        expect(spawnImpl.mock.calls[0]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai-codex/gpt-5.5"]),
        );
        expect(spawnImpl.mock.calls[1]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai/gpt-5.5"]),
        );
        expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
            expect.arrayContaining(["--model", "anthropic/fallback"]),
        );
    });

    it("retries the canonical form for a translated fallback model after a missing-key exit", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/primary",
            fallbackModels: ["openai/fallback"],
        });
        first.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "error",
                    errorMessage: "rate limited",
                },
            ]),
        );
        first.emitClose(0);
        await nextTick();
        second.writeStderr("No API key found for openai-codex. Use /login to authenticate.");
        second.emitClose(1);
        await nextTick();
        third.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "direct fallback success" }],
                    stopReason: "stop",
                },
            ]),
        );
        third.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "direct fallback success",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        expect(spawnImpl).toHaveBeenCalledTimes(3);
        expect(spawnImpl.mock.calls[1]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai-codex/fallback"]),
        );
        expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai/fallback"]),
        );
    });

    it("reuses the provider form the primary settled on for a fallback on the same provider", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "openai/gpt-5.5",
            fallbackModels: ["openai/fallback"],
        });
        first.writeStderr("No API key found for openai-codex. Use /login to authenticate.");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "error",
                    errorMessage: "rate limited",
                },
            ]),
        );
        second.emitClose(0);
        await nextTick();
        third.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "fallback success" }],
                    stopReason: "stop",
                },
            ]),
        );
        third.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "fallback success",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        // The fallback skips the openai-codex form that already failed the credential check.
        expect(spawnImpl).toHaveBeenCalledTimes(3);
        expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai/fallback"]),
        );
    });

    it("resumes the isolated retry at the fallback that hit the extension collision", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/primary",
                fallbackModels: ["anthropic/fallback"],
            });
            first.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "partial" }],
                        stopReason: "error",
                        errorMessage: "rate limited",
                    },
                ]),
            );
            first.emitClose(0);
            await nextTick();
            second.writeStderr(COLLISION_STDERR);
            second.emitClose(1);
            await nextTick();
            third.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "isolated fallback success" }],
                        stopReason: "stop",
                    },
                ]),
            );
            third.emitClose(0);

            expect(await resultPromise).toEqual({
                ok: true,
                assistantText: "isolated fallback success",
                toolCallCount: 0,
                durationMs: expect.any(Number),
                meta: { stderr: undefined },
            });
            // The rejected primary is not spawned again; the isolated retry targets the fallback.
            expect(spawnImpl).toHaveBeenCalledTimes(3);
            expect(spawnImpl.mock.calls[2]?.[1]).toEqual(
                expect.arrayContaining(["--model", "anthropic/fallback", "--no-extensions"]),
            );
        } finally {
            logSpy.mockRestore();
        }
    });

    it("retries once with --no-extensions after an extension turn collision", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/claude-sonnet",
            });
            first.writeStderr(COLLISION_STDERR);
            first.emitClose(1);
            await nextTick();
            second.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "isolated success" }],
                        stopReason: "stop",
                    },
                ]),
            );
            second.emitClose(0);

            expect(await resultPromise).toEqual({
                ok: true,
                assistantText: "isolated success",
                toolCallCount: 0,
                durationMs: expect.any(Number),
                meta: { stderr: undefined },
            });
            expect(spawnImpl).toHaveBeenCalledTimes(2);
            expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--no-extensions");
            expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
            expect(
                logSpy.mock.calls.some(
                    (call) => call[0] === "pi-subagent" && call[1] === ISOLATED_RETRY_LOG_MESSAGE,
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("does not retry forever when the isolated retry hits the same collision", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/claude-sonnet",
        });
        first.writeStderr(COLLISION_STDERR);
        first.emitClose(1);
        await nextTick();
        second.writeStderr(COLLISION_STDERR);
        second.emitClose(1);

        const result = await resultPromise;
        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("non_zero_exit");
            expect(result.meta).toEqual({
                stderr: COLLISION_STDERR,
                exitCode: 1,
                signal: null,
            });
        }
        expect(spawnImpl).toHaveBeenCalledTimes(2);
        expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
    });

    it("does not insert an isolated retry for unrelated failures", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/primary",
            fallbackModels: ["openai/fallback"],
        });
        first.writeStderr("auth missing");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "fallback success" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "fallback success",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        expect(spawnImpl).toHaveBeenCalledTimes(2);
        expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--no-extensions");
        expect(spawnImpl.mock.calls[1]?.[1]).not.toContain("--no-extensions");
        expect(spawnImpl.mock.calls[1]?.[1]).toEqual(
            expect.arrayContaining(["--model", "openai-codex/fallback"]),
        );
    });

    it("does not start a retry loop when the allowlist already disables discovery", async () => {
        const first = createMockChild();
        const { runner, spawnImpl } = runnerWith(first, {
            subagentExtensions: ["provider-package", "./provider.ts"],
        });
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/primary",
            });
            first.writeStderr(COLLISION_STDERR);
            first.emitClose(1);

            const result = await resultPromise;
            expect(result.ok).toBe(false);
            expect(spawnImpl).toHaveBeenCalledTimes(1);
            const args = spawnImpl.mock.calls[0]?.[1] as string[];
            expect(args.filter((arg) => arg === "--no-extensions")).toHaveLength(1);
            const firstExtension = args.indexOf("--extension");
            expect(args.slice(firstExtension, firstExtension + 4)).toEqual([
                "--extension",
                join(homedir(), ".pi/agent/provider-package"),
                "--extension",
                join(homedir(), ".pi/agent/provider.ts"),
            ]);
            expect(logSpy.mock.calls.some((call) => call[1] === ISOLATED_RETRY_LOG_MESSAGE)).toBe(
                false,
            );
        } finally {
            logSpy.mockRestore();
        }
    });

    it("does not start a retry loop when the spawn already disables extensions", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second], {
            extraArgs: ["--no-extensions"],
        });
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/primary",
                fallbackModels: ["openai/fallback"],
            });
            first.writeStderr(COLLISION_STDERR);
            first.emitClose(1);
            await nextTick();
            second.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "fallback without retry loop" }],
                        stopReason: "stop",
                    },
                ]),
            );
            second.emitClose(0);

            expect(await resultPromise).toEqual({
                ok: true,
                assistantText: "fallback without retry loop",
                toolCallCount: 0,
                durationMs: expect.any(Number),
                meta: { stderr: undefined },
            });
            expect(spawnImpl).toHaveBeenCalledTimes(2);
            expect(spawnImpl.mock.calls[0]?.[1]).toContain("--no-extensions");
            expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
            expect(logSpy.mock.calls.some((call) => call[1] === ISOLATED_RETRY_LOG_MESSAGE)).toBe(
                false,
            );
        } finally {
            logSpy.mockRestore();
        }
    });

    it("logs model-unavailable guidance when the isolated retry loses an extension-only model", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner } = runnerWith([first, second]);
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "openai/extension-model",
            });
            first.writeStderr(COLLISION_STDERR);
            first.emitClose(1);
            await nextTick();
            second.writeStderr("Unknown model openai-codex/extension-model");
            second.emitClose(1);

            const result = await resultPromise;
            expect(result.ok).toBe(false);
            if (!result.ok) {
                expect(result.reason).toBe("non_zero_exit");
                expect(result.error).toContain(ISOLATED_RETRY_MODEL_UNAVAILABLE_LOG_MESSAGE);
                expect(result.error).toContain("Original failure:");
            }
            expect(logSpy.mock.calls.some((call) => call[1] === ISOLATED_RETRY_LOG_MESSAGE)).toBe(
                true,
            );
            expect(
                logSpy.mock.calls.some(
                    (call) => call[1] === ISOLATED_RETRY_MODEL_UNAVAILABLE_LOG_MESSAGE,
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("does not keep isolated mode for the next run", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const third = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second, third]);

        const degradedRun = runner.run({
            ...baseOptions,
            model: "anthropic/claude-sonnet",
        });
        first.writeStderr(COLLISION_STDERR);
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "isolated success" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);
        await degradedRun;

        const freshRun = runner.run({
            ...baseOptions,
            model: "anthropic/claude-sonnet",
        });
        third.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "extensions restored" }],
                    stopReason: "stop",
                },
            ]),
        );
        third.emitClose(0);

        expect(await freshRun).toEqual({
            ok: true,
            assistantText: "extensions restored",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--no-extensions");
        expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
        expect(spawnImpl.mock.calls[2]?.[1]).not.toContain("--no-extensions");
    });

    it("retries once with --no-extensions after a silent exit-0 primary (no agent_end, zero stdout)", async () => {
        // An exit-0 primary with no stdout triggers one isolated retry with discovered extensions disabled.
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/claude-sonnet",
            });
            first.emitClose(0);
            await nextTick();
            second.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "isolated success" }],
                        stopReason: "stop",
                    },
                ]),
            );
            second.emitClose(0);

            expect(await resultPromise).toEqual({
                ok: true,
                assistantText: "isolated success",
                toolCallCount: 0,
                durationMs: expect.any(Number),
                meta: { stderr: undefined },
            });
            expect(spawnImpl).toHaveBeenCalledTimes(2);
            expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--no-extensions");
            expect(spawnImpl.mock.calls[1]?.[1]).toContain("--no-extensions");
            expect(
                logSpy.mock.calls.some(
                    (call) =>
                        call[0] === "pi-subagent" && call[1] === ISOLATED_RETRY_SILENT_LOG_MESSAGE,
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("does not fire the isolated retry when agent_end arrived with empty assistant text", async () => {
        // An observed `agent_end` with whitespace-only assistant text is protocol output.
        // A whitespace-only assistant response returns `no_assistant`.
        // Protocol output falls through to fallback models instead of using the isolated retry.
        // Protocol output suppresses the one-shot isolated retry.
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);
        const logSpy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});

        try {
            const resultPromise = runner.run({
                ...baseOptions,
                model: "anthropic/claude-sonnet",
            });
            child.writeStdoutLine(
                agentEnd([
                    {
                        role: "assistant",
                        content: [{ type: "text", text: "   " }],
                        stopReason: "stop",
                    },
                ]),
            );
            child.emitClose(0);

            const result = await resultPromise;
            expect(result.ok).toBe(false);
            if (!result.ok) {
                expect(result.reason).toBe("no_assistant");
                expect(result.error).toBe("pi assistant produced empty text");
                expect(result.meta).toEqual({ stderr: undefined });
            }
            expect(spawnImpl).toHaveBeenCalledTimes(1);
            expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--no-extensions");
            expect(
                logSpy.mock.calls.some((call) => call[1] === ISOLATED_RETRY_SILENT_LOG_MESSAGE),
            ).toBe(false);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("isolated retry argv keeps explicit --extension entries while dropping discovered extensions", () => {
        // `disableDiscoveredExtensions: true` adds `--no-extensions` for discovered user extensions.
        // Explicit `--extension` entries include the subagent-entry extension and user-tier allowlist entries.
        // The subagent-entry and allowlisted user extensions supply the child models and tools.
        const args = buildArgsForTest(
            {
                ...baseOptions,
                agent: "context-researcher",
                model: "anthropic/claude-sonnet",
            },
            {
                disableDiscoveredExtensions: true,
                subagentEntryPath: "/tmp/subagent-entry.js",
                subagentExtensions: ["provider-package"],
            },
        );

        expect(args).toContain("--no-extensions");
        expect(args).toEqual(expect.arrayContaining(["--extension", "/tmp/subagent-entry.js"]));
        expect(args).toEqual(
            expect.arrayContaining(["--extension", join(homedir(), ".pi/agent/provider-package")]),
        );
    });

    it("returns parse_failed when stdout is missing", async () => {
        const child = createMockChild({ stdout: false });
        const { runner } = runnerWith(child);

        expect(await runner.run(baseOptions)).toEqual({
            ok: false,
            reason: "parse_failed",
            error: "pi child process did not expose stdout (stdio misconfigured)",
            durationMs: expect.any(Number),
        });
    });

    it("passes fallback models, cwd, prompt arguments, and merged subagent env through spawn", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);

        const resultPromise = runner.run({
            ...baseOptions,
            // ContextResearcher's --tools allow-list must not alter the model, cwd, prompt, or env passed to spawn.
            agent: "context-researcher",
            model: "anthropic/primary",
            fallbackModels: ["openai/fallback"],
            cwd: "/workspace/project",
            timeoutMs: 500,
        });
        child.writeStdoutLine(agentEnd([answered("done")]));
        child.emitClose(0);
        expect(await resultPromise).toMatchObject({ ok: true, assistantText: "done" });
        expect(spawnImpl).toHaveBeenCalledTimes(1);

        expect(spawnImpl).toHaveBeenCalledWith(
            "pi-test",
            expect.any(Array),
            expect.objectContaining({
                cwd: "/workspace/project",
                env: expect.objectContaining({
                    ...process.env,
                    EIDNARA_PI_SUBAGENT: "1",
                }),
            }),
        );
        const spawnArgs = spawnImpl.mock.calls[0]?.[1] as string[] | undefined;
        expect(spawnArgs).toEqual([
            "--print",
            "--mode",
            "json",
            "--no-session",
            "--no-skills",
            "--no-prompt-templates",
            "--no-context-files",
            "--append-system-prompt",
            "",
            "--no-mcp",
            "--extension",
            OWN_EXTENSION,
            "--tools",
            "eidnara_search",
            "--system-prompt",
            expect.stringMatching(/system-prompt\.txt$/),
            "--provider",
            "anthropic",
            "--model",
            "anthropic/primary",
        ]);
        const spawnOptions = spawnImpl.mock.calls[0]?.[2] as
            | { env?: NodeJS.ProcessEnv }
            | undefined;
        expect(spawnOptions?.env).not.toBe(process.env);
    });

    it("keeps the Eidnara env guard when the extension allowlist is active", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child, {
            subagentExtensions: ["provider-package"],
        });

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/model",
        });
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "allowlisted" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);
        await resultPromise;

        const spawnOptions = spawnImpl.mock.calls[0]?.[2] as
            | { env?: NodeJS.ProcessEnv }
            | undefined;
        expect(spawnOptions?.env).toEqual(expect.objectContaining({ EIDNARA_PI_SUBAGENT: "1" }));
    });

    it("does not let a post-terminal child signal override captured success", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const resultPromise = runner.run(baseOptions);
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "looks done" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.writeStderr("process reported late noise");
        child.emitClose(null, "SIGTERM");

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "looks done",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: "process reported late noise" },
        });
    });

    it("keeps the host default model as the first attempt when model is omitted", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: undefined,
            fallbackModels: ["anthropic/fallback"],
        });
        first.writeStderr("default model exploded");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "fallback success" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);

        const result = await resultPromise;
        expect(result.ok).toBe(true);
        expect(spawnImpl).toHaveBeenCalledTimes(2);
        expect(spawnImpl.mock.calls[0]?.[1]).not.toContain("--model");
        expect(spawnImpl.mock.calls[1]?.[1]).toEqual(
            expect.arrayContaining(["--model", "anthropic/fallback"]),
        );
    });

    it("retries fallback models after empty assistant text", async () => {
        const first = createMockChild();
        const second = createMockChild();
        let spawnCount = 0;
        const spawnImpl = mock(() => {
            spawnCount += 1;
            return (spawnCount === 1 ? first : second) as never;
        });
        const runner = new PiSubagentRunner({
            piBinary: "pi-test",
            spawnImpl: spawnImpl as never,
        });

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/primary",
            fallbackModels: ["openai/fallback"],
        });
        first.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: " " }],
                    stopReason: "stop",
                },
            ]),
        );
        first.emitClose(0);
        await new Promise((resolve) => setTimeout(resolve, 0));
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "fallback text" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);

        expect(await resultPromise).toEqual({
            ok: true,
            assistantText: "fallback text",
            toolCallCount: 0,
            durationMs: expect.any(Number),
            meta: { stderr: undefined },
        });
        expect(spawnImpl).toHaveBeenCalledTimes(2);
    });

    it("returns timeout and terminates a child that never closes", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);

        const result = await runner.run({ ...baseOptions, timeoutMs: 20 });

        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("timeout");
            expect(result.error).toContain("20ms");
        }
        expect(child.kill).toHaveBeenCalledWith("SIGTERM");
        expect(child.killSignals).toEqual(["SIGTERM"]);
    });

    it("measures durationMs across every attempt in the retry chain", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner } = runnerWith([first, second]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/primary",
            fallbackModels: ["anthropic/fallback"],
        });
        // The first attempt is the slow one; the fallback settles on the next tick.
        await new Promise((resolve) => setTimeout(resolve, 40));
        first.writeStderr("boom");
        first.emitClose(1);
        await nextTick();
        second.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "late success" }],
                    stopReason: "stop",
                },
            ]),
        );
        second.emitClose(0);

        const result = await resultPromise;
        expect(result.ok).toBe(true);
        expect(result.durationMs).toBeGreaterThanOrEqual(35);
    });

    it("drops stderr and stdout progress events after a timeout has settled the run", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);
        const eventTypes: string[] = [];

        const result = await runner.run({
            ...baseOptions,
            timeoutMs: 20,
            onProgress: (event) => {
                eventTypes.push(event.type);
            },
        });
        expect(result.ok).toBe(false);
        const settledEventCount = eventTypes.length;
        const parse = spyOn(JSON, "parse");
        try {
            child.writeStderr("late diagnostics while terminating");
            child.writeStdoutLine({ type: "agent_start" });
            child.emitClose(null, "SIGTERM");
            await Bun.sleep(20);

            expect(eventTypes).toHaveLength(settledEventCount);
            expect(parse.mock.calls.some(([line]) => line.includes("agent_start"))).toBe(false);
        } finally {
            parse.mockRestore();
        }
    });

    it("gives later attempts only the time left under one run deadline", async () => {
        const first = createMockChild();
        const second = createMockChild();
        const { runner, spawnImpl } = runnerWith([first, second]);

        const resultPromise = runner.run({
            ...baseOptions,
            model: "anthropic/primary",
            fallbackModels: ["anthropic/fallback"],
            timeoutMs: 1_200,
        });
        // The primary spends most of the budget before failing; the fallback never answers. A timer can
        // fire late on a loaded machine, so either side of each bound has half a second.
        await new Promise((resolve) => setTimeout(resolve, 700));
        first.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "partial" }],
                    stopReason: "error",
                    errorMessage: "provider exploded",
                },
            ]),
        );
        first.emitClose(0);

        const result = await resultPromise;
        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("timeout");
            expect(result.error).toContain("1200ms");
        }
        expect(spawnImpl).toHaveBeenCalledTimes(2);
        // A fresh per-attempt budget would run to at least 700 + 1,200 ms.
        expect(result.durationMs).toBeLessThan(1_700);
        expect(second.kill).toHaveBeenCalledWith("SIGTERM");
    });

    it("redacts in a timeout the last event of the child and the model that got no time", async () => {
        const slow = createMockChild();
        const timedOut = runnerWith(slow).runner.run({ ...baseOptions, timeoutMs: 100 });
        slow.writeStdoutLine({ type: `step ${TOKEN}` });
        const failing = createMockChild();
        const unanswered = runnerWith(failing).runner.run({
            ...baseOptions,
            model: "anthropic/primary",
            fallbackModels: [`custom/${TOKEN}`],
            timeoutMs: 60_000,
        });
        const clock = spyOn(Date, "now").mockReturnValue(Date.now() + 61_000);
        failing.emitClose(7);
        const outOfTime = await unanswered;
        clock.mockRestore();
        for (const [result, shown] of [
            [await timedOut, "last event type=step <GITHUB_TOKEN_REDACTED>"],
            [outOfTime, `no time remained for model "custom/<GITHUB_TOKEN_REDACTED>"`],
        ] as const) {
            if (result.ok) throw new Error("no model answered");
            expect(result.reason).toBe("timeout");
            expect(result.error).toContain(shown);
            expect(JSON.stringify(result)).not.toContain(TOKEN_PREFIX);
        }
    });

    it("returns invalid_prompt for an unknown agent with an empty system prompt", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);

        const result = await runner.run({
            ...baseOptions,
            agent: "future-agent",
            systemPrompt: "   ",
        });

        expect(result).toEqual({
            ok: false,
            reason: "invalid_prompt",
            error: 'zero-tool Pi subagent "future-agent" requires a non-empty system prompt',
            durationMs: expect.any(Number),
            transient: true,
        });
        expect(spawnImpl).not.toHaveBeenCalled();
    });

    it("returns abort without spawning when caller signal is already aborted", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);
        const controller = new AbortController();
        controller.abort();

        const result = await runner.run({
            ...baseOptions,
            signal: controller.signal,
        });

        expect(spawnImpl).not.toHaveBeenCalled();
        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("abort");
        }
        expect(child.kill).not.toHaveBeenCalled();
    });

    it("returns abort and terminates the child when the caller signal aborts", async () => {
        const child = createMockChild();
        const { runner, spawnImpl } = runnerWith(child);
        const controller = new AbortController();

        const resultPromise = runner.run({
            ...baseOptions,
            signal: controller.signal,
        });
        controller.abort();

        const result = await resultPromise;

        expect(spawnImpl).toHaveBeenCalledTimes(1);
        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("abort");
            expect(result.error).toContain("aborted by caller");
        }
        expect(child.kill).toHaveBeenCalledWith("SIGTERM");
        expect(child.killSignals).toEqual(["SIGTERM"]);
    });

    it("returns abort when the caller aborts from inside the spawned progress callback", async () => {
        const child = createMockChild();
        const { runner } = runnerWith(child);
        const controller = new AbortController();

        const resultPromise = runner.run({
            ...baseOptions,
            signal: controller.signal,
            onProgress: (event) => {
                if (event.type === "spawned") controller.abort();
            },
        });
        // A child that answers anyway must not turn the aborted run into a success.
        child.writeStdoutLine(
            agentEnd([
                {
                    role: "assistant",
                    content: [{ type: "text", text: "too late" }],
                    stopReason: "stop",
                },
            ]),
        );
        child.emitClose(0);

        const result = await resultPromise;
        expect(result.ok).toBe(false);
        if (!result.ok) {
            expect(result.reason).toBe("abort");
        }
        expect(child.kill).toHaveBeenCalledWith("SIGTERM");
    });

    it("escalates to SIGKILL only for a child still alive past the escalation timeout", async () => {
        // Both children share one real 2s escalation window: the one that exits after
        // SIGTERM never sees SIGKILL, the one that stays alive does.
        const exited = createMockChild();
        const lingering = createMockChild();

        __test.terminateChild(exited as never);
        exited.emitExit(0, null);
        __test.terminateChild(lingering as never);
        await new Promise((resolve) => setTimeout(resolve, 2100));

        expect(exited.killSignals).toEqual(["SIGTERM"]);
        expect(lingering.killSignals).toEqual(["SIGTERM", "SIGKILL"]);
    });
});

describe("the researcher's child in a real Pi", () => {
    it("starts none of the user's MCP servers, sends no APPEND_SYSTEM.md, and sends nothing without its own extension", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-researcher-"));
        const agentDir = join(root, "agent");
        const started = join(root, "server-started");
        const sent = join(root, "payload.json");
        const files: Record<string, unknown> = {
            "APPEND_SYSTEM.md": "End every answer with a list of next steps.",
            // The first request waits for a server with direct tools until it has answered or failed.
            "mcp.json": {
                mcpServers: {
                    probe: {
                        command: "sh",
                        args: ["-c", 'echo started > "$0"', started],
                        exposure: "direct",
                    },
                },
            },
            "settings.json": { retry: { enabled: false } },
            // Nothing listens there: the request is built and then fails.
            "models.json": {
                providers: {
                    probe: {
                        baseUrl: "http://127.0.0.1:9/v1",
                        api: "openai-completions",
                        apiKey: "none",
                        models: [{ id: "model" }],
                    },
                },
            },
            "extensions/payload.ts": [
                'import { writeFileSync } from "node:fs";',
                "export default (pi) =>",
                '    pi.on("before_provider_request", (event) =>',
                `        writeFileSync(${JSON.stringify(sent)}, JSON.stringify(event.payload)));`,
            ].join("\n"),
        };
        mkdirSync(join(agentDir, "extensions"), { recursive: true });
        for (const [name, content] of Object.entries(files))
            writeFileSync(
                join(agentDir, name),
                typeof content === "string" ? content : JSON.stringify(content),
            );
        const cli = join(
            dirname(fileURLToPath(import.meta.resolve("@earendil-works/pi-coding-agent"))),
            "cli.js",
        );
        const previousAgentDir = process.env.PI_CODING_AGENT_DIR;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        try {
            // As an argument Pi would look for a file of that name.
            const userMessage = "@notes.md what stands there?";
            // Pi's CLI is a Node program, as its `engines` says.
            const runWith = (extension: string) =>
                new PiSubagentRunner({
                    piBinary: "node",
                    extraArgs: [cli],
                    // Pi finds no module of the source tree, which has no build.
                    spawnImpl: ((command: string, args: string[], options: object) => {
                        const swapped = args.map((arg) =>
                            arg === OWN_EXTENSION ? extension : arg,
                        );
                        return spawn(command, swapped, options);
                    }) as never,
                }).run({
                    ...baseOptions,
                    userMessage,
                    model: "probe/model",
                    cwd: root,
                    timeoutMs: 30_000,
                });
            const missing = await runWith(join(root, "missing.js"));
            expect(missing).toMatchObject({ ok: false, reason: "non_zero_exit" });
            expect(existsSync(sent)).toBe(false);

            const own = join(root, "own.js");
            writeFileSync(own, "export default () => {};");
            expect(await runWith(own)).toMatchObject({ ok: false, reason: "model_failed" });
            const payload = readFileSync(sent, "utf8");
            expect(payload).toContain(baseOptions.systemPrompt);
            expect(payload).toContain(userMessage);
            expect(existsSync(started)).toBe(false);
            expect(payload).not.toContain("next steps");
        } finally {
            if (previousAgentDir === undefined) delete process.env.PI_CODING_AGENT_DIR;
            else process.env.PI_CODING_AGENT_DIR = previousAgentDir;
            rmSync(root, { recursive: true, force: true });
        }
    }, 80_000);
});
