import { describe, expect, it, spyOn } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import {
    CAPTURE_QUEUE,
    ONE_RESTS,
    severalRest,
} from "@eidnara/opencode/testing/capture-queue-block";
import { checkoutTree, OWN_PROJECT_SENTENCE } from "@eidnara/opencode/testing/checkout-tree";
import { plain } from "@eidnara/opencode/testing/plain";
import { createFakePi, fakeContext, fakeKernelResolver } from "../__tests__/test-utils";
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
        await command.handler(args, {
            ...base,
            hasUI: false,
            ui: {
                ...base.ui,
                setStatus: (_key: string, text: string | undefined) => {
                    footer.push(text);
                },
            },
            ...ctx,
        });
        return entries;
    };
    return { pi, run, footer };
}

describe("Pi /eidnara-flush", () => {
    it("reads what waits ahead of session.flush and names it", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(({ method }) => ({
            result: method === "session.flush" ? { armed: true } : { pending_drop_count: 1 },
        }));
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(module.calls).toEqual(
            ["session.status", "session.flush"].map((method) => ({
                method,
                body: { method, session_id: "ses-1" },
                timeoutMs: method === "session.status" ? 2_000 : undefined,
                projectRoot: CWD_ROOT,
            })),
        );
        expect(entry?.text).toContain(
            "Flushed: 1 dropped part waited. Your next message takes in what it can of that.",
        );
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
            compactionOff: "a cause",
        });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toBe("Unavailable: Eidnara compaction is disabled (a cause).");
        expect(module.calls).toHaveLength(0);
    });
});

