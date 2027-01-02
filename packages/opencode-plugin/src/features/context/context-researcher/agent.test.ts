/// <reference types="bun-types" />

import { afterAll, afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import type { ContextResearcherConfig } from "../../../config/schema/eidnara";
import { childSystemTexts } from "../../../hooks/context/child-session-spawn";
import type { PluginContext } from "../../../plugin/types";
import * as logger from "../../../shared/logger";
import { researched } from "../../../testing/researched";
import { readAnswer, runContextResearcher } from "./agent";
import { UNSEARCHED_NOTICE } from "./core";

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
                data: args.messages ?? researched("Relevant memory briefing"),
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
                messages: researched(text),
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
            messages: researched("<think>searched</think>No relevant memories found."),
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
    /** What a list of three models gives, each of which leaves the next of `answers` in its session, or the last one again. */
    type Answer = { role?: string; error?: unknown; finish?: string; parts: unknown[] };
    const behind = async (...answers: (Answer | unknown[] | "down")[]) => {
        const sessions: unknown[][] = [];
        const asked: unknown[] = [];
        const client = createContextResearcherClient();
        const { create, prompt, messages } = client.session as unknown as Record<
            "create" | "prompt" | "messages",
            ReturnType<typeof mock>
        >;
        create.mockImplementation(async () => ({ data: { id: `${sessions.push([]) - 1}` } }));
        messages.mockImplementation(async ({ path }) => ({ data: sessions[Number(path.id)] }));
        prompt.mockImplementation(async ({ path, body }) => {
            const answer = answers[asked.length] ?? answers[answers.length - 1];
            asked.push(body.model?.modelID ?? "primary");
            if (answer === "down") throw new Error("down");
            const transcript = sessions[Number(path.id)];
            if (Array.isArray(answer)) transcript?.push(...answer);
            else {
                const { role = "assistant", error, finish, parts } = answer as Answer;
                const time = { created: Date.now() };
                const info = { role, agent: "context-researcher", time, error, finish };
                transcript?.push(...researched("", time.created).slice(0, 1), { info, parts });
            }
        });
        const answer = await runContextResearcher({
            client,
            projectPath: "/repo/project",
            userMessage: "Which prefix do temporary files take here?",
            config: { ...baseConfig, fallback_models: ["custom/second", "custom/third"] },
            // The command hands its own signal on, which nobody aborts here.
            signal: new AbortController().signal,
        });
        const removed = (client.session.delete as ReturnType<typeof mock>).mock.calls;
        expect(removed.map(([{ path }]) => path.id)).toEqual(sessions.map((_, id) => `${id}`));
        expect(sessions).toHaveLength(asked.length);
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

    describe("readAnswer", () => {
        const agent = "context-researcher";
        const [answeredSearch] = researched("");
        const message = (info: object, ...parts: object[]) => ({
            info: {
                role: "assistant",
                agent,
                time: { created: Date.now() },
                finish: "stop",
                ...info,
            },
            parts: [{ type: "text", text: "Temporary files take the pre" }, ...parts],
        });
        const searched = (state: object, tool = "eidnara_search") =>
            message({ finish: "tool-calls", time: { created: 1 } }, { type: "tool", tool, state });
        const completed = { status: "completed", output: "[1] [memory] id=mem_1 Use Bun." };
        const empty = { ...completed, output: 'No results found for "x" in the memories of /p.' };

        it("takes the researcher's own whole last message behind a search that gave a memory", () => {
            for (const search of [answeredSearch, searched(completed)])
                expect(readAnswer([search, message({})])).toEqual({
                    text: "Temporary files take the pre",
                    refused: undefined,
                    isAborted: false,
                });
        });

        it("takes the reply that there is no memory behind a search that did not fail", () => {
            const none = [{ type: "text", text: "No relevant memories found." }];
            const refusedBehind = (state?: object) =>
                readAnswer([state && searched(state), { ...message({}), parts: none }]).refused;
            expect([completed, empty].map(refusedBehind)).toEqual([undefined, undefined]);
            const failed = { ...completed, output: "Error: off." };
            const unborne = "got no answer from the memory";
            expect([undefined, failed].map(refusedBehind)).toEqual([unborne, unborne]);
        });

        // Each row rejects a reading that leaves one condition out, or that knows bad finishes by a list. A provider that
        // sends no reason has `unknown` or `other`, and a stream that broke off has too.
        it.each([
            ...["length", "tool-calls", "content-filter", "unknown", "other", undefined].map(
                (finish) => [`the finish ${finish}`, message({ finish })] as const,
            ),
            ["an error", message({ error: boom })],
            ["an error named stop", message({ error: { name: "stop" }, finish: "length" })],
            ["a tool call beside stop", message({}, { type: "tool", tool: "eidnara_search" })],
            ["a summary of OpenCode's own", message({ agent: "compaction", summary: true })],
        ])("refuses a last message with %s", (_what, last) => {
            const { refused } = readAnswer([
                answeredSearch,
                message({ time: { created: 2 } }),
                last,
            ]);
            expect(refused).toStartWith("gave no whole answer (");
        });

        it.each([
            ["none", undefined],
            [
                "one that failed, with what it had by then",
                searched({ ...completed, status: "error" }),
            ],
            ["one that found nothing", searched(empty)],
            [
                "one of no source",
                searched({
                    ...completed,
                    output: "No results found: no source was named, so nothing was searched.",
                }),
            ],
            ["one that never ended", searched({ status: "running" })],
            [
                "one that gave an error as its text",
                searched({ ...completed, output: "Error: off." }),
            ],
            ["one of another tool", searched(completed, "task")],
        ])("refuses a whole answer behind no search of the memory: %s", (_what, search) => {
            expect(readAnswer([search, message({})]).refused).toBe("got no answer from the memory");
        });

        it("reads the text and the end of one message, and an abort beside an end that cannot be read", () => {
            const times = [1, Number.MAX_SAFE_INTEGER];
            const flips = {
                get created() {
                    return times.shift() ?? times[0];
                },
            };
            const cut = {
                ...message({ finish: "length", time: flips }),
                parts: [{ type: "text", text: "Cut" }],
            };
            expect(readAnswer([answeredSearch, message({}), cut])).toMatchObject({
                text: "Temporary files take the pre",
                refused: undefined,
            });
            const info = {
                role: "assistant",
                agent,
                time: {},
                error: ABORTED,
                get finish(): never {
                    throw new Error("trap");
                },
            };
            expect(readAnswer([{ info, parts: [] }]).isAborted).toBe(true);
        });
    });

    it("gives no text that was cut off, asks the next model, and ends the list behind an abort", async () => {
        const logged = spyOn(logger, "log").mockImplementation(() => {});
        const parts = [{ type: "text", text: "Temporary files take the pre" }];
        const cut = { finish: "length", parts };
        expect(await behind(cut, researched("They take tmp_."))).toEqual({
            answer: { kind: "found", text: "They take tmp_." },
            asked: ["primary", "second"],
        });
        expect(await behind({ error: ABORTED, parts })).toEqual({
            answer: { kind: "failed" },
            asked: ["primary"],
        });
        expect(await behind(cut)).toEqual({
            answer: { kind: "failed" },
            asked: ["primary", "second", "third"],
        });
        expect(logged).toHaveBeenLastCalledWith(
            "[eidnara] context_researcher failed:",
            new Error("ContextResearcher gave no whole answer (length)."),
        );
    });

    // The notice is for a last model that did not search. Rejects one that an earlier model of the list leaves standing.
    it("says that nothing was found where the last model of the list did not search the memory", async () => {
        const unsearched = researched("They take tmp_.").slice(1);
        const all = ["primary", "second", "third"];
        const notice = UNSEARCHED_NOTICE;
        expect(await behind(unsearched)).toEqual({
            answer: { kind: "failed", notice },
            asked: all,
        });
        expect(await behind(unsearched, unsearched, "down")).toEqual({
            answer: { kind: "failed" },
            asked: all,
        });
        expect((await behind(unsearched, researched("They take tmp_."))).answer.kind).toBe("found");
    });

    it("names the configured model in the first request too, since another plugin can register the agent anew", async () => {
        for (const [model, providerID, modelID] of [
            ["custom/first", "custom", "first"],
            ["custom/of/a-vendor", "custom", "of/a-vendor"],
            // OpenCode reads a name without a provider so, and has no such model.
            ["first", "first", ""],
        ]) {
            const client = createContextResearcherClient();
            const config = { ...baseConfig, model };
            await runContextResearcher({ client, projectPath: "/p", userMessage: "x", config });
            const [[{ body }]] = (client.session.prompt as ReturnType<typeof mock>).mock.calls;
            expect(body.model).toEqual({ providerID, modelID });
        }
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
        // It can still run, and its text keeps OpenCode's own and a summary by another model out.
        expect(childSystemTexts.has("context_researcher-child")).toBe(true);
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
