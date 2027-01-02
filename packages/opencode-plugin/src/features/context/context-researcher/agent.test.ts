/// <reference types="bun-types" />

import { afterAll, afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import type { ContextResearcherConfig } from "../../../config/schema/eidnara";
import type { PluginContext } from "../../../plugin/types";
import * as logger from "../../../shared/logger";
import { runContextResearcher } from "./agent";

const baseConfig: ContextResearcherConfig = {
    enabled: true,
    timeout_ms: 5_000,
};

function createContextResearcherClient(
    args: { createSessionId?: string | null; messages?: unknown[] } = {},
): PluginContext["client"] {
    return {
        session: {
            create: mock(async () =>
                args.createSessionId === null
                    ? { data: {} }
                    : { data: { id: args.createSessionId ?? "context_researcher-child" } },
            ),
            prompt: mock(async () => undefined),
            messages: mock(async () => ({
                data: args.messages ?? [
                    {
                        info: { role: "assistant", time: { created: Date.now() }, finish: "stop" },
                        parts: [{ type: "text", text: "Relevant memory briefing" }],
                    },
                ],
            })),
            delete: mock(async () => ({ data: undefined })),
        },
    } as unknown as PluginContext["client"];
}

afterEach(() => {
    mock.restore();
});

afterAll(() => {
    mock.restore();
});

describe("runContextResearcher", () => {
    it("creates a child session, prompts the context_researcher agent, and deletes the child session", async () => {
        const client = createContextResearcherClient();

        const result = await runContextResearcher({
            client,
            sessionId: "ses-parent",
            projectPath: "/repo/project",
            sessionDirectory: "/repo/project",
            userMessage: "Implement context_researcher and keep Bun workflow rules.",
            config: baseConfig,
        });

        expect(result).toEqual({ kind: "found", text: "Relevant memory briefing" });
        expect(client.session.create).toHaveBeenCalledWith({
            body: { parentID: "ses-parent", title: "eidnara-context_researcher" },
            query: { directory: "/repo/project" },
        });
        expect(client.session.prompt).toHaveBeenCalledWith(
            expect.objectContaining({
                path: { id: "context_researcher-child" },
                query: { directory: "/repo/project" },
                body: {
                    agent: "context-researcher",
                    system: expect.stringContaining('eidnara_search(query="'),
                    parts: [
                        {
                            type: "text",
                            text: "Implement context_researcher and keep Bun workflow rules.",
                            synthetic: true,
                        },
                    ],
                },
            }),
        );
        expect(client.session.messages).toHaveBeenCalledWith({
            path: { id: "context_researcher-child" },
            query: { directory: "/repo/project", limit: 50 },
        });
        expect(client.session.delete).toHaveBeenCalledWith({
            path: { id: "context_researcher-child" },
        });
    });

    it("strips closed and trailing unterminated thinking blocks and rejects reasoning-only output", async () => {
        for (const [text, expected] of [
            ["<think>hidden</think>Focused result", "Focused result"],
            ["<think>hidden</think>Focused result<think>more reasoning", "Focused result"],
            ["<think>reasoning cut off mid-", null],
        ] as const) {
            const client = createContextResearcherClient({
                messages: [
                    {
                        info: { role: "assistant", time: { created: Date.now() }, finish: "stop" },
                        parts: [{ type: "text", text }],
                    },
                ],
            });

            const result = await runContextResearcher({
                client,
                projectPath: "/repo/project",
                userMessage: "Implement context_researcher.",
                config: baseConfig,
            });

            expect(result).toEqual(
                expected === null ? { kind: "failed" } : { kind: "found", text: expected },
            );
        }
    });

    it("says for the no-result sentinel that it found nothing, and not that it failed", async () => {
        const client = createContextResearcherClient({
            messages: [
                {
                    info: { role: "assistant", time: { created: Date.now() }, finish: "stop" },
                    parts: [
                        {
                            type: "text",
                            text: "<think>searched</think>No relevant memories found.",
                        },
                    ],
                },
            ],
        });

        const result = await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Implement context_researcher.",
            config: baseConfig,
        });

        expect(result).toEqual({ kind: "nothing" });
        // The sentinel is a completed run, so it must not trigger a fallback-model retry.
        expect(client.session.prompt).toHaveBeenCalledTimes(1);
    });

    it("fails when the child session cannot be created", async () => {
        const client = createContextResearcherClient({ createSessionId: null });

        const result = await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Implement context_researcher.",
            config: baseConfig,
        });

        expect(result).toEqual({ kind: "failed" });
        expect(client.session.delete).not.toHaveBeenCalled();
    });

    // OpenCode 1.19.6 leaves this error in a session that a client of its server aborted.
    const ABORTED = { name: "MessageAbortedError", data: { message: "Aborted" } };
    const boom = { name: "UnknownError", data: { message: "Aborted" } };
    /** The answer behind a list of three models, each of which leaves the next of `answers`, or the last one again. */
    type Answer = { role?: string; error?: unknown; finish?: string; parts: unknown[] };
    const behind = async (...answers: Answer[]) => {
        const messages: unknown[] = [];
        const asked: unknown[] = [];
        const client = createContextResearcherClient({ messages });
        (client.session.prompt as ReturnType<typeof mock>).mockImplementation(async ({ body }) => {
            const { role, error, finish, parts } =
                answers[asked.length] ?? answers[answers.length - 1];
            const time = { created: asked.length };
            asked.push(body.model?.modelID ?? "primary");
            messages.push({ info: { role: role ?? "assistant", time, error, finish }, parts });
        });
        const answer = await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Which prefix do temporary files take here?",
            config: { ...baseConfig, fallback_models: ["custom/second", "custom/third"] },
            // The command hands its own signal on, which nobody aborts here.
            signal: new AbortController().signal,
        });
        return { answer, asked };
    };

    // The last row rejects a cure that reads the session's first answer, or heeds a cancel of the first model alone.
    it("asks no further model of the list where OpenCode ended the researcher's session by its own cancel", async () => {
        const logged = spyOn(logger, "log").mockImplementation(() => {});
        const failed = (...asked: string[]) => ({ answer: { kind: "failed" }, asked });
        const cutOff = [{ type: "text", text: "<think>cut off mid-" }];
        const aborted = { error: ABORTED, parts: [] };
        expect(await behind(aborted)).toEqual(failed("primary"));
        expect(await behind({ ...aborted, parts: cutOff })).toEqual(failed("primary"));
        expect(await behind({ parts: [] }, aborted)).toEqual(failed("primary", "second"));
        expect(logged).toHaveBeenLastCalledWith(
            "[eidnara] context_researcher failed:",
            new Error("OpenCode aborted its session."),
        );
    });

    // Rejects a cure that picks the answer whose error it reads by another rule than the answer whose text it reads.
    it("reads the error of the newest answer, wherever it stands and whatever else cannot be read", async () => {
        const unreadable = {
            get info(): never {
                throw new Error("trap");
            },
        };
        const of = (created: number, error?: unknown) => ({
            info: { role: "assistant", time: { created }, error },
            parts: [],
        });
        for (const [messages, prompts] of [
            [[unreadable, of(2, ABORTED), of(1)], 1],
            [[unreadable, of(2), of(1, ABORTED)], 2],
        ] as const) {
            const client = createContextResearcherClient({ messages: [...messages] });
            const config = { ...baseConfig, fallback_models: ["custom/second"] };
            await runContextResearcher({ client, projectPath: "/p", userMessage: "x", config });
            expect(client.session.prompt).toHaveBeenCalledTimes(prompts);
        }
    });

    // Rejects a cure that ends the list behind every empty answer. The last row is what OpenCode leaves of an abort ahead
    // of the answer's message: it records none.
    it("asks each further model of the list behind an answer with no text and no such error", async () => {
        const prompt = { role: "user", parts: [{ type: "text", text: "Which prefix?" }] };
        for (const last of [{ parts: [] }, { error: boom, parts: [] }, prompt])
            expect(await behind(last)).toEqual({
                answer: { kind: "failed" },
                asked: ["primary", "second", "third"],
            });
    });

    // Rejects each reading that takes an answer for whole by its text, by the lack of an error, by its `finish` alone, or by
    // a list of bad ones. A provider that sends no reason has `unknown` or `other`, and a stream that broke off has too.
    it("takes no answer that was cut off for a finding, and asks the next model of the list", async () => {
        const logged = spyOn(logger, "log").mockImplementation(() => {});
        const parts = [{ type: "text", text: "Temporary files take the pre" }];
        const whole = [{ type: "text", text: "Temporary files take the prefix tmp_." }];
        const unended = ["length", "tool-calls", "content-filter", "unknown", "other", undefined];
        for (const cut of [
            ...unended.map((finish) => ({ finish })),
            { error: boom },
            { error: boom, finish: "stop" },
        ]) {
            expect(await behind({ ...cut, parts }, { finish: "stop", parts: whole })).toEqual({
                answer: { kind: "found", text: "Temporary files take the prefix tmp_." },
                asked: ["primary", "second"],
            });
        }
        expect(await behind({ error: ABORTED, parts })).toEqual({
            answer: { kind: "failed" },
            asked: ["primary"],
        });
        await behind({ finish: "length", parts });
        expect(logged).toHaveBeenLastCalledWith(
            "[eidnara] context_researcher failed:",
            new Error("ContextResearcher's answer was cut off (length)."),
        );
    });

    // Rejects a retry of the prompt with the model that an error names, in each form in which a host can name one.
    it("asks the models of its list alone where a host suggests another one", async () => {
        const data = { providerID: "custom", modelID: "second", suggestions: ["unlisted"] };
        const payload = { name: "ProviderModelNotFoundError", data };
        const words = "Model not found: custom/second. Did you mean: unlisted?";
        for (const refuse of [
            () => Promise.reject(Object.assign(new Error("no such model"), payload)),
            () => Promise.reject(new Error("refused", { cause: { body: payload, status: 400 } })),
            () => Promise.resolve({ error: { name: "UnknownError", data: { message: words } } }),
        ]) {
            const client = createContextResearcherClient({ messages: [] });
            const prompt = client.session.prompt as ReturnType<typeof mock>;
            prompt.mockImplementation(refuse);
            const config = { ...baseConfig, fallback_models: ["custom/second", "other/third"] };
            await runContextResearcher({ client, projectPath: "/p", userMessage: "x", config });
            expect(prompt.mock.calls.map(([{ body }]) => body.model)).toEqual([
                undefined,
                { providerID: "custom", modelID: "second" },
                { providerID: "other", modelID: "third" },
            ]);
        }
    });

    it("logs a transcript that OpenCode refuses as an answer with no output", async () => {
        const client = createContextResearcherClient();
        (client.session.messages as ReturnType<typeof mock>).mockResolvedValue({ error: boom });
        const logged = spyOn(logger, "log").mockImplementation(() => {});
        await runContextResearcher({
            client,
            projectPath: "/p",
            userMessage: "x",
            config: baseConfig,
        });
        expect(logged).toHaveBeenCalledWith(
            "[eidnara] context_researcher failed:",
            new Error("ContextResearcher returned no assistant output."),
        );
    });

    it("fails when prompting fails and still deletes the child session", async () => {
        const client = createContextResearcherClient();
        (client.session.prompt as ReturnType<typeof mock>).mockRejectedValue(
            new Error("prompt timed out after 5000ms"),
        );

        const result = await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Implement context_researcher.",
            config: baseConfig,
        });

        expect(result).toEqual({ kind: "failed" });
        expect(client.session.delete).toHaveBeenCalledTimes(1);
    });

    it("logs a child session that stays with the session that asked for it", async () => {
        const client = createContextResearcherClient();
        const failure = new Error("gone");
        (client.session.delete as ReturnType<typeof mock>).mockRejectedValue(failure);
        const ofSession = spyOn(logger, "sessionLog").mockImplementation(() => {});

        await runContextResearcher({
            client,
            sessionId: "ses_one",
            projectPath: "/repo/project",
            userMessage: "Implement context_researcher.",
            config: baseConfig,
        });

        expect(ofSession.mock.calls).toEqual([
            ["ses_one", "failed to delete context_researcher child session:", failure],
        ]);
    });

    it("uses config system_prompt when provided", async () => {
        const client = createContextResearcherClient();

        await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Implement context_researcher.",
            config: {
                ...baseConfig,
                system_prompt: "Custom context_researcher system prompt",
            },
        });

        expect((client.session.prompt as ReturnType<typeof mock>).mock.calls[0]?.[0]).toEqual(
            expect.objectContaining({
                body: expect.objectContaining({
                    system: "Custom context_researcher system prompt",
                }),
            }),
        );
    });
});
