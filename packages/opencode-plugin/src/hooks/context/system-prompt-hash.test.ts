/// <reference types="bun-types" />

import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildHiddenAgentRegistrations } from "../../agents/hidden-agent-registrations";
import {
    CONTEXT_RESEARCHER_SYSTEM_PROMPT,
    runContextResearcher,
} from "../../features/context/context-researcher/agent";
import { sessionLog } from "../../shared/logger";
import { Database } from "../../shared/sqlite";
import { clearEidnaraReduceAvailability } from "./eidnara-reduce-availability";
import { createSystemPromptHashHandler, isEidnaraInternalAgent } from "./system-prompt-hash";

const tempDirs: string[] = [];
const originalXdgDataHome = process.env.XDG_DATA_HOME;

/** An empty data home has no `opencode.db`, so the eidnara_reduce verdict is frozen fail-open and the hash persists. */
function useTempDataHome(prefix: string): string {
    const dir = mkdtempSync(join(tmpdir(), prefix));
    tempDirs.push(dir);
    process.env.XDG_DATA_HOME = dir;
    return dir;
}

afterEach(() => {
    process.env.XDG_DATA_HOME = originalXdgDataHome;
    for (const dir of tempDirs) {
        try {
            rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
        } catch {
            // Removing a scratch data home is best effort.
        }
    }
    tempDirs.length = 0;
});

type HandlerDeps = Parameters<typeof createSystemPromptHashHandler>[0];

function buildHandler(
    opts?: Partial<HandlerDeps>,
): ReturnType<typeof createSystemPromptHashHandler> {
    return createSystemPromptHashHandler({
        resolveModel: () => ({ providerID: "provider", modelID: "default-model" }),
        historyRefreshSessions: new Set<string>(),
        systemPromptRefreshSessions: new Set<string>(),
        pendingMaterializationSessions: new Set<string>(),
        lastHeuristicsTurnId: new Map<string, string>(),
        ...opts,
    });
}

/** Runs one pass so the session holds a persisted hash that mismatches later content. */
async function seedHash(
    handler: ReturnType<typeof createSystemPromptHashHandler>["handler"],
    sessionId: string,
): Promise<void> {
    await handler({ sessionID: sessionId }, { system: ["seed prompt"] });
}

describe("system-prompt-hash drain semantics", () => {
    it("drains pre-existing systemPromptRefresh flag set by /eidnara-flush", async () => {
        useTempDataHome("sph-drain-existing-");
        const sessionId = "ses-existing-flag";
        const systemPromptRefreshSessions = new Set<string>([sessionId]);
        const { handler } = buildHandler({ systemPromptRefreshSessions });

        await handler({ sessionID: sessionId }, { system: ["You are a helpful agent."] });

        expect(systemPromptRefreshSessions.has(sessionId)).toBe(false);
    });

    it("does NOT drain just-added flag from hash-change detection", async () => {
        useTempDataHome("sph-drain-just-added-");
        const sessionId = "ses-hash-change";
        const systemPromptRefreshSessions = new Set<string>();
        const historyRefreshSessions = new Set<string>();
        const pendingMaterializationSessions = new Set<string>();
        const { handler } = buildHandler({
            historyRefreshSessions,
            systemPromptRefreshSessions,
            pendingMaterializationSessions,
        });
        await seedHash(handler, sessionId);

        await handler(
            { sessionID: sessionId },
            { system: ["You are a helpful agent.", "New system content here"] },
        );

        expect(historyRefreshSessions.has(sessionId)).toBe(true);
        expect(pendingMaterializationSessions.has(sessionId)).toBe(true);
        expect(systemPromptRefreshSessions.has(sessionId)).toBe(true);
    });

    it("does NOT drain if handler short-circuits before the drain (early return)", async () => {
        useTempDataHome("sph-drain-early-return-");
        const sessionId = "ses-empty-prompt";
        const systemPromptRefreshSessions = new Set<string>([sessionId]);
        const { handler } = buildHandler({ systemPromptRefreshSessions });

        await handler({ sessionID: sessionId }, { system: [] });

        expect(systemPromptRefreshSessions.has(sessionId)).toBe(true);
    });

    it("keeps a refresh raised by a hash change on a pass that was already cache-busting", async () => {
        useTempDataHome("sph-drain-busting-hash-change-");
        const sessionId = "ses-busting-hash-change";
        const systemPromptRefreshSessions = new Set<string>();
        const { handler } = buildHandler({ systemPromptRefreshSessions });
        await seedHash(handler, sessionId);

        // A /eidnara-flush flag and a prompt change land on the same pass.
        systemPromptRefreshSessions.add(sessionId);
        await handler({ sessionID: sessionId }, { system: ["Changed while flushing"] });
        expect(systemPromptRefreshSessions.has(sessionId)).toBe(true);

        // The next pass consumes the raised refresh like any other.
        await handler({ sessionID: sessionId }, { system: ["Changed while flushing"] });
        expect(systemPromptRefreshSessions.has(sessionId)).toBe(false);
    });
});

