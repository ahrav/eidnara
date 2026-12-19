import { describe, expect, it } from "bun:test";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import {
    WRAPUP_CANCEL_REQUESTED,
    WRAPUP_CANCELLED,
    WRAPUP_NOTHING_TO_CANCEL,
    WRAPUP_STARTING,
} from "@eidnara/opencode/shared/wrapup-command";
import {
    createFakePi,
    fakeContext,
    selectUi,
    untilAborted,
    waitUntil,
} from "../__tests__/test-utils";
import {
    COMPACTION_OFF_COMMAND_UNAVAILABLE,
    WRAPUP_CONFIRM_TITLE,
    WRAPUP_DECLINED,
} from "./daemon-session-routes";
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
    sessionId = "ses-1",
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
            ...fakeContext(sessionId, "/srv/pi"),
            hasUI: false,
            ...ctx,
        });
        return entries;
    };
    const texts = () => entries.map((entry) => entry.text);
    return { calls, entries, run, texts };
}

describe("Pi /eidnara-wrapup", () => {
    it("sends session.wrapup with the default keep, a minted command id, the request budget, and the abort signal", async () => {
        const { calls, run } = wrapupHarness(() => ({ result: { disposition: "completed" } }));
        const agentRun = new AbortController();
        const entries = await run("", { signal: agentRun.signal });
        expect(calls).toHaveLength(1);
        expect(calls[0]?.method).toBe("session.wrapup");
        expect(calls[0]?.timeoutMs).toBe(MAX_WRAPUP_REQUEST_BUDGET_MS);
        expect(calls[0]?.signal?.aborted).toBe(false);
        agentRun.abort();
        expect(calls[0]?.signal?.aborted).toBe(true);
        expect(calls[0]?.body).toMatchObject({
            method: "session.wrapup",
            session_id: "ses-1",
            keep: 20,
        });
        expect(String(calls[0]?.body.command_id)).toMatch(/^opencode-wrapup-/);
        expect(calls[0]?.projectRoot).toBe("/srv/pi");
        expect(entries[0]?.text).toBe(WRAPUP_STARTING);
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
        expect(badEntries.at(-1)?.text).toContain("`/eidnara-wrapup cancel`");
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

    it("reports an aborted agent run as a failure rather than a cancel", async () => {
        const { calls, run, texts } = wrapupHarness((call) => untilAborted(call.signal));
        const agentRun = new AbortController();
        const pending = run("", { signal: agentRun.signal });
        await waitUntil(() => calls.length === 1);
        agentRun.abort(new Error("agent run aborted"));
        await pending;
        expect(texts().at(-1)).toEndWith("Failed\n\nagent run aborted");
    });

    it("refuses in compaction-off mode without calling the daemon", async () => {
        const { calls, run } = wrapupHarness(() => ({}), { compactionOff: true });
        const entries = await run();
        expect(calls).toHaveLength(0);
        expect(entries).toHaveLength(1);
        expect(entries[0]?.text).toBe(COMPACTION_OFF_COMMAND_UNAVAILABLE);
        expect(entries[0]?.level).toBe("warning");
    });

    it("cancels the session's running wrapup through `/eidnara-wrapup cancel`", async () => {
        const { calls, run, texts } = wrapupHarness(
            (call) => untilAborted(call.signal),
            {},
            "ses-pi-cancel",
        );
        const wrapup = run("", { mode: "rpc" });
        await waitUntil(() => calls.length === 1);
        expect(calls[0]?.signal?.aborted).toBe(false);

        await run(" cancel ", { mode: "rpc" });
        expect(calls[0]?.signal?.aborted).toBe(true);
        await wrapup;
        await run("cancel", { mode: "rpc" });

        expect(calls).toHaveLength(1);
        expect(texts()).toEqual([
            WRAPUP_STARTING,
            WRAPUP_CANCEL_REQUESTED,
            WRAPUP_CANCELLED,
            WRAPUP_NOTHING_TO_CANCEL,
        ]);
    });
});

describe("Pi /eidnara-wrapup in the interactive UI", () => {
    it("asks with No first and the per-attempt cost, and the preselected No or Escape starts nothing", async () => {
        for (const answer of ["initial", "escape"]) {
            const { calls, run, texts } = wrapupHarness(() => ({}));
            const { select, questions } = selectUi(answer);
            await run("7", { mode: "tui", hasUI: true, ui: { select } });
            expect(questions).toHaveLength(1);
            const [question] = questions;
            expect(question?.options).toEqual(["No", "Yes"]);
            expect(question?.opts?.blockedKind).toBe("permission");
            expect(question?.title.split("\n")[0]).toBe(WRAPUP_CONFIRM_TITLE);
            expect(question?.title).toContain("keeps at least the newest 7 messages raw");
            expect(question?.title).toContain(
                "A round can try more than one summarizer model when a fallback is needed, and each model attempt may be charged at that model's rate.",
            );
            expect(question?.title).toContain("63-minute budget");
            expect(question?.title).toContain("Run `/eidnara-wrapup cancel` while it runs");
            expect(calls).toHaveLength(0);
            expect(texts()).toEqual([WRAPUP_DECLINED]);
        }
    });

    it("asks a UI context with no mode, and dispatches without asking in rpc, json, and print modes", async () => {
        const modeless = selectUi("initial");
        const asked = wrapupHarness(() => ({}));
        await asked.run("", { hasUI: true, ui: { select: modeless.select } });
        expect(modeless.questions).toHaveLength(1);
        expect(asked.calls).toHaveLength(0);

        for (const mode of ["rpc", "json", "print"]) {
            const { select, questions } = selectUi("initial");
            const { calls, run } = wrapupHarness(() => ({ result: { disposition: "completed" } }));
            await run("", { mode, hasUI: mode === "rpc", ui: { select } });
            expect(questions).toHaveLength(0);
            expect(calls.map((call) => call.method)).toEqual(["session.wrapup"]);
        }
    });

    it("refuses invalid arguments and compaction-off mode without asking", async () => {
        const cases: Array<[string, Partial<RegisterCtxWrapupDeps>]> = [
            ["0", {}],
            ["lots", {}],
            ["", { compactionOff: true }],
        ];
        for (const [args, deps] of cases) {
            const { calls, run, texts } = wrapupHarness(() => ({}), deps);
            const { select, questions } = selectUi("Yes");
            await run(args, { mode: "tui", hasUI: true, ui: { select } });
            expect(questions).toHaveLength(0);
            expect(calls).toHaveLength(0);
            expect(texts()).toHaveLength(1);
        }
    });

    it("returns at dispatch once approved, so `/eidnara-wrapup cancel` reaches the running wrapup", async () => {
        const { calls, run, texts } = wrapupHarness(
            (call) => untilAborted(call.signal),
            {},
            "ses-pi-tui-cancel",
        );
        const { select } = selectUi("Yes");
        await run("", { mode: "tui", hasUI: true, ui: { select } });
        expect(calls).toHaveLength(1);
        expect(calls[0]?.signal?.aborted).toBe(false);
        expect(texts()).toEqual([WRAPUP_STARTING]);

        await run("cancel", { mode: "tui", hasUI: true, ui: { select } });
        expect(calls[0]?.signal?.aborted).toBe(true);
        await waitUntil(() => texts().length === 3);
        expect(texts()).toEqual([WRAPUP_STARTING, WRAPUP_CANCEL_REQUESTED, WRAPUP_CANCELLED]);
    });

    it("settles a pending question at runtime shutdown with no call and no entry", async () => {
        const lifetime = new AbortController();
        const { calls, run, texts } = wrapupHarness(() => ({}), {
            runtimeClosing: lifetime.signal,
        });
        const { select, questions } = selectUi("hold");
        const pending = run("", { mode: "tui", hasUI: true, ui: { select } });
        await waitUntil(() => questions.length === 1);
        expect(questions[0]?.opts?.signal).toBe(lifetime.signal);
        lifetime.abort();
        await pending;
        expect(calls).toHaveLength(0);
        expect(texts()).toEqual([]);
    });

    it("aborts a running wrapup at runtime shutdown and posts no result to the closing runtime", async () => {
        const lifetime = new AbortController();
        let settled = false;
        const { calls, run, texts } = wrapupHarness(
            (call) =>
                untilAborted(call.signal).finally(() => {
                    settled = true;
                }),
            { runtimeClosing: lifetime.signal },
            "ses-pi-shutdown",
        );
        const { select } = selectUi("Yes");
        await run("", { mode: "tui", hasUI: true, ui: { select } });
        expect(calls[0]?.signal?.aborted).toBe(false);
        lifetime.abort();
        expect(calls[0]?.signal?.aborted).toBe(true);
        await waitUntil(() => settled);
        await Bun.sleep(5);
        expect(texts()).toEqual([WRAPUP_STARTING]);
    });
});
