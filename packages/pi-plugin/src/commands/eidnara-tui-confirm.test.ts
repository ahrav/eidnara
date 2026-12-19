import { describe, expect, it } from "bun:test";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { WRAPUP_CANCELLED } from "@eidnara/opencode/hooks/context/command-handler";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import { createFakePi, fakeContext } from "../__tests__/test-utils";
import {
    RECOMP_CONFIRM_MESSAGE,
    RECOMP_CONFIRM_TITLE,
    RECOMP_DECLINED,
    WRAPUP_CONFIRM_TITLE,
    WRAPUP_DECLINED,
    WRAPUP_PROGRESS_MESSAGE,
} from "./daemon-session-routes";
import { registerCtxRecompCommand } from "./eidnara-recomp";
import { registerCtxWrapupCommand } from "./eidnara-wrapup";
import type { CtxStatusEntryData } from "./pi-command-utils";

interface RecordedCall {
    method: string;
    body: Record<string, unknown>;
    signal?: AbortSignal;
}

interface OpenedComponent {
    render(width: number): string[];
    handleInput?(data: string): void;
    dispose?(): void;
}

type CustomFactory = (
    tui: unknown,
    theme: unknown,
    keybindings: unknown,
    done: (result: unknown) => void,
) => OpenedComponent;

function tuiUi(answer: boolean) {
    const confirms: Array<[string, string]> = [];
    const footer: Array<string | undefined> = [];
    const opened: Array<{ component: OpenedComponent; closed: boolean }> = [];
    let onOpen: () => void = () => {};
    const firstOpen = new Promise<void>((resolve) => {
        onOpen = resolve;
    });
    const ui = {
        notify: () => undefined,
        setStatus: (_key: string, text: string | undefined) => {
            footer.push(text);
        },
        confirm: async (title: string, message: string) => {
            confirms.push([title, message]);
            return answer;
        },
        custom: (factory: CustomFactory) =>
            new Promise<unknown>((resolve) => {
                const entry = { component: undefined as unknown as OpenedComponent, closed: false };
                const done = (result: unknown) => {
                    if (entry.closed) return;
                    entry.closed = true;
                    entry.component?.dispose?.();
                    resolve(result);
                };
                entry.component = factory(
                    { requestRender: () => undefined },
                    { fg: (_color: string, text: string) => text },
                    {},
                    done,
                );
                if (entry.closed) entry.component.dispose?.();
                opened.push(entry);
                onOpen();
            }),
    };
    return { ui, confirms, footer, opened, firstOpen };
}

