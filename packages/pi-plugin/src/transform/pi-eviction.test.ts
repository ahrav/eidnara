import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai/compat";
import {
    type CompactionEntry,
    type ExtensionFactory,
    type SessionBeforeCompactEvent,
    type SessionBeforeCompactResult,
    SessionManager,
} from "@earendil-works/pi-coding-agent";
import {
    HostModuleTransport,
    type RouteAnswerListener,
} from "@eidnara/opencode/hooks/context/module-transport";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { Type } from "typebox";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import { textOf } from "../__tests__/test-utils";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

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
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-eviction-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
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

const M0 = "<session-history>\n## 1-2 · folded\n</session-history>";
const MEMORY = "\n\n<project-memory>\nmem_1: Deploy from main.\n</project-memory>";
const SINCE =
    "<session-history-since>\n<new-history_segments>\n## 3-4 \u00b7 newer\n</new-history_segments>\n</session-history-since>";

/**
 * A daemon that folds every pass through the second-newest row. A `fixed` daemon renders the
 * boundary of its first pass on every later pass, so the acknowledged boundary never moves.
 * `memory` is what its text holds behind the history, `since` the message behind that text, and
 * `ahead` what the text holds ahead of the history.
 */
function foldingDaemon(
    fixed = false,
    otherCallMs = 0,
    headOf: (rows: { id: string; message?: Json }[]) => number = (rows) => rows.length - 2,
    memory = "",
    since = "",
    ahead = "",
) {
    const transforms: Json[] = [];
    const boundaries: (string | undefined)[] = [];
    let sequence = 0;
    let pinned: string | undefined;
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        const body = input.body as Json;
        if (input.method === "transform.boundary") return { anchors: [] };
        if (input.method !== "transform") {
            if (otherCallMs > 0) await Bun.sleep(otherCallMs);
            return { state: "accepted" };
        }
        transforms.push(body);
        const rows = body.native_messages as { id: string; message?: Json }[];
        let head = Math.max(0, headOf(rows));
        if (fixed && pinned !== undefined)
            head = Math.max(
                0,
                rows.findIndex((row) => row.id === pinned),
            );
        else sequence += 1;
        pinned ??= rows[head]?.id;
        boundaries.push(rows[head]?.id);
        return {
            status: "ok",
            action: "HARD",
            boundary: { mid: rows[head]?.id, sequence },
            base_revision: body.base_revision,
            output_revision: `out-${sequence}`,
            operations: [
                {
                    op: "insert",
                    values: [
                        {
                            id: "eidnara:synthetic:m0",
                            message: {
                                role: "user",
                                content: [{ type: "text", text: `${ahead}${M0}${memory}` }],
                                timestamp: 0,
                            },
                        },
                        ...(since
                            ? [
                                  {
                                      id: "eidnara:synthetic:m1",
                                      message: {
                                          role: "user",
                                          content: [{ type: "text", text: since }],
                                          timestamp: 0,
                                      },
                                  },
                              ]
                            : []),
                    ],
                },
                { op: "keep", source: "input", start: head, count: rows.length - head },
            ],
        };
    });
    return { call, transforms, boundaries };
}

function unfoldedDaemon() {
    return spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        const body = input.body as Json;
        if (input.method === "transform.boundary") return { anchors: [] };
        if (input.method !== "transform") return { state: "accepted" };
        return {
            status: "ok",
            action: "SOFT",
            boundary: null,
            base_revision: body.base_revision,
            output_revision: `raw-${String(body.base_revision)}`,
            operations: [
                {
                    op: "keep",
                    source: "input",
                    start: 0,
                    count: (body.native_messages as unknown[]).length,
                },
            ],
        };
    });
}

function compactions(h: TestAgentSession): CompactionEntry[] {
    return h.sessionManager
        .getEntries()
        .filter((entry): entry is CompactionEntry => entry.type === "compaction");
}

async function eventually(check: () => boolean): Promise<void> {
    const deadline = Date.now() + 5_000;
    while (!check()) {
        if (Date.now() > deadline) throw new Error("condition did not hold within 5 s");
        await Bun.sleep(5);
    }
}

/** Pi takes an answer that is not younger than the last compaction, by the millisecond, for a stale one. */
async function clockPastCompaction(h: TestAgentSession): Promise<void> {
    const compactedAt = Date.parse(compactions(h).at(-1)?.timestamp as string);
    await eventually(() => Date.now() > compactedAt);
}

const SETTINGS = { compaction: { enabled: true, keepRecentTokens: 1 } };

interface CompactionEnd {
    reason: string;
    aborted: boolean;
    errorMessage?: string;
    result?: { summary: string; firstKeptEntryId: string };
}

/** Every `compaction_end` the session emits, in order. */
function compactionEnds(h: TestAgentSession): CompactionEnd[] {
    const ends: CompactionEnd[] = [];
    h.session.subscribe((event) => {
        if (event.type === "compaction_end") ends.push(event as unknown as CompactionEnd);
    });
    return ends;
}

