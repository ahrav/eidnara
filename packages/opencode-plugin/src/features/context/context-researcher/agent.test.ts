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

    // Seat h446 (outside, use). OpenCode 1.19.6 leaves in a session that it ended by its own cancel (`POST
    // /session/<id>/abort`, which a client of the server or a person inside the researcher's session sends) an
    // assistant message with no text and the error `MessageAbortedError`. A cancel is no model that is unavailable, so
    // the next model of `fallback_models` is not asked. The wrong reading that this rejects: the cancelled run counts
    // as an answer with no output, and the list goes on (the cell `oc-AC-stall-own`: the second model's request
    // starts 23 ms behind the cancel).
    it("asks no further model of the list where OpenCode ended the researcher's session by its own cancel", async () => {
        const client = createContextResearcherClient({
            messages: [
                {
                    info: {
                        role: "assistant",
                        time: { created: Date.now() },
                        error: { name: "MessageAbortedError", data: { message: "Aborted" } },
                    },
                    parts: [],
                },
            ],
        });

        const result = await runContextResearcher({
            client,
            sessionId: "ses-parent",
            projectPath: "/repo/project",
            userMessage: "Which prefix do temporary files take here?",
            config: {
                ...baseConfig,
                fallback_models: ["amazon-bedrock/us.anthropic.claude-sonnet-4-6"],
            },
        });

        expect(result.kind).not.toBe("found");
        expect(client.session.prompt).toHaveBeenCalledTimes(1);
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
