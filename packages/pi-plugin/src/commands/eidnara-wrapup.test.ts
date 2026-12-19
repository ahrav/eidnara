import { describe, expect, it, spyOn } from "bun:test";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import * as logger from "@eidnara/opencode/shared/logger";
import { createFakePi, fakeContext, recordingSelect } from "../__tests__/test-utils";
import { COMPACTION_OFF_COMMAND_UNAVAILABLE } from "./daemon-session-routes";
import { type RegisterCtxWrapupDeps, registerCtxWrapupCommand } from "./eidnara-wrapup";
import type { CtxStatusEntryData } from "./pi-command-utils";

interface RecordedCall {
    method: string;
    body: Record<string, unknown>;
    timeoutMs?: number;
    projectRoot: string;
    signal?: AbortSignal;
}

function wrapupHarness(
    respond: (call: RecordedCall) => unknown,
    deps: Partial<RegisterCtxWrapupDeps> = {},
) {
    const calls: RecordedCall[] = [];
    const moduleClient: RustModeModuleClient = {
        call: async (args) => {
            const call: RecordedCall = {
                method: args.method,
                body: args.body as Record<string, unknown>,
                timeoutMs: (args as { timeoutMs?: number }).timeoutMs,
                projectRoot: args.projectRoot,
                signal: args.signal,
            };
            calls.push(call);
            return respond(call);
        },
    };
    const fake = createFakePi();
    const entries: CtxStatusEntryData[] = [];
    const pi = {
        ...fake.pi,
        appendEntry: (_type: string, data: CtxStatusEntryData) => {
            entries.push(data);
        },
    } as unknown as ExtensionAPI;
    registerCtxWrapupCommand(pi, { moduleClient, ...deps });
    const run = async (args = "", ctx: Record<string, unknown> = {}) => {
        const command = fake.commands.get("eidnara-wrapup") as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        await command.handler(args, {
            ...fakeContext("ses-1", "/tmp/pi"),
            hasUI: false,
            ...ctx,
        });
        return entries;
    };
    return { calls, run };
}

describe("Pi /eidnara-wrapup", () => {
    it("sends session.wrapup with the default keep, a minted command id, the request budget, and the abort signal", async () => {
        const { calls, run } = wrapupHarness(() => ({ result: { disposition: "completed" } }));
        const signal = new AbortController().signal;
        const entries = await run("", { signal });
        expect(calls).toHaveLength(1);
        expect(calls[0]?.method).toBe("session.wrapup");
        expect(calls[0]?.timeoutMs).toBe(MAX_WRAPUP_REQUEST_BUDGET_MS);
        // The forwarded signal lets a cancelled wrapup stop without waiting out its budget.
        expect(calls[0]?.signal).toBe(signal);
        expect(calls[0]?.body).toMatchObject({
            method: "session.wrapup",
            session_id: "ses-1",
            keep: 20,
        });
        expect(String(calls[0]?.body.command_id)).toMatch(/^opencode-wrapup-/);
        expect(calls[0]?.projectRoot).toBe("/tmp/pi");
        expect(entries[0]?.text).toBe("## Eidnara Wrapup\n\nStarting wrapup…");
        expect(entries[1]?.text).toBe("## Eidnara Wrapup\n\nWrapup completed.");
        expect(entries[1]?.level).toBe("info");
    });

    it("parses an explicit messages_to_keep into the keep field", async () => {
        const { calls, run } = wrapupHarness(() => ({
            result: { disposition: "completed", summary: "Compacted 30 messages.", rounds: 2 },
        }));
        const entries = await run(" 7 ");
        expect(calls[0]?.body.keep).toBe(7);
        expect(entries[1]?.text).toBe("## Eidnara Wrapup\n\nCompacted 30 messages. (2 rounds)");
    });

    it("rejects non-positive or non-numeric keep values without calling the daemon", async () => {
        const { calls, run } = wrapupHarness(() => ({}));
        const entries = await run("0");
        expect(calls).toHaveLength(0);
        expect(entries[0]?.text).toContain("## Eidnara Wrapup — Invalid Arguments");
        expect(entries[0]?.text).toContain("messages_to_keep must be a positive integer.");
        expect(entries[0]?.level).toBe("error");
        const badEntries = await run("lots");
        expect(calls).toHaveLength(0);
        expect(badEntries.at(-1)?.text).toContain("Usage: `/eidnara-wrapup [messages_to_keep]`");
    });

    const outcomes: Array<[string, string, CtxStatusEntryData["level"]]> = [
        ["nothing_to_compact", "## Eidnara Wrapup\n\nNothing to compact.", "info"],
        [
            "already_in_progress",
            "## Eidnara Wrapup — Skipped\n\n/eidnara-wrapup is already running for this session.",
            "warning",
        ],
        ["retryable", "## Eidnara Wrapup — Partial\n\n", "warning"],
        [
            "failed",
            "## Eidnara Wrapup — Failed\n\nWrapup failed; try /eidnara-wrapup again.",
            "error",
        ],
    ];
    for (const [disposition, expected, level] of outcomes) {
        it(`maps the ${disposition} disposition`, async () => {
            const { run } = wrapupHarness(() => ({ result: { disposition } }));
            const entries = await run();
            expect(entries[1]?.text).toContain(expected);
            expect(entries[1]?.level).toBe(level);
        });
    }

    it("renders a transport failure as Failed", async () => {
        const { run } = wrapupHarness(() => {
            throw new Error("request budget exhausted");
        });
        const entries = await run();
        expect(entries[1]?.text).toBe("## Eidnara Wrapup — Failed\n\nrequest budget exhausted");
        expect(entries[1]?.level).toBe("error");
    });

    it("refuses in compaction-off mode without calling the daemon", async () => {
        const { calls, run } = wrapupHarness(() => ({}), { compactionOff: true });
        const entries = await run();
        expect(calls).toHaveLength(0);
        expect(entries).toHaveLength(1);
        expect(entries[0]?.text).toBe(COMPACTION_OFF_COMMAND_UNAVAILABLE);
        expect(entries[0]?.level).toBe("warning");
    });
});