describe("system-prompt-hash token estimation", () => {
    it("does not refresh systemPromptTokens when the system prompt hash is unchanged", async () => {
        useTempDataHome("sph-unchanged-token-skip-");
        const sessionId = "ses-unchanged-token-skip";
        const { handler, promptStateFor } = buildHandler();

        const firstPassSystem = ["You are a helpful coding assistant."];
        await handler({ sessionID: sessionId }, { system: firstPassSystem });

        const initialized = promptStateFor(sessionId);
        expect(initialized?.systemPromptHash).toBe(
            createHash("md5").update(firstPassSystem.join("\n")).digest("hex"),
        );
        expect(initialized?.systemPromptTokens).toBeGreaterThan(5);

        await handler({ sessionID: sessionId }, { system: [...firstPassSystem] });

        const unchanged = promptStateFor(sessionId);
        expect(unchanged).toBe(initialized);
    });
});

describe("system-prompt-hash fail-open (per-turn handler must never throw)", () => {
    it("resolves and still records the hash when isSubagentSession throws", async () => {
        useTempDataHome("sph-fail-open-");
        const sessionId = "ses-fail-open";
        const { handler, promptStateFor } = buildHandler({
            isSubagentSession: () => {
                throw new Error("subagent lookup exploded");
            },
        });

        const system = ["You are a helpful agent."];
        await expect(handler({ sessionID: sessionId }, { system })).resolves.toBeUndefined();

        expect(system).toEqual(["You are a helpful agent."]);
        expect(promptStateFor(sessionId)?.isSubagent).toBe(false);
        expect(promptStateFor(sessionId)?.systemPromptHash).toBeString();
    });

    it("refreshes a stale isSubagent classification when the hash is unchanged", async () => {
        useTempDataHome("sph-subagent-refresh-");
        const sessionId = "ses-subagent-refresh";
        let lookupFails = true;
        const { handler, promptStateFor } = buildHandler({
            isSubagentSession: () => {
                if (lookupFails) throw new Error("subagent lookup exploded");
                return true;
            },
        });

        const system = ["You are a coding subagent."];
        await handler({ sessionID: sessionId }, { system: [...system] });
        const initial = promptStateFor(sessionId);
        expect(initial?.isSubagent).toBe(false);

        lookupFails = false;
        await handler({ sessionID: sessionId }, { system: [...system] });

        const refreshed = promptStateFor(sessionId);
        expect(refreshed?.isSubagent).toBe(true);
        expect(refreshed?.systemPromptHash).toBe(initial?.systemPromptHash);
        expect(refreshed?.systemPromptTokens).toBe(initial?.systemPromptTokens);
    });

    it("does not demote a recorded subagent when the lookup later fails or returns false", async () => {
        useTempDataHome("sph-subagent-keep-");
        const sessionId = "ses-subagent-keep";
        let lookup: () => boolean = () => true;
        const { handler, promptStateFor } = buildHandler({
            isSubagentSession: () => lookup(),
        });

        const system = ["You are a coding subagent."];
        await handler({ sessionID: sessionId }, { system: [...system] });
        expect(promptStateFor(sessionId)?.isSubagent).toBe(true);

        lookup = () => {
            throw new Error("subagent lookup exploded");
        };
        await handler({ sessionID: sessionId }, { system: [...system] });
        expect(promptStateFor(sessionId)?.isSubagent).toBe(true);

        lookup = () => false;
        await handler({ sessionID: sessionId }, { system: [...system] });
        expect(promptStateFor(sessionId)?.isSubagent).toBe(true);
    });

    it("clearSession drops the recorded state", async () => {
        useTempDataHome("sph-clear-session-");
        const sessionId = "ses-clear";
        const { handler, promptStateFor, clearSession } = buildHandler();
        await handler({ sessionID: sessionId }, { system: ["prompt"] });
        expect(promptStateFor(sessionId)).toBeDefined();

        clearSession(sessionId);

        expect(promptStateFor(sessionId)).toBeUndefined();
    });
});

