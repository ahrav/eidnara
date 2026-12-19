import { describe, expect, it, spyOn } from "bun:test";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { COMPACTION_ENABLED_PATH } from "@eidnara/opencode/config/agent-disable";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import * as logger from "@eidnara/opencode/shared/logger";
import {
    createFakePi,
    fakeContext,
    fakeKernelResolver,
    INVOCATION_INTERRUPTS,
    recordingSelect,
} from "../__tests__/test-utils";
import { renderStatusText } from "../status-line";
import { COMPACTION_OFF_COMMAND_UNAVAILABLE } from "./daemon-session-routes";
import { registerCtxFlushCommand } from "./eidnara-flush";
import { registerCtxRecompCommand } from "./eidnara-recomp";
import { registerCtxStatusCommand } from "./eidnara-status";
import type { CtxStatusEntryData } from "./pi-command-utils";

/** The harness cwd is not a git checkout, so the route root is its canonical spelling. */
const CWD = "/tmp/pi";
const CWD_ROOT = resolveProjectRootDirectory(CWD);

interface RecordedCall {
    method: string;
    body: Record<string, unknown>;
    timeoutMs?: number;
    projectRoot: string;
}

function fakeModuleClient(respond: (call: RecordedCall) => unknown) {
    const calls: RecordedCall[] = [];
    const client: RustModeModuleClient = {
        call: async (args) => {
            const call: RecordedCall = {
                method: args.method,
                body: args.body as Record<string, unknown>,
                timeoutMs: (args as { timeoutMs?: number }).timeoutMs,
                projectRoot: args.projectRoot,
            };
            calls.push(call);
            return respond(call);
        },
    };
    return { calls, client };
}

function harness() {
    const fake = createFakePi();
    const entries: CtxStatusEntryData[] = [];
    const footer: Array<string | undefined> = [];
    const pi = {
        ...fake.pi,
        appendEntry: (_type: string, data: CtxStatusEntryData) => {
            entries.push(data);
        },
    } as unknown as ExtensionAPI;
    const run = async (name: string, args = "", ctx: Record<string, unknown> = {}) => {
        const command = fake.commands.get(name) as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        const base = fakeContext("ses-1", CWD);
        const { ui, ...rest } = ctx;
        await command.handler(args, {
            ...base,
            hasUI: false,
            ...rest,
            ui: {
                ...base.ui,
                setStatus: (_key: string, text: string | undefined) => {
                    footer.push(text);
                },
                ...(ui as Record<string, unknown> | undefined),
            },
        });
        return entries;
    };
    return { pi, run, footer };
}

describe("Pi /eidnara-flush", () => {
    it("routes session.flush through the module client and reports the armed result", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: { armed: true } }));
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(module.calls).toEqual([
            {
                method: "session.flush",
                body: { method: "session.flush", session_id: "ses-1" },
                timeoutMs: undefined,
                projectRoot: CWD_ROOT,
            },
        ]);
        expect(entry?.text).toContain("Flushed: Changes take effect on next message.");
        expect(entry?.level).toBe("success");
    });

    it("reports nothing pending when the daemon is not armed", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ armed: false }));
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toContain("No pending operations to flush.");
    });

    it("renders a module failure as an error entry", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("daemon down");
        });
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toContain("Error: Failed to flush context operations. daemon down");
        expect(entry?.level).toBe("error");
    });

    it("refuses in compaction-off mode without calling the daemon", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({}));
        registerCtxFlushCommand(pi, {
            moduleClient: module.client,
            compactionOff: true,
        });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toBe(COMPACTION_OFF_COMMAND_UNAVAILABLE);
        expect(entry?.text).toContain(`${COMPACTION_ENABLED_PATH}=false`);
        expect(module.calls).toHaveLength(0);
    });
});

