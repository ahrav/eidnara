import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { AssistantMessage } from "@earendil-works/pi-ai";
import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai/compat";
import {
    __setProjectIdentityTestHooks,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import {
    HostModuleTransport,
    isModuleCallBodyValid,
} from "@eidnara/opencode/hooks/context/module-transport";
import type { KernelTransportCall } from "@eidnara/opencode/shared/kernel-client";
import { Type } from "typebox";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import { fakeKernelResolver } from "../__tests__/test-utils";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";
import { observePiSystemPrompt, piSystemPromptStateFor } from "../system-prompt";

type Json = Record<string, unknown>;

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;
let serves: ReturnType<typeof spyOn>;

beforeEach(() => {
    serves = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockReturnValue(true);
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-context-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    // A summarizer chain in user configuration makes Eidnara own compaction.
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({ history_summarizer: { model: "fixture/deterministic" } }),
    );
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    await harness?.dispose();
    harness = undefined;
    serves.mockRestore();
    __test.clearPiEidnaraActive();
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

function textOf(message: unknown): string {
    const content = (message as { content?: unknown }).content;
    if (typeof content === "string") return content;
    return (content as { text?: string }[]).map((part) => part.text ?? "").join("");
}

function keepWindow(body: Json): Json {
    return {
        status: "ok",
        action: "SOFT",
        boundary: null,
        base_revision: body.base_revision,
        output_revision: `out-${String(body.base_revision)}`,
        operations: [
            {
                op: "keep",
                source: "input",
                start: 0,
                count: (body.native_messages as unknown[]).length,
            },
        ],
    };
}

function daemon(transform: (body: Json) => unknown) {
    const transforms: Json[] = [];
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        const body = input.body as Json;
        if (input.method === "transform.boundary") return { anchors: [] };
        if (input.method === "transform") {
            transforms.push(body);
            return transform(body);
        }
        return { state: "accepted" };
    });
    return { call, transforms };
}

