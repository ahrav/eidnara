import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { visibleWidth } from "@earendil-works/pi-tui";
import { resolveProjectIdentity } from "@eidnara/opencode/features/context/project-identity";
import type { RustSessionStatus } from "@eidnara/opencode/plugin/rpc-handlers";
import { setHarness } from "@eidnara/opencode/shared/harness";
import {
    ANTI_MEMORY_CATEGORY,
    renderAntiMemoryContent,
} from "@eidnara/opencode/shared/kernel-client/anti-memory";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import { NO_KEY } from "@eidnara/opencode/shared/moved-address";
import { refusedModelNotices } from "@eidnara/opencode/shared/summarizer-failure";
import { captureAnswer } from "@eidnara/opencode/testing/capture-answer";
import {
    checkoutTree,
    OWN_PROJECT_SENTENCE,
    sharedFolderSentence,
    youngCheckoutSentence,
} from "@eidnara/opencode/testing/checkout-tree";
import { gitEntryReads } from "@eidnara/opencode/testing/git-entry-reads";
import { fakeContext, fakeKernelResolver } from "../__tests__/test-utils";
import { buildPiStatusDetail, type StatusDialogDeps, showStatusDialog } from "./status-dialog";

// As the extension does when Pi loads it.
setHarness("pi");

const DAEMON_STATUS: RustSessionStatus = {
    usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
    history_segment_count: 4,
    history_segment_tokens: 23,
    pending_drop_count: 2,
    wrapup_active: true,
    tail_hygiene: {
        u: 65_100,
        t: 100_000,
        severity: 0.651,
        evaluable: true,
        generation_invalidated: false,
        baseline_generation: 7,
        computed_at_ms: 123,
    },
};

const fakePi = { getAllTools: () => [] } as never;

function deps(kernelClient = fakeKernelResolver().kernelClient) {
    const projectIdentity = resolveProjectIdentity(process.cwd());
    return { kernelClient, projectIdentity, beginsWithMemories: true };
}

function reservedWindowContext(sessionId: string) {
    return {
        ...fakeContext(sessionId),
        model: { provider: "anthropic", id: "claude", contextWindow: 100_000, maxTokens: 20_000 },
        getContextUsage: () => ({ tokens: 50_000, percent: 50, contextWindow: 100_000 }),
        getSystemPrompt: () => "system prompt",
    };
}

/** A Pi UI whose `custom` renders the dialog once at `width` and records the lines. */
function renderingContext(sessionId: string, width: number, keepOpen = false) {
    const rendered: string[][] = [];
    const warnings: string[] = [];
    let component: { render: (width: number) => string[]; dispose?: () => void } | undefined;
    const ctx = {
        ...fakeContext(sessionId),
        ui: {
            async custom(factory: unknown) {
                const makeComponent = factory as (
                    tui: unknown,
                    theme: {
                        fg: (_name: string, text: string) => string;
                        bold: (text: string) => string;
                    },
                    keybindings: unknown,
                    done: (isShown: boolean) => void,
                ) => { render: (width: number) => string[]; dispose?: () => void };
                component = makeComponent(
                    { requestRender: () => undefined, terminal: { columns: width, rows: 200 } },
                    {
                        fg: (name, text) => {
                            if (name === "warning") warnings.push(text);
                            return text;
                        },
                        bold: (text) => text,
                    },
                    undefined,
                    () => undefined,
                );
                rendered.push(component.render(width));
                // Disposing clears the dialog's refresh interval; a `keepOpen` caller drives `refresh` and disposes itself.
                if (!keepOpen) component.dispose?.();
                return true;
            },
        },
        getSystemPrompt: () => "system prompt",
    };
    const refresh = async () => {
        const open = component as unknown as { refresh: () => Promise<void> };
        await open.refresh();
        rendered.push((component as { render: (width: number) => string[] }).render(width));
    };
    return {
        ctx,
        text: () => rendered.flat().join("\n"),
        rows: () => rendered.flat(),
        warnings: () => warnings.join(" "),
        reset: () => (rendered.length = 0),
        refresh,
        dispose: () => component?.dispose?.(),
    };
}

function daemonSource(initial: RustSessionStatus, read = async () => initial) {
    return { initial, read };
}