const HISTORY_SUMMARIZER_HEAD =
    "You are HistorySummarizer — the hippocampus of a long-running coding agent. You and the primary agent are one mind.";

describe("system-prompt-hash skips OpenCode internal hidden agents", () => {
    const TITLE_PROMPT_HEAD =
        "You are a title generator. You output ONLY a thread title. Nothing else.";
    const SUMMARY_PROMPT_HEAD =
        "Summarize what was done in this conversation. Write like a pull request description.";
    const COMPACTION_PROMPT_HEAD =
        "You are an anchored context summarization assistant for coding sessions.";

    for (const [label, head] of [
        ["title", TITLE_PROMPT_HEAD],
        ["summary", SUMMARY_PROMPT_HEAD],
        ["compaction", COMPACTION_PROMPT_HEAD],
    ] as const) {
        it(`skips tracking for the ${label} agent (prompt signature)`, async () => {
            useTempDataHome(`sph-skip-${label}-`);
            const sessionId = `ses-${label}`;
            const { handler, promptStateFor } = buildHandler();

            const system = [head];
            await handler({ sessionID: sessionId }, { system });

            expect(system).toEqual([head]);
            expect(promptStateFor(sessionId)).toBeUndefined();
        });
    }

    it.each([
        true,
        false,
    ])("leaves OpenCode 1.19.6's summary agent without guidance in a subagent's session alone (%p)", async (isSubagent) => {
        useTempDataHome("sph-summary-1-19-6-");
        const sessionId = `ses-summary-${isSubagent}`;
        const head = "You are a context summarization agent.";
        const { handler, promptStateFor } = buildHandler({
            isSubagentSession: () => isSubagent,
            fetchGuidance: async () => "GUIDANCE",
        });

        const system = [head];
        await handler({ sessionID: sessionId }, { system });

        expect(system[0]?.includes("GUIDANCE")).toBe(!isSubagent);
        expect(promptStateFor(sessionId) === undefined).toBe(isSubagent);
    });

    it("does NOT update systemPromptHash for OpenCode-internal or Eidnara-child calls", async () => {
        useTempDataHome("sph-skip-no-hash-update-");
        for (const [label, head] of [
            ["title", TITLE_PROMPT_HEAD],
            ["history_summarizer", HISTORY_SUMMARIZER_HEAD],
        ] as const) {
            const sessionId = `ses-no-hash-update-${label}`;
            const { handler, promptStateFor } = buildHandler();
            await handler({ sessionID: sessionId }, { system: ["main agent prompt"] });
            const mainAgentHash = promptStateFor(sessionId)?.systemPromptHash;
            expect(mainAgentHash, label).toMatch(/^[0-9a-f]{32}$/);

            await handler({ sessionID: sessionId }, { system: [head] });

            expect(promptStateFor(sessionId)?.systemPromptHash, label).toBe(mainAgentHash);
        }
    });

    it("tracks a custom agent that quotes an internal signature inside its own prose", async () => {
        useTempDataHome("sph-tracks-quoted-signature-");
        const sessionId = "ses-quoted-signature";
        const { handler, promptStateFor } = buildHandler();

        const system = [
            `You are a prompt reviewer.\nThe title agent's prompt begins: "${TITLE_PROMPT_HEAD}" Critique it.`,
        ];
        await handler({ sessionID: sessionId }, { system });

        expect(promptStateFor(sessionId)).toBeDefined();
    });

    it("still skips a signature that opens a later segment after leading whitespace", async () => {
        useTempDataHome("sph-skip-later-segment-");
        const sessionId = "ses-later-segment";
        const { handler, promptStateFor } = buildHandler();

        await handler(
            { sessionID: sessionId },
            { system: ["<provider header>", `\n  ${TITLE_PROMPT_HEAD}`] },
        );

        expect(promptStateFor(sessionId)).toBeUndefined();
    });
});