describe("Pi eviction", () => {
    it("evicts through the acknowledged boundary at the next idle agent_end with no LLM call", async () => {
        const { call, transforms } = foldingDaemon();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const [compaction] = compactions(harness);
            const boundary = (transforms.at(-1)?.native_messages as { id: string }[]).at(-2)?.id;
            expect(compaction?.summary).toBe(M0);
            expect(compaction?.firstKeptEntryId).toBe(boundary as string);
            expect(compaction?.details).toEqual({
                sequence: 2,
                eidnaraSummarySha256: createHash("sha256").update(M0).digest("hex"),
            });
            expect(compaction?.fromHook).toBe(true);
            expect(harness.requests).toHaveLength(2);

            await harness.session.prompt("three");
            const served = (harness.requests.at(-1)?.messages ?? []).map(textOf);
            expect(served[0]).toBe(M0);
            expect(served.filter((text) => text.includes(M0))).toHaveLength(1);
            const sent = (transforms.at(-1)?.native_messages as { id: string }[]).map(
                (row) => row.id,
            );
            expect(sent[0]).toBe(compaction?.firstKeptEntryId as string);
            expect(sent.some((id) => id.startsWith("eidnara:compactionSummary:"))).toBe(false);
        } finally {
            call.mockRestore();
        }
    });

    it("cancels a compaction whose acknowledged boundary left the branch", async () => {
        const { call } = foldingDaemon();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await harness.session.prompt(`three ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const before = compactions(harness).length;
            const first = harness.sessionManager
                .getEntries()
                .find((entry) => entry.type === "message" && entry.message.role === "assistant");
            await harness.session.navigateTree(first?.id as string);
            const outcome = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("Compaction cancelled");
            expect(compactions(harness)).toHaveLength(before);
        } finally {
            call.mockRestore();
        }
    });

    it("answers an overflow with the fold and completes the turn on the retry", async () => {
        const { call } = foldingDaemon();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const evicted = compactions(harness).length;
            const requests = harness.requests.length;
            const ends = compactionEnds(harness);
            await clockPastCompaction(harness);
            harness.respond([
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "prompt is too long: 213462 tokens > 200000 maximum",
                }),
                fauxAssistantMessage("after the fold"),
            ]);
            await harness.session.prompt("overflowing");
            await eventually(() => textOf(harness?.session.messages.at(-1)) === "after the fold");
            expect(compactions(harness).length).toBeGreaterThan(evicted);
            expect(compactions(harness).every((entry) => entry.summary === M0)).toBe(true);
            const overflow = ends.find((end) => end.reason === "overflow");
            expect(overflow?.aborted).toBe(false);
            expect(overflow?.result?.summary).toBe(M0);
            // The failed call and its one retry; the fold makes no LLM call.
            expect(harness.requests.length - requests).toBe(2);
        } finally {
            call.mockRestore();
        }
    });

    it("cancels Pi's compaction over an Eidnara compaction after a declined pass, and says so", async () => {
        const { call } = foldingDaemon(true);
        const { ui, notices } = recordingUi();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
                ui,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const [evicted] = compactions(harness);
            // The daemon is gone: the next pass declines and Pi keeps its own array.
            call.mockImplementation(async (input) => {
                if (input.method === "transform") throw new Error("daemon down");
                return input.method === "transform.boundary"
                    ? { anchors: [] }
                    : { state: "accepted" };
            });
            await harness.session.prompt(`three ${"x".repeat(400)}`);
            const requests = harness.requests.length;
            const shown = [...notices];
            expect(await compactWith(harness, undefined)).toBe("Compaction cancelled");
            expect(notices).toEqual([...shown, CANCELLED_NOTICE]);
            expect(compactions(harness)).toEqual([evicted as CompactionEntry]);
            expect(harness.requests).toHaveLength(requests);
        } finally {
            call.mockRestore();
        }
    });

    const QUESTION =
        "Eidnara takes in nothing more of this session as it is, and Pi's own summary can end that. Once Eidnara can take the session in again, its own summaries of it are deleted. Your memories stay. Go on?";
    const CANCELLED = "Compaction cancelled";
    const INSTRUCTIONS = "keep the migration decisions";
    const UNANSWERED_NOTICE: [string, string | undefined] = [
        "Eidnara manages this session's context, so /compact was cancelled: its question got no answer, and nothing was lost.",
        "info",
    ];

    function refuseRequests(call: ReturnType<typeof foldingDaemon>["call"]): void {
        call.mockImplementation(async ({ method }) => {
            if (method === "transform")
                throw new HostCallError("terminal", "refused", "unrecognized_request_shape");
            return method === "transform.boundary" ? { anchors: [] } : { state: "accepted" };
        });
    }

    /**
     * A session that Eidnara has folded and whose requests the daemon refuses from then on, as where a message holds half
     * of an emoji. `answer` is what the user says to each question, and `undefined` leaves the session without an interface.
     */
    async function refusedSession(answer: ((signal?: AbortSignal) => unknown) | undefined) {
        const daemon = foldingDaemon(true);
        const serves = daemon.call.getMockImplementation();
        const asked: unknown[] = [];
        const { ui, notices } = recordingUi();
        const select = async (
            title: string,
            options: string[],
            opts?: { signal?: AbortSignal; timeout?: number },
        ) => {
            asked.push([title, ...options, opts?.timeout]);
            return (await answer?.(opts?.signal)) as string | undefined;
        };
        const h = await createTestAgentSession({
            cwd: root,
            extensionFactories: [eidnaraPiExtension],
            contextWindow: 20_000,
            settings: { compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 16_000 } },
            ...(answer ? { ui: { ...ui, select } } : {}),
        });
        harness = h;
        for (const prompt of ["one", "two"]) await h.session.prompt(`${prompt} ${"x".repeat(400)}`);
        await eventually(() => compactions(h).length > 0);
        await h.session.prompt("three");
        const ahead = h.sessionManager.getLeafId() as string;
        refuseRequests(daemon.call);
        await h.session.prompt("cut in two: \ud83d");
        return { h, asked, notices, ahead, call: daemon.call, serves };
    }

    it("leaves /compact over an Eidnara compaction to Pi at the user's yes where the session's requests are refused", async () => {
        const { h, asked, notices, call } = await refusedSession(() => "Yes");
        try {
            const ends = compactionEnds(h);
            const before = h.requests.length;
            const shown = [...notices];
            // What Pi asks for by itself at its threshold stays cancelled, and asks and tells nobody.
            await h.session.prompt(`big ${"x".repeat(20_000)}`);
            await eventually(() => ends.length > 0);
            expect(ends).toMatchObject([{ reason: "threshold", aborted: true }]);
            expect(asked).toEqual([]);
            expect(notices).toEqual(shown);

            h.respond([fauxAssistantMessage("pi summary")]);
            expect(await compactWith(h, "Keep the names.")).toBe("compacted");
            expect(notices).toEqual(shown);
            expect(asked).toEqual([[QUESTION, "No", "Yes", 120_000]]);
            expect(compactions(h)).toHaveLength(2);
            const latest = compactions(h).at(-1);
            expect(latest?.fromHook).not.toBe(true);
            expect(latest?.summary).toContain("pi summary");
            // Its model reads what Eidnara has folded, what the daemon refuses, and the user's instructions.
            const sent = JSON.stringify(h.requests.slice(before + 1));
            for (const part of ["## 1-2 · folded", "cut in two", "Keep the names."])
                expect(sent).toContain(part);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["says no", () => "No", 1, []],
        ["leaves the question or lets it run out", () => undefined, 1, [UNANSWERED_NOTICE]],
        [
            "cannot be asked, since the question fails",
            () => {
                throw new Error("no terminal");
            },
            1,
            [UNANSWERED_NOTICE],
        ],
        ["gives an answer that was not offered", () => "Maybe", 1, [UNANSWERED_NOTICE]],
        ["has no interface", undefined, 0, []],
    ] as const)("cancels /compact in a refused session and says who did where its question got no answer: the user %s", async (_what, answer, questions, told) => {
        const { h, asked, notices, call } = await refusedSession(answer);
        const logged = recordingLog();
        try {
            const before = h.requests.length;
            const entries = h.sessionManager.getEntries().length;
            const shown = [...notices];
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            expect(asked).toHaveLength(questions);
            expect(notices).toEqual([...shown, ...told]);
            // Behind the question typed instructions bring the standing warning alone, whatever its end.
            await expect(h.session.compact(INSTRUCTIONS)).rejects.toThrow(CANCELLED);
            expect(asked).toHaveLength(2 * questions);
            expect(notices).toEqual(answer ? [...shown, ...told, UNUSED] : []);
            expect(h.requests).toHaveLength(before);
            expect(h.sessionManager.getEntries()).toHaveLength(entries);
            // The log tells of the two cancels, and of what was typed behind the second it holds nothing.
            expect(logged.written()).toContain("compact");
            expect(logged.written()).not.toContain(INSTRUCTIONS);
        } finally {
            logged.restore();
            call.mockRestore();
        }
    });

    it("asks nothing once the user has gone to another place of the session, until a request there is refused", async () => {
        const { h, asked, notices, ahead, call } = await refusedSession(() => "No");
        try {
            const shown = [...notices];
            await h.session.navigateTree(ahead);
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            expect(asked).toEqual([]);
            expect(notices).toEqual([...shown, CANCELLED_NOTICE]);
            await h.session.prompt("cut in two again: \ud83d");
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            expect(asked).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it("asks nothing where the first request at another place of the session is cut off", async () => {
        const { h, asked, ahead, call } = await refusedSession(() => "No");
        try {
            await h.session.navigateTree(ahead);
            const isSent = Promise.withResolvers<void>();
            call.mockImplementation(async ({ method, signal }) => {
                if (method === "transform.boundary") return { anchors: [] };
                if (method !== "transform") return { state: "accepted" };
                return new Promise((_, reject) => {
                    signal?.addEventListener("abort", () => reject(signal.reason));
                    isSent.resolve();
                });
            });
            const turn = h.session.prompt("later");
            await isSent.promise;
            await h.session.abort();
            await turn;
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            expect(asked).toEqual([]);
        } finally {
            call.mockRestore();
        }
    });

    it("asks as well where the daemon has gone away since the session's requests were refused", async () => {
        const { h, asked, call } = await refusedSession(() => "No");
        try {
            call.mockImplementation(async ({ method }) => {
                if (method === "transform")
                    throw new HostCallError("outcome_unknown", "lost", "connection_dropped");
                return method === "transform.boundary" ? { anchors: [] } : { state: "accepted" };
            });
            await h.session.prompt("later");
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            expect(asked).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["with", INSTRUCTIONS],
        ["without", undefined],
    ])("ends the question with the /compact %s instructions that asked it, and shows no notice", async (_, given) => {
        const isOpen = Promise.withResolvers<void>();
        const { h, asked, notices, call } = await refusedSession(async (signal) => {
            isOpen.resolve();
            await new Promise((resolve) => signal?.addEventListener("abort", resolve));
            return undefined;
        });
        try {
            const shown = [...notices];
            const outcome = h.session.compact(given).catch((error: Error) => error.message);
            await isOpen.promise;
            h.session.abortCompaction();
            expect(await outcome).toBe(CANCELLED);
            expect(asked).toHaveLength(1);
            expect(notices).toEqual(shown);
        } finally {
            call.mockRestore();
        }
    });

    it("shows no notice where the user's yes leaves a /compact without instructions to Pi", async () => {
        const { h, notices, call } = await refusedSession(() => "Yes");
        try {
            const shown = [...notices];
            h.respond([fauxAssistantMessage("pi summary")]);
            expect(await compactWith(h, undefined)).toBe("compacted");
            expect(notices).toEqual(shown);
        } finally {
            call.mockRestore();
        }
    });

    it("asks nothing once Eidnara has taken the session in again", async () => {
        const answers = [undefined, "No", "Yes"];
        const { h, asked, notices, call, serves } = await refusedSession(() => answers.shift());
        try {
            const shown = [...notices];
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            if (serves) call.mockImplementation(serves);
            await h.session.prompt("later");
            await expect(h.session.compact()).rejects.toThrow(CANCELLED);
            expect(asked).toHaveLength(2);
            // The first question got no answer and the second a no, and neither end reaches past its own /compact.
            expect(notices).toEqual([...shown, UNANSWERED_NOTICE, CANCELLED_NOTICE]);
            expect(compactions(h)).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it("hands an overflow over an Eidnara compaction back to Pi after a declined pass", async () => {
        const { call } = foldingDaemon(true);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const evicted = compactions(harness).length;
            call.mockImplementation(async (input) => {
                if (input.method === "transform") throw new Error("daemon down");
                return input.method === "transform.boundary"
                    ? { anchors: [] }
                    : { state: "accepted" };
            });
            await harness.session.prompt(`three ${"x".repeat(400)}`);
            const ends = compactionEnds(harness);
            await clockPastCompaction(harness);
            harness.respond([
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "prompt is too long: 213462 tokens > 200000 maximum",
                }),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("after the recovery"),
            ]);
            await harness.session.prompt("overflowing");
            await eventually(() => ends.some((end) => end.reason === "overflow"));
            expect(ends.find((end) => end.reason === "overflow")?.aborted).toBe(false);
            const latest = compactions(harness).at(-1);
            expect(compactions(harness).length).toBeGreaterThan(evicted);
            expect(latest?.fromHook).not.toBe(true);
            expect(latest?.summary).not.toBe(M0);
        } finally {
            call.mockRestore();
        }
    });

    it("hands Pi's own compaction a previous summary without the project memory", async () => {
        const { call } = foldingDaemon(true, 0, undefined, MEMORY);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            call.mockImplementation(async (input) => {
                if (input.method === "transform") throw new Error("daemon down");
                return input.method === "transform.boundary"
                    ? { anchors: [] }
                    : { state: "accepted" };
            });
            await harness.session.prompt(`three ${"x".repeat(400)}`);
            const ends = compactionEnds(harness);
            const before = harness.requests.length;
            await clockPastCompaction(harness);
            harness.respond([
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "prompt is too long: 213462 tokens > 200000 maximum",
                }),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("after the recovery"),
            ]);
            await harness.session.prompt("overflowing");
            await eventually(() => ends.some((end) => end.reason === "overflow"));
            const asked = harness.requests.slice(before).map((sent) => JSON.stringify(sent));
            const updates = asked.filter((sent) => sent.includes("<previous-summary>"));
            expect(updates).not.toEqual([]);
            for (const sent of updates) expect(sent).toContain("## 1-2 · folded");
            expect(asked.filter((sent) => sent.includes("mem_1"))).toEqual([]);
        } finally {
            call.mockRestore();
        }
    });

    it("hands an overflow with no acknowledged boundary back to Pi, though every pass applied", async () => {
        const call = unfoldedDaemon();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            const ends = compactionEnds(harness);
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            harness.respond([
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "prompt is too long: 213462 tokens > 200000 maximum",
                }),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("after the recovery"),
            ]);
            await harness.session.prompt("overflowing");
            await eventually(() => ends.some((end) => end.reason === "overflow"));
            expect(ends.find((end) => end.reason === "overflow")?.aborted).toBe(false);
            const latest = compactions(harness).at(-1);
            expect(latest?.fromHook).not.toBe(true);
            // Pi keeps the overflowing response as an omitted entry and cuts at it, so its
            // summary carries the split turn's prefix after the history.
            expect(latest?.summary).toBe(
                "pi summary\n\n---\n\n**Turn Context (split turn):**\n\npi summary",
            );
        } finally {
            call.mockRestore();
        }
    });

    it("keeps the profile and the project memory in the request and out of the session Pi stores", async () => {
        const docs = "<project-docs>\nThe project.\n</project-docs>\n\n";
        const profile = "<user-profile>\n- Speaks Danish.\n</user-profile>\n\n";
        const { call } = foldingDaemon(false, 0, undefined, MEMORY, "", `${docs}${profile}`);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            expect(textOf(harness.requests.at(-1)?.messages[0])).toBe(
                `${docs}${profile}${M0}${MEMORY}`,
            );
            expect(compactions(harness)[0]?.summary).toBe(`${docs}${M0}`);
            const stored = JSON.stringify(harness.sessionManager.getEntries());
            expect(stored).not.toContain("mem_1");
            expect(stored).not.toContain("Danish");
        } finally {
            call.mockRestore();
        }
    });

    it("sends Pi's own array, led by every summary, when a pass after the eviction throws", async () => {
        const { call } = foldingDaemon(false, 0, undefined, MEMORY, SINCE);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            call.mockImplementation(async (input) => {
                if (input.method === "transform") throw new Error("handler failed");
                return input.method === "transform.boundary"
                    ? { anchors: [] }
                    : { state: "accepted" };
            });
            await harness.session.prompt("after the failure");
            const served = textOf(harness.requests.at(-1)?.messages[0]);
            expect(served).toStartWith("The conversation history before this point was compacted");
            expect(served).toContain(`${M0}\n\n${SINCE}`);
            expect(served).not.toContain("mem_1");
        } finally {
            call.mockRestore();
        }
    });

    function recordingReasons() {
        const reasons: string[] = [];
        const recordsReasons: ExtensionFactory = (pi) => {
            pi.on("session_before_compact", (event) => void reasons.push(event.reason));
        };
        return { reasons, recordsReasons };
    }

    /**
     * A daemon that serves each message as it is and answers each route that is opened with `says`: a name other than
     * `undefined` is why it has no copy of Pi. The route of the session is opened with its first request, and one of the
     * plugin's own ahead of a cancel. `questions` counts these. `lastTry` answers the status of the session.
     */
    function daemonWithoutCopy(says: {
        copy: string | undefined;
        isAway?: boolean;
        lastTry?: () => unknown;
    }) {
        const call = unfoldedDaemon();
        const serve = call.getMockImplementation() as HostModuleTransport["call"];
        const opened = new Set<string>();
        const questions: unknown[] = [];
        call.mockImplementation(async function (this: HostModuleTransport, input) {
            const isQuestion = input.sessionId === "eidnara-runner-question";
            if (isQuestion) questions.push(input.method);
            const isNew = !opened.has(input.sessionId);
            opened.add(input.sessionId);
            if (isQuestion && says.isAway) throw new Error("no answer in time");
            if (!isQuestion && input.method === "session.status" && says.lastTry)
                return says.lastTry();
            if (isNew) {
                const answer = says.copy === undefined ? {} : { harnessUnavailable: says.copy };
                const told = this as unknown as { onRouteAnswer?: RouteAnswerListener };
                told.onRouteAnswer?.(answer, Uint8Array.of(1), {});
            }
            return serve.call(this, input);
        });
        const forget = spyOn(HostModuleTransport.prototype, "forgetRoute").mockImplementation(
            async (sessionId) => void opened.delete(sessionId),
        );
        const restore = () => {
            call.mockRestore();
            forget.mockRestore();
        };
        return { restore, questions };
    }

    // The daemon's word as the session's route was opened, its word now, whether it gives one, and whose the compaction is.
    // Rejects a hook that cancels while no summary can come, one that goes by the word of the session's own route, by which a
    // copy that came or went since then is not seen, and one that leaves every compaction to Pi.
    it.each([
        ["has no copy", "descriptor_absent", "descriptor_absent", false, "Pi's"],
        ["has lost its copy since", undefined, "closure_incomplete", false, "Pi's"],
        ["has got a copy since", "descriptor_absent", undefined, false, "cancelled"],
        ["has a copy", undefined, undefined, false, "cancelled"],
        ["had none and does not answer now", "descriptor_absent", undefined, true, "Pi's"],
        ["had one and does not answer now", undefined, "descriptor_absent", true, "cancelled"],
    ] as const)("where the daemon %s, a compaction that Pi begins is whose it has to be", async (_, first, now, isAway, whose) => {
        const says: Parameters<typeof daemonWithoutCopy>[0] = { copy: first };
        const { restore, questions } = daemonWithoutCopy(says);
        const { ui, notices } = recordingUi();
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow: 20_000,
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 16_000 },
                },
                ui,
            });
            harness = h;
            const ends = compactionEnds(h);
            await h.session.prompt(`one ${"x".repeat(400)}`);
            expect(questions).toEqual([]);
            Object.assign(says, { copy: now, isAway });
            h.respond([
                fauxAssistantMessage("two"),
                fauxAssistantMessage("what Pi says of one and two"),
            ]);
            await h.session.prompt(`two ${"x".repeat(20_000)}`);
            await eventually(() => ends.length > 0);
            expect(questions).toEqual(["session.status"]);
            expect(ends[0]).toMatchObject({ reason: "threshold", aborted: whose !== "Pi's" });
            // Pi adds what it says of the turn that it split.
            const made = compactions(h).map(({ summary }) => summary.split("\n")[0]);
            expect(made).toEqual(whose === "Pi's" ? ["what Pi says of one and two"] : []);
            // One that the user types goes by the daemon's word of then, which is the other one by now.
            Object.assign(says, {
                copy: whose === "Pi's" ? undefined : "descriptor_absent",
                isAway: false,
            });
            await h.session.prompt("three");
            const typed = notices.length;
            expect(await compactWith(h, undefined)).toBe(
                whose === "Pi's" ? "Compaction cancelled" : "compacted",
            );
            expect(notices.slice(typed)).toEqual(whose === "Pi's" ? [CANCELLED_NOTICE] : []);
        } finally {
            restore();
        }
    });

    /** The status of a session whose last try failed at two models for `causes`. */
    const tried = (causes: string[], run_alive: unknown = false) => ({
        history_summarizer: {
            model_failures: causes.map((cause, at) => ({ model: `anthropic/model-${at}`, cause })),
            run_alive,
        },
    });

    // What the daemon says of the session's last try, and whose the compaction is. Rejects a hook that cancels where each
    // try is refused, one that leaves it to Pi where a model was only busy or a run is under way, and one that goes on
    // leaving it to Pi once a model has given a summary.
    it.each([
        ["was refused at each model", () => tried(["refused", "aws_login"]), "Pi's"],
        [
            "was refused at one model and met a busy one",
            () => tried(["refused", "unavailable"]),
            "cancelled",
        ],
        [
            "was refused, and the next is under way",
            () => tried(["refused", "refused"], true),
            "cancelled",
        ],
        [
            "was refused, and the daemon does not say whether the next is under way",
            () => tried(["refused"], null),
            "cancelled",
        ],
        ["gave a summary", () => ({ history_summarizer: { run_alive: false } }), "cancelled"],
        [
            "is not told",
            () => {
                throw new Error("no answer in time");
            },
            "cancelled",
        ],
    ] as const)("where the last try for a summary %s, a compaction that Pi begins is whose it has to be", async (_, lastTry, whose) => {
        const says: Parameters<typeof daemonWithoutCopy>[0] = { copy: undefined, lastTry };
        const { restore } = daemonWithoutCopy(says);
        const { ui, notices } = recordingUi();
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow: 20_000,
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 16_000 },
                },
                ui,
            });
            harness = h;
            const ends = compactionEnds(h);
            await h.session.prompt(`one ${"x".repeat(400)}`);
            h.respond([
                fauxAssistantMessage("two"),
                fauxAssistantMessage("what Pi says of one and two"),
            ]);
            await h.session.prompt(`two ${"x".repeat(20_000)}`);
            await eventually(() => ends.length > 0);
            expect(ends[0]).toMatchObject({ reason: "threshold", aborted: whose !== "Pi's" });
            const made = compactions(h).map(({ summary }) => summary.split("\n")[0]);
            expect(made).toEqual(whose === "Pi's" ? ["what Pi says of one and two"] : []);
            // One that the user types goes by what the daemon says then.
            says.lastTry = whose === "Pi's" ? () => tried([]) : () => tried(["refused"]);
            await h.session.prompt("three");
            const typed = notices.length;
            expect(await compactWith(h, undefined)).toBe(
                whose === "Pi's" ? "Compaction cancelled" : "compacted",
            );
            expect(notices.slice(typed)).toEqual(whose === "Pi's" ? [CANCELLED_NOTICE] : []);
        } finally {
            restore();
        }
    });

    // Pi's own compaction on or off, whether the daemon has a copy of Pi, why the last try failed, and whether the user is
    // told. Rejects a notice where Pi or Eidnara compacts, one ahead of the place where Pi would, and one at each request
    // from there on.
    it.each([
        [false, "descriptor_absent", "unavailable", true],
        [true, "descriptor_absent", "unavailable", false],
        [false, undefined, "unavailable", false],
        [false, undefined, "refused", true],
        [true, undefined, "refused", false],
    ] as const)("where Pi's compaction is %p, the daemon's copy %p and the last try %s, says that nothing compacts: %p", async (enabled, copy, cause, isTold) => {
        const agentDir = process.env.PI_CODING_AGENT_DIR;
        process.env.PI_CODING_AGENT_DIR = join(root, "agent");
        const compaction = { enabled, keepRecentTokens: 1, reserveTokens: 16_000 };
        mkdirSync(join(root, "agent"));
        writeFileSync(join(root, "agent", "settings.json"), JSON.stringify({ compaction }));
        const { restore } = daemonWithoutCopy({ copy, lastTry: () => tried([cause]) });
        const { ui, notices } = recordingUi();
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow: 20_000,
                // The session's own compaction stays off in each case, so that the requests stay long.
                settings: { compaction: { ...compaction, enabled: false } },
                ui,
            });
            harness = h;
            const told = () => notices.filter(([said]) => said.startsWith("Nothing compacts"));
            await h.session.prompt("short");
            await h.session.prompt("short as well");
            expect(told()).toEqual([]);
            await h.session.prompt(`long ${"x".repeat(20_000)}`);
            await h.session.prompt("behind it");
            expect(told()).toEqual(
                isTold
                    ? [
                          [
                              "Nothing compacts this session: Eidnara can make no summary in it (/eidnara-status says why), and Pi's Auto-compact is off. Type /compact now, while the conversation still fits the model. To have Pi compact by itself, turn Auto-compact on in /settings.",
                              "warning",
                          ],
                      ]
                    : [],
            );
        } finally {
            restore();
            if (agentDir === undefined) delete process.env.PI_CODING_AGENT_DIR;
            else process.env.PI_CODING_AGENT_DIR = agentDir;
        }
    });

    it("answers a threshold compaction with the fold", async () => {
        const { reasons, recordsReasons } = recordingReasons();
        // Memory calls that take a while hold the threshold compaction's hook open while the idle
        // eviction's timer fires.
        const { call } = foldingDaemon(false, 20);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [recordsReasons, eidnaraPiExtension],
                contextWindow: 20_000,
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 16_000 },
                },
            });
            const ends = compactionEnds(harness);
            await harness.session.prompt(`big ${"x".repeat(20_000)}`);
            await eventually(() => reasons.includes("threshold"));
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const threshold = ends.find((end) => end.reason === "threshold");
            expect(threshold?.aborted).toBe(false);
            expect(threshold?.result?.summary).toBe(M0);
            // The idle eviction's timer finds the threshold compaction already evicting.
            await Bun.sleep(20);
            expect(compactions(harness)).toHaveLength(1);
            expect(compactions(harness)[0]?.summary).toBe(M0);
            expect(compactions(harness)[0]?.fromHook).toBe(true);
            expect(harness.requests).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it("retries a refused eviction at a later agent_end", async () => {
        const { call } = foldingDaemon(true);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: true, keepRecentTokens: 600 } },
            });
            const ends = compactionEnds(harness);
            await harness.session.prompt("short");
            await eventually(() => ends.length > 0);
            expect(ends[0]?.errorMessage).toContain("Nothing to compact");
            expect(compactions(harness)).toHaveLength(0);
            for (const turn of [1, 2, 3, 4])
                await harness.session.prompt(`turn ${turn} ${"x".repeat(2_000)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const [compaction] = compactions(harness);
            expect(compaction?.details).toMatchObject({ sequence: 1 });
            expect(ends.filter((end) => end.result !== undefined)).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it("has Pi write the text of an earlier build once more, and shows no failed compaction before", async () => {
        const sessionManager = SessionManager.inMemory(root);
        const say = (text: string) =>
            sessionManager.appendMessage({ role: "user", content: text, timestamp: Date.now() });
        say("one");
        const kept = say("two");
        // That build wrote the history and left out what stood behind it.
        const eidnaraSummarySha256 = createHash("sha256").update(M0).digest("hex");
        sessionManager.appendCompaction(M0, kept, 42, { sequence: 1, eidnaraSummarySha256 }, true);
        const headOf = (rows: { id: string }[]) => rows.findIndex(({ id }) => id === kept);
        const { call } = foldingDaemon(true, 0, headOf, "", SINCE);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                sessionManager,
                settings: { compaction: { enabled: true, keepRecentTokens: 20_000 } },
            });
            const ends = compactionEnds(harness);
            for (const turn of [1, 2, 3]) {
                await harness.session.prompt(`turn ${turn}`);
                await Bun.sleep(5);
            }
            expect(ends).toEqual([]);
            await harness.session.prompt(`long ${"x".repeat(80_000)}`);
            await eventually(() => ends.length > 0);
            await harness.session.prompt("the last turn");
            await Bun.sleep(20);
            expect(ends.map(({ errorMessage }) => errorMessage)).toEqual([undefined]);
            const { summary, firstKeptEntryId } = compactions(harness).at(-1) ?? {};
            expect({ summary, firstKeptEntryId }).toEqual({
                summary: `${M0}\n\n${SINCE}`,
                firstKeptEntryId: kept,
            });
        } finally {
            call.mockRestore();
        }
    });

    it("hands an overflow back to Pi over the text of an earlier build, however much stands behind it", async () => {
        const sessionManager = SessionManager.inMemory(root);
        const say = (text: string) =>
            sessionManager.appendMessage({ role: "user", content: text, timestamp: Date.now() });
        say("one");
        const kept = say(`two ${"x".repeat(80_000)}`);
        const eidnaraSummarySha256 = createHash("sha256").update(M0).digest("hex");
        sessionManager.appendCompaction(M0, kept, 42, { sequence: 1, eidnaraSummarySha256 }, true);
        const headOf = (rows: { id: string }[]) => rows.findIndex(({ id }) => id === kept);
        const { call } = foldingDaemon(true, 0, headOf, "", SINCE);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                sessionManager,
                settings: SETTINGS,
            });
            const ends = compactionEnds(harness);
            await clockPastCompaction(harness);
            harness.respond([
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "prompt is too long: 213462 tokens > 200000 maximum",
                }),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("pi summary"),
                fauxAssistantMessage("after the recovery"),
            ]);
            // The text written once more at its own place makes nothing shorter, and Pi tries an overflow once.
            await harness.session.prompt(`overflowing ${"x".repeat(80_000)}`);
            await eventually(() => ends.some((end) => end.reason === "overflow"));
            const overflow = ends.find((end) => end.reason === "overflow");
            expect(overflow?.errorMessage).toBeUndefined();
            expect(overflow?.result?.summary).toContain("pi summary");
            expect(overflow?.result?.firstKeptEntryId).not.toBe(kept);
        } finally {
            call.mockRestore();
        }
    });

    it("backs off its retries while Pi keeps refusing the eviction", async () => {
        const { call } = foldingDaemon(true);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: true, keepRecentTokens: 100_000 } },
            });
            const ends = compactionEnds(harness);
            const refusedAfter: number[] = [];
            for (let turn = 1; turn <= 7; turn += 1) {
                const before = ends.length;
                await harness.session.prompt(`turn ${turn}`);
                await Bun.sleep(5);
                if (ends.length > before) refusedAfter.push(turn);
            }
            // Refusals at the 1st, 2nd, and 4th completed runs; the next is due at the 8th.
            expect(refusedAfter).toEqual([1, 2, 4]);
            expect(ends.every((end) => end.errorMessage?.includes("Nothing to compact"))).toBe(
                true,
            );
            expect(compactions(harness)).toHaveLength(0);
        } finally {
            call.mockRestore();
        }
    });

    it("commits one eviction per boundary whichever path commits it", async () => {
        const { call } = foldingDaemon(true);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
            });
            const ends = compactionEnds(harness);
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            for (const turn of [3, 4]) await harness.session.prompt(`turn ${turn}`);
            await Bun.sleep(20);
            expect(compactions(harness)).toHaveLength(1);
            expect(ends.filter((end) => end.aborted || end.errorMessage)).toHaveLength(0);
            const manual = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(manual).toBe("Compaction cancelled");
        } finally {
            call.mockRestore();
        }
    });

    it("leaves a queued follow-up to run before evicting", async () => {
        const { call } = foldingDaemon();
        let queued = false;
        const followUp = (pi: {
            on: (event: string, handler: () => undefined) => void;
            sendUserMessage: (text: string, options: { deliverAs: string }) => void;
        }) =>
            pi.on("agent_end", () => {
                if (queued) return;
                queued = true;
                pi.sendUserMessage("follow-up", { deliverAs: "followUp" });
            });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [followUp as never, eidnaraPiExtension],
                settings: SETTINGS,
            });
            const order: string[] = [];
            harness.session.subscribe((event) => {
                if (event.type === "compaction_start") order.push("compaction");
                if (event.type === "message_end" && event.message.role === "assistant")
                    order.push(textOf(event.message));
            });
            // The follow-up's model call is still running when the eviction's timer fires.
            harness.respond([
                fauxAssistantMessage("first answer"),
                async () => {
                    await Bun.sleep(50);
                    return fauxAssistantMessage("followed");
                },
            ]);
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await eventually(() => order.includes("compaction"));
            expect(order).toEqual(["first answer", "followed", "compaction"]);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
        } finally {
            call.mockRestore();
        }
    });

    it("leaves Pi's retry of an errored run to finish before evicting", async () => {
        const { call } = foldingDaemon();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { ...SETTINGS, retry: { enabled: true, maxRetries: 1, baseDelayMs: 50 } },
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            harness.respond([
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "529 overloaded_error: Overloaded",
                }),
                fauxAssistantMessage("after the retry"),
            ]);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => textOf(harness?.session.messages.at(-1)) === "after the retry");
        } finally {
            call.mockRestore();
        }
    });

    it("lets a tool loop run to its end before evicting", async () => {
        const { call, transforms } = foldingDaemon();
        const calls: number[] = [];
        const probe = (pi: { registerTool: (tool: unknown) => void }) =>
            pi.registerTool({
                name: "probe",
                label: "probe",
                description: "probe",
                parameters: Type.Object({ n: Type.Number() }),
                execute: async (_id: string, params: { n: number }) => {
                    calls.push(params.n);
                    return { content: [{ type: "text", text: `probed ${params.n}` }], details: {} };
                },
            });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension, probe as never],
                tools: ["probe"],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            harness.respond([
                fauxAssistantMessage(fauxToolCall("probe", { n: 1 })),
                fauxAssistantMessage(fauxToolCall("probe", { n: 2 })),
                fauxAssistantMessage(fauxToolCall("probe", { n: 3 })),
                fauxAssistantMessage("loop done"),
            ]);
            await harness.session.prompt(`loop ${"x".repeat(400)}`);
            expect(calls).toEqual([1, 2, 3]);
            expect(textOf(harness.session.messages.at(-1))).toBe("loop done");
            expect(transforms.length).toBeGreaterThanOrEqual(5);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
        } finally {
            call.mockRestore();
        }
    });

    // Pi can append settings and extension entries while a tool runs, placing them on the
    // branch between the assistant's tool call and its result.
    it.each([
        ["nothing", () => undefined],
        [
            "settings and custom entries",
            () => {
                const sessionManager = (harness as TestAgentSession).sessionManager;
                sessionManager.appendThinkingLevelChange("high");
                sessionManager.appendModelChange("faux", "other");
                sessionManager.appendCustomEntry("probe-note", { n: 1 });
                sessionManager.appendSessionInfo("probing");
            },
        ],
    ])("keeps the call of a tool result the boundary lands on with %s between them", async (_, during) => {
        const { call } = foldingDaemon(false, 0, (rows) =>
            rows.findLastIndex((row) => row.message?.role === "toolResult"),
        );
        const probe = (pi: { registerTool: (tool: unknown) => void }) =>
            pi.registerTool({
                name: "probe",
                label: "probe",
                description: "probe",
                parameters: Type.Object({ n: Type.Number() }),
                execute: async () => {
                    during();
                    return { content: [{ type: "text", text: "probed" }], details: {} };
                },
            });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension, probe as never],
                tools: ["probe"],
                settings: SETTINGS,
            });
            harness.respond([
                fauxAssistantMessage(fauxToolCall("probe", { n: 1 })),
                fauxAssistantMessage("probe done"),
            ]);
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const entries = harness.sessionManager.getEntries();
            const kept = entries.find(
                (entry) =>
                    entry.id === compactions(harness as TestAgentSession)[0]?.firstKeptEntryId,
            ) as { message?: Json } | undefined;
            expect(kept?.message?.role).toBe("assistant");
            const content = kept?.message?.content as Json[];
            expect(content.some((part) => part.type === "toolCall")).toBe(true);

            // Pi's own array, which it sends whenever a pass declines, keeps the call. The
            // context event omits the system messages the session holds.
            const roles = harness.session.messages
                .map((message) => (message as Json).role)
                .filter((role) => role !== "system");
            expect(roles[0]).toBe("compactionSummary");
            const result = roles.indexOf("toolResult");
            expect(result).toBeGreaterThan(0);
            expect(roles[result - 1]).toBe("assistant");
        } finally {
            call.mockRestore();
        }
    });

    it("reaches the hook for a model with no stored provider key", async () => {
        const { call } = foldingDaemon();
        let dropKey = false;
        // The key goes after the turn's model call and before the idle eviction's compaction.
        const dropsKey = (pi: { on: (event: string, handler: () => Promise<void>) => void }) =>
            pi.on("agent_end", async () => {
                if (dropKey) await harness?.modelRuntime.removeRuntimeApiKey("faux");
            });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [dropsKey as never, eidnaraPiExtension],
                settings: SETTINGS,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            const before = compactions(harness).length;
            const ends = compactionEnds(harness);
            dropKey = true;
            await harness.session.prompt(`three ${"x".repeat(400)}`);
            await eventually(() => ends.length > 0);
            expect(ends[0]?.errorMessage).toBeUndefined();
            expect(ends[0]?.result?.summary).toBe(M0);
            expect(compactions(harness)).toHaveLength(before + 1);
        } finally {
            call.mockRestore();
        }
    });

    it("cancels a compaction with no acknowledged boundary, and shows a notice for a /compact alone", async () => {
        const { reasons, recordsReasons } = recordingReasons();
        const call = unfoldedDaemon();
        const { ui, notices } = recordingUi();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [recordsReasons, eidnaraPiExtension],
                contextWindow: 20_000,
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 16_000 },
                },
                ui,
            });
            const ends = compactionEnds(harness);
            await harness.session.prompt(`first ${"x".repeat(2_000)}`);
            await harness.session.prompt(`big ${"x".repeat(20_000)}`);
            await eventually(() => ends.some((end) => end.reason === "threshold"));
            expect(ends.find((end) => end.reason === "threshold")?.aborted).toBe(true);
            expect(compactions(harness)).toHaveLength(0);
            expect(harness.requests).toHaveLength(2);
            expect(reasons).toEqual(["threshold"]);
            expect(notices).toEqual([]);
            expect(await compactWith(harness, undefined)).toBe("Compaction cancelled");
            expect(notices).toEqual([CANCELLED_NOTICE]);
            expect(await compactWith(harness, INSTRUCTIONS)).toBe("Compaction cancelled");
            expect(notices).toEqual([CANCELLED_NOTICE, UNUSED]);
        } finally {
            call.mockRestore();
        }
    });

    /** A run that ends in it schedules no eviction, so the next one is left to `/compact`. */
    const failedAnswer = fauxAssistantMessage("", {
        stopReason: "error",
        errorMessage: "400 invalid request",
    });

    /** Every way into the log. The levels of `log` and `sessionLog` stay in place for the code under test. */
    function recordingLog() {
        const { log, sessionLog } = loggerModule;
        const levels = ["debug", "info", "warn", "error"] as const;
        const perLevel = (real: typeof log | typeof sessionLog) =>
            levels.map((level) => spyOn(real, level));
        const ofSession = perLevel(sessionLog);
        const spies: { mock: { calls: unknown[][] }; mockRestore: () => void }[] = [
            ...perLevel(log),
            ...ofSession,
        ];
        const bare = Object.assign(spyOn(loggerModule, "sessionLog"), sessionLog);
        spies.push(
            Object.assign(spyOn(loggerModule, "log"), log),
            bare,
            spyOn(loggerModule, "logFact"),
        );
        return {
            /** What was logged, call by call, with the text of each error. */
            written: () =>
                spies
                    .flatMap((spy) => spy.mock.calls)
                    .map((call) => Bun.inspect(call, { depth: 8 }))
                    .join("\n"),
            /** The sessions that `message` was logged under at info: `sessionLog` itself writes there too. */
            sessionsToldAtInfo: (message: string) =>
                [ofSession[levels.indexOf("info")], bare]
                    .flatMap((spy) => spy.mock.calls)
                    .filter(([, logged]) => String(logged).includes(message))
                    .map(([session]) => session),
            restore: () => {
                for (const spy of spies.reverse()) spy.mockRestore();
            },
        };
    }

    /**
     * An interface that records its notices, and throws on each when `fails`. What Eidnara says
     * about its daemon or a home directory is other tests' business.
     */
    function recordingUi(fails = false) {
        const notices: [string, string | undefined][] = [];
        const ui = {
            notify: (text: string, type?: string) => {
                if (/daemon|home directory/.test(text)) return;
                notices.push([text, type]);
                if (fails) throw new Error("notify failed");
            },
        };
        return { ui, notices };
    }

    /** Runs `/compact` past the timer that shows the notice about an eviction. */
    async function compactWith(h: TestAgentSession, instructions: unknown): Promise<string> {
        const outcome = await h.session.compact(instructions as string).then(
            () => "compacted",
            (error: Error) => error.message,
        );
        await new Promise((resolve) => setTimeout(resolve, 0));
        return outcome;
    }

    /**
     * A session whose first runs are evicted through the boundary of the daemon's latest pass, and
     * whose last run failed. `extensions` answer Pi's events in their order.
     */
    async function evictedSession(
        { boundaries }: { boundaries: (string | undefined)[] },
        ui: Parameters<typeof createTestAgentSession>[0]["ui"],
        extensions: ExtensionFactory[] = [eidnaraPiExtension],
    ) {
        const h = await createTestAgentSession({
            cwd: root,
            extensionFactories: extensions,
            settings: { ...SETTINGS, retry: { enabled: false } },
            ui,
        });
        harness = h;
        await h.session.prompt(`one ${"x".repeat(400)}`);
        await h.session.prompt(`two ${"x".repeat(400)}`);
        await eventually(
            () =>
                !h.session.isCompacting &&
                compactions(h).at(-1)?.firstKeptEntryId === boundaries.at(-1),
        );
        h.respond([failedAnswer]);
        await h.session.prompt(`three ${"x".repeat(400)}`);
        return h;
    }

    /**
     * An extension whose handler of `session_before_compact` runs `answer` once a test arms it. Pi
     * takes an answer in place of an earlier extension's, and none leaves that one.
     */
    function answering(
        answer: (event: SessionBeforeCompactEvent) => SessionBeforeCompactResult | undefined,
    ) {
        const armed = { now: false };
        const extension: ExtensionFactory = (pi) => {
            pi.on("session_before_compact", (event) => (armed.now ? answer(event) : undefined));
        };
        return { armed, extension };
    }

    const UNUSED: [string, string | undefined] = [
        "Eidnara manages this session's context, so the instructions you gave /compact were not used.",
        "warning",
    ];
    const CANCELLED_NOTICE: [string, string | undefined] = [
        "Eidnara manages this session's context, so /compact was cancelled: there is nothing for it to compact now, and nothing was lost.",
        "info",
    ];

    it.each([
        [
            "the eviction did not use /compact's instructions",
            false,
            INSTRUCTIONS,
            "compacted",
            1,
            UNUSED,
        ],
        [
            "a cancel did not use /compact's instructions",
            true,
            INSTRUCTIONS,
            "Compaction cancelled",
            0,
            UNUSED,
        ],
        [
            "a cancel did not use /compact's instructions in another script",
            true,
            "決定を残す。",
            "Compaction cancelled",
            0,
            UNUSED,
        ],
        [
            "Eidnara cancelled a /compact with no instructions",
            true,
            undefined,
            "Compaction cancelled",
            0,
            CANCELLED_NOTICE,
        ],
        [
            "Eidnara cancelled a /compact with blank instructions",
            true,
            " \n\t",
            "Compaction cancelled",
            0,
            CANCELLED_NOTICE,
        ],
        [
            "Eidnara cancelled a /compact whose instructions a client sent as null",
            true,
            null,
            "Compaction cancelled",
            0,
            CANCELLED_NOTICE,
        ],
    ] as const)("tells the user once that %s", async (_, fixed, given, outcome, added, notice) => {
        const daemon = foldingDaemon(fixed);
        const { ui, notices } = recordingUi();
        let logged: ReturnType<typeof recordingLog> | undefined;
        try {
            const h = await evictedSession(daemon, ui);
            logged = recordingLog();
            const before = compactions(h).length;
            const entries = h.sessionManager.getEntries().length;
            const requests = h.requests.length;
            expect(notices).toEqual([]);
            let shownAtEnd: number | undefined;
            h.session.subscribe((event) => {
                if (event.type === "compaction_end") shownAtEnd = notices.length;
            });
            expect(await compactWith(h, given)).toBe(outcome);
            expect(notices).toEqual([notice]);
            // Pi's TUI clears the chat at the end of a compaction that committed.
            expect(shownAtEnd).toBe(1 - added);
            expect(compactions(h)).toHaveLength(before + added);
            expect(h.sessionManager.getEntries()).toHaveLength(entries + added);
            expect(compactions(h).every((entry) => entry.summary === M0)).toBe(true);
            expect(h.requests).toHaveLength(requests);
            if (added > 0) {
                // Behind a compaction Pi refuses a /compact by itself, ahead of the hook, and nothing more is shown.
                expect(await compactWith(h, undefined)).toBe("Already compacted");
                expect(notices).toEqual([notice]);
            } else {
                expect(await compactWith(h, given)).toBe(outcome);
                expect(notices).toEqual([notice, notice]);
                // The notice and the warning are apart: neither takes the other's place later.
                const [other, otherNotice] =
                    notice === UNUSED
                        ? ([undefined, CANCELLED_NOTICE] as const)
                        : ([INSTRUCTIONS, UNUSED] as const);
                expect(await compactWith(h, other)).toBe(outcome);
                expect(notices).toEqual([notice, notice, otherNotice]);
            }
            // The log tells of these calls, and where a notice was shown too it holds nothing the user typed.
            const written = logged.written();
            expect(written).toContain("compact");
            for (const typed of [INSTRUCTIONS, given])
                if (typed?.trim()) expect(written).not.toContain(typed);
        } finally {
            logged?.restore();
            daemon.call.mockRestore();
        }
    });

    it("is given the reason `manual` for a /compact and `threshold` for Pi's own, where every fold is committed", async () => {
        const { reasons, recordsReasons } = recordingReasons();
        const { call } = foldingDaemon(true);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [recordsReasons, eidnaraPiExtension],
                contextWindow: 20_000,
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 16_000 },
                },
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            await eventually(() => compactions(harness as TestAgentSession).length > 0);
            await clockPastCompaction(harness);
            const ends = compactionEnds(harness);
            reasons.length = 0;
            await harness.session.prompt(`big ${"x".repeat(20_000)}`);
            expect(await compactWith(harness, undefined)).toBe("Compaction cancelled");
            expect(reasons).toEqual(["threshold", "manual"]);
            expect(ends.map(({ reason, aborted }) => [reason, aborted])).toEqual([
                ["threshold", true],
                ["manual", true],
            ]);
            expect(compactions(harness)).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["ends in a cancel", false],
        ["ends in a cancel in a session whose requests are refused, and asks nothing", true],
    ])("shows no notice where the plugin's own eviction %s", async (_, refused) => {
        const daemon = foldingDaemon();
        const { ui, notices } = recordingUi();
        const asked: string[] = [];
        const select = async (title: string) => void asked.push(title);
        const { reasons, recordsReasons } = recordingReasons();
        // The boundary leaves the branch between the eviction's timer and the plugin's answer.
        const leaving = answering(() => {
            const sessionManager = (harness as TestAgentSession).sessionManager;
            sessionManager.branch(sessionManager.getEntries()[0]?.id as string);
            return undefined;
        });
        try {
            const h = await evictedSession(daemon, { ...ui, select }, [
                recordsReasons,
                leaving.extension,
                eidnaraPiExtension,
            ]);
            if (refused) {
                refuseRequests(daemon.call);
                h.respond([failedAnswer]);
                await h.session.prompt("cut in two: \ud83d");
                // The refusal is told once, and from here a /compact that is cancelled would ask.
                expect(notices.map(([, level]) => level)).toEqual(["warning"]);
                notices.length = 0;
            }
            const before = compactions(h).length;
            const ends = compactionEnds(h);
            reasons.length = 0;
            leaving.armed.now = true;
            await h.session.prompt(`four ${"x".repeat(400)}`);
            await eventually(() => ends.length > 0);
            // Pi names the eviction as it names a typed /compact.
            expect(reasons).toEqual(["manual"]);
            expect(ends.map(({ aborted }) => aborted)).toEqual([true]);
            expect(compactions(h)).toHaveLength(before);
            expect(notices).toEqual([]);
            expect(asked).toEqual([]);
        } finally {
            daemon.call.mockRestore();
        }
    });

    it("asks for no notice about a cancelled /compact where Pi has no interface", async () => {
        const daemon = foldingDaemon(true);
        const { ui, notices } = recordingUi();
        // Pi hands an extension an interface that shows nothing, and says so in `hasUI`.
        let silent: ReturnType<typeof spyOn> | undefined;
        const watching: ExtensionFactory = (pi) => {
            pi.on("session_before_compact", (_event, ctx) => {
                silent ??= spyOn(ctx.ui, "notify").mockImplementation(ui.notify);
            });
        };
        try {
            const h = await evictedSession(daemon, undefined, [watching, eidnaraPiExtension]);
            expect(await compactWith(h, undefined)).toBe("Compaction cancelled");
            expect(await compactWith(h, INSTRUCTIONS)).toBe("Compaction cancelled");
            expect(silent).toBeDefined();
            expect(notices).toEqual([]);
        } finally {
            silent?.mockRestore();
            daemon.call.mockRestore();
        }
    });

    it("waits with the notice for an extension that takes its time over the commit", async () => {
        const daemon = foldingDaemon();
        const { ui, notices } = recordingUi();
        const slow: ExtensionFactory = (pi) => {
            pi.on("session_compact", () => Bun.sleep(30));
        };
        try {
            const h = await evictedSession(daemon, ui, [eidnaraPiExtension, slow]);
            let shownAtEnd: number | undefined;
            h.session.subscribe((event) => {
                if (event.type === "compaction_end") shownAtEnd = notices.length;
            });
            expect(await compactWith(h, INSTRUCTIONS)).toBe("compacted");
            await eventually(() => notices.length > 0);
            expect(shownAtEnd).toBe(0);
            expect(notices).toEqual([UNUSED]);
        } finally {
            daemon.call.mockRestore();
        }
    });

    it.each([
        ["commits the eviction", "its instructions", false, INSTRUCTIONS, "compacted", 1, UNUSED],
        ["cancels", "its instructions", true, INSTRUCTIONS, "Compaction cancelled", 0, UNUSED],
        ["cancels", "the cancel", true, undefined, "Compaction cancelled", 0, CANCELLED_NOTICE],
    ] as const)("%s when the notice about %s fails", async (_, _about, fixed, given, outcome, added, notice) => {
        const daemon = foldingDaemon(fixed);
        const { ui, notices } = recordingUi(true);
        const logged = recordingLog();
        try {
            const h = await evictedSession(daemon, ui);
            const before = compactions(h).length;
            const requests = h.requests.length;
            expect(await compactWith(h, given)).toBe(outcome);
            expect(notices).toEqual([notice]);
            // The log holds the failure once, with the error's own text, and nothing of what the user typed.
            const written = logged.written();
            expect(written.split("notice not shown")).toHaveLength(2);
            // It stands under its session, at info.
            expect(logged.sessionsToldAtInfo("notice not shown")).toStrictEqual([
                h.sessionManager.getSessionId(),
            ]);
            expect(written).toContain("notify failed");
            expect(written).not.toContain(INSTRUCTIONS);
            // Pi compacts by itself, with a model call, when a hook throws.
            expect(compactions(h)).toHaveLength(before + added);
            expect(compactions(h).at(-1)).toMatchObject({ summary: M0, fromHook: true });
            expect(h.requests).toHaveLength(requests);
        } finally {
            logged.restore();
            daemon.call.mockRestore();
        }
    });

    /** Another extension whose handler leaves `field` of Pi's event unreadable. */
    const hiding = (field: keyof SessionBeforeCompactEvent) =>
        answering((event) => {
            Object.defineProperty(event, field, {
                get: () => {
                    throw new Error("not readable");
                },
            });
            return undefined;
        });

    it.each([
        ["reason", expect.any(Number)],
        ["preparation", 0],
    ] as const)("commits the eviction when the %s of Pi's event cannot be read", async (field, tokensBefore) => {
        const daemon = foldingDaemon();
        const { ui, notices } = recordingUi();
        const hidden = hiding(field);
        try {
            const h = await evictedSession(daemon, ui, [hidden.extension, eidnaraPiExtension]);
            const before = compactions(h).length;
            const requests = h.requests.length;
            hidden.armed.now = true;
            expect(await compactWith(h, INSTRUCTIONS)).toBe("compacted");
            // Pi compacts by itself, with a model call, when a hook throws.
            expect(compactions(h)).toHaveLength(before + 1);
            expect(compactions(h).at(-1)).toMatchObject({
                summary: M0,
                fromHook: true,
                tokensBefore,
            });
            expect(h.requests).toHaveLength(requests);
            expect(notices).toEqual([UNUSED]);
        } finally {
            daemon.call.mockRestore();
        }
    });

    const unreadable = hiding("customInstructions");
    const unreadableReason = hiding("reason");
    const unreadableSignal = hiding("signal");
    it.each([
        ["are blank", "  ", [eidnaraPiExtension]],
        ["are no text", { keep: "all" }, [eidnaraPiExtension]],
        ["cannot be read", INSTRUCTIONS, [unreadable.extension, eidnaraPiExtension]],
    ] as const)("commits the eviction, with no notice, when a caller's instructions %s", async (_, given, extensions) => {
        const daemon = foldingDaemon();
        const { ui, notices } = recordingUi();
        try {
            const h = await evictedSession(daemon, ui, [...extensions]);
            const before = compactions(h).length;
            const requests = h.requests.length;
            unreadable.armed.now = true;
            expect(await compactWith(h, given)).toBe("compacted");
            expect(compactions(h)).toHaveLength(before + 1);
            expect(compactions(h).at(-1)).toMatchObject({ summary: M0, fromHook: true });
            expect(h.requests).toHaveLength(requests);
            expect(notices).toEqual([]);
        } finally {
            unreadable.armed.now = false;
            daemon.call.mockRestore();
        }
    });

    it.each([
        ["a caller's instructions are no text", { keep: "all" }, [eidnaraPiExtension]],
        ["a caller's instructions are a number", 0, [eidnaraPiExtension]],
        [
            "a caller's instructions cannot be read",
            INSTRUCTIONS,
            [unreadable.extension, eidnaraPiExtension],
        ],
        [
            "the reason of Pi's event cannot be read",
            undefined,
            [unreadableReason.extension, eidnaraPiExtension],
        ],
        [
            "the signal of Pi's event cannot be read",
            undefined,
            [unreadableSignal.extension, eidnaraPiExtension],
        ],
    ] as const)("cancels, with no notice, when %s", async (_, given, extensions) => {
        const daemon = foldingDaemon(true);
        const { ui, notices } = recordingUi();
        const hidden = [unreadable, unreadableReason, unreadableSignal];
        try {
            const h = await evictedSession(daemon, ui, [...extensions]);
            const requests = h.requests.length;
            for (const { armed } of hidden) armed.now = true;
            expect(await compactWith(h, given)).toBe("Compaction cancelled");
            expect(h.requests).toHaveLength(requests);
            expect(notices).toEqual([]);
        } finally {
            for (const { armed } of hidden) armed.now = false;
            daemon.call.mockRestore();
        }
    });

    it.each([
        ["other", "Theirs"],
        ["the same", M0],
    ])("shows no notice where another extension's compaction with %s text took the eviction's place", async (_, summary) => {
        const daemon = foldingDaemon();
        const { ui, notices } = recordingUi();
        const theirs = answering(({ preparation: { firstKeptEntryId, tokensBefore } }) => ({
            compaction: { summary, firstKeptEntryId, tokensBefore },
        }));
        try {
            const h = await evictedSession(daemon, ui, [eidnaraPiExtension, theirs.extension]);
            theirs.armed.now = true;
            expect(await compactWith(h, INSTRUCTIONS)).toBe("compacted");
            expect(compactions(h).at(-1)).toMatchObject({ summary, details: undefined });
            expect(notices).toEqual([]);
        } finally {
            daemon.call.mockRestore();
        }
    });

    it("offers an eviction again after an interrupted /compact, which shows no notice", async () => {
        const daemon = foldingDaemon();
        const { ui, notices } = recordingUi();
        const interrupting = answering(() => {
            harness?.session.abortCompaction();
            return undefined;
        });
        try {
            const h = await evictedSession(daemon, ui, [
                eidnaraPiExtension,
                interrupting.extension,
            ]);
            const before = compactions(h).length;
            interrupting.armed.now = true;
            expect(await compactWith(h, INSTRUCTIONS)).toBe("Compaction cancelled");
            expect(compactions(h)).toHaveLength(before);
            interrupting.armed.now = false;
            expect(await compactWith(h, undefined)).toBe("compacted");
            expect(compactions(h)).toHaveLength(before + 1);
            expect(compactions(h).at(-1)).toMatchObject({ summary: M0, fromHook: true });
            expect(notices).toEqual([]);
        } finally {
            daemon.call.mockRestore();
        }
    });

    it.each([
        ["with", INSTRUCTIONS],
        ["without", undefined],
    ])("shows no notice for an interrupted /compact %s instructions that Eidnara cancels", async (_, given) => {
        const daemon = foldingDaemon(true);
        const { ui, notices } = recordingUi();
        const interrupting = answering(() => {
            harness?.session.abortCompaction();
            return undefined;
        });
        try {
            const h = await evictedSession(daemon, ui, [
                interrupting.extension,
                eidnaraPiExtension,
            ]);
            interrupting.armed.now = true;
            expect(await compactWith(h, given)).toBe("Compaction cancelled");
            expect(notices).toEqual([]);
        } finally {
            daemon.call.mockRestore();
        }
    });

    it("shows no notice where Pi itself answers /compact, with instructions or without", async () => {
        writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), "{}");
        const call = unfoldedDaemon();
        const { ui, notices } = recordingUi();
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: SETTINGS,
                ui,
            });
            await harness.session.prompt(`one ${"x".repeat(400)}`);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            const requests = harness.requests.length;
            expect(await compactWith(harness, INSTRUCTIONS)).toBe("compacted");
            expect(compactions(harness).at(-1)?.fromHook).not.toBe(true);
            const asked = harness.requests.slice(requests);
            expect(JSON.stringify(asked)).toContain(INSTRUCTIONS);
            await harness.session.prompt(`three ${"x".repeat(400)}`);
            expect(await compactWith(harness, undefined)).toBe("compacted");
            expect(notices).toEqual([]);
        } finally {
            call.mockRestore();
        }
    });
});