describe("Pi /eidnara-status", () => {
    const statusDeps = (moduleClient: RustModeModuleClient, compactionOff = false) => ({
        moduleClient,
        compactionOff,
        kernelClient: fakeKernelResolver().kernelClient,
        resolveProjectSettings: () => ({ projectIdentity: "proj" }),
    });
    const DAEMON_STATUS = {
        usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
        boundary_present: true,
        coverage_ordinal: 12,
        history_segment_count: 4,
        tail_hygiene: { u: 6_510, t: 10_000, severity: 0.651, evaluable: true },
    };
    function dialogUi() {
        let opened = 0;
        const ui = {
            notify: () => undefined,
            async custom(factory: unknown) {
                opened += 1;
                const component = (
                    factory as (
                        tui: unknown,
                        theme: unknown,
                        keybindings: unknown,
                        done: () => void,
                    ) => { dispose?: () => void }
                )(
                    { requestRender: () => undefined },
                    { fg: (_name: string, text: string) => text, bold: (text: string) => text },
                    undefined,
                    () => undefined,
                );
                // Disposing clears the dialog's refresh interval so the test process exits cleanly.
                component.dispose?.();
                return undefined;
            },
        };
        return { ui, opened: () => opened };
    }

    it("renders the daemon status fields as text when no TUI is available", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(module.calls[0]?.method).toBe("session.status");
        expect(module.calls[0]?.projectRoot).toBe(CWD_ROOT);
        expect(module.calls[0]?.body).toEqual({
            method: "session.status",
            session_id: "ses-1",
        });
        expect(entry?.text).toContain("### Module Cache");
        expect(entry?.text).toContain(
            `- Usage: ${(42_000).toLocaleString()} / ${(100_000).toLocaleString()} tokens`,
        );
        expect(entry?.text).toContain("- Boundary: present");
        expect(entry?.text).toContain("- Coverage ordinal: 12");
        expect(entry?.text).toContain("- HistorySegments: 4");
        expect(entry?.text).toContain("- AWS credentials: unknown");
        expect(entry?.text).toContain("### Tail Hygiene");
        expect(entry?.text).toContain("65.1%");
    });

    it("renders the daemon's cached AWS credential observation", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({
            result: {
                ...DAEMON_STATUS,
                aws_credentials: { kind: "environment", state: "ready", consecutive_failures: 0 },
            },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("- AWS credentials: environment ready");
    });

    it("renders the window derivation only when the daemon limit is absent or equals the usable window", async () => {
        const reservedModel = {
            model: {
                provider: "anthropic",
                id: "claude",
                contextWindow: 100_000,
                maxTokens: 20_000,
            },
            getContextUsage: () => ({ tokens: 42_000, percent: 42, contextWindow: 100_000 }),
        };
        const statuses = [
            { ...DAEMON_STATUS.usage },
            { current_total_input_tokens: 42_000, context_limit_tokens: 80_000 },
            { current_total_input_tokens: 42_000 },
        ];
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, usage: statuses.shift() },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));

        const [differing] = await run("eidnara-status", "", reservedModel);
        expect(differing?.text).toContain("- Usage: 42,000 / 100,000 tokens");
        expect(differing?.text).not.toContain("usable (");

        const [, agreeing] = await run("eidnara-status", "", reservedModel);
        expect(agreeing?.text).toContain("- Usage: 42,000 / 80,000 tokens");
        expect(agreeing?.text).toContain("42k / 80k usable (52.5%)");

        const [, , noLimit] = await run("eidnara-status", "", reservedModel);
        expect(noLimit?.text).toContain("- Usage: 42,000 tokens");
        expect(noLimit?.text).toContain("42k / 80k usable (52.5%)");
    });

    it("resolves project settings and the daemon route from the same invoking cwd", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: {} }));
        const resolvedFor: string[] = [];
        registerCtxStatusCommand(pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: ({ cwd }) => {
                resolvedFor.push(cwd);
                return { projectIdentity: `proj:${cwd}` };
            },
        });
        await run("eidnara-status", "", { cwd: "/tmp/project-a" });
        await run("eidnara-status", "", { cwd: "/tmp/project-b" });
        expect(resolvedFor).toEqual(["/tmp/project-a", "/tmp/project-b"]);
        expect(module.calls.map((call) => call.projectRoot)).toEqual([
            resolveProjectRootDirectory("/tmp/project-a"),
            resolveProjectRootDirectory("/tmp/project-b"),
        ]);
    });

    it("reports the unavailable line when session.status fails and notes compaction-off", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("socket closed");
        });
        registerCtxStatusCommand(pi, statusDeps(module.client, true));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("Session status is unavailable: socket closed");
        expect(entry?.text).toContain(
            `**Compaction:** disabled (${COMPACTION_ENABLED_PATH}: false)`,
        );
        expect(entry?.text).not.toContain("### Module Cache");
    });

    it("opens the dialog with a daemon answer and routes the read through the cwd root", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const { ui, opened } = dialogUi();
        const entries = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(1);
        expect(entries).toHaveLength(0);
        expect(module.calls.map((call) => call.method)).toEqual(["session.status"]);
        expect(module.calls[0]?.projectRoot).toBe(CWD_ROOT);
    });

    it("reports a status failure as text instead of opening a dialog of zero counts", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("socket closed");
        });
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const { ui, opened } = dialogUi();
        const [entry] = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(0);
        expect(entry?.text).toContain("Session status is unavailable: socket closed");
    });

    it("reports compaction-off as text instead of a dialog that cannot show the mode", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client, true));
        const { ui, opened } = dialogUi();
        const [entry] = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(0);
        expect(entry?.text).toContain(
            `**Compaction:** disabled (${COMPACTION_ENABLED_PATH}: false)`,
        );
        expect(entry?.text).toContain("### Module Cache");
    });
});