describe("system-prompt-hash skips Eidnara internal child agents", () => {
    for (const [label, head] of [
        ["history_summarizer", HISTORY_SUMMARIZER_HEAD],
        ["context-researcher", CONTEXT_RESEARCHER_SYSTEM_PROMPT],
    ] as const) {
        it(`skips tracking for the ${label} agent (prompt signature)`, async () => {
            useTempDataHome(`sph-skip-eidnara-${label}-`);
            const sessionId = `ses-eidnara-${label}`;
            const { handler, promptStateFor } = buildHandler();
            const system = [head];
            await handler({ sessionID: sessionId }, { system });
            expect(system).toEqual([head]);
            expect(promptStateFor(sessionId)).toBeUndefined();
        });
    }

    it("detects every registered hidden-agent prompt", () => {
        const registrations = buildHiddenAgentRegistrations({
            context_researcherPrompt: CONTEXT_RESEARCHER_SYSTEM_PROMPT,
        });

        for (const registration of registrations) {
            expect(registration.prompt, registration.id).toBeString();
            expect(isEidnaraInternalAgent(registration.prompt as string), registration.id).toBe(
                true,
            );
        }
    });

    it("tracks a primary agent whose guidance mentions the memory system", async () => {
        useTempDataHome("sph-tracks-memory-system-phrase-");
        const sessionId = "ses-memory-system-phrase";
        const { handler, promptStateFor } = buildHandler();

        const system = [
            "You are a helpful coding assistant.",
            "Use eidnara_search for the memory system before answering questions about prior work.",
        ];
        await handler({ sessionID: sessionId }, { system });

        expect(isEidnaraInternalAgent(system.join("\n"))).toBe(false);
        expect(promptStateFor(sessionId)).toBeDefined();
    });

    it("skips tracking via the internalChildSessions flag even when the prompt has no known signature", async () => {
        useTempDataHome("sph-skip-eidnara-flag-");
        const sessionId = "ses-eidnara-flagged";
        const { handler, promptStateFor } = buildHandler({
            internalChildSessions: new Set<string>([sessionId]),
        });
        const system = ["Some custom internal prompt with no known opener."];
        await handler({ sessionID: sessionId }, { system });
        expect(system).toHaveLength(1);
        expect(promptStateFor(sessionId)).toBeUndefined();
    });

    // What the researcher answers goes to the agent as the memory's. Rejects a hook that leaves OpenCode's own text in, that
    // drops one of the user's two instructions, that goes by the opening words of the text, or that holds one text for all
    // sessions or behind a session's end.
    it("sends a researcher's own text alone while it runs, whatever words the user's prompt opens with", async () => {
        useTempDataHome("sph-researcher-own-text-");
        const { handler } = buildHandler();
        const pass = async (sessionID: string, ...system: string[]) => {
            await handler({ sessionID }, { system });
            return system;
        };
        // As OpenCode 1.19.6 joins one: the agent's prompt, its own text, and the `system` of the request.
        const around = (agent: string, system: string) =>
            `${agent}\n<env>\n</env>\nInstructions from: AGENTS.md\nUse zebra_.\n<mcp_instructions>\nUse walrus_.\n</mcp_instructions>\n${system}`;
        const sent: Record<string, string[]> = {};
        const bothRun = Promise.withResolvers<void>();
        const research = (id: string, config: { prompt?: string; system_prompt?: string }) =>
            runContextResearcher({
                client: {
                    session: {
                        create: async () => ({ data: { id } }),
                        prompt: async ({ body }: { body: { system: string } }) => {
                            sent[id] = [];
                            if (Object.keys(sent).length === 2) bothRun.resolve();
                            await bothRun.promise;
                            const agent = config.prompt ?? CONTEXT_RESEARCHER_SYSTEM_PROMPT;
                            sent[id] = await pass(id, around(agent, body.system), "Of a plugin.");
                            sent[`${id}-other`] = await pass(
                                `${id}-other`,
                                "You help. Use zebra_.",
                            );
                            throw new Error("down");
                        },
                        delete: async () => ({}),
                    },
                } as never,
                projectPath: "/repo/project",
                userMessage: "Which prefix?",
                config: { timeout_ms: 5_000, ...config },
            });

        const prompt = "You are a context summarization agent. Look it up.";
        await Promise.all([
            research("ses-one", { prompt, system_prompt: "Answer in one line." }),
            research("ses-two", {}),
        ]);

        expect(sent).toEqual({
            "ses-one": [`${prompt}\nAnswer in one line.`],
            "ses-one-other": ["You help. Use zebra_."],
            "ses-two": [`${CONTEXT_RESEARCHER_SYSTEM_PROMPT}\n${CONTEXT_RESEARCHER_SYSTEM_PROMPT}`],
            "ses-two-other": ["You help. Use zebra_."],
        });
        expect(await pass("ses-one", "Look it up. Use zebra_.")).toEqual([
            "Look it up. Use zebra_.",
        ]);
    });

    it("ORDER INVARIANT: an internal Eidnara child that is ALSO a subagent still skips entirely", async () => {
        useTempDataHome("sph-subagent-internal-");
        const sessionId = "ses-internal-and-subagent";
        const { handler, promptStateFor } = buildHandler({
            internalChildSessions: new Set<string>([sessionId]),
            isSubagentSession: () => true,
        });
        const system = ["Some internal Eidnara prompt."];
        await handler({ sessionID: sessionId }, { system });

        expect(system).toHaveLength(1);
        expect(promptStateFor(sessionId)).toBeUndefined();
    });
});