describe("Pi context handler under createAgentSession", () => {
    it("sends the session's directory beneath the checkout root with each pass", async () => {
        const { call, transforms } = daemon(keepWindow);
        const checkout = join(root, "checkout");
        const nested = join(checkout, "packages", "app");
        mkdirSync(join(checkout, ".git"), { recursive: true });
        mkdirSync(nested, { recursive: true });
        try {
            harness = await createTestAgentSession({
                cwd: nested,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("first question");
            expect(transforms[0]?.working_directory).toBe("packages/app");
        } finally {
            call.mockRestore();
        }
    });

    it("says in the footer whether the daemon prepared the latest request", async () => {
        let isThere = true;
        const { call } = daemon((body) => {
            if (!isThere) throw new Error("no daemon");
            return keepWindow(body);
        });
        const footer: (string | undefined)[] = [];
        const setStatus = (key: string, text: string | undefined) => {
            if (key === "eidnara") footer.push(text);
        };
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: () => undefined, setStatus },
            });
            expect(footer.at(-1)).toMatch(/^eidnara: .*\)$/);
            await harness.session.prompt("first question");
            expect(footer.at(-1)).toEndWith(" · on");
            isThere = false;
            await harness.session.prompt("second question");
            expect(footer.at(-1)).toEndWith(" · off");
            isThere = true;
            await harness.session.prompt("third question");
            expect(footer.at(-1)).toEndWith(" · on");
        } finally {
            call.mockRestore();
        }
    });

    /** Runs `act` in a session with a footer, whose words `latest` tells. */
    async function withFooter(act: (latest: () => string | undefined) => Promise<void>) {
        const footer: (string | undefined)[] = [];
        const setStatus = (key: string, text: string | undefined) => {
            if (key === "eidnara") footer.push(text);
        };
        harness = await createTestAgentSession({
            cwd: root,
            extensionFactories: [eidnaraPiExtension],
            ui: { notify: () => undefined, setStatus },
        });
        await act(() => footer.at(-1));
    }

    it("says off in the footer of a session with no project and no way to fold", async () => {
        writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), "{}");
        const home = resolveProjectRootDirectory(root);
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const { call, transforms } = daemon(keepWindow);
        try {
            await withFooter(async (latest) => {
                expect(latest()).toMatch(/^eidnara: .*\)$/);
                await harness?.session.prompt("first question");
                expect(latest()).toEndWith(" · off");
                expect(harness?.requests).toHaveLength(1);
            });
            expect(transforms).toEqual([]);
        } finally {
            __setProjectIdentityTestHooks({});
            call.mockRestore();
        }
    });

    it("keeps the footer's word where the pass of a request that the user stopped fails", async () => {
        let isStopped = false;
        const { call } = daemon((body) => {
            if (!isStopped) return keepWindow(body);
            void harness?.session.abort();
            throw new Error("the daemon went");
        });
        try {
            await withFooter(async (latest) => {
                await harness?.session.prompt("first question");
                isStopped = true;
                await harness?.session.prompt("second question");
                expect(latest()).toEndWith(" · on");
                expect(harness?.requests).toHaveLength(1);
            });
        } finally {
            call.mockRestore();
        }
    });

    it("serves the applied values to the provider and names rows by entry ids", async () => {
        const { call, transforms } = daemon((body) => ({
            status: "ok",
            action: "HARD",
            boundary: null,
            base_revision: body.base_revision,
            output_revision: "out-1",
            operations: [
                {
                    op: "insert",
                    values: [
                        {
                            id: "eidnara:synthetic:m0",
                            message: { role: "user", content: "folded history", timestamp: 0 },
                        },
                    ],
                },
                {
                    op: "keep",
                    source: "input",
                    start: 0,
                    count: (body.native_messages as unknown[]).length,
                },
            ],
        }));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("first question");
            const served = harness.requests[0]?.messages ?? [];
            expect(served.map(textOf)).toEqual(["folded history", "first question"]);
            const sent = transforms[0] ?? {};
            expect(sent.serializer_profile).toBe("pi");
            const userEntry = harness.sessionManager
                .getEntries()
                .find((entry) => entry.type === "message" && entry.message.role === "user");
            expect((sent.native_messages as { id: string }[]).map((row) => row.id)).toEqual([
                userEntry?.id as string,
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("leaves Pi's array unchanged when the daemon declines", async () => {
        const { call } = daemon(() => {
            throw new Error("daemon unavailable");
        });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("plain question");
            expect((harness.requests[0]?.messages ?? []).map(textOf)).toEqual(["plain question"]);
        } finally {
            call.mockRestore();
        }
    });

    it("names the retry's rows by entry ids after Pi drops the failed response", async () => {
        const { call, transforms } = daemon(keepWindow);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { retry: { enabled: true, maxRetries: 1, baseDelayMs: 1 } },
            });
            harness.respond([
                fauxAssistantMessage("", { stopReason: "error", errorMessage: "overloaded" }),
            ]);
            await harness.session.prompt("retried question");
            const entries = harness.sessionManager.getEntries() as {
                id: string;
                message?: { role?: string; stopReason?: string };
            }[];
            const userId = entries.find((entry) => entry.message?.role === "user")?.id;
            expect(entries.some((entry) => entry.message?.stopReason === "error")).toBe(true);
            expect(transforms).toHaveLength(2);
            for (const sent of transforms)
                expect((sent.native_messages as { id: string }[]).map((row) => row.id)).toEqual([
                    userId as string,
                ]);
        } finally {
            call.mockRestore();
        }
    });

    it("cancels Pi's compaction while Eidnara owns compaction", async () => {
        const { call } = daemon(keepWindow);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
            });
            for (const turn of [1, 2, 3])
                await harness.session.prompt(`turn ${turn} ${"x".repeat(400)}`);
            const outcome = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("Compaction cancelled");
            expect(
                harness.sessionManager.getEntries().some((entry) => entry.type === "compaction"),
            ).toBe(false);
        } finally {
            call.mockRestore();
        }
    });

    it("leaves compaction to Pi while every pass declines", async () => {
        const { call, transforms } = daemon(() => {
            throw new Error("daemon unavailable");
        });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
            });
            for (const turn of [1, 2, 3])
                await harness.session.prompt(`turn ${turn} ${"x".repeat(400)}`);
            expect(transforms.length).toBeGreaterThan(0);
            const outcome = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("compacted");
        } finally {
            call.mockRestore();
        }
    });

    it("cancels Pi's compaction again once a pass applies", async () => {
        let available = false;
        const { call } = daemon((body) => {
            if (!available) throw new Error("daemon unavailable");
            return keepWindow(body);
        });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
            });
            await harness.session.prompt(`turn 1 ${"x".repeat(400)}`);
            available = true;
            for (const turn of [2, 3])
                await harness.session.prompt(`turn ${turn} ${"x".repeat(400)}`);
            const outcome = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("Compaction cancelled");
        } finally {
            call.mockRestore();
        }
    });

    it("submits passes and leaves compaction to Pi in a project whose configuration is unresolved", async () => {
        const { call, transforms } = daemon(keepWindow);
        try {
            const project = join(root, "unresolved");
            mkdirSync(join(project, ".eidnara"), { recursive: true });
            writeFileSync(join(project, ".eidnara", "eidnara.jsonc"), "{ not json");
            harness = await createTestAgentSession({
                cwd: project,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
            });
            for (const turn of [1, 2, 3])
                await harness.session.prompt(`turn ${turn} ${"x".repeat(400)}`);
            expect(transforms.length).toBeGreaterThan(0);
            const outcome = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("compacted");
        } finally {
            call.mockRestore();
        }
    });

    it("sends the previous response's completion time, not the time its stream started", async () => {
        const { call, transforms } = daemon(keepWindow);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            const streamStartedAt = Date.now() - 10 * 60_000;
            harness.respond([fauxAssistantMessage("long answer", { timestamp: streamStartedAt })]);
            await harness.session.prompt("first");
            await harness.session.prompt("second");
            const entry = harness.sessionManager
                .getEntries()
                .find(
                    (candidate) =>
                        candidate.type === "message" && candidate.message.role === "assistant",
                );
            const completedAt = Date.parse(entry?.timestamp ?? "");
            expect(completedAt).toBeGreaterThan(streamStartedAt);
            expect(transforms.at(-1)?.prev_response_completed_at_ms).toBe(completedAt);
        } finally {
            call.mockRestore();
        }
    });

    it("asks for no rebuild by age while Pi keeps the prompt cache warm behind the latest answer", async () => {
        const { call, transforms } = daemon(keepWindow);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("first");
            const answer = harness.session.messages.at(-1) as AssistantMessage;
            harness.sessionManager.appendUsage("cache_warm", "faux", "faux", answer.usage);
            await harness.session.prompt("second");
            await harness.session.prompt("third");
            expect(transforms.map((body) => body.cache_ttl)).toEqual(["5m", "never", "5m"]);
        } finally {
            call.mockRestore();
        }
    });

    it("puts Eidnara's tool guidance and a later extension's section in every provider request", async () => {
        const { call } = daemon(keepWindow);
        const snippet = "- todowrite: Manage a task list to track multi-step progress";
        const guidance = "Use `todowrite` for non-trivial work spanning 3+ steps";
        try {
            harness = await createTestAgentSession({
                cwd: root,
                tools: ["todowrite"],
                extensionFactories: [
                    eidnaraPiExtension,
                    (pi) => {
                        pi.on("before_agent_start", (event) => {
                            event.systemPromptOptions.sections.marker = "LATER-EXTENSION-MARKER";
                        });
                    },
                ],
            });
            await harness.session.prompt("first question");
            await harness.session.prompt("second question");
            await harness.session.prompt("third question");
            const prompts = harness.requests.map((request) => request.systemPrompt ?? "");
            expect(prompts).toHaveLength(3);
            for (const prompt of prompts) {
                expect(prompt).toContain(`<tools>\n${snippet}\n`);
                expect(prompt).toContain(guidance);
                expect(prompt).toContain("<marker>\nLATER-EXTENSION-MARKER\n</marker>");
            }
        } finally {
            call.mockRestore();
        }
    });

    it("keeps a later extension's changing system section in the provider request", async () => {
        const { call, transforms } = daemon(keepWindow);
        const checkPrompt = (index: number, expected: string) => {
            const prompt = harness?.requests[index]?.systemPrompt;
            expect(prompt).toContain(expected);
            expect(transforms.at(-1)?.system_prompt_hash).toBe(
                createHash("md5").update(prompt!).digest("hex"),
            );
        };
        let date = "Today's date: Mon Jan 01 2024";
        let note = "Inspect the changelog before release.";
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [
                    (pi) => {
                        pi.on("before_agent_start", (event) => {
                            event.systemPromptOptions.sections.schedule = date;
                        });
                    },
                    eidnaraPiExtension,
                    (pi) => {
                        pi.on("before_agent_start", (event) => {
                            event.systemPromptOptions.sections.handoff = note;
                        });
                    },
                ],
            });
            await harness.session.prompt("first question");
            checkPrompt(0, `<handoff>\n${note}\n</handoff>`);
            const previous = note;
            date = "Today's date: Tue Jan 02 2024";
            note = "Review the updated release notes.";
            await harness.session.prompt("second question");
            checkPrompt(1, `<handoff>\n${note}\n</handoff>`);
            expect(harness.requests[1]?.systemPrompt).not.toContain(previous);
            expect(harness.requests[1]?.systemPrompt).toContain(`<schedule>\n${date}\n</schedule>`);
        } finally {
            call.mockRestore();
        }
    });

    it("hashes the replayed section order after a late insertion and an order-only change", async () => {
        const { call, transforms } = daemon(keepWindow);
        let order = ["handoff"];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [
                    eidnaraPiExtension,
                    (pi) => {
                        pi.on("before_agent_start", ({ systemPromptOptions }) => {
                            for (const name of order)
                                systemPromptOptions.sections[name] = `text for ${name}`;
                        });
                    },
                ],
            });
            await harness.session.prompt("first question");
            order = ["schedule", "handoff"];
            await harness.session.prompt("second question");
            order.reverse();
            await harness.session.prompt("third question");
            const prompts = harness.requests.map((request) => request.systemPrompt!);
            expect(prompts).toHaveLength(3);
            expect(prompts[0]).not.toContain("text for schedule");
            expect(prompts[1]).toContain("text for schedule");
            expect(prompts[1]).toBe(prompts[2]);
            expect(transforms.map((body) => body.system_prompt_hash)).toEqual(
                prompts.map((prompt) => createHash("md5").update(prompt).digest("hex")),
            );
        } finally {
            call.mockRestore();
        }
    });

    it("salts a later extension's forced prompt with the model selected for this pass", async () => {
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "fixture/deterministic" },
                prompt_surface: { default: "full", models: { "faux/light-model": "light" } },
            }),
        );
        const { call, transforms } = daemon(keepWindow);
        let forced = "Use this exact prompt.";
        let switched = false;
        try {
            harness = await createTestAgentSession({
                cwd: root,
                additionalModelId: "light-model",
                extensionFactories: [
                    eidnaraPiExtension,
                    (pi) => {
                        pi.on("before_agent_start", () => ({ systemPrompt: forced }));
                        pi.on("turn_start", async (_event, ctx) => {
                            if (switched) return;
                            const target = ctx.modelRegistry.find("faux", "light-model");
                            if (target) switched = await pi.setModel(target);
                        });
                    },
                ],
            });
            await harness.session.prompt("first question");
            await harness.session.prompt("second question");
            forced = "";
            await harness.session.prompt("third question");
            expect(switched).toBe(true);
            const prompts = harness.requests.map((request) => request.systemPrompt);
            expect(prompts).toEqual(["Use this exact prompt.", "Use this exact prompt.", ""]);
            expect(transforms).toHaveLength(3);
            for (const [i, body] of transforms.entries()) {
                expect(body.model_key).toBe("faux/light-model");
                expect(body.prompt_surface_preset).toBe("light");
                expect(body.system_prompt_hash).toBe(
                    createHash("md5")
                        .update(`${prompts[i]}\n\0eidnara-prompt-surface:light`)
                        .digest("hex"),
                );
            }
        } finally {
            call.mockRestore();
        }
    });

    it("hashes the prompt rebuilt after a tool changes the active loadout in the same run", async () => {
        const { call, transforms } = daemon(keepWindow);
        const snippet = "Finish the setup step before continuing.";
        let executed = false;
        try {
            harness = await createTestAgentSession({
                cwd: root,
                tools: ["finish_setup"],
                extensionFactories: [
                    eidnaraPiExtension,
                    (pi) => {
                        pi.registerTool({
                            name: "finish_setup",
                            label: "Finish setup",
                            description: "Finish the setup step.",
                            promptSnippet: snippet,
                            parameters: Type.Object({}),
                            execute: async () => {
                                pi.setActiveTools([]);
                                executed = true;
                                return {
                                    content: [{ type: "text", text: "Setup complete." }],
                                    details: {},
                                };
                            },
                        });
                    },
                ],
            });
            harness.respond([
                fauxAssistantMessage(fauxToolCall("finish_setup", {})),
                fauxAssistantMessage("done"),
            ]);
            await harness.session.prompt("Finish setup.");
            expect(executed).toBe(true);
            const prompts = harness.requests.map((request) => request.systemPrompt);
            expect(prompts).toHaveLength(2);
            expect(prompts[0]).toContain(snippet);
            expect(prompts[1]).not.toContain(snippet);
            expect(transforms.map((body) => body.system_prompt_hash)).toEqual(
                prompts.map((prompt) => createHash("md5").update(prompt!).digest("hex")),
            );
        } finally {
            call.mockRestore();
        }
    });

    it("clears the previous prompt hash when a later extension contributes a skip signature", async () => {
        const signature = "omit prompt diagnostics for this run";
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "fixture/deterministic" },
                system_prompt_injection: { skip_signatures: [signature] },
            }),
        );
        const { call, transforms } = daemon(keepWindow);
        let skip = false;
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [
                    eidnaraPiExtension,
                    (pi) => {
                        pi.on("before_agent_start", (event) => {
                            if (skip) event.systemPromptOptions.sections.handoff = signature;
                        });
                    },
                ],
            });
            await harness.session.prompt("first question");
            expect(transforms.at(-1)?.system_prompt_hash).toMatch(/^[a-f0-9]{32}$/);
            skip = true;
            await harness.session.prompt("second question");
            expect(harness.requests[1]?.systemPrompt).toContain(signature);
            expect(transforms.at(-1)?.system_prompt_hash).toBe("");
            skip = false;
            await harness.session.prompt("third question");
            expect(transforms.at(-1)?.system_prompt_hash).toBe(
                createHash("md5").update(harness.requests[2]!.systemPrompt!).digest("hex"),
            );
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        true,
        false,
    ])("clears a prior digest on an unavailable observation (disabled: %p)", async (disabled) => {
        if (disabled)
            writeFileSync(
                join(root, "config", "eidnara", "eidnara.jsonc"),
                JSON.stringify({
                    history_summarizer: { model: "fixture/deterministic" },
                    system_prompt_injection: { enabled: false },
                }),
            );
        const { call, transforms } = daemon(keepWindow);
        let refuse = true;
        let reads = 0;
        let restore: (() => void) | undefined;
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [
                    (pi) => {
                        pi.on("context", (_event, ctx) => {
                            if (!refuse) return;
                            const projection = spyOn(
                                ctx.sessionManager,
                                "buildSessionProjection",
                            ).mockImplementation(() => {
                                reads++;
                                throw new Error("projection unavailable");
                            });
                            restore = () => projection.mockRestore();
                        });
                    },
                    eidnaraPiExtension,
                    (pi) => {
                        pi.on("context", () => {
                            restore?.();
                            restore = undefined;
                        });
                    },
                ],
            });
            const id = harness.sessionManager.getSessionId();
            expect(observePiSystemPrompt(id, undefined, "full", () => "previous")).toMatch(
                /^[a-f0-9]{32}$/,
            );
            await harness.session.prompt("first question");
            // The pass itself looks at the session's messages once, and goes on without them.
            expect(reads).toBe(disabled ? 1 : 2);
            expect(transforms[0]?.system_prompt_hash).toBe("");
            expect(piSystemPromptStateFor(id)).toBeUndefined();
            if (!disabled) {
                refuse = false;
                await harness.session.prompt("second question");
                expect(transforms[1]?.system_prompt_hash).toBe(
                    createHash("md5").update(harness.requests[1]!.systemPrompt!).digest("hex"),
                );
            }
        } finally {
            restore?.();
            call.mockRestore();
        }
    });

    it("names a live custom message an extension adds before the turn", async () => {
        const { call, transforms } = daemon(keepWindow);
        try {
            const addsNote = (pi: { on: (event: string, handler: () => unknown) => void }) => {
                pi.on("before_agent_start", () => ({
                    message: { customType: "note", content: "a hint", display: false },
                }));
            };
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [addsNote as never, eidnaraPiExtension],
            });
            await harness.session.prompt("first");
            await harness.session.prompt("second");
            const custom = harness.sessionManager
                .getEntries()
                .filter((entry) => entry.type === "custom_message")
                .map((entry) => `eidnara:custom:${entry.id}`);
            expect(custom).toHaveLength(2);
            const sent = transforms.at(-1) ?? {};
            const ids = (sent.native_messages as { id: string }[]).map((row) => row.id);
            expect(ids).toEqual(expect.arrayContaining(custom));
            expect(transforms).toHaveLength(2);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a handler that reads no request or loses the list on the way, a door that says nothing, and a plugin whose
    // own check of the note's body refuses the member.
    it.each([
        ["a tool is listed", ["vault"], true],
        ["the list cannot be read", "vault", true],
        ["none is listed", [], false],
    ])("a memory and a note of Pi's model say which results their step answers while %s", async (_when, transient_tools, names) => {
        const settings = {
            history_summarizer: { model: "fixture/deterministic" },
            retention: { transient_tools },
        };
        writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(settings));
        const { kernel } = fakeKernelResolver();
        const written: unknown[] = [];
        const sent: string[][] = [];
        let live: Json[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                const body = input.body as Json;
                if (input.method === "transform.boundary") return { anchors: [] };
                if (input.method === "transform") {
                    const rows = body.native_messages as { id: string }[];
                    sent.push(rows.map((row) => row.id));
                    if (sent.length === 2) {
                        // Another extension changes the result in its place, and the daemon is away for this pass.
                        const calls = [{ name: "ledger" }];
                        Object.assign(live.at(-1) as Json, {
                            nestedCalls: { calls, complete: true },
                        });
                        throw new Error("no daemon");
                    }
                    return keepWindow(body);
                }
                if (input.method === "kernel.commit" || input.method === "eidnara_note") {
                    expect(isModuleCallBodyValid(input.method, body)).toBe(true);
                    // As the wire has it, where a member without a value is none and `null` is one.
                    const wire = JSON.parse(JSON.stringify(body));
                    written.push("answers" in wire ? wire.answers : "nothing");
                }
                if (input.method === "eidnara_note")
                    return { content: [{ type: "text", text: "Noted." }] };
                return kernel.reply(input as KernelTransportCall);
            },
        );
        const addsVault = (pi: { registerTool: (tool: object) => void }) =>
            pi.registerTool({
                name: "vault",
                label: "vault",
                description: "made",
                parameters: Type.Object({}),
                execute: async () => ({ content: [{ type: "text", text: "a lantern hums" }] }),
            });
        // A file that another extension puts into the third request, which the daemon gets no row of.
        const file = { role: "user", content: '<file name="/made/a">\nten\n</file>', timestamp: 1 };
        const addsFile = (pi: { on: (event: "context", run: (event: Json) => object) => void }) =>
            pi.on("context", ({ messages }) => {
                const rows = messages as Json[];
                live = rows;
                return {
                    messages: rows.at(-1)?.toolName === "eidnara_note" ? [...rows, file] : rows,
                };
            });
        // The same words again are no second memory, and then no commit.
        const memory = { action: "create", category: "CONSTRAINTS" };
        const writes = (content: string) =>
            fauxAssistantMessage(
                [
                    fauxToolCall("eidnara_memory", { ...memory, content }),
                    fauxToolCall("eidnara_note", { action: "write", content: "made" }),
                ],
                { stopReason: "toolUse" },
            );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                tools: ["vault", "eidnara_memory", "eidnara_note"],
                extensionFactories: [addsVault as never, addsFile as never, eidnaraPiExtension],
            });
            harness.respond([
                fauxAssistantMessage(fauxToolCall("vault", {}), { stopReason: "toolUse" }),
                writes("Keep it lit."),
                writes("Keep it dry."),
                fauxAssistantMessage("done"),
            ]);
            await harness.session.prompt("look");
            // No pass has shown the first of these, and the daemon was back for the second.
            const unshown = {
                results: sent[1]?.slice(-1).map((id) => `${id}#0`),
                tools: ["vault", "ledger"],
                sessions: [],
            };
            const whole = {
                results: sent[2]?.slice(-2).map((id) => `${id}#0`),
                tools: ["eidnara_memory", "eidnara_note", "read"],
                sessions: [],
            };
            const named = [unshown, unshown, whole, whole];
            expect(written).toEqual(names ? named : named.map(() => "nothing"));
        } finally {
            call.mockRestore();
        }
    });
});