describe("Pi /eidnara-recomp", () => {
    const footerState = (text: string | undefined) => text?.split(" · ").at(-1);

    const cases: Array<[string, string, CtxStatusEntryData["level"]]> = [
        ["started", "HistorySummarizer recomp started.", "info"],
        ["already_in_progress", "## Eidnara Recomp — Skipped", "warning"],
        ["nothing_to_do", "Nothing to rebuild", "info"],
        ["failed", "## Eidnara Recomp — Failed", "error"],
    ];
    for (const [disposition, expected, level] of cases) {
        it(`maps the ${disposition} disposition`, async () => {
            const { pi, run } = harness();
            const module = fakeModuleClient(() => ({ result: { disposition } }));
            registerCtxRecompCommand(pi, { moduleClient: module.client });
            const [entry] = await run("eidnara-recomp");
            const body = module.calls[0]?.body ?? {};
            expect(module.calls[0]?.method).toBe("session.recomp");
            expect(module.calls[0]?.projectRoot).toBe(CWD_ROOT);
            expect(body).toMatchObject({ method: "session.recomp", session_id: "ses-1" });
            expect(String(body.command_id)).toMatch(/^opencode-recomp-/);
            expect(entry?.text).toContain(expected);
            expect(entry?.level).toBe(level);
        });
    }

    it("shows recomp in the footer while session.recomp is in flight and idle once it returns", async () => {
        const { pi, run, footer } = harness();
        let footerDuringCall: string | undefined;
        const module = fakeModuleClient(() => {
            footerDuringCall = footer.at(-1);
            return { result: { disposition: "started" } };
        });
        registerCtxRecompCommand(pi, { moduleClient: module.client });
        await run("eidnara-recomp");
        expect(footerState(footerDuringCall)).toBe("recomp");
        expect(footer.map(footerState)).toEqual(["recomp", "idle"]);
    });

    it("returns the footer to idle when session.recomp throws", async () => {
        const { pi, run, footer } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("daemon down");
        });
        registerCtxRecompCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-recomp");
        expect(entry?.text).toContain("## Eidnara Recomp — Failed");
        expect(footer.map(footerState)).toEqual(["recomp", "idle"]);
    });

    it("refuses a message range or malformed arguments without calling the daemon or touching the footer", async () => {
        const { pi, run, footer } = harness();
        const module = fakeModuleClient(() => ({}));
        registerCtxRecompCommand(pi, { moduleClient: module.client });
        const [ranged] = await run("eidnara-recomp", "1-40");
        expect(ranged?.text).toContain("## Eidnara Recomp — Unsupported");
        expect(ranged?.text).toContain("Requested range: `1-40`");
        expect(ranged?.text).toContain("`session.recomp` accepts no message range.");
        const [, malformed] = await run("eidnara-recomp", "bogus");
        expect(malformed?.text).toContain("## Eidnara Recomp — Invalid Arguments");
        expect(module.calls).toHaveLength(0);
        expect(footer).toHaveLength(0);
    });

    it("refuses in compaction-off mode", async () => {
        const { pi, run, footer } = harness();
        const module = fakeModuleClient(() => ({}));
        registerCtxRecompCommand(pi, {
            moduleClient: module.client,
            compactionOff: true,
        });
        const [entry] = await run("eidnara-recomp");
        expect(entry?.text).toBe(COMPACTION_OFF_COMMAND_UNAVAILABLE);
        expect(module.calls).toHaveLength(0);
        expect(footer).toHaveLength(0);
    });

    it("asks in a terminal UI with No first, and Enter on the default or Escape runs nothing", async () => {
        for (const answer of [(options: string[]) => options[0], () => undefined]) {
            const { pi, run, footer } = harness();
            const module = fakeModuleClient(() => ({ result: { disposition: "started" } }));
            registerCtxRecompCommand(pi, { moduleClient: module.client });
            const { select, questions } = recordingSelect(answer);
            const entries = await run("eidnara-recomp", "", {
                mode: "tui",
                hasUI: true,
                ui: { select },
            });
            expect(questions.map((question) => question.options)).toEqual([["No", "Yes"]]);
            expect(questions[0]?.opts?.blockedKind).toBe("permission");
            expect(questions[0]?.title).toContain("Recomp deletes the saved folds now.");
            expect(questions[0]?.title).toContain(
                "Later turns fold the history Pi still supplies when their fold conditions hold.",
            );
            expect(questions[0]?.title).toContain(
                "Each summarizer call is billed at its model's rate.",
            );
            expect(module.calls).toHaveLength(0);
            expect(footer).toHaveLength(0);
            expect(entries.map((entry) => entry.text)).toEqual([
                "## Eidnara Recomp Not Run\n\nThe session's folds are unchanged.",
            ]);
        }
    });

    it("runs session.recomp once the terminal UI user selects Yes", async () => {
        const { pi, run, footer } = harness();
        const module = fakeModuleClient(() => ({ result: { disposition: "started" } }));
        registerCtxRecompCommand(pi, { moduleClient: module.client });
        const { select, questions } = recordingSelect(() => "Yes");
        const [entry] = await run("eidnara-recomp", "", {
            mode: "tui",
            hasUI: true,
            ui: { select },
        });
        expect(questions).toHaveLength(1);
        expect(module.calls.map((call) => call.method)).toEqual(["session.recomp"]);
        expect(entry?.text).toContain("HistorySummarizer recomp started.");
        expect(footer.map(footerState)).toEqual(["recomp", "idle"]);
    });

    it("dispatches before its first await outside Pi's terminal UI, a mode-less context included", async () => {
        for (const mode of [undefined, "rpc", "json", "print"]) {
            const { pi, run } = harness();
            const module = fakeModuleClient(() => ({ result: { disposition: "started" } }));
            registerCtxRecompCommand(pi, { moduleClient: module.client });
            const { select, questions } = recordingSelect(() => "No");
            const pending = run("eidnara-recomp", "", {
                mode,
                hasUI: true,
                ui: { select, timeoutStartsOnPresentation: true },
            });
            expect(module.calls.map((call) => call.method)).toEqual(["session.recomp"]);
            const [entry] = await pending;
            expect(questions).toHaveLength(0);
            expect(entry?.text).toContain("HistorySummarizer recomp started.");
        }
    });

    it("sends nothing for a scripted recomp that arrives after shutdown began, and logs the drop", async () => {
        const log = spyOn(logger, "sessionLog");
        try {
            const { pi, run, footer } = harness();
            const lifetime = new AbortController();
            lifetime.abort();
            const module = fakeModuleClient(() => ({ result: { disposition: "started" } }));
            registerCtxRecompCommand(pi, {
                moduleClient: module.client,
                runtimeClosing: lifetime.signal,
            });
            const entries = await run("eidnara-recomp", "", { mode: "rpc", hasUI: true });
            expect(module.calls).toHaveLength(0);
            expect(entries).toHaveLength(0);
            expect(footer).toHaveLength(0);
            expect(log).toHaveBeenCalledWith(
                "ses-1",
                "/eidnara-recomp: dropped the dispatch because the runtime is shutting down",
            );
        } finally {
            log.mockRestore();
        }
    });

    it("drops any answer that settles after runtime shutdown or a session switch, and logs it", async () => {
        const log = spyOn(logger, "sessionLog");
        try {
            for (const [reason, interrupt] of INVOCATION_INTERRUPTS) {
                for (const answer of ["Yes", "No", undefined]) {
                    const { pi, run, footer } = harness();
                    const lifetime = new AbortController();
                    const session = { id: "ses-1" };
                    const module = fakeModuleClient(() => ({ result: { disposition: "started" } }));
                    registerCtxRecompCommand(pi, {
                        moduleClient: module.client,
                        runtimeClosing: lifetime.signal,
                    });
                    const { select, questions } = recordingSelect(() => {
                        interrupt(lifetime, session);
                        return answer;
                    });
                    const entries = await run("eidnara-recomp", "", {
                        mode: "tui",
                        hasUI: true,
                        ui: { select },
                        sessionManager: { getSessionId: () => session.id },
                    });
                    expect(questions[0]?.opts?.signal).toBe(lifetime.signal);
                    expect(module.calls).toHaveLength(0);
                    expect(entries).toHaveLength(0);
                    expect(footer).toHaveLength(0);
                    expect(log).toHaveBeenCalledWith(
                        "ses-1",
                        `/eidnara-recomp: dropped the answer ${answer ?? "(none)"} because ${reason}`,
                    );
                }
            }
        } finally {
            log.mockRestore();
        }
    });

    it("logs an approved recomp's result and leaves the session and footer alone after shutdown or a switch during the call", async () => {
        const log = spyOn(logger, "sessionLog");
        const started =
            "## Eidnara Recomp\n\nHistorySummarizer recomp started. Rebuilding history_segments from raw session history now.";
        try {
            for (const [reason, interrupt] of INVOCATION_INTERRUPTS) {
                const { pi, run, footer } = harness();
                const lifetime = new AbortController();
                const session = { id: "ses-1" };
                const module = fakeModuleClient(() => {
                    interrupt(lifetime, session);
                    return { result: { disposition: "started" } };
                });
                registerCtxRecompCommand(pi, {
                    moduleClient: module.client,
                    runtimeClosing: lifetime.signal,
                });
                const { select } = recordingSelect(() => "Yes");
                const entries = await run("eidnara-recomp", "", {
                    mode: "tui",
                    hasUI: true,
                    ui: { select },
                    sessionManager: { getSessionId: () => session.id },
                });
                expect(module.calls.map((call) => call.method)).toEqual(["session.recomp"]);
                expect(entries).toHaveLength(0);
                expect(footer.map(footerState)).toEqual(["recomp"]);
                expect(renderStatusText(fakeContext("ses-1", CWD) as never, "ses-1")).toEndWith(
                    " · idle",
                );
                expect(log).toHaveBeenCalledWith(
                    "ses-1",
                    `/eidnara-recomp: dropped the result ${JSON.stringify(started)} because ${reason}`,
                );
            }
        } finally {
            log.mockRestore();
        }
    });
});