describe("system-prompt-hash honors per-agent opt-out", () => {
    it("skips tracking when injectionEnabled=false (global escape hatch)", async () => {
        useTempDataHome("sph-optout-disabled-");
        const sessionId = "ses-disabled";
        const { handler, promptStateFor } = buildHandler({ injectionEnabled: false });

        const system = ["You are a helpful coding assistant."];
        await handler({ sessionID: sessionId }, { system });

        expect(system).toEqual(["You are a helpful coding assistant."]);
        expect(promptStateFor(sessionId)).toBeUndefined();
    });

    it("skips tracking when any configured skip signature appears in the prompt", async () => {
        useTempDataHome("sph-optout-skip-sig-");
        for (const [label, signatures, prompt] of [
            [
                "single",
                ["<!-- eidnara: skip -->"],
                "You are a read-only QA agent.\n<!-- eidnara: skip -->\nDeny all writes.",
            ],
            [
                "second-of-two",
                ["<!-- eidnara: skip -->", "I AM A TINY SPECIALIZED AGENT"],
                "I AM A TINY SPECIALIZED AGENT — do nothing else.",
            ],
        ] as const) {
            const sessionId = `ses-skipsig-${label}`;
            const { handler, promptStateFor } = buildHandler({
                injectionSkipSignatures: [...signatures],
            });

            const system = [prompt];
            await handler({ sessionID: sessionId }, { system });

            expect(system, label).toEqual([prompt]);
            expect(promptStateFor(sessionId), label).toBeUndefined();
        }
    });

    it("keeps tracking when no non-empty skip signature matches the prompt", async () => {
        useTempDataHome("sph-optout-no-match-");
        for (const [label, signatures, prompt] of [
            [
                "no-match",
                ["<!-- eidnara: skip -->"],
                "You are a normal agent without any skip marker.",
            ],
            // An empty signature is a substring of every prompt and must not opt everyone out.
            [
                "empty-ignored",
                ["", "<!-- eidnara: skip -->"],
                "You are a normal agent — no skip marker here.",
            ],
        ] as const) {
            const sessionId = `ses-nomatch-${label}`;
            const { handler, promptStateFor } = buildHandler({
                injectionSkipSignatures: [...signatures],
            });

            await handler({ sessionID: sessionId }, { system: [prompt] });

            expect(promptStateFor(sessionId), label).toBeDefined();
        }
    });
});