function harness(respond: (call: RecordedCall) => unknown) {
    const calls: RecordedCall[] = [];
    const moduleClient: RustModeModuleClient = {
        call: async (args) => {
            const call: RecordedCall = {
                method: args.method,
                body: args.body as Record<string, unknown>,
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
    registerCtxRecompCommand(pi, { moduleClient });
    registerCtxWrapupCommand(pi, { moduleClient });
    const run = (name: string, args: string, ctx: Record<string, unknown>) => {
        const command = fake.commands.get(name) as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        // Omitting `signal` models an idle Pi agent.
        const { signal: _idle, ...base } = fakeContext("ses-1", "/srv/x");
        return command.handler(args, { ...base, ...ctx });
    };
    return { calls, entries, run };
}

function untilAborted(call: RecordedCall): Promise<never> {
    return new Promise((_resolve, reject) => {
        call.signal?.addEventListener("abort", () => reject(call.signal?.reason));
    });
}

describe("Pi manual commands in the interactive TUI", () => {
    it("asks before /eidnara-recomp with its cost and leaves history alone when declined", async () => {
        const { calls, entries, run } = harness(() => ({ result: { disposition: "started" } }));
        const { ui, confirms, footer } = tuiUi(false);
        await run("eidnara-recomp", "", { mode: "tui", ui });
        expect(confirms).toEqual([[RECOMP_CONFIRM_TITLE, RECOMP_CONFIRM_MESSAGE]]);
        expect(RECOMP_CONFIRM_MESSAGE).toContain("costs what its model charges");
        expect(RECOMP_CONFIRM_MESSAGE).toContain("cannot be restored");
        expect(calls).toHaveLength(0);
        expect(footer).toHaveLength(0);
        expect(entries.map((entry) => entry.text)).toEqual([RECOMP_DECLINED]);
    });

    it("runs /eidnara-recomp once the user confirms", async () => {
        const { calls, entries, run } = harness(() => ({ result: { disposition: "started" } }));
        const { ui, confirms } = tuiUi(true);
        await run("eidnara-recomp", "", { mode: "tui", ui });
        expect(confirms).toHaveLength(1);
        expect(calls.map((call) => call.method)).toEqual(["session.recomp"]);
        expect(entries.at(-1)?.text).toContain("HistorySummarizer recomp started.");
    });

    it("asks before /eidnara-wrapup with its keep count, cost, and budget and starts nothing when declined", async () => {
        const { calls, entries, run } = harness(() => ({ result: { disposition: "completed" } }));
        const { ui, confirms, opened } = tuiUi(false);
        await run("eidnara-wrapup", "7", { mode: "tui", ui });
        expect(confirms).toHaveLength(1);
        const [title, message] = confirms[0] ?? [];
        expect(title).toBe(WRAPUP_CONFIRM_TITLE);
        expect(message).toContain("keeps at least the newest 7 messages raw");
        expect(message).toContain("costs what its model charges");
        expect(message).toContain("63-minute budget");
        expect(calls).toHaveLength(0);
        expect(opened).toHaveLength(0);
        expect(entries.map((entry) => entry.text)).toEqual([WRAPUP_DECLINED]);
    });

    it("cancels a running /eidnara-wrapup when Escape reaches its spinner", async () => {
        const { calls, entries, run } = harness(untilAborted);
        const { ui, opened, firstOpen } = tuiUi(true);
        const pending = run("eidnara-wrapup", "", { mode: "tui", ui });
        await firstOpen;
        const spinner = opened[0];
        expect(spinner?.component.render(120).join("\n")).toContain(WRAPUP_PROGRESS_MESSAGE);
        expect(calls).toHaveLength(1);
        expect(calls[0]?.signal?.aborted).toBe(false);

        spinner?.component.handleInput?.("\x1b");
        await pending;

        expect(calls[0]?.signal?.aborted).toBe(true);
        expect(spinner?.closed).toBe(true);
        expect(entries.map((entry) => entry.text)).toEqual([
            "## Eidnara Wrapup\n\nStarting wrapup…",
            WRAPUP_CANCELLED,
        ]);
    });

    it("closes the spinner when the wrapup settles and keeps the command's abort signal", async () => {
        const { calls, entries, run } = harness(() => ({ result: { disposition: "completed" } }));
        const { ui, opened } = tuiUi(true);
        const agentRun = new AbortController();
        await run("eidnara-wrapup", "", { mode: "tui", ui, signal: agentRun.signal });
        expect(opened).toHaveLength(1);
        expect(opened[0]?.closed).toBe(true);
        expect(entries.at(-1)?.text).toBe("## Eidnara Wrapup\n\nWrapup completed.");
        expect(calls[0]?.signal?.aborted).toBe(false);
        agentRun.abort();
        expect(calls[0]?.signal?.aborted).toBe(true);
    });

    it("reports an aborted agent run as a failure rather than a user cancel", async () => {
        const { entries, run } = harness(untilAborted);
        const { ui, firstOpen } = tuiUi(true);
        const agentRun = new AbortController();
        const pending = run("eidnara-wrapup", "", { mode: "tui", ui, signal: agentRun.signal });
        await firstOpen;
        agentRun.abort(new Error("agent run aborted"));
        await pending;
        const failure = entries.at(-1)?.text ?? "";
        expect(failure).toStartWith("## Eidnara Wrapup");
        expect(failure).toEndWith(" Failed\n\nagent run aborted");
    });

    for (const mode of ["rpc", "json", "print"]) {
        it(`runs both commands without a dialog in ${mode} mode`, async () => {
            const { calls, run } = harness((call) => ({
                result: {
                    disposition: call.method === "session.recomp" ? "started" : "completed",
                },
            }));
            const dialogs: string[] = [];
            const ui = {
                notify: () => undefined,
                setStatus: () => undefined,
                confirm: async () => {
                    dialogs.push("confirm");
                    return false;
                },
                custom: async () => {
                    dialogs.push("custom");
                },
            };
            await run("eidnara-recomp", "", { mode, hasUI: mode === "rpc", ui });
            await run("eidnara-wrapup", "", { mode, hasUI: mode === "rpc", ui });
            expect(dialogs).toEqual([]);
            expect(calls.map((call) => call.method)).toEqual(["session.recomp", "session.wrapup"]);
        });
    }
});