describe("Pi /eidnara-status", () => {
    const statusDeps = (moduleClient: RustModeModuleClient, compactionOff?: string) => ({
        moduleClient,
        compactionOff,
        kernelClient: fakeKernelResolver().kernelClient,
        resolveProjectSettings: () => ({ projectIdentity: "proj", beginsWithMemories: true }),
    });
    const DAEMON_STATUS = {
        usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
        boundary_present: true,
        coverage_ordinal: 12,
        history_segment_count: 4,
        tail_hygiene: { u: 6_510, t: 10_000, severity: 0.651, evaluable: true },
    };
    interface OpenDialog {
        dispose?: () => void;
        refresh: () => Promise<void>;
        render: (width: number) => string[];
    }
    function dialogUi(use: (dialog: OpenDialog) => Promise<void> = async () => undefined) {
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
                    ) => OpenDialog
                )(
                    { requestRender: () => undefined },
                    { fg: (_name: string, text: string) => text, bold: (text: string) => text },
                    undefined,
                    () => undefined,
                );
                await use(component);
                // Disposing clears the dialog's refresh interval so the test process exits cleanly.
                component.dispose?.();
                return undefined;
            },
        };
        return { ui, opened: () => opened };
    }

    it("says in the text why there are no summaries", async () => {
        const { pi, run } = harness();
        const model_failures = [{ model: "openai/gpt-6", cause: "refused" }];
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, history_summarizer: { model_failures } },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "- ⚠ HistorySummarizer: The last try to summarize this session failed. The call to `openai/gpt-6` was refused",
        );
        const { pi: other, run: runOther } = harness();
        const unservedAddresses = () => ({ openai: "https://gateway.example" });
        registerCtxStatusCommand(other, { ...statusDeps(module.client), unservedAddresses });
        expect((await runOther("eidnara-status")).at(-1)?.text).toContain(
            "Your configuration sends the calls to openai to gateway.example",
        );
        // A daemon that the user has named is started again with the variable.
        const { pi: third, run: runThird } = harness();
        const bedrock = fakeModuleClient(() => ({
            result: {
                ...DAEMON_STATUS,
                history_summarizer: {
                    model_failures: [{ model: "amazon-bedrock/m", cause: "harness_unavailable" }],
                },
            },
        }));
        registerCtxStatusCommand(third, {
            ...statusDeps(bedrock.client),
            unservedAddresses: () => ({ "amazon-bedrock": "https://gateway.example" }),
            isNamedDaemon: true,
        });
        const named = (await runThird("eidnara-status")).at(-1)?.text;
        expect(named).toContain("your host.connection_file names again, with the same variable");
        expect(named).not.toContain("daemon stop");
    });

    it("says in the text whose memory the session has, and nothing for a session without a project", async () => {
        const tree = checkoutTree();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        const textAt = async (cwd: string, projectIdentity = "proj", more = {}) => {
            const { pi, run } = harness();
            const resolveProjectSettings = () => ({
                projectIdentity,
                beginsWithMemories: true,
                ...more,
            });
            registerCtxStatusCommand(pi, { ...statusDeps(module.client), resolveProjectSettings });
            const [entry] = await run("eidnara-status", "", { cwd });
            return entry?.text ?? "";
        };
        try {
            // Of the two directories Pi reads the root of the checkout alone.
            expect(await textAt(tree.below)).toEndWith(
                `\n\n### Memory Project\n- ${tree.first}\n- Memories: 0`,
            );
            expect(await textAt(tree.belowLinked)).toEndWith(
                `\n\n### Memory Project\n- ${tree.linked}\n- Memories: 0\n${OWN_PROJECT_SENTENCE}`,
            );
            const section = `\n\n### Memory Project\n- ${tree.linked}\n- Memories: 0\n${OWN_PROJECT_SENTENCE}`;
            const withProject = await textAt(tree.linked);
            expect(withProject).toEndWith(section);
            const without = await textAt(tree.linked, "");
            expect(without).toStartWith("## Eidnara Status\n");
            expect(without).toBe(withProject.slice(0, -section.length));
            const noticed = await textAt(tree.linked, "proj", { memoryNotice: "A notice." });
            expect(noticed).toEndWith(`${section}\n\n**Memory:** A notice.`);
            for (const [cwd, checkout, root] of [
                [tree.below, tree.below, tree.first],
                [tree.plain, tree.base, tree.plain],
            ] as const) {
                const moving = fakeModuleClient(() => {
                    mkdirSync(join(checkout, ".git"));
                    return { result: DAEMON_STATUS };
                });
                const { pi, run } = harness();
                registerCtxStatusCommand(pi, statusDeps(moving.client));
                const [during] = await run("eidnara-status", "", { cwd });
                expect(moving.calls.map((call) => call.projectRoot)).toEqual([root]);
                expect(during?.text).toEndWith(`\n\n### Memory Project\n- ${root}\n- Memories: 0`);
            }
        } finally {
            tree.remove();
        }
    });

    it("answers over RPC by a notification, where Pi draws neither a dialog nor an entry", async () => {
        const answers = [{ result: DAEMON_STATUS }, new Error("the daemon is gone")];
        const module = fakeModuleClient(() => {
            const next = answers.shift();
            if (next instanceof Error) throw next;
            return next;
        });
        const { pi, run } = harness();
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const notified: string[] = [];
        const { ui, opened } = dialogUi();
        const rpc = {
            hasUI: true,
            mode: "rpc",
            ui: {
                ...ui,
                notify: (text: string, level: string) => notified.push(`${level}: ${text}`),
            },
        };
        await run("eidnara-status", "", rpc);
        const entries = await run("eidnara-status", "", rpc);
        expect(notified[0]).toStartWith("info: ## Eidnara Status\n");
        expect(notified[0]).toContain("\n- Memories: 0");
        expect(notified[1]).toContain("Session status is unavailable: the daemon is gone");
        const refused = harness();
        registerCtxStatusCommand(refused.pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: () => "Eidnara is off: a file is refused.",
        });
        await refused.run("eidnara-status", "", rpc);
        expect(notified[2]).toBe("error: ## Eidnara Status\n\nEidnara is off: a file is refused.");
        expect(notified).toHaveLength(3);
        expect([entries.length, opened()]).toEqual([0, 0]);
    });

    it("counts the stored memories for who has not chosen a model, as the dialog does", async () => {
        const fake = fakeKernelResolver();
        for (const n of [1, 2, 3, 4])
            fake.kernel.seedDecision({
                object_id: `mem_${String(n).repeat(32)}`,
                decision_kind: "NAMING",
                summary: `Memory ${n}.`,
                projectRoot: CWD_ROOT,
                labeled: n === 3,
                disposition: n === 4 ? "stale" : "active",
            });
        const answers = [{ result: DAEMON_STATUS }, { result: DAEMON_STATUS }];
        const module = fakeModuleClient(() => {
            const next = answers.shift();
            if (next === undefined) throw new Error("the daemon is gone");
            return next;
        });
        const textOf = async (projectIdentity: string) => {
            const { pi, run } = harness();
            registerCtxStatusCommand(pi, {
                ...statusDeps(module.client, "no summarizer model is configured"),
                kernelClient: fake.kernelClient,
                resolveProjectSettings: () => ({ projectIdentity, beginsWithMemories: true }),
            });
            const [entry] = await run("eidnara-status", "", { hasUI: true });
            return entry?.text ?? "";
        };
        expect(await textOf("proj")).toContain(
            `\n\n### Memory Project\n- ${CWD_ROOT}\n- Memories: 4, 1 by search alone (1 marked stale)`,
        );
        // Without a project nothing is counted, and without the daemon nobody can.
        expect(await textOf("")).not.toContain("Memories:");
        expect(await textOf("proj")).not.toContain("Memories:");
        expect(fake.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
    });

    it("says in the text how many messages wait for a model", async () => {
        const { pi, run } = harness();
        const waiting_messages = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, waiting_messages } }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "**Memory:** 2 messages wait to be read for memory, the oldest",
        );
    });

    /** The text of the command, and what its dialog draws as it opens and behind each of `refreshes` refreshes. */
    const toldWith = async (
        respond: () => unknown,
        client: Partial<RustModeModuleClient>,
        refreshes = 3,
    ) => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: respond() }));
        const settings = { projectIdentity: "proj", beginsWithMemories: true, offersCapture: true };
        registerCtxStatusCommand(pi, {
            ...statusDeps({ ...module.client, ...client }),
            resolveProjectSettings: () => settings,
        });
        const drawn: string[] = [];
        const { ui } = dialogUi(async (dialog) => {
            for (let n = 0; n <= refreshes; n++) {
                if (n > 0) await dialog.refresh();
                drawn.push(
                    dialog
                        .render(100)
                        .join(" ")
                        .replace(/[│\s]+/g, " "),
                );
            }
        });
        await run("eidnara-status", "", { hasUI: true, ui });
        return { pi, run, drawn };
    };
    const oneLine = (text: string) => ` ${text.replace(/\s+/g, " ")}`;

    it("says how many messages of all projects rest behind failed tries, in the text and in the dialog", async () => {
        const waiting_messages = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        const status = { ...DAEMON_STATUS, waiting_messages };
        const textWith = async (respond: () => unknown, client: Partial<RustModeModuleClient>) => {
            const { run } = await toldWith(respond, client, 0);
            return (await run("eidnara-status"))[0]?.text;
        };
        const rests = { captureQueue: async () => ({ ...CAPTURE_QUEUE, paused: 1 }) };
        for (const [answer, lead] of [
            [status, " "],
            [DAEMON_STATUS, "\n\n**Memory:** "],
        ] as const) {
            const today = await textWith(() => answer, {});
            expect(await textWith(() => answer, rests)).toBe(`${today}${lead}${ONE_RESTS}`);
            const late = { captureQueue: async () => undefined };
            expect(await textWith(() => answer, late)).toBe(today);
        }

        const counts = [1, 2, 0, undefined];
        const { drawn } = await toldWith(() => status, {
            captureQueue: async () => {
                const paused = counts.shift();
                return paused === undefined ? undefined : { ...CAPTURE_QUEUE, paused };
            },
        });
        const plain = (await toldWith(() => status, {})).drawn;
        const said = [oneLine(ONE_RESTS), oneLine(severalRest(2)), "", ""];
        expect(drawn.map((text, n) => text.includes(said[n] as string))).toEqual(
            Array(4).fill(true),
        );
        expect(drawn.map((text, n) => text.replace(said[n] as string, ""))).toEqual(plain);
    });

    it("asks for no queue where the session's status could not be read", async () => {
        const { pi, run } = harness();
        const { client } = fakeModuleClient(() => {
            throw new Error("the daemon is gone");
        });
        let asked = 0;
        const captureQueue = async () => {
            asked += 1;
            return { ...CAPTURE_QUEUE, paused: 1 };
        };
        registerCtxStatusCommand(pi, statusDeps({ ...client, captureQueue }));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("Session status is unavailable: the daemon is gone");
        expect(entry?.text).not.toContain("after failed tries");
        expect(asked).toBe(0);
    });

    it("draws no pause behind a refresh that could not read the session's status, and keeps the counts", async () => {
        const waiting_messages = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        let answers = 0;
        const respond = () => {
            answers += 1;
            if (answers === 2) throw new Error("the daemon is gone");
            return { ...DAEMON_STATUS, waiting_messages };
        };
        const captureQueue = async () => ({ ...CAPTURE_QUEUE, paused: 1 });
        const { drawn } = await toldWith(respond, { captureQueue }, 2);
        const says = (text: string) => drawn.map((one) => one.includes(text));
        expect(says(oneLine(ONE_RESTS))).toEqual([true, false, true]);
        expect(says("1 message waits to be read for memory")).toEqual([true, true, true]);
    });

    it("keeps no word on capture of a daemon that went while the queue was asked for", async () => {
        let generation = 1;
        const answers = [{ capture: "on" }];
        const { drawn } = await toldWith(
            () => ({ ...DAEMON_STATUS, ...answers.shift() }),
            {
                generation: () => generation,
                captureQueue: async () => {
                    generation = 2;
                    return undefined;
                },
            },
            1,
        );
        expect(drawn.map((text) => text.includes("Capture is on"))).toEqual([true, false]);
    });

    it("says in the text that capture is on, ahead of what waits", async () => {
        const { pi, run } = harness();
        const waiting_messages = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, waiting_messages, capture: "on" },
        }));
        registerCtxStatusCommand(pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                offersCapture: true,
            }),
        });
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 2 messages wait",
        );
    });

    it("asks for the project's settings again at each refresh of the dialog", async () => {
        const off = "Memory is off, by a file.";
        let memoryOff: string | undefined = off;
        const { pi, run } = harness();
        registerCtxStatusCommand(pi, {
            ...statusDeps(fakeModuleClient(() => ({ result: DAEMON_STATUS })).client),
            resolveProjectSettings: () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                memoryOff,
            }),
        });
        const said: boolean[] = [];
        const { ui } = dialogUi(async (dialog) => {
            said.push(dialog.render(100).join("\n").includes(off));
            memoryOff = undefined;
            await dialog.refresh();
            said.push(dialog.render(100).join("\n").includes(off));
        });
        await run("eidnara-status", "", { hasUI: true, ui });
        expect(said).toEqual([true, false]);
    });

    it("has the daemon look at the user's file as the dialog opens, and at no refresh of it", async () => {
        const on = "Capture is on";
        const off = "Automatic capture is off";
        // What the look of the opening finds, what the answer to each refresh says, and what the dialog says behind each.
        for (const [first, later, shown] of [
            ["on", [undefined, undefined], [on, on, on]],
            ["on", ["off", undefined], [on, off, undefined]],
            ["off", ["off", undefined], [off, off, undefined]],
            ["on", ["another connection", undefined], [on, undefined, undefined]],
            ["on", ["no answer"], [on, undefined]],
        ] as const) {
            const { pi, run } = harness();
            let generation = 1;
            const answers = [...later];
            const module = fakeModuleClient(({ body }) => {
                const said = body.looks === true ? first : answers.shift();
                if (said === "no answer") throw new Error("the daemon is gone");
                if (said === "another connection") generation += 1;
                const capture = said === "on" || said === "off" ? { capture: said } : {};
                return { result: { ...DAEMON_STATUS, ...capture } };
            });
            registerCtxStatusCommand(pi, {
                ...statusDeps({ ...module.client, generation: () => generation }),
                resolveProjectSettings: () => ({
                    projectIdentity: "proj",
                    beginsWithMemories: true,
                    offersCapture: true,
                }),
            });
            const said: string[][] = [];
            const { ui } = dialogUi(async (dialog) => {
                const says = () => {
                    const text = dialog.render(100).join("\n");
                    return [on, off].filter((word) => text.includes(word));
                };
                said.push(says());
                for (const _answer of later) {
                    await dialog.refresh();
                    said.push(says());
                }
            });
            await run("eidnara-status", "", { hasUI: true, ui });
            // Asked here, since the command answers a throw inside of the dialog with a text of its own.
            expect([first, later, said]).toEqual([
                first,
                later,
                shown.map((word) => (word === undefined ? [] : [word])),
            ]);
            const looks = module.calls.map(({ body }) => body.looks);
            expect(looks).toEqual([true, ...later.map(() => undefined)]);
        }
    });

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
            looks: true,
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

    it("names each configured model that Pi does not have", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({
            result: {
                ...DAEMON_STATUS,
                // The run that ended on the name is a failed summary too, and says no more of it.
                history_summarizer: {
                    model_failures: [{ model: "openai/gpt-6", cause: "refused" }],
                },
                refused_models: {
                    models: [{ named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" }],
                    summarizer_stopped: false,
                },
            },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "- Pi has no model `openai/gpt-6`. It would use `openai/gpt-6.3-astra` instead,",
        );
        expect(entry?.text).not.toContain("no new summaries");
        expect(entry?.text).not.toContain("HistorySummarizer:");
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
                return { projectIdentity: `proj:${cwd}`, beginsWithMemories: true };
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
        registerCtxStatusCommand(pi, statusDeps(module.client, "a cause"));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("Session status is unavailable: socket closed");
        expect(entry?.text).toContain(
            "**Compaction:** disabled (a cause). Pi's own compaction, if it is on, owns the context window.",
        );
        expect(entry?.text).not.toContain("### Module Cache");
    });

    it.each([
        "lookup",
        "rendering",
    ])("redacts a failed %s in what it shows and in what it logs", async (failing) => {
        const { pi, run } = harness();
        const lookup = failing === "lookup";
        const fail = (): never => {
            throw Object.assign(new TypeError(plain('password¦="hunter2" token¦="hunter3"')), {
                code: lookup ? "EPIPE" : plain("token¦: hunter3"),
            });
        };
        const module = fakeModuleClient(() => (lookup ? fail() : { result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        const fact = spyOn(loggerModule, "logFact").mockImplementation(() => {});
        try {
            const [entry] = await run(
                "eidnara-status",
                "",
                lookup ? {} : { getContextUsage: fail },
            );
            const shown = plain('password¦="<REDACTED:password>" token¦="<REDACTED:token>"');
            expect(entry?.text).toContain(shown);
            const lines = log.mock.calls.map(([, message]) => message);
            expect(lines.filter((line) => line.includes(shown))).toHaveLength(lookup ? 2 : 1);
            // An error among the arguments has its text in members that JSON leaves out.
            expect(Bun.inspect([entry, log.mock.calls])).not.toMatch(/hunter[23]/);
            expect(fact.mock.calls).toEqual(
                lookup ? [["error", { class: "TypeError", code: "EPIPE" }, "ses-1"]] : [],
            );
        } finally {
            log.mockRestore();
            fact.mockRestore();
        }
    });

    it.each([
        ["lookup", 500],
        ["rendering", 200],
    ] as const)("shows and logs no word of a secret that the cut of a failed %s goes through", async (failing, max) => {
        const { pi, run } = harness();
        const words = "y ".repeat(max / 2 - 10);
        const fail = (): never => {
            throw new Error(plain(`${words}password¦="ALPHA ${"b ".repeat(20)}"`));
        };
        const lookup = failing === "lookup";
        const module = fakeModuleClient(() => (lookup ? fail() : { result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        try {
            const usage = lookup ? {} : { getContextUsage: fail };
            const [entry] = await run("eidnara-status", "", usage);
            expect(entry?.text).toContain(`${words}…`);
            expect(Bun.inspect(log.mock.calls)).toContain(`${words}…`);
            expect(Bun.inspect([entry, log.mock.calls])).not.toContain("ALPHA");
        } finally {
            log.mockRestore();
        }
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
        // The plugin knows from its own load that memory is off, so the text says it with no word of the daemon.
        const storedMemoryOff = "Memory is off, by a file.";
        const memoryOff = "Memory is off, by /home/u/a-file.";
        registerCtxStatusCommand(pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                memoryOff,
                storedMemoryOff,
            }),
        });
        const { ui, opened } = dialogUi();
        const [entry] = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(0);
        expect(entry?.text).toContain("Session status is unavailable: socket closed");
        expect(entry?.text).toEndWith(`\n\n**Memory:** ${storedMemoryOff}`);
    });

    it("reports compaction-off as text instead of a dialog that cannot show the mode", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client, "a cause"));
        const { ui, opened } = dialogUi();
        const [entry] = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(0);
        expect(entry?.text).toContain(
            "**Compaction:** disabled (a cause). Pi's own compaction, if it is on, owns",
        );
        expect(entry?.text).toContain("### Module Cache");
    });
});

describe("Pi /eidnara-recomp", () => {
    it("says that it is off, whatever is typed behind it, and touches no footer", async () => {
        const { pi, run, footer } = harness();
        registerCtxRecompCommand(pi);
        for (const args of ["", "1-40", "bogus"]) {
            const entry = (await run("eidnara-recomp", args)).at(-1);
            expect(entry?.text).toBe(
                "## Eidnara Recomp: Off\n\n/eidnara-recomp is off for now. It could take the early part of a long session away from the model. Your summaries are as they were.",
            );
            expect(entry?.level).toBe("warning");
        }
        expect(footer).toEqual([]);
    });
});
