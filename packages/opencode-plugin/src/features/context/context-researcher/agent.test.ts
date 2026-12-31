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
                        info: { role: "assistant", time: { created: Date.now() } },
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
                        info: { role: "assistant", time: { created: Date.now() } },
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
                    info: { role: "assistant", time: { created: Date.now() } },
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
    const behind = async (...answers: { error?: unknown; parts: unknown[] }[]) => {
        const messages: unknown[] = [];
        const client = createContextResearcherClient({ messages });
        (client.session.prompt as ReturnType<typeof mock>).mockImplementation(async () => {
            const { error, parts } = answers[messages.length] ?? answers[answers.length - 1];
            const time = { created: messages.length };
            messages.push({ info: { role: "assistant", time, error }, parts });
        });
        const answer = await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Which prefix do temporary files take here?",
            config: { ...baseConfig, fallback_models: ["custom/second", "custom/third"] },
        });
        return { answer, asked: messages.length };
    };

    // The last row rejects a cure that reads the session's first answer, or heeds a cancel of the first model alone.
    it("asks no further model of the list where OpenCode ended the researcher's session by its own cancel", async () => {
        const failed = (asked: number) => ({ answer: { kind: "failed" }, asked });
        const cutOff = [{ type: "text", text: "<think>cut off mid-" }];
        expect(await behind({ error: ABORTED, parts: [] })).toEqual(failed(1));
        expect(await behind({ error: ABORTED, parts: cutOff })).toEqual(failed(1));
        expect(await behind({ parts: [] }, { error: ABORTED, parts: [] })).toEqual(failed(2));
    });

    // Rejects a cure that ends the list behind every empty answer.
    it("asks each further model of the list behind an answer with no text and no such error", async () => {
        for (const error of [undefined, boom])
            expect(await behind({ error, parts: [] })).toEqual({
                answer: { kind: "failed" },
                asked: 3,
            });
    });

    // Rejects a cure that reads the error ahead of the text, which would take the answer from the prompt.
    it("keeps the text that the researcher had written where OpenCode ended its session", async () => {
        const parts = [{ type: "text", text: "Relevant memory briefing" }];
        expect(await behind({ error: ABORTED, parts })).toEqual({
            answer: { kind: "found", text: "Relevant memory briefing" },
            asked: 1,
        });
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