describe("system-prompt-hash sticky dates", () => {
    const DAY_ONE = "Today's date: Mon Sep 07 2026";
    const DAY_TWO = "Today's date: Tue Sep 08 2026";

    it("freezes only the host's date value and leaves the rest of its element intact", async () => {
        useTempDataHome("sph-sticky-env-block-");
        const sessionId = "ses-sticky-env-block";
        const { handler } = buildHandler();

        await handler(
            { sessionID: sessionId },
            { system: ["You are an agent.", `<env>\n  ${DAY_ONE}\n  Platform: linux\n</env>`] },
        );
        const system = ["You are an agent.", `<env>\n  ${DAY_TWO}\n  Platform: linux\n</env>`];
        await handler({ sessionID: sessionId }, { system });

        expect(system[1]).toBe(`<env>\n  ${DAY_ONE}\n  Platform: linux\n</env>`);
    });

    it("ignores prose that mentions the phrase without a date value", async () => {
        useTempDataHome("sph-sticky-prose-");
        const sessionId = "ses-sticky-prose";
        const historyRefreshSessions = new Set<string>();
        const { handler, promptStateFor } = buildHandler({ historyRefreshSessions });
        const guidance = "Today's date: comes from the host env block; do not ask the user for it.";

        await handler({ sessionID: sessionId }, { system: [guidance, DAY_ONE] });
        const system = [guidance, DAY_TWO];
        await handler({ sessionID: sessionId }, { system });

        expect(system[0]).toBe(guidance);
        expect(system[1]).toBe(DAY_ONE);
        expect(historyRefreshSessions.has(sessionId)).toBe(false);

        // Editing the prose is a content change: the hash moves and the date may advance.
        const edited = "Today's date: comes from the host env block; trust it.";
        await handler({ sessionID: sessionId }, { system: [edited, DAY_TWO] });
        expect(historyRefreshSessions.has(sessionId)).toBe(true);
        expect(promptStateFor(sessionId)?.systemPromptHash).toBe(
            createHash("md5").update([edited, DAY_TWO].join("\n")).digest("hex"),
        );
    });

    it("leaves a date-shaped example embedded in user prose untouched by the freeze", async () => {
        useTempDataHome("sph-sticky-embedded-example-");
        const sessionId = "ses-sticky-embedded";
        const historyRefreshSessions = new Set<string>();
        const { handler } = buildHandler({ historyRefreshSessions });
        const guidance = `The host writes a line like "${DAY_TWO}" inside <env>; never ask for the date.`;

        await handler(
            { sessionID: sessionId },
            { system: [guidance, `<env>\n  ${DAY_ONE}\n</env>`] },
        );
        const system = [guidance, `<env>\n  ${DAY_TWO}\n</env>`];
        await handler({ sessionID: sessionId }, { system });

        expect(system[0]).toBe(guidance);
        expect(system[1]).toBe(`<env>\n  ${DAY_ONE}\n</env>`);
        expect(historyRefreshSessions.has(sessionId)).toBe(false);
    });

    it("forgets the sticky date together with the evicted prompt state", async () => {
        useTempDataHome("sph-sticky-evict-");
        const sessionId = "ses-sticky-evict";
        const { handler, promptStateFor } = buildHandler();

        await handler({ sessionID: sessionId }, { system: ["You are an agent.", DAY_ONE] });
        // Filling the 1000-entry LRU with other sessions evicts `sessionId`.
        for (let i = 0; i < 1000; i++) {
            await handler({ sessionID: `ses-filler-${i}` }, { system: [`filler ${i}`] });
        }
        expect(promptStateFor(sessionId)).toBeUndefined();

        const system = ["You are an agent.", DAY_TWO];
        await handler({ sessionID: sessionId }, { system });

        expect(system[1]).toBe(DAY_TWO);
        expect(promptStateFor(sessionId)?.systemPromptHash).toBe(
            createHash("md5").update(system.join("\n")).digest("hex"),
        );
    });
});