describe("Pi /eidnara-wrapup approval", () => {
    const completed = async () => {
        await Bun.sleep(5);
        return { result: { disposition: "completed" } };
    };
    const STARTING = "## Eidnara Wrapup\n\nStarting wrapup…";
    const COMPLETED = "## Eidnara Wrapup\n\nWrapup completed.";

    it("asks in a terminal UI with No first and the cost, and Enter on the default or Escape runs nothing", async () => {
        for (const answer of [(options: string[]) => options[0], () => undefined]) {
            const { calls, run } = wrapupHarness(completed);
            const { select, questions } = recordingSelect(answer);
            const entries = await run("7", { mode: "tui", hasUI: true, ui: { select } });
            expect(questions.map((question) => question.options)).toEqual([["No", "Yes"]]);
            expect(questions[0]?.opts?.blockedKind).toBe("permission");
            expect(questions[0]?.title).toContain("keeps the newest 7 messages raw");
            expect(questions[0]?.title).toContain(
                "Each summarizer call is billed at its model's rate, and the rounds can run for up to 63 minutes.",
            );
            expect(calls).toHaveLength(0);
            expect(entries.map((entry) => entry.text)).toEqual([
                "## Eidnara Wrapup Not Run\n\nThe session's history is unchanged.",
            ]);
        }
    });

    it("awaits session.wrapup once the terminal UI user selects Yes", async () => {
        const { calls, run } = wrapupHarness(completed);
        const { select, questions } = recordingSelect(() => "Yes");
        const entries = await run("", { mode: "tui", hasUI: true, ui: { select } });
        expect(questions).toHaveLength(1);
        expect(calls.map((call) => call.method)).toEqual(["session.wrapup"]);
        expect(entries.map((entry) => entry.text)).toEqual([STARTING, COMPLETED]);
    });

    it("awaits session.wrapup without asking in rpc, json, and print modes", async () => {
        for (const mode of ["rpc", "json", "print"]) {
            const { calls, run } = wrapupHarness(completed);
            const { select, questions } = recordingSelect(() => "No");
            const entries = await run("", { mode, hasUI: mode === "rpc", ui: { select } });
            expect(questions).toHaveLength(0);
            expect(calls.map((call) => call.method)).toEqual(["session.wrapup"]);
            expect(entries.map((entry) => entry.text)).toEqual([STARTING, COMPLETED]);
        }
    });

    it("asks a context without a mode only when its UI carries timeoutStartsOnPresentation", async () => {
        const marked = recordingSelect(() => "No");
        const asked = wrapupHarness(completed);
        await asked.run("", {
            hasUI: true,
            ui: { select: marked.select, timeoutStartsOnPresentation: true },
        });
        expect(marked.questions).toHaveLength(1);
        expect(asked.calls).toHaveLength(0);

        const unmarked = recordingSelect(() => "No");
        const dispatched = wrapupHarness(completed);
        const entries = await dispatched.run("", { hasUI: true, ui: { select: unmarked.select } });
        expect(unmarked.questions).toHaveLength(0);
        expect(dispatched.calls.map((call) => call.method)).toEqual(["session.wrapup"]);
        expect(entries.map((entry) => entry.text)).toEqual([STARTING, COMPLETED]);
    });

    it("drops a Yes that settles after runtime shutdown or a session switch, and logs the drop", async () => {
        const log = spyOn(logger, "sessionLog");
        try {
            let currentSession = "ses-1";
            const cases = [
                ["the runtime is shutting down", (lifetime: AbortController) => lifetime.abort()],
                ["the invoking session is no longer current", () => (currentSession = "ses-2")],
            ] as const;
            for (const [reason, interrupt] of cases) {
                const lifetime = new AbortController();
                const { calls, run } = wrapupHarness(completed, {
                    runtimeClosing: lifetime.signal,
                });
                const { select, questions } = recordingSelect(() => {
                    interrupt(lifetime);
                    return "Yes";
                });
                const entries = await run("", {
                    mode: "tui",
                    hasUI: true,
                    ui: { select },
                    sessionManager: { getSessionId: () => currentSession },
                });
                expect(questions[0]?.opts?.signal).toBe(lifetime.signal);
                expect(calls).toHaveLength(0);
                expect(entries).toHaveLength(0);
                expect(log).toHaveBeenCalledWith(
                    "ses-1",
                    `/eidnara-wrapup: dropped the answer Yes because ${reason}`,
                );
            }
        } finally {
            log.mockRestore();
        }
    });
});