describe("Pi status dialog", () => {
    it("displays live usage against the output-reserved safe window without a daemon status", () => {
        const sessionId = "ses-status-reserved-window";
        const detail = buildPiStatusDetail(
            fakePi,
            reservedWindowContext(sessionId) as never,
            deps(),
            sessionId,
            fakeKernelResolver().kernel.snapshot("explicit_search"),
        );
        expect(detail.contextLimit).toBe(80_000);
        expect(detail.usagePercentage).toBe(62.5);
        expect(detail.inputTokens).toBe(50_000);
    });

    it("maps the daemon status onto usage, history_segments, pending drops, hygiene, and history_summarizer and holds storage-only fields neutral", () => {
        const sessionId = "ses-status-daemon";
        const detail = buildPiStatusDetail(
            fakePi,
            reservedWindowContext(sessionId) as never,
            deps(),
            sessionId,
            fakeKernelResolver().kernel.snapshot("explicit_search"),
            DAEMON_STATUS,
        );
        expect(detail.inputTokens).toBe(42_000);
        expect(detail.contextLimit).toBe(100_000);
        expect(detail.usagePercentage).toBe(42);
        expect(detail.history_segmentCount).toBe(4);
        expect(detail.history_segmentTokens).toBe(23);
        expect(detail.pendingOpsCount).toBe(2);
        expect(detail.history_summarizerRunning).toBe(true);
        expect(detail.tailHygiene).toMatchObject({ u: 65_100, t: 100_000, evaluable: true });
        expect(detail.historyBlockTokens).toBe(23);
        // HistorySegments carry the daemon's count; the conversation bucket absorbs the remainder.
        expect(
            detail.systemPromptTokens +
                detail.history_segmentTokens +
                detail.conversationTokens +
                detail.toolDefinitionTokens,
        ).toBe(42_000);
        // The daemon reports none of the storage-backed counters, so they stay at their neutral value.
        expect(detail).toMatchObject({
            lastTransformError: null,
            isSubagent: false,
            factTokens: 0,
            memoryTokens: 0,
            docsTokens: 0,
            profileTokens: 0,
            toolCallTokens: 0,
            newWorkTokens: 0,
            totalInputTokens: 0,
        });
    });

    // Rejects a dialog that keeps the line of its start, and a refresh that drops it.
    it("says which of Eidnara's four tools are off, and nothing where none is", async () => {
        const four = ["eidnara_search", "eidnara_memory", "eidnara_note", "eidnara_reduce"];
        const said =
            "Tools of Eidnara's that are off in this session: eidnara_note, eidnara_reduce. To have one on again, open the session once with `pi --session /s/a.jsonl --tools +eidnara_note`.";
        const two = four.slice(0, 2);
        for (const [first, then] of [
            [two, four],
            [four, two],
        ] as const) {
            const open = renderingContext("ses-status-tools", 78, true);
            let active = first;
            const pi = {
                getAllTools: () => four.map((name) => ({ name })),
                getActiveTools: () => active,
            } as never;
            const { ctx } = open;
            const sessionManager = { ...ctx.sessionManager, getSessionFile: () => "/s/a.jsonl" };
            const says = () => {
                const words = open
                    .rows()
                    .map((row) => row.replace(/^│ | *│$/g, "").trim())
                    .join(" ");
                expect(words).toContain("Pending drops: 2");
                expect(words.includes("Tools of Eidnara's")).toBe(words.includes(said));
                return words.includes(said);
            };
            try {
                const at = { ...ctx, sessionManager } as never;
                await showStatusDialog(pi, at, deps(), daemonSource(DAEMON_STATUS));
                expect(says()).toBe(first === two);
                active = then;
                open.reset();
                await open.refresh();
                expect(says()).toBe(then === two);
            } finally {
                open.dispose();
            }
        }
    });

    it("renders the daemon hygiene ratio and counts", async () => {
        const sessionId = "ses-status-hygiene";
        const { ctx, text } = renderingContext(sessionId, 90);
        await showStatusDialog(fakePi, ctx as never, deps(), daemonSource(DAEMON_STATUS));
        expect(text()).toContain("Hygiene 65.1% · 65,100 / 100,000 tok");
        expect(text()).toContain("Conversation and tool calls*");
        expect(text()).toContain("not counted apart; hygiene excludes reasoning ");
        expect(text()).toContain("Counts: 4 history_segments");
        expect(text()).toContain("Pending drops: 2");
        expect(text()).toContain("HistorySummarizer: running");
        expect(text()).not.toContain("Context:");
    });

    it("says why there are no summaries, with the first model's step, in place of idle", async () => {
        const { ctx, text } = renderingContext("ses-status-failed", 78);
        const history_summarizer = {
            model_failures: [
                { model: "openai/gpt-6", cause: "credential_missing" },
                { model: "anthropic/claude-haiku-4-5", cause: "unavailable" },
            ],
        };
        await showStatusDialog(
            fakePi,
            ctx as never,
            deps(),
            daemonSource({ ...DAEMON_STATUS, wrapup_active: false, history_summarizer }),
        );
        const shown = text().replace(/[\s│]+/g, " ");
        expect(shown).toContain(
            "HistorySummarizer: last try failed The last try to summarize this session failed.",
        );
        expect(shown).toContain("in the environment that Pi starts from");
        expect(shown).toContain("A later one does not step in.");
        // This window cannot scroll, so each other model has a phrase and no step.
        expect(shown).toContain("Also: anthropic/claude-haiku-4-5 does not answer.");
        expect(shown).not.toContain("doctor");
    });

    it("says under an idle summarizer that its last try gave way", async () => {
        const { ctx, text } = renderingContext("ses-status-gave-way", 90);
        const history_summarizer = { gave_way: true };
        const status = { ...DAEMON_STATUS, wrapup_active: false, history_summarizer };
        await showStatusDialog(fakePi, ctx as never, deps(), daemonSource(status));
        expect(text().replace(/[\s│]+/g, " ")).toContain(
            "HistorySummarizer: idle The last try to summarize this session gave way to a newer request",
        );
    });

    it("renders the daemon's AWS credential observation and unknown when it is absent or malformed", async () => {
        for (const [aws_credentials, line] of [
            [undefined, "AWS credentials: unknown"],
            [{ kind: "profile", state: "ready", profile: "canary" }, "AWS credentials: unknown"],
            [
                { kind: "environment", state: "ready", consecutive_failures: 0 },
                "AWS credentials: environment ready",
            ],
        ] as const) {
            const { ctx, text } = renderingContext("ses-status-aws", 90);
            await showStatusDialog(
                fakePi,
                ctx as never,
                deps(),
                daemonSource({ ...DAEMON_STATUS, aws_credentials }),
            );
            expect(text()).toContain(line);
            expect(text()).not.toContain("canary");
        }
    });

    it("says ahead of the first try that neither side has a key for the first model's provider", async () => {
        const status = { ...DAEMON_STATUS, wrapup_active: false, history_summarizer: {} };
        for (const [unserved, words] of [
            [{ anthropic: NO_KEY }, "HistorySummarizer: no summaries Eidnara's daemon has no"],
            [{}, "HistorySummarizer: idle Pending drops"],
        ] as const) {
            const { ctx, text } = renderingContext(`ses-status-untried-${words.length}`, 78);
            const keyless = { ...deps(), unservedAddresses: () => unserved };
            await showStatusDialog(fakePi, ctx as never, keyless, daemonSource(status));
            expect(text().replace(/[\s│]+/g, " ")).toContain(words);
        }
    });

    it("says that the daemon does not call a provider at the user's own address", async () => {
        const { ctx, text } = renderingContext("ses-status-moved", 78);
        const model_failures = [{ model: "openai-codex/gpt-6", cause: "harness_unavailable" }];
        const status = {
            ...DAEMON_STATUS,
            wrapup_active: false,
            history_summarizer: { model_failures },
        };
        const unservedAddresses = () => ({ openai: "https://gateway.example" });
        const moved = { ...deps(), unservedAddresses };
        await showStatusDialog(fakePi, ctx as never, moved, daemonSource(status));
        const shown = text().replace(/[\s│]+/g, " ");
        expect(shown).toContain("Your configuration sends the calls to openai to gateway.example");
        expect(shown).not.toContain("verified copy");
    });

    it("names the daemon's own start for a gateway of Bedrock's where the user has named the daemon", async () => {
        const model_failures = [{ model: "amazon-bedrock/m", cause: "harness_unavailable" }];
        const status = {
            ...DAEMON_STATUS,
            wrapup_active: false,
            history_summarizer: { model_failures },
        };
        const unservedAddresses = () => ({ "amazon-bedrock": "https://gateway.example" });
        for (const isNamedDaemon of [false, true]) {
            const { ctx, text } = renderingContext(`ses-status-named-${isNamedDaemon}`, 78);
            const moved = { ...deps(), unservedAddresses, isNamedDaemon };
            await showStatusDialog(fakePi, ctx as never, moved, daemonSource(status));
            const shown = text().replace(/[\s│]+/g, " ");
            expect(shown.includes("eidnara daemon stop")).toBe(!isNamedDaemon);
            expect(shown.includes("connection_file names again")).toBe(isNamedDaemon);
        }
    });

    it("says running for a summary that the daemon makes behind a turn", async () => {
        const { ctx, text } = renderingContext("ses-status-behind", 90);
        const status = {
            ...DAEMON_STATUS,
            wrapup_active: false,
            history_summarizer: { recent_firings: [{ fired_at_ms: Date.now() - 1_000 }] },
        };
        await showStatusDialog(fakePi, ctx as never, deps(), daemonSource(status));
        expect(text()).toContain("HistorySummarizer: running");
    });

    it("leaves open whether a summary runs when a read fails, whatever the last answer said", async () => {
        const model_failures = [{ model: "openai/gpt-6", cause: "refused" }];
        const failed = { wrapup_active: false, history_summarizer: { model_failures } };
        for (const [last, said] of [
            [DAEMON_STATUS, "running"],
            [{ ...DAEMON_STATUS, ...failed }, "last try failed"],
        ] as const) {
            const { ctx, text, reset, refresh, dispose } = renderingContext("ses-open", 90, true);
            const refuse = () => Promise.reject(new Error("socket closed"));
            try {
                await showStatusDialog(fakePi, ctx as never, deps(), daemonSource(last, refuse));
                expect(text()).toContain(`HistorySummarizer: ${said}`);
                reset();
                await refresh();
                expect(text()).toContain("HistorySummarizer: unknown");
                expect(text()).toContain("Counts: 4 history_segments");
            } finally {
                dispose();
            }
        }
    });

    it("renders each configured model that Pi does not have, whole at any width", async () => {
        const refused_models = {
            models: [{ named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" }],
            summarizer_stopped: true,
        };
        const { ctx, rows } = renderingContext("ses-status-refused-models", 60);
        await showStatusDialog(
            fakePi,
            ctx as never,
            deps(),
            daemonSource({
                ...DAEMON_STATUS,
                wrapup_active: false,
                history_summarizer: {
                    model_failures: [{ model: "openai/gpt-6", cause: "refused" }],
                },
                refused_models,
            }),
        );
        const words = rows()
            .map((row) => row.replace(/^│ | *│$/g, "").trim())
            .join(" ");
        const [notice] = refusedModelNotices({
            models: refused_models.models,
            summarizerStopped: true,
        });
        expect(words).toContain(notice?.text ?? "no notice");
        expect(words).toContain("HistorySummarizer: last try failed");
        expect(words).not.toContain("The last try to summarize");

        const plain = renderingContext("ses-status-no-refused-models", 60);
        await showStatusDialog(fakePi, plain.ctx as never, deps(), daemonSource(DAEMON_STATUS));
        expect(plain.text()).not.toContain("Pi has no model");
    });

    it("re-reads the daemon status on each refresh and keeps the counts of the last answer when a read fails", async () => {
        const sessionId = "ses-status-refresh";
        const settled: RustSessionStatus = {
            ...DAEMON_STATUS,
            history_segment_count: 5,
            pending_drop_count: 0,
            wrapup_active: false,
        };
        const answers: Array<() => Promise<RustSessionStatus>> = [
            async () => settled,
            async () => {
                throw new Error("socket closed");
            },
        ];
        const { ctx, text, reset, refresh, dispose } = renderingContext(sessionId, 90, true);
        try {
            await showStatusDialog(
                fakePi,
                ctx as never,
                deps(),
                daemonSource(DAEMON_STATUS, () => (answers.shift() ?? (async () => settled))()),
            );
            expect(text()).toContain("HistorySummarizer: running");

            reset();
            await refresh();
            expect(text()).toContain("Counts: 5 history_segments");
            expect(text()).toContain("Pending drops: 0");
            expect(text()).toContain("HistorySummarizer: idle");

            reset();
            await refresh();
            expect(text()).toContain("Counts: 5 history_segments");
            expect(text()).toContain("HistorySummarizer: unknown");
        } finally {
            dispose();
        }
    });

    it("says that the plugin reads memory as off, also where the daemon says that capture is off", async () => {
        const memoryOff = "Memory is off, by /repo/.eidnara/eidnara.jsonc.";
        let settings: Partial<StatusDialogDeps> = { memoryOff };
        const { ctx, text, reset, refresh, dispose } = renderingContext("ses-off", 120, true);
        let isGone = true;
        const daemon = daemonSource({ ...DAEMON_STATUS, capture: "off" }, async () => {
            if (isGone) throw new Error("the daemon is gone");
            // The root changes back while the daemon answers. The settings were asked for ahead of the reads, so
            // this refresh tells of one project, and the next one of the other.
            settings = { memoryOff };
            return { ...DAEMON_STATUS, capture: "on" };
        });
        const projectSettings = () => settings;
        const opened = { ...deps(), ...settings, projectSettings };
        await showStatusDialog(fakePi, ctx as never, opened, daemon);
        try {
            expect(text()).toContain(memoryOff);
            expect(text()).toContain("Automatic capture is off");
            // The plugin knows it from its own load, so a read of the daemon that fails takes nothing away.
            reset();
            await refresh();
            expect(text()).toContain("HistorySummarizer: unknown");
            expect(text()).toContain(memoryOff);
            // The project's root changed under the open dialog, to one whose memory is on.
            settings = {
                offersCapture: true,
                memoryNotice: "No model reads yet.",
                memoryOff: undefined,
            };
            isGone = false;
            reset();
            await refresh();
            expect(text()).toContain("Capture is on");
            expect(text()).toContain("No model reads yet.");
            expect(text()).not.toContain("Memory is off");
        } finally {
            dispose();
        }
    });

    // Rejects both sentences, and neither.
    it("says that the plugin reads memory as off unless it says the project's no in its place, which goes by the last answer", async () => {
        const memoryOff = "Memory is off, by /repo/.eidnara/eidnara.jsonc.";
        const projectCaptureOff = "Memory is off for this project.";
        const { ctx, text, reset, refresh, dispose } = renderingContext("ses-no", 120, true);
        const answers: (() => typeof DAEMON_STATUS)[] = [
            () => {
                throw new Error("the daemon is gone");
            },
            // An answer without `capture`, as for a session whose keys the daemon does not have.
            () => DAEMON_STATUS,
        ];
        const daemon = daemonSource({ ...DAEMON_STATUS, capture: "off" }, async () => {
            const next = answers.shift();
            if (next === undefined) throw new Error("no further read");
            return next();
        });
        const opened = { ...deps(), memoryOff, projectCaptureOff };
        await showStatusDialog(fakePi, ctx as never, opened, daemon);
        const said = () => [text().includes(projectCaptureOff), text().includes(memoryOff)];
        try {
            expect(said()).toEqual([true, false]);
            reset();
            await refresh();
            expect(said()).toEqual([true, false]);
            reset();
            await refresh();
            expect(said()).toEqual([false, true]);
        } finally {
            dispose();
        }
    });

    it("renders the memory notice its project settings carry, whole at any width, and none without one", async () => {
        const notice = MEMORY_EXTRACTION_WAITS_NOTICE;
        for (const width of [60, 80, 120]) {
            for (const memoryNotice of [notice, undefined]) {
                const { ctx, rows } = renderingContext(`ses-status-memory-notice-${width}`, width);
                await showStatusDialog(
                    fakePi,
                    ctx as never,
                    { ...deps(), memoryNotice },
                    daemonSource(DAEMON_STATUS),
                );
                const text = rows()
                    .map((row) => row.replace(/^│ | *│$/g, ""))
                    .join(" ");
                expect(text.includes(notice)).toBe(memoryNotice !== undefined);
                expect(text).toContain("AWS credentials:");
            }
        }
    });

    it("renders why the session's requests are refused, ahead of the memory notice", async () => {
        for (const memoryNotice of [MEMORY_EXTRACTION_WAITS_NOTICE, undefined]) {
            const { ctx, rows } = renderingContext("ses-status-refused", 80);
            const standingNotice = "The requests of this session are refused.";
            await showStatusDialog(
                fakePi,
                ctx as never,
                { ...deps(), memoryNotice, standingNotice },
                daemonSource(DAEMON_STATUS),
            );
            const text = rows()
                .map((row) => row.replace(/^│ | *│$/g, ""))
                .join(" ");
            expect(text).toContain([standingNotice, memoryNotice].filter(Boolean).join(" "));
        }
    });

    it("renders which settings file is not read as rows under the memory notice, and without one", async () => {
        const file = "/r/api/.eidnara/eidnara.jsonc";
        const unreadFileNotice = `${file} is not read: a Pi session takes a project's settings from /r/.eidnara/eidnara.jsonc. Put the setting there.`;
        for (const memoryNotice of [MEMORY_EXTRACTION_WAITS_NOTICE, undefined]) {
            const { ctx, rows, warnings } = renderingContext("ses-status-unread-file", 60);
            await showStatusDialog(
                fakePi,
                ctx as never,
                { ...deps(), memoryNotice, unreadFileNotice },
                daemonSource(DAEMON_STATUS),
            );
            const lines = rows().map((row) => row.replace(/^│ | *│$/g, ""));
            expect(lines.some((line) => line.startsWith(`${file} is not read`))).toBe(true);
            expect(lines.join(" ")).toContain(
                memoryNotice ? `${memoryNotice} ${unreadFileNotice}` : unreadFileNotice,
            );
            expect(warnings()).toEndWith(unreadFileNotice);
        }
    });

    it("renders how many messages wait for a model", async () => {
        const { ctx, rows } = renderingContext("ses-status-waiting-messages", 120);
        const waiting_messages = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        await showStatusDialog(
            fakePi,
            ctx as never,
            deps(),
            daemonSource({ ...DAEMON_STATUS, waiting_messages }),
        );
        const text = rows()
            .map((row) => row.replace(/^│ | *│$/g, ""))
            .join(" ");
        expect(text).toContain("2 messages wait to be read for memory, the oldest since");
        expect(text).toContain(
            " One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.",
        );
    });

    it("tells a session with a name what waits under none", async () => {
        const { ctx, rows } = renderingContext("ses-status-under-no-name", 120);
        const waiting_under_no_name = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const source = daemonSource({ ...DAEMON_STATUS, waiting_under_no_name });
        await showStatusDialog(fakePi, ctx as never, deps(), source);
        const text = rows().map((row) => row.replace(/^│ | *│$/g, ""));
        expect(text.join(" ")).toContain("2 messages from sessions here with no name set (");
    });

    it("says what the calls of Eidnara's daemon took, and nothing where the daemon counts none", async () => {
        const tokens = { input: 5_000, output: 900, cache_read: 0, cache_write: 0 };
        const row = { kind: "summary", calls: 3, refused: 1, ...tokens };
        const word = "Reviews under the recorded approval are not counted.";
        for (const [model_usage, isExcluded] of [
            [undefined, false],
            [undefined, true],
            [{ since_ms: 1, session: [row] }, true],
        ] as const) {
            const name = `ses-status-usage-${!!model_usage}-${isExcluded}`;
            const { ctx, rows } = renderingContext(name, 120);
            const excluded = isExcluded ? { recorded_review_usage_excluded: true } : {};
            const status = { ...DAEMON_STATUS, model_usage, ...excluded };
            await showStatusDialog(fakePi, ctx as never, deps(), daemonSource(status));
            const text = rows().join("\n");
            const isCounted = model_usage !== undefined;
            expect(text.includes("Model calls of Eidnara since its daemon started, ")).toBe(
                isCounted,
            );
            expect(text.includes(" Summaries of this session: 3 calls, 5,000 tokens ")).toBe(
                isCounted,
            );
            expect(text.includes(" Answers among them that Eidnara could not use: 1.")).toBe(
                isCounted,
            );
            expect(text.split(word)).toHaveLength(isExcluded ? 2 : 1);
        }
    });

    it("says that capture is on, and not where this process hands in nothing", async () => {
        for (const [capture, says] of [
            ["on", "Capture is on: "],
            ["unanswered", "cannot tell now whether capture is on"],
            [
                "refused",
                "Capture is refused for this session: Eidnara took what was said in it earlier for another folder, or under another name than the one it has now, or under none. So its messages are not queued for new memory. To save memory here, fork this session.",
            ],
        ] as const)
            for (const offersCapture of [true, false]) {
                const name = `ses-status-capture-${offersCapture}-${capture}`;
                const { ctx, rows } = renderingContext(name, 120);
                await showStatusDialog(
                    fakePi,
                    ctx as never,
                    { ...deps(), offersCapture },
                    daemonSource({ ...DAEMON_STATUS, ...captureAnswer(capture) }),
                );
                const text = rows().join(" ");
                // A status that failed says nothing of capture either.
                expect(text).toContain(`${DAEMON_STATUS.history_segment_count} history_segments`);
                expect(text.replace(/[\s│]+/g, " ").includes(says)).toBe(offersCapture);
                expect(text).not.toContain("Automatic capture is off");
            }
    });

    it("keeps every row within the render width, including widths under 24 columns", async () => {
        for (const width of [16, 24, 90]) {
            const sessionId = `ses-status-width-${width}`;
            const { ctx, rows } = renderingContext(sessionId, width);
            await showStatusDialog(
                fakePi,
                { ...ctx, getSystemPrompt: () => "system prompt" } as never,
                deps(),
                daemonSource(DAEMON_STATUS),
            );
            const widths = rows().map((row) => visibleWidth(row));
            expect(widths.length).toBeGreaterThan(2);
            expect(Math.max(...widths)).toBe(width);
            expect(Math.min(...widths)).toBe(width);
        }
    });

    it("renders the window derivation only when its usable limit is the summary denominator", () => {
        const sessionId = "ses-status-derivation";
        const ctx = reservedWindowContext(sessionId) as never;
        const memory = fakeKernelResolver().kernel.snapshot("explicit_search");

        // Pi alone: the summary divides by the derived usable window, so the derivation agrees.
        const live = buildPiStatusDetail(fakePi, ctx, deps(), sessionId, memory);
        expect(live.contextLimit).toBe(80_000);
        expect(live.windowGeometry?.usableSoft).toBe(80_000);

        // A daemon limit equal to the derived usable window keeps the derivation.
        const agreeing = buildPiStatusDetail(fakePi, ctx, deps(), sessionId, memory, {
            ...DAEMON_STATUS,
            usage: { current_total_input_tokens: 42_000, context_limit_tokens: 80_000 },
        });
        expect(agreeing.contextLimit).toBe(80_000);
        expect(agreeing.windowGeometry?.usableSoft).toBe(80_000);

        // A daemon limit that differs (100,000 vs 80,000) would show a second percentage, so the
        // derivation line is suppressed rather than rendered against the wrong denominator.
        const differing = buildPiStatusDetail(
            fakePi,
            ctx,
            deps(),
            sessionId,
            memory,
            DAEMON_STATUS,
        );
        expect(differing.contextLimit).toBe(100_000);
        expect(differing.usagePercentage).toBe(42);
        expect(differing.windowGeometry).toBeUndefined();
    });

    it("suppresses the window line in the rendered dialog when the daemon limit differs", async () => {
        const sessionId = "ses-status-window-suppressed";
        const { ctx, text, reset } = renderingContext(sessionId, 90);
        const withModel = {
            ...ctx,
            model: {
                provider: "anthropic",
                id: "claude",
                contextWindow: 100_000,
                maxTokens: 20_000,
            },
            getContextUsage: () => ({ tokens: 50_000, percent: 50, contextWindow: 100_000 }),
        };

        await showStatusDialog(fakePi, withModel as never, deps(), daemonSource(DAEMON_STATUS));
        expect(text()).toContain("42.0%");
        expect(text()).not.toContain("Window ");

        reset();
        await showStatusDialog(
            fakePi,
            withModel as never,
            deps(),
            daemonSource({
                ...DAEMON_STATUS,
                usage: { current_total_input_tokens: 42_000, context_limit_tokens: 80_000 },
            }),
        );
        expect(text()).toContain("52.5%");
        expect(text()).toContain("Window ");
        expect(text()).not.toContain("42.0%");
    });

    it("says in one line that the model has no window here, with what it states, and only under 16,000 tokens", async () => {
        const line =
            "Context: no window for this model (12,000 tokens stated; Eidnara reads one from 16,000 on)";
        for (const [contextWindow, times] of [
            [12_000, 1],
            [15_999, 1],
            [16_000, 0],
            [0, 0],
            [undefined, 0],
        ] as const) {
            // The line is longer than this dialog, and wraps.
            const { ctx, rows } = renderingContext("ses-status-no-window", 60);
            const model = { provider: "local", id: "small", contextWindow };
            await showStatusDialog(
                fakePi,
                { ...ctx, model } as never,
                deps(),
                // Pi's own count of the usage names 100,000, as behind a virtual model's last answer.
                daemonSource({ ...DAEMON_STATUS, usage: { current_total_input_tokens: 42_000 } }),
            );
            const text = rows()
                .map((row) => row.replace(/^│ | *│$/g, ""))
                .join(" ");
            expect([contextWindow, text.split("no window for this model").length - 1]).toEqual([
                contextWindow,
                times,
            ]);
            if (contextWindow === 12_000) expect(text).toContain(line);
            if (contextWindow === 15_999) expect(text).toContain("(15,999 tokens stated;");
            expect(text).toContain(times > 0 ? "42K / ? tokens" : "42K / 100K tokens");
            expect(text.includes("Window ")).toBe(times === 0);
        }
    });

    it("labels the history block's budget as history compression on its own row", async () => {
        // A 100,000-token limit and a 0.15 history share give 13,500 tokens at 90% and 9,750 at 65%.
        for (const [executeThresholdPercentage, row] of [
            [90, /^│ History compression budget ~13\.5K tok \(50% used\) +│$/],
            [65, /^│ History compression budget ~9\.8K tok \(69% used\) +│$/],
        ] as const) {
            const { ctx, rows } = renderingContext("ses-status-compression-budget", 78);
            await showStatusDialog(
                fakePi,
                ctx as never,
                { ...deps(), executeThresholdPercentage, historyBudgetPercentage: 0.15 },
                daemonSource({ ...DAEMON_STATUS, history_segment_tokens: 6_750 }),
            );
            const budgetRows = rows().filter((line) => line.includes("budget ~"));
            expect(budgetRows).toHaveLength(1);
            expect(budgetRows[0]).toMatch(row);
            expect(rows().some((line) => line.includes("Budget ~"))).toBe(false);
        }
    });

    it("omits the history compression budget row when no context limit is known", async () => {
        const { ctx, rows, text } = renderingContext("ses-status-no-compression-budget", 78);
        await showStatusDialog(
            fakePi,
            { ...ctx, getContextUsage: () => undefined } as never,
            deps(),
        );
        expect(text()).toContain("0 / ? tokens");
        expect(rows().some((line) => line.includes("History block ~0 tok"))).toBe(true);
        expect(rows().some((line) => line.includes("History compression budget"))).toBe(false);
    });

    it("scales estimated buckets so the legend never exceeds the reported input total", () => {
        const sessionId = "ses-status-bucket-overflow";
        // A long system prompt estimates to far more than the 100 reported input tokens.
        const ctx = {
            ...reservedWindowContext(sessionId),
            getContextUsage: () => ({ tokens: 100, percent: 0.1, contextWindow: 100_000 }),
            getSystemPrompt: () => "system prompt ".repeat(2_000),
        } as never;
        const detail = buildPiStatusDetail(
            fakePi,
            ctx,
            deps(),
            sessionId,
            fakeKernelResolver().kernel.snapshot("explicit_search"),
            { ...DAEMON_STATUS, usage: {}, history_segment_tokens: 50 },
        );
        expect(detail.inputTokens).toBe(100);
        expect(detail.systemPromptTokens).toBeGreaterThan(0);
        expect(detail.history_segmentTokens).toBeGreaterThan(0);
        expect(detail.conversationTokens).toBeGreaterThanOrEqual(0);
        expect(
            detail.systemPromptTokens +
                detail.history_segmentTokens +
                detail.conversationTokens +
                detail.toolDefinitionTokens,
        ).toBe(100);
    });

    it("reports empty buckets when no input tokens are known", () => {
        const sessionId = "ses-status-no-input";
        const detail = buildPiStatusDetail(
            fakePi,
            { ...fakeContext(sessionId), getSystemPrompt: () => "system prompt" } as never,
            deps(),
            sessionId,
            fakeKernelResolver().kernel.snapshot("explicit_search"),
        );
        expect(detail.inputTokens).toBe(0);
        expect(detail.systemPromptTokens).toBe(0);
        expect(detail.history_segmentTokens).toBe(0);
        expect(detail.conversationTokens).toBe(0);
        expect(detail.toolDefinitionTokens).toBe(0);
    });

    it("reports the kernel state and row count instead of claim-lane counts", async () => {
        const sessionId = "ses-status-kernel";
        const fake = fakeKernelResolver();
        fake.kernel.seedDecision({
            object_id: `mem_${"1".repeat(32)}`,
            decision_kind: "NAMING",
            summary: "One memory.",
            labeled: false,
        });
        const { ctx, text, reset } = renderingContext(sessionId, 90);

        await showStatusDialog(fakePi, ctx as never, deps(fake.kernelClient));
        expect(text()).toMatch(/· memories 1 {2,}/);
        expect(fake.transport.calls[0]?.body).toMatchObject({
            surface: "explicit_search",
            gated: true,
        });

        fake.kernel.seedDecision({
            object_id: `mem_${"4".repeat(32)}`,
            decision_kind: "NAMING",
            summary: "One out of a list.",
            labeled: true,
        });
        reset();
        await showStatusDialog(fakePi, ctx as never, deps(fake.kernelClient));
        expect(text()).toContain("· memories 2, 1+ by search alone ");
        reset();
        const off = { ...deps(fake.kernelClient), beginsWithMemories: false };
        await showStatusDialog(fakePi, ctx as never, off);
        expect(text()).toContain("· memories 2 by search alone ");

        fake.transport.fileExists = false;
        reset();
        await showStatusDialog(fakePi, ctx as never, deps(fake.kernelClient));
        expect(text()).toContain("· memories unavailable:daemon_absent ");
    });

    it("counts the memories explicit search serves while the freshness gate withholds the read", async () => {
        const sessionId = "ses-status-canonical";
        for (const state of [
            { kind: "stale", lag_positions: 4, oldest_unconsumed_age_ms: 61_000 },
            { kind: "unavailable", reason: "no_required_consumer" },
        ] as const) {
            const fake = fakeKernelResolver();
            fake.kernel.seedDecision({
                object_id: `mem_${"3".repeat(32)}`,
                decision_kind: "NAMING",
                summary: "One memory.",
                labeled: false,
            });
            fake.kernel.gatedSurfaceStates.set("explicit_search", state);
            const { ctx, text } = renderingContext(sessionId, 110);

            await showStatusDialog(fakePi, ctx as never, deps(fake.kernelClient));
            const label = state.kind === "stale" ? "stale" : "unavailable:no_required_consumer";
            expect(text()).toContain(`· memories 1 (${label})`);
            expect(
                fake.transport.calls.map((call) => (call.body as { gated: boolean }).gated),
            ).toEqual([true, false]);
        }
    });

    it("shows the whole line of the counts at the width that Pi gives the dialog", async () => {
        const fake = fakeKernelResolver();
        for (const n of [1, 2, 3, 4])
            fake.kernel.seedDecision({
                object_id: `mem_${String(n).repeat(32)}`,
                decision_kind: "NAMING",
                summary: `Memory ${n}.`,
                labeled: n === 4,
            });
        const state = { kind: "unavailable", reason: "no_required_consumer" } as const;
        fake.kernel.gatedSurfaceStates.set("explicit_search", state);
        const { ctx, text } = renderingContext("ses-status-narrow", 78);

        await showStatusDialog(fakePi, ctx as never, deps(fake.kernelClient));
        const shown = text().replace(/[│\s]+/g, " ");
        expect(shown).toContain(
            "· memories 4, 1+ by search alone (unavailable:no_required_consumer) ",
        );
    });

    it("forwards the command's abort signal to the memory read", async () => {
        const sessionId = "ses-status-signal";
        const fake = fakeKernelResolver();
        const signal = new AbortController().signal;
        const { ctx } = renderingContext(sessionId, 90);

        await showStatusDialog(fakePi, { ...ctx, signal } as never, deps(fake.kernelClient));

        expect(fake.transport.calls).toHaveLength(1);
        expect(fake.transport.calls[0]?.signal).toBe(signal);
    });

    it("marks a truncated read's memory count as a lower bound", async () => {
        const sessionId = "ses-status-truncated";
        const fake = fakeKernelResolver();
        fake.kernel.seedDecision({
            object_id: `mem_${"2".repeat(32)}`,
            decision_kind: "NAMING",
            summary: "One memory.",
        });
        fake.kernel.readTruncated = true;
        const { ctx, text } = renderingContext(sessionId, 90);
        await showStatusDialog(fakePi, ctx as never, deps(fake.kernelClient));
        expect(text()).toContain("· memories 1+ ");
    });

    it("an expired anti-memory stays out of the memory count", () => {
        const sessionId = "ses-status-expired-anti";
        const fake = fakeKernelResolver();
        fake.kernel.seedDecision({
            object_id: `mem_${"a".repeat(32)}`,
            decision_kind: "PROJECT_RULES",
            summary: "Always use Bun for builds",
        });
        for (const [idChar, expiresAt] of [
            ["b", 1],
            ["c", Date.now() + 60_000],
        ] as const) {
            fake.kernel.seedDecision({
                object_id: `mem_${idChar.repeat(32)}`,
                decision_kind: ANTI_MEMORY_CATEGORY,
                summary: renderAntiMemoryContent({
                    trigger: "asked to bypass the daemon",
                    rejectedStrategy: "write straight to the store",
                    rejectionReason: "the daemon owns commit ordering",
                    expiresAt,
                }),
            });
        }

        const detail = buildPiStatusDetail(
            fakePi,
            { ...fakeContext(sessionId), getSystemPrompt: () => "system prompt" } as never,
            deps(fake.kernelClient),
            sessionId,
            fake.kernel.snapshot("explicit_search"),
        );
        expect(detail.memoryCount).toBe(2);
    });

    it("counts by one present: two anti-memories of one expiry leave the count together", () => {
        const fake = fakeKernelResolver();
        const expiresAt = Date.now() + 60_000;
        const words = { trigger: "asked", rejectedStrategy: "write", rejectionReason: "no" };
        for (const idChar of ["b", "c"]) {
            fake.kernel.seedDecision({
                object_id: `mem_${idChar.repeat(32)}`,
                decision_kind: ANTI_MEMORY_CATEGORY,
                summary: renderAntiMemoryContent({ ...words, expiresAt }),
            });
        }
        const memory = fake.kernel.snapshot("explicit_search");
        const ctx = fakeContext("ses-status-one-present") as never;
        const clock = spyOn(Date, "now");
        const counts: number[] = [];
        try {
            for (let before = 0; before < 40; before++) {
                let calls = 0;
                clock.mockImplementation(() => (calls++ < before ? expiresAt - 1 : expiresAt));
                const read = deps(fake.kernelClient);
                counts.push(buildPiStatusDetail(fakePi, ctx, read, "ses", memory).memoryCount);
            }
        } finally {
            clock.mockRestore();
        }
        expect([...new Set(counts)].sort()).toEqual([0, 2]);
    });

    describe("the project of the count", () => {
        let tree: ReturnType<typeof checkoutTree>;
        beforeEach(() => {
            tree = checkoutTree();
        });
        afterEach(() => tree.remove());

        /**
         * The rows of a dialog of `width`, without its border, for a session in `cwd`; each fits the dialog. `reads` takes
         * the root of each read of the memories.
         */
        async function rowsAt(
            cwd: string,
            width: number,
            projectIdentity = "git:one",
            reads: string[] = [],
            fake = fakeKernelResolver(),
        ) {
            const { ctx, rows } = renderingContext("ses-status-project", width);
            const { kernelClient } = fake;
            const recording = deps((scope) => {
                reads.push(scope.projectRoot);
                return kernelClient(scope);
            });
            const read = { ...recording, projectIdentity };
            await showStatusDialog(fakePi, { ...ctx, cwd } as never, read);
            for (const row of rows()) expect(visibleWidth(row)).toBe(width);
            return rows().map((row) => row.replace(/^│ |\s*│$/g, ""));
        }

        it("the status names the root the count is read under, and says in a folder below it that it is shared", async () => {
            for (const cwd of [tree.first, tree.below]) {
                const reads: string[] = [];
                const rows = await rowsAt(cwd, 200, undefined, reads);
                expect(reads).toEqual([tree.first]);
                const count = rows.findIndex((row) => row.startsWith("Counts: "));
                expect(rows[count + 1]).toBe(`Memory of ${tree.first}`);
                const shared = rows.indexOf(sharedFolderSentence(tree.first));
                expect(shared).toBe(cwd === tree.first ? -1 : count + 2);
                expect(rows.join("\n")).not.toContain("a project of its own");
            }
            const linked = await rowsAt(tree.belowLinked, 200);
            const root = linked.indexOf(`Memory of ${tree.linked}`);
            expect(linked.slice(root + 1, root + 3)).toEqual([
                sharedFolderSentence(tree.linked),
                OWN_PROJECT_SENTENCE,
            ]);
        });

        it("says under the root when a young checkout was made, by its memories that can enter the block alone", async () => {
            const fake = fakeKernelResolver();
            const row = {
                object_id: `mem_${"a".repeat(32)}`,
                decision_kind: "PROJECT_RULES",
                summary: "Always use Bun for builds",
                labeled: false,
            };
            const files = { ...row, domain_id: "named-files" };
            fake.kernel.seedDecision({ ...files, object_id: `mem_${"f".repeat(32)}` });
            const uncounted = await rowsAt(tree.first, 78, undefined, undefined, fake);
            expect(uncounted).toContain("Counts: 0 history_segments · memories 0");
            expect(uncounted.join(" ")).not.toContain("This checkout was made");
            for (const [outside, count] of [
                [{ labeled: true }, "1 by search alone"],
                [{ disposition: "stale" }, "1 (1 marked stale)"],
            ] as const) {
                fake.kernel.seedDecision({ ...row, ...outside });
                const rows = await rowsAt(tree.first, 78, undefined, undefined, fake);
                expect(rows).toContain(`Counts: 0 history_segments · memories ${count}`);
                expect(rows.join(" ")).not.toContain("This checkout was made");
            }
            fake.kernel.seedDecision(row);
            const today = youngCheckoutSentence("today");
            for (const [root, said] of [
                [tree.first, today],
                [tree.linked, `${OWN_PROJECT_SENTENCE} ${today}`],
                [tree.plain, ""],
            ] as const) {
                const rows = await rowsAt(root, 78, undefined, undefined, fake);
                const at = rows.findIndex((row) => row.startsWith("Memory of "));
                expect(rows[at - 1]).toBe("Counts: 0 history_segments · memories 1");
                const next = rows.findIndex((row) => row.startsWith("HistorySummarizer: "));
                expect(rows.slice(at + 1, next).join(" ")).toBe(said);
                const open = () => rowsAt(root, 78, undefined, undefined, fake);
                expect(await gitEntryReads(spyOn, root, open)).toBe(1);
            }
        });

        it("wraps the sentence on a project of its own at the width of the overlay, and cuts none of it", async () => {
            const rows = await rowsAt(tree.linked, 78);
            const root = rows.findIndex((row) => row.startsWith("Memory of "));
            const next = rows.findIndex((row) => row.startsWith("HistorySummarizer: "));
            expect(next - root).toBeGreaterThan(2);
            expect(rows.slice(root + 1, next).join(" ")).toBe(OWN_PROJECT_SENTENCE);
        });

        it("names the root of the read when the session's directory becomes a checkout during it", async () => {
            const { ctx, rows, refresh, reset, dispose } = renderingContext("ses-moves", 200, true);
            const { kernelClient } = fakeKernelResolver();
            const reads: string[] = [];
            const moving = deps((scope) => {
                reads.push(scope.projectRoot);
                mkdirSync(join(tree.below, ".git"), { recursive: true });
                return kernelClient(scope);
            });
            const named = () =>
                rows()
                    .map((row) => row.replace(/^│ |\s*│$/g, ""))
                    .filter((row) => row.startsWith("Memory of "));
            const at = { ...ctx, cwd: tree.below } as never;
            await showStatusDialog(fakePi, at, { ...moving, projectIdentity: "git:one" });
            try {
                expect(named()).toEqual([`Memory of ${tree.first}`]);
                reset();
                await refresh();
                expect(named()).toEqual([`Memory of ${tree.below}`]);
                expect(reads).toEqual([tree.first, tree.below]);
            } finally {
                dispose();
            }
        });

        it("a long path keeps its end", async () => {
            for (const name of ["a-long-name-of-a-directory", "長い名前のディレクトリ"]) {
                const root = join(tree.base, name.repeat(3), "repo");
                mkdirSync(join(root, ".git"), { recursive: true });
                const row = (await rowsAt(root, 60)).find((line) => line.startsWith("Memory of "));
                expect(row).toStartWith("Memory of …");
                const shown = row?.slice("Memory of …".length) ?? "";
                expect(shown).toEndWith(`${name}/repo`.slice(-16));
                expect(root).toEndWith(shown);
                // One column of a wide letter can stay free, and no more.
                expect(visibleWidth(row ?? "")).toBeGreaterThanOrEqual(55);
            }
        });

        it("a path cannot draw on the terminal", async () => {
            const root = join(tree.base, "a\u001b[2Jb");
            mkdirSync(join(root, ".git"), { recursive: true });
            const text = (await rowsAt(root, 200)).join("\n");
            expect(text).toContain(`Memory of ${tree.base}/a\\u001b[2Jb`);
            expect(text).not.toContain("\u001b[2J");
        });

        it("a session without a project has no row", async () => {
            const rows = await rowsAt(tree.linked, 200, "");
            expect(rows.some((row) => row.startsWith("Counts: "))).toBe(true);
            expect(rows.join("\n")).not.toMatch(/Memory of|a project of its own/);
        });
    });
});