describe("provisional eidnara_reduce availability (pre-first-user race)", () => {
    function createOpenCodeDb(dataHome: string, firstUser?: { sessionId: string; tools: unknown }) {
        mkdirSync(join(dataHome, "opencode"), { recursive: true });
        const oc = new Database(join(dataHome, "opencode", "opencode.db"));
        oc.exec(
            "CREATE TABLE IF NOT EXISTS message (id TEXT PRIMARY KEY, session_id TEXT, time_created INTEGER, time_updated INTEGER, data TEXT)",
        );
        if (firstUser) {
            oc.prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, 1, 1, ?)",
            ).run(
                "msg-first-user",
                firstUser.sessionId,
                JSON.stringify({ role: "user", tools: firstUser.tools }),
            );
        }
        oc.close();
    }

    it("records the subagent classification and token count while the verdict is provisional", async () => {
        const dir = useTempDataHome("sph-provisional-subagent-");
        createOpenCodeDb(dir);
        const sessionId = "ses-provisional-subagent";
        clearEidnaraReduceAvailability(sessionId);
        const systemPromptRefreshSessions = new Set<string>([sessionId]);
        const { handler, promptStateFor } = buildHandler({
            isSubagentSession: () => true,
            systemPromptRefreshSessions,
        });

        await handler({ sessionID: sessionId }, { system: ["You are a coding subagent."] });

        const state = promptStateFor(sessionId);
        expect(state?.isSubagent).toBe(true);
        expect(state?.systemPromptHash).toBe("");
        expect(state?.systemPromptTokens).toBeGreaterThan(0);
        // The refresh flag survives until a pass that can persist the hash drains it.
        expect(systemPromptRefreshSessions.has(sessionId)).toBe(true);
    });

    it("fetches the no-reduce guidance variant while the verdict is provisional, matching the transform's tool_present gate", async () => {
        const dir = useTempDataHome("sph-provisional-guidance-");
        createOpenCodeDb(dir);
        const sessionId = "ses-provisional-guidance";
        clearEidnaraReduceAvailability(sessionId);
        const calls: boolean[] = [];
        const { handler } = buildHandler({
            fetchGuidance: async (args) => {
                calls.push(args.toolPresent);
                return "## Eidnara\n\nGuidance block.";
            },
        });

        await handler({ sessionID: sessionId }, { system: ["Host prompt"] });

        // The transform sends `tool_present: frozen && callable`; a provisional verdict must not select guidance for a surface the transform has turned off.
        expect(calls).toEqual([false]);
    });

    it("persists the hash from the frozen deny-verdict variant once the first user row exists", async () => {
        const dir = useTempDataHome("sph-frozen-deny-");
        const sessionId = "ses-frozen-deny";
        clearEidnaraReduceAvailability(sessionId);
        createOpenCodeDb(dir, { sessionId, tools: { "*": false, read: true } });
        const { handler, promptStateFor } = buildHandler();

        await handler({ sessionID: sessionId }, { system: ["Base agent prompt"] });

        expect(promptStateFor(sessionId)?.systemPromptHash).toMatch(/^[0-9a-f]{32}$/);
    });

    it.each([
        ["the no-reduce guidance where OpenCode's configuration takes the tool away", true],
        ["the guidance on the tool where it does not", false],
    ])("fetches %s, also where no pass has asked for the session before", async (_what, takenAway) => {
        const dir = useTempDataHome("sph-taken-away-");
        const sessionId = "ses-taken-away";
        clearEidnaraReduceAvailability(sessionId);
        createOpenCodeDb(dir, { sessionId, tools: undefined });
        const calls: boolean[] = [];
        const { handler, promptStateFor } = buildHandler({
            isReduceTakenAway: () => takenAway,
            fetchGuidance: async (args) => {
                calls.push(args.toolPresent);
                return "## Eidnara\n\nGuidance block.";
            },
        });

        await handler({ sessionID: sessionId }, { system: ["Host prompt"] });

        expect(calls).toEqual([!takenAway]);
        // The hash is kept only behind a verdict that is final.
        expect(promptStateFor(sessionId)?.systemPromptHash).toMatch(/^[0-9a-f]{32}$/);
    });
});

describe("system-prompt-hash guidance injection", () => {
    it.each([
        ["neither where the parent is named", true],
        ["both where nothing is learned", false],
    ])("a wait for the guidance gives the block and the hash: %s during it", async (_what, named) => {
        useTempDataHome("sph-guidance-late-parent-");
        const sessionId = "ses-late-parent";
        const asked = Promise.withResolvers<void>();
        const guidance = Promise.withResolvers<string>();
        let isChild = false;
        const { handler, promptStateFor } = buildHandler({
            isSubagentSession: () => isChild,
            fetchGuidance: () => {
                asked.resolve();
                return guidance.promise;
            },
        });
        const output = { system: ["Host prompt"] };
        const handled = handler({ sessionID: sessionId }, output);
        await asked.promise;
        isChild = named;
        guidance.resolve("## Eidnara");
        await handled;

        expect(output.system).toEqual([named ? "Host prompt" : "Host prompt\n\n## Eidnara"]);
        const { systemPromptHash, isSubagent } = promptStateFor(sessionId) ?? {};
        expect([systemPromptHash === "", isSubagent]).toEqual([named, named]);
    });

    it("appends the fetched block to the host entry once and skips a prompt that already carries it", async () => {
        useTempDataHome("sph-guidance-append-");
        const sessionId = "ses-guidance";
        const calls: { toolPresent: boolean; isCacheBusting: boolean }[] = [];
        const { handler } = buildHandler({
            fetchGuidance: async (args) => {
                calls.push({ toolPresent: args.toolPresent, isCacheBusting: args.isCacheBusting });
                return "## Eidnara\n\nGuidance block.";
            },
        });

        const output = { system: ["Host prompt", "Second entry"] };
        await handler({ sessionID: sessionId }, output);
        expect(output.system).toEqual([
            "Host prompt\n\n## Eidnara\n\nGuidance block.",
            "Second entry",
        ]);
        // No opencode.db: the eidnara_reduce verdict is fail-open, so the tool reads as present.
        expect(calls).toEqual([{ toolPresent: true, isCacheBusting: false }]);

        // The marker is already present: no second fetch, no second block.
        await handler({ sessionID: sessionId }, output);
        expect(output.system[0]).toBe("Host prompt\n\n## Eidnara\n\nGuidance block.");
        expect(calls).toHaveLength(1);

        // Nothing to append to means nothing is fetched.
        await handler({ sessionID: sessionId }, { system: [] });
        expect(calls).toHaveLength(1);
    });

    it("injects when the prompt only mentions the marker in prose, not as a heading line", async () => {
        useTempDataHome("sph-guidance-prose-marker-");
        let calls = 0;
        const { handler } = buildHandler({
            fetchGuidance: async () => {
                calls += 1;
                return "## Eidnara\n\nGuidance block.";
            },
        });

        const output = { system: ["Never emit a `## Eidnara` heading yourself; it is reserved."] };
        await handler({ sessionID: "ses-guidance-prose" }, output);
        expect(calls).toBe(1);
        expect(output.system[0]).toEndWith("\n\n## Eidnara\n\nGuidance block.");

        // Now the heading line is present: no second fetch.
        await handler({ sessionID: "ses-guidance-prose" }, output);
        expect(calls).toBe(1);
    });

    it("keeps the prompt unchanged and warns once per session when the fetch fails", async () => {
        useTempDataHome("sph-guidance-fail-open-");
        const sessionId = "ses-guidance-fail";
        let attempts = 0;
        const { handler, promptStateFor } = buildHandler({
            fetchGuidance: async () => {
                attempts += 1;
                throw new Error("daemon unavailable");
            },
        });

        const output = { system: ["Host prompt"] };
        await handler({ sessionID: sessionId }, output);
        await handler({ sessionID: sessionId }, output);
        expect(output.system).toEqual(["Host prompt"]);
        expect(attempts).toBe(2);
        expect(promptStateFor(sessionId)).toBeDefined();
    });

    it("forgets the once-per-session warning with the rest of an evicted session's state", async () => {
        useTempDataHome("sph-guidance-warn-bound-");
        const warn = spyOn(sessionLog, "warn").mockImplementation(() => {});
        try {
            const { handler, promptStateFor } = buildHandler({
                fetchGuidance: async () => {
                    throw new Error("daemon unavailable");
                },
            });
            const guidanceWarnings = (): number =>
                warn.mock.calls.filter(([, message]) =>
                    String(message).startsWith("guidance fetch failed"),
                ).length;
            await handler({ sessionID: "ses-first" }, { system: ["Host prompt"] });
            await handler({ sessionID: "ses-first" }, { system: ["Host prompt"] });
            expect(guidanceWarnings()).toBe(1);
            // One thousand later sessions evict the first from every per-session structure.
            for (let index = 0; index < 1000; index += 1) {
                await handler({ sessionID: `ses-${index}` }, { system: ["Host prompt"] });
            }
            expect(promptStateFor("ses-first")).toBeUndefined();
            await handler({ sessionID: "ses-first" }, { system: ["Host prompt"] });
            expect(guidanceWarnings()).toBe(1002);
        } finally {
            warn.mockRestore();
        }
    });
});
