import { describe, expect, it, spyOn } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type ExtensionAPI, SessionManager } from "@earendil-works/pi-coding-agent";
import type { MemoryOffSource } from "@eidnara/opencode/config/project-security";
import { createEidnaraCommandHandler } from "@eidnara/opencode/hooks/context/command-handler";
import { createKernelClient } from "@eidnara/opencode/hooks/context/kernel-transport";
import {
    type CommandLifetimes,
    createCommandLifetimes,
} from "@eidnara/opencode/shared/command-lifetimes";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { answerOf } from "@eidnara/opencode/testing/command-answer";
import {
    ALICE,
    ALICE_BACK,
    ALICE_REACH,
    aliceScopeId,
} from "@eidnara/opencode/testing/named-person";
import {
    createFakePi,
    fakeContext,
    fakeKernelResolver,
    userMessage,
} from "../__tests__/test-utils";
import { registerEidnaraMemoryMarkCommand } from "./eidnara-memory-mark";
import {
    type CtxStatusEntryData,
    registerCtxStatusEntryRenderer,
    shownEntryText,
} from "./pi-command-utils";

const PROJECT = "/projects/pi";
/** Up to where the daemon counted. */
const THROUGH = "812-9f3c5a7e1b2d4068";
/** A session can start below its project's root. */
const CWD = "/projects/pi/nested";

/** The whole calls of the logger while `act` runs, since a logger takes data beside its message. */
async function loggedBy(act: () => Promise<unknown>): Promise<unknown[][]> {
    const spy = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
    try {
        await act();
        return spy.mock.calls.map((call) => [...call]);
    } finally {
        spy.mockRestore();
    }
}

function harness(
    options: {
        memoryNotice?: string;
        /** Whether the plugin hands in what is said. */
        offersCapture?: boolean;
        /** What the daemon answers to `session.status`. */
        status?: unknown;
        /** Runs as that call comes. */
        onStatus?: (lifetimes: CommandLifetimes) => void;
        /** With these the plugin reads memory as off. */
        memoryOffSources?: readonly MemoryOffSource[];
        /** Pi refuses to register the renderer of our entries. */
        rendererFails?: boolean;
        project?: string | null;
        mode?: "tui" | "rpc" | "json" | "print";
        sessionManager?: SessionManager;
        /** The `memory.auto_inject.enabled` that the plugin loaded. */
        autoInject?: boolean;
    } = {},
) {
    const fake = createFakePi();
    const mode = options.mode ?? "tui";
    /** As the session file holds them. */
    const entries: CtxStatusEntryData[] = [];
    /** The newest one as the terminal draws it. */
    let drawn: CtxStatusEntryData | undefined;
    const notified: unknown[][] = [];
    const confirmations: Array<{ title: string; message: string }> = [];
    let answer: boolean | undefined = true;
    let onConfirm = () => {};
    let leave = () => {};
    const pi = {
        ...fake.pi,
        registerEntryRenderer: () => {
            if (options.rendererFails) throw new Error("no renderer");
        },
        appendEntry: (type: string, data: CtxStatusEntryData) => {
            options.sessionManager?.appendCustomEntry(type, data);
            entries.push(JSON.parse(JSON.stringify(data)));
            if (mode === "tui") drawn = { ...data, text: shownEntryText(data) };
        },
    } as unknown as ExtensionAPI;
    const resolver = fakeKernelResolver();
    const { memoryOffSources } = options;
    resolver.kernel.memoryOff = memoryOffSources !== undefined;
    const lifetimes = createCommandLifetimes();
    /** What the daemon got for `drop-waiting`. */
    const drops: unknown[] = [];
    /** The calls of `session.status`. */
    const statuses: unknown[] = [];
    registerEidnaraMemoryMarkCommand(pi, {
        daemon: {
            moduleClient: {
                call: async ({ body, ...request }) => {
                    if (request.method === "session.status") {
                        statuses.push({ ...request, body });
                        options.onStatus?.(lifetimes);
                        return { result: options.status ?? {} };
                    }
                    drops.push(body);
                    const { preview } = body as { preview: boolean };
                    const bound = preview ? { through: THROUGH } : { since: 0 };
                    return {
                        state: preview ? "waiting" : "dropped",
                        count: 2,
                        elsewhere: 0,
                        ...bound,
                    };
                },
            },
        },
        drawsEntries: registerCtxStatusEntryRenderer(pi),
        kernelClient: memoryOffSources
            ? (scope) =>
                  createKernelClient({
                      ...scope,
                      config: { memory: { enabled: false }, memoryOffSources },
                      transport: resolver.transport,
                  })
            : resolver.kernelClient,
        lifetimes,
        projectRoot: () => (options.project === null ? undefined : PROJECT),
        memoryNotice: () => options.memoryNotice,
        offersCapture: () => options.offersCapture ?? true,
        autoInject: options.autoInject,
    });
    const run = async (args: string, hasUI = true, replaceSessionOnConfirm = false) => {
        drawn = undefined;
        const command = fake.commands.get("eidnara-memory-mark") as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        const base = fakeContext("ses-1", CWD);
        // Pi's real `ctx` throws on every property once its session is replaced; `stale` stands in for that invalidation.
        let stale = false;
        leave = () => {
            stale = true;
        };
        const ctx = new Proxy(
            {
                ...base,
                sessionManager: options.sessionManager ?? base.sessionManager,
                hasUI,
                mode,
                ui: {
                    ...base.ui,
                    notify: (...shown: unknown[]) => notified.push(shown),
                    confirm: async (
                        title: string,
                        message: string,
                        options: { signal?: AbortSignal } = {},
                    ) => {
                        confirmations.push({ title, message });
                        onConfirm();
                        // As Pi's own, a dialog that nobody answers ends with its signal alone.
                        if (answer === undefined)
                            return new Promise<boolean>((resolve) => {
                                options.signal?.addEventListener("abort", () => resolve(false));
                            });
                        if (replaceSessionOnConfirm) stale = true;
                        return answer;
                    },
                },
            },
            {
                get(target, property, receiver) {
                    if (stale) throw new Error("This extension ctx is stale");
                    return Reflect.get(target, property, receiver);
                },
            },
        );
        await command.handler(args, ctx);
        return drawn as CtxStatusEntryData;
    };
    return {
        drops,
        statuses,
        kernel: resolver.kernel,
        entries,
        notified,
        transport: resolver.transport,
        leaveSession: () => leave(),
        /** What Pi does ahead of a switch: the routes go, and the command's context still reads. */
        releaseRoutes: () => lifetimes.end("ses-1"),
        run,
        confirmations,
        setAnswer: (value: boolean | undefined, whileOpen = () => {}) => {
            answer = value;
            onConfirm = whileOpen;
        },
    };
}

describe("Pi /eidnara-memory-mark", () => {
    it("asks in the dialog before it drops what waits for a model, and the log keeps no text", async () => {
        const h = harness();
        const sent = (preview: boolean) => ({
            method: "memory.capture.drop",
            session_id: "ses-1",
            all: false,
            preview,
            ...(preview ? {} : { through: THROUGH }),
        });
        h.setAnswer(false);
        expect((await h.run("drop-waiting")).text).toContain("Nothing was dropped.");
        expect(h.confirmations).toEqual([
            {
                title: "Drop 2 messages",
                message:
                    'Drop 2 messages of this project in Pi ("/projects/pi") that wait to become memories? A long one counts as several. One that a model gives back or has read before you answer is dropped as well, if it still waits by then. A memory that was saved before the drop stays. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again. The drop keeps a model from reading them for memory, but for one that a model has or has read already. Where Eidnara manages a session\'s context window, their words also stay in that session\'s stored history in Eidnara\'s store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".',
            },
        ]);
        expect(h.drops).toEqual([sent(true)]);

        h.setAnswer(true);
        const logged = await loggedBy(() => h.run("drop-waiting"));
        expect(h.drops).toEqual([sent(true), sent(true), sent(false)]);
        expect(h.entries.at(-1)?.text).toContain(
            '2 messages of this project in Pi ("/projects/pi") dropped.',
        );
        expect(h.entries.at(-1)?.level).toBe("success");
        expect(JSON.stringify(logged)).toContain("drop-waiting: dropped");
        expect(JSON.stringify(logged)).not.toContain("2 messages");
    });

    it("drops nothing where Pi has no dialog, the session went during it, or a word is wrong", async () => {
        const h = harness();
        const asked = await h.run("drop-waiting", false);
        expect(asked.text).toContain(`drop-waiting up-to-${THROUGH} --yes`);
        await h.run("drop-waiting", true, true);
        const wrong = await h.run("drop-waiting everything");
        expect(wrong.text).toContain(
            "Invalid Arguments\n\nUsage: /eidnara-memory-mark drop-waiting [all] [--yes]",
        );
        expect(h.drops).toHaveLength(2);
    });

    it("drops for a session without a project what waits in all of them, and nothing of one", async () => {
        const homeless = harness({ project: null });
        for (const line of ["drop-waiting", "drop-waiting --yes", "drop-waiting all all"]) {
            expect((await homeless.run(line)).text).toContain("no project");
        }
        expect(homeless.drops).toEqual([]);
        const everywhere = await homeless.run("drop-waiting all");
        expect(everywhere.text).toContain("2 messages of all your projects in Pi dropped.");
        expect(homeless.drops).toMatchObject([
            { all: true, preview: true },
            { all: true, preview: false, through: THROUGH },
        ]);
    });

    it.each([
        false,
        true,
    ])("counts, asks and answers a drop on stderr in print mode, renderer refused: %s", async (rendererFails) => {
        const stderr = spyOn(process.stderr, "write").mockImplementation(() => true);
        try {
            const h = harness({ mode: "print", rendererFails });
            const printed = async (line: string) => {
                stderr.mockClear();
                const logged = await loggedBy(() => h.run(line, false));
                expect(JSON.stringify(logged)).not.toContain("2 messages");
                expect(stderr).toHaveBeenCalledTimes(1);
                return String(stderr.mock.calls[0]?.[0]);
            };
            const yes = `drop-waiting up-to-${THROUGH} --yes`;
            const asked = await printed("drop-waiting");
            expect(asked).toContain("Drop 2 messages of this project");
            expect(asked).toEndWith(`/eidnara-memory-mark ${yes}\n`);
            expect(h.drops).toMatchObject([{ preview: true }]);
            expect(await printed(yes)).toContain(
                '2 messages of this project in Pi ("/projects/pi") dropped.',
            );
            expect(h.drops).toMatchObject([
                { preview: true },
                { preview: false, through: THROUGH },
            ]);
            expect(await printed("drop-waiting everything")).toContain("Invalid Arguments");
            expect(h.drops).toHaveLength(2);
            expect(h.entries).toEqual([]);
            expect(h.notified).toEqual([]);
        } finally {
            stderr.mockRestore();
        }
    });

    it("applies a tightening on a labeled memory without a dialog", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "r",
        });
        const entry = await h.run(
            "mark_disputed mem_rule --path src/lib.rs@0123456789abcdef0123456789abcdef01234567",
        );
        expect(h.confirmations).toEqual([]);
        expect(entry.level).toBe("success");
        expect(entry.text).toContain("active -> disputed");
        expect(h.kernel.objects.get("mem_rule")?.disposition).toBe("disputed");
    });

    // Rejects a sentence for every mark, and one that the log keeps.
    it("says in the dialog and under the applied mark that a mark on the project's memory holds for every session", async () => {
        let applied = "";
        for (const [person, scopeId, owner, reach] of [
            [undefined, undefined, "", ""],
            [ALICE, undefined, ", the project's", `\n${ALICE_REACH}`],
            [ALICE, aliceScopeId(PROJECT), ", yours", ""],
        ] as const) {
            const h = harness();
            h.transport.person = person;
            h.kernel.seedDecision({
                object_id: "mem_verified",
                decision_kind: "PROJECT_RULES",
                summary: "Use tabs.",
                labeled: false,
            });
            if (scopeId !== undefined) h.kernel.scopeIds.set("mem_verified", scopeId);
            let text = "";
            const logged = await loggedBy(async () => {
                text = (await h.run("mark_stale mem_verified")).text;
            });
            expect(h.confirmations).toEqual([
                {
                    title: "Apply mark_stale to mem_verified",
                    message: `The memory, as the list shows it:\n- mem_verified\n  block${owner}: Use tabs.\n\nmark_stale on mem_verified changes what is served (active -> stale):\n- auto_inject: visible -> hidden\n- auto_search: visible -> hidden\n- explicit_search: visible -> labeled${reach}`,
                },
            ]);
            // The first session is under no name, and a named one's answer is that and the sentence.
            if (person === undefined) applied = text;
            expect(applied).toStartWith("## Eidnara Memory: Applied\n\n");
            expect(applied).toEndWith("\nReceipt #2.");
            expect(text).toBe(`${applied}${reach}${reach && `\n${ALICE_BACK}`}`);
            expect(h.kernel.receipts.size).toBe(1);
            expect(h.transport.methods()).toEqual([
                "kernel.commit",
                ...(person === undefined ? [] : ["kernel.read"]),
                "kernel.read",
                "kernel.commit",
            ]);
            expect(JSON.stringify(logged)).toContain("mark_stale: applied");
            expect(JSON.stringify(logged)).not.toContain("alice");
        }
        // The session's route named nobody, and the preview opens it anew under the name of now.
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "Use tabs.",
            labeled: false,
        });
        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) => {
            h.transport.person = ALICE;
            return reply(call);
        };
        const { text } = await h.run("mark_stale mem_rule");
        expect(h.confirmations[0]?.message).toEndWith(`\n${ALICE_REACH}`);
        expect(text).toEndWith(`\n${ALICE_REACH}\n${ALICE_BACK}`);
    });

    // Rejects a stale mark that one line of a named person's writes on the project's note, a dialog for a session under no name, one for a note of the person's own, and one for a note that has the mark.
    it("asks a named person in the dialog about a stale mark on a note of the project's, and asks nobody else", async () => {
        for (const [person, scopeId, asks] of [
            [undefined, undefined, false],
            [ALICE, undefined, true],
            [ALICE, aliceScopeId(PROJECT), false],
        ] as const) {
            const h = harness();
            h.transport.person = person;
            const note = { decision_kind: "PROJECT_RULES", summary: "Use tabs.", labeled: true };
            h.kernel.seedDecision({ ...note, object_id: "mem_note" });
            if (scopeId !== undefined) h.kernel.scopeIds.set("mem_note", scopeId);
            h.setAnswer(false);
            const { text } = await h.run("mark_stale mem_note");
            expect([text.split("\n")[0], h.kernel.receipts.size]).toEqual(
                asks ? ["## Eidnara Memory: Not Applied", 0] : ["## Eidnara Memory: Applied", 1],
            );
            if (!asks) {
                expect(h.confirmations).toEqual([]);
                continue;
            }
            expect(h.confirmations).toEqual([
                {
                    title: "Apply mark_stale to mem_note",
                    message: `The memory, as the list shows it:\n- mem_note\n  not in block (written with the memory tool; a search finds it), the project's: Use tabs.\n\nmark_stale on mem_note changes how it is marked (active -> stale).\n${ALICE_REACH}`,
                },
            ]);
            h.setAnswer(true);
            const applied = await h.run("mark_stale mem_note");
            expect(applied.text).toStartWith("## Eidnara Memory: Applied\n");
            expect(h.kernel.receipts.size).toBe(1);
            // The declined line, the confirmed one and its commit go under the key that one applied at once had before marks of this kind asked.
            const keys = h.transport.calls
                .filter(({ method }) => method === "kernel.commit")
                .map(
                    ({ body }) =>
                        (body as { intent: { operation_key: string } }).intent.operation_key,
                );
            expect(keys).toEqual(
                Array(3).fill("f54be81fe2bd22802daf8a07e41c9a224fcd3057e78c7bc77afa65a84c55f6b7"),
            );
            // A note that another session has marked already.
            h.kernel.seedDecision({ ...note, object_id: "mem_marked", disposition: "stale" });
            const again = await h.run("mark_stale mem_marked");
            expect(again.text).toStartWith("## Eidnara Memory: Unchanged\n");
            expect(h.confirmations).toHaveLength(2);
            expect(h.kernel.receipts.size).toBe(1);
        }
    });

    it("asks through the dialog when a served surface would change; declining writes nothing", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "PROJECT_RULES",
            summary: "The words of the rule.",
            labeled: false,
        });
        h.setAnswer(false);
        const declined = await h.run("quarantine mem_verified");
        expect(h.confirmations).toHaveLength(1);
        expect(h.confirmations[0]?.message).toStartWith(
            "The memory, as the list shows it:\n- mem_verified\n  block: The words of the rule.\n\nquarantine on mem_verified changes what is served",
        );
        expect(h.confirmations[0]?.message).toContain("auto_inject: visible -> hidden");
        const final =
            "This cannot be taken back: the memory has no valid approval, so no mark brings it back.";
        expect(h.confirmations[0]?.message).toEndWith(`\n\n${final}`);
        // The dialog alone shows the memory: an entry goes into the session's exports and shares.
        expect(h.entries).toHaveLength(1);
        expect(JSON.stringify(h.entries)).not.toContain("The words of the rule.");
        expect(declined.level).toBe("warning");
        expect(declined.text).toContain("Not Applied");
        expect(h.kernel.receipts.size).toBe(0);

        h.setAnswer(true);
        const applied = await h.run("quarantine mem_verified");
        expect(applied.level).toBe("success");
        expect(applied.text).toContain(`\n${final}\nReceipt #`);
        expect(applied.text).not.toContain("mark_stale");
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("quarantined");

        // With a valid approval the dialog asks as before, and the answer names the way back.
        h.kernel.seedApproval("approval-1");
        h.kernel.seedDecision({
            object_id: "mem_approved",
            decision_kind: "PROJECT_RULES",
            summary: "Use spaces.",
            labeled: false,
        }).approval_object_id = "approval-1";
        const back = await h.run("quarantine mem_approved");
        expect(h.confirmations[2]?.message).toEndWith("explicit_search: visible -> hidden");
        expect(back.text).toContain("\n/eidnara-memory-mark mark_stale mem_approved\n");

        // A memory whose id no word can hold is read by the id that is stored, and shown in the form the mark takes.
        h.kernel.seedDecision({
            object_id: "note one",
            decision_kind: "PROJECT_RULES",
            summary: "Use tabs.",
            labeled: false,
        });
        await h.run("mark_stale --id=note%20one");
        expect(h.confirmations[3]?.message).toStartWith(
            "The memory, as the list shows it:\n- --id=note%20one\n  block: Use tabs.\n\nmark_stale on --id=note%20one changes what is served",
        );
    });

    it("asks in the dialog with the id alone where the memory cannot be read", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "PROJECT_RULES",
            summary: "The words of the rule.",
            labeled: false,
        });
        const call = h.transport.call.bind(h.transport);
        h.transport.call = async (request) => {
            if (request.method === "kernel.read") throw new Error("the daemon went");
            return call(request);
        };
        const applied = await h.run("mark_stale mem_verified");
        expect(h.confirmations[0]?.message).toStartWith("mark_stale on mem_verified changes");
        expect(applied.text).toContain("active -> stale");
    });

    it.each([
        false,
        true,
    ])("answers each mark and help on stderr in print mode and stores no entry, renderer refused: %s", async (rendererFails) => {
        const stderr = spyOn(process.stderr, "write").mockImplementation(() => true);
        try {
            const h = harness({ mode: "print", rendererFails });
            h.kernel.seedDecision({
                object_id: "mem_rule",
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Always run clippy.",
                labeled: false,
                source_id: "memory_capture",
            });
            const printed = async (line: string) => {
                stderr.mockClear();
                await h.run(line, false);
                expect(stderr).toHaveBeenCalledTimes(1);
                const text = String(stderr.mock.calls[0]?.[0]);
                // That form is OpenCode's.
                expect(text).not.toContain("opencode run");
                return text;
            };
            const asked = await printed("mark_stale mem_rule");
            expect(asked).toStartWith(
                "## Eidnara Memory: Confirmation Needed\n\nNothing was written. To apply it, run:\n/eidnara-memory-mark mark_stale mem_rule --yes\n",
            );
            expect(asked).toContain("- mem_rule\n  block: User stated: Always run clippy.");
            expect(h.kernel.receipts.size).toBe(0);
            expect(await printed("mark_stale mem_rule --yes")).toStartWith(
                "## Eidnara Memory: Applied\n\nmark_stale: it no longer holds. It leaves the block",
            );
            h.kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            expect(await printed("explicit_reject mem_rule --yes")).toStartWith(
                "## Eidnara Memory: Preview Refused\n\nAdmission policy rejected the request",
            );
            expect(await printed("help")).toStartWith("## Eidnara Memory: Help\n\nUsage: ");
            expect(h.entries).toEqual([]);
            expect(h.notified).toEqual([]);
        } finally {
            stderr.mockRestore();
        }
    });

    it("writes nothing and answers nowhere when the session is replaced while the dialog is open", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "PROJECT_RULES",
            summary: "v",
            labeled: false,
        });
        h.setAnswer(true);
        await h.run("quarantine mem_verified", true, true);
        expect(h.confirmations).toHaveLength(1);
        expect(h.kernel.receipts.size).toBe(0);
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("active");
        expect(h.entries).toEqual([]);
    });

    // Rejects a dialog that outlives its session, and holds the memory's turn for the rest of the process.
    it("ends the dialog of a session that goes, so that the next mark of the memory has its turn", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "PROJECT_RULES",
            summary: "v",
            labeled: false,
        });
        const isOpen = Promise.withResolvers<void>();
        h.setAnswer(undefined, isOpen.resolve);
        const left = h.run("mark_stale mem_verified");
        await isOpen.promise;
        h.releaseRoutes();
        await left;
        expect(h.kernel.receipts.size).toBe(0);
        h.setAnswer(true);
        const next = await h.run("mark_stale mem_verified");
        expect(next.text).toStartWith("## Eidnara Memory: Applied\n");
    });

    // Rejects a reach that is read for a session that Pi has replaced, whose route that read would open anew.
    it("reads the reach of a mark behind its preview, and not once the session is replaced by then", async () => {
        for (const leaves of [false, true]) {
            const h = harness();
            h.transport.person = ALICE;
            h.kernel.seedDecision({
                object_id: "mem_verified",
                decision_kind: "PROJECT_RULES",
                summary: "v",
                labeled: false,
            });
            const reply = h.transport.call.bind(h.transport);
            h.transport.call = async (args) => {
                const answer = await reply(args);
                if (leaves) h.leaveSession();
                return answer;
            };
            await h.run("mark_stale mem_verified", false);
            const asked = ["kernel.commit", "kernel.read"];
            expect(h.transport.methods()).toEqual(leaves ? asked.slice(0, 1) : asked);
            expect(h.entries).toHaveLength(leaves ? 0 : 1);
        }
    });

    it("falls back to the confirm flag when no dialog is available", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "PROJECT_RULES",
            summary: "v",
            labeled: false,
        });
        const pending = await h.run("mark_stale mem_verified", false);
        expect(h.confirmations).toEqual([]);
        expect(pending.text).toContain("--yes");
        expect(h.kernel.receipts.size).toBe(0);
        const applied = await h.run("mark_stale mem_verified --yes", false);
        expect(applied.level).toBe("success");
    });

    it("reports a denied relaxation and malformed arguments", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_q",
            decision_kind: "PROJECT_RULES",
            summary: "q",
            disposition: "quarantined",
        });
        const denied = await h.run("mark_stale mem_q");
        expect(denied.level).toBe("warning");
        expect(denied.text).toContain("Denied");
        expect(h.kernel.objects.get("mem_q")?.disposition).toBe("quarantined");

        expect((await h.run("help")).level).toBe("info");
        const malformed = await h.run("stale mem_q");
        expect(malformed.level).toBe("error");
        expect(malformed.text).toContain("Invalid Arguments");
    });

    it("answers a named file's id, plain and confirmed, and asks the daemon nothing", async () => {
        const h = harness();
        const hex = "58543811d6f363858f368626007af796";
        for (const args of [`explicit_reject nfu_${hex}`, `mark_stale dnf_${hex} --yes`])
            expect((await h.run(args)).text).toContain(
                "No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back.",
            );
        expect(h.transport.calls).toEqual([]);
        // An encoded id goes to the daemon as before.
        await h.run(`explicit_reject --id=nfu_${hex}`);
        expect(h.transport.calls).toHaveLength(1);
    });

    it("lists and marks a memory of an older store whose id has a named file's prefix and not its form", async () => {
        const h = harness();
        const hex = "58543811d6f363858f368626007af796";
        for (const rest of ["1", hex.toUpperCase(), `g${hex.slice(1)}`])
            for (const object_id of [`nfu_${rest}`, `dnf_${rest}`]) {
                h.kernel.seedDecision({
                    object_id,
                    decision_kind: "PROJECT_RULES",
                    summary: "User stated: Use tabs.",
                    source_id: "memory_capture",
                });
                expect((await h.run(`list ${object_id}`)).text).toContain(
                    `- ${object_id}\n  not in block: User stated: Use tabs.\n`,
                );
                const marked = await h.run(`explicit_reject ${object_id} --yes`);
                expect(marked.text).toContain(`by explicit_reject on ${object_id}\n`);
                expect(h.kernel.objects.get(object_id)?.disposition).toBe("rejected");
            }
    });

    it.each([
        "explicit_reject",
        "quarantine",
    ])("says after %s that the text is kept, and shows none of it", async (event) => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Always run clippy.",
            labeled: false,
            source_id: "memory_capture",
        });
        expect((await h.run("list")).text).toContain("Always run clippy");
        for (const title of ["Applied", "Unchanged"]) {
            const reply = await h.run(`${event} mem_rule --yes`);
            expect(reply.text).toStartWith(`## Eidnara Memory: ${title}\n\n`);
            expect(reply.text).toContain("The memory's text stays in the store");
            expect(reply.text).not.toContain("clippy");
        }
    });

    it("lists and marks the memories of the session's project alone, with ids the mark form takes", async () => {
        const h = harness();
        for (const [object_id, projectRoot] of [
            ["mem_rule", PROJECT],
            ["mem_foreign", "/projects/other"],
        ] as const)
            h.kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Always run clippy.",
                labeled: false,
                projectRoot,
                source_id: "memory_capture",
            });
        const listed = await h.run("");
        expect(listed.level).toBe("info");
        expect(listed.text).toContain(`1 memory of ${PROJECT}`);
        expect(listed.text).toContain("- mem_rule\n  block: User stated: Always run clippy.");
        await h.run("mark_stale mem_rule");
        const after = await h.run("list clippy");
        expect(after.text).toContain(
            "- mem_rule\n  stale, not in block: User stated: Always run clippy.",
        );
        for (const { text } of [listed, after]) expect(text).not.toContain("mem_foreign");

        const scope = { sessionId: "ses-1", projectRoot: PROJECT };
        expect(h.transport.calls).toMatchObject([
            { ...scope, method: "kernel.read" },
            { ...scope, method: "kernel.commit", body: { preview: true } },
            { ...scope, method: "kernel.read", body: { object_ids: ["mem_rule"] } },
            { ...scope, method: "kernel.commit" },
            { ...scope, method: "kernel.read" },
            { ...scope, method: "kernel.chain", body: { ids: ["mem_rule"] } },
        ]);
        expect(h.transport.calls[3]?.body).not.toHaveProperty("preview");
        expect(h.kernel.objects.get("mem_rule")?.disposition).toBe("stale");
        expect(h.kernel.objects.get("mem_foreign")?.disposition).toBe("active");

        // The dialog ahead of a mark on the rule that is stale by now shows it so, and a no writes nothing.
        h.setAnswer(false);
        const receipts = h.kernel.receipts.size;
        await h.run("explicit_reject mem_rule");
        expect(h.confirmations.at(-1)?.message).toContain(
            "- mem_rule\n  stale, not in block: User stated: Always run clippy.\n",
        );
        expect(h.kernel.objects.get("mem_rule")?.disposition).toBe("stale");
        expect(h.kernel.receipts.size).toBe(receipts);
    });

    for (const mode of ["tui", "rpc", "json"] as const) {
        it(`answers the list on the available surface and stores the rows only in JSON mode: ${mode}`, async () => {
            const h = harness({ mode });
            h.kernel.seedDecision({
                object_id: "mem_rule",
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Always run clippy.",
                labeled: false,
                source_id: "memory_capture",
            });
            const row = "- mem_rule\n  block: User stated: Always run clippy.";
            const listed = await h.run("list", mode === "tui" || mode === "rpc");
            if (mode === "rpc") {
                expect(h.notified).toEqual([[expect.stringContaining(row), "info"]]);
                expect(h.entries).toEqual([]);
            } else {
                const shown = mode === "tui" ? listed : h.entries[0];
                expect(shown?.text).toContain(row);
                expect(h.notified).toEqual([]);
                expect(h.entries).toHaveLength(1);
            }
            const stored = JSON.stringify(h.entries);
            // The events of this mode are its only output, and each entry is one.
            expect(stored.includes("mem_rule")).toBe(mode === "json");
            expect(stored.includes("clippy")).toBe(mode === "json");
            if (mode === "tui") expect(stored).toContain("run /eidnara-memory-mark list");

            await h.run("mark_stale mem_rule --yes", mode === "tui" || mode === "rpc");
            expect(h.entries.at(-1)?.text).toContain("active -> stale");
        });
    }

    it.each([
        "tui",
        "rpc",
        "json",
        "print",
    ] as const)("shows where a memory came from, and neither the session nor the log keeps it: %s", async (mode) => {
        const stderr = spyOn(process.stderr, "write").mockImplementation(() => true);
        try {
            const h = harness({ mode });
            h.kernel.seedDecision({
                object_id: "mem_rule",
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Always run clippy.",
                labeled: false,
                source_id: "memory_capture",
                rationale: JSON.stringify({
                    source: "memory_capture",
                    session: "ses-source",
                    message: "msg-source",
                    quote: "Always run clippy.",
                    speaker: "user",
                }),
            });
            let drawn: CtxStatusEntryData | undefined;
            const logged = await loggedBy(async () => {
                drawn = await h.run("show mem_rule", mode === "tui" || mode === "rpc");
            });
            expect(logged).toEqual([["pi-status", "/eidnara-memory-mark: showed a stored memory"]]);
            const text = [
                "## Eidnara Memory",
                "",
                "- mem_rule",
                "  block: User stated: Always run clippy.",
                "",
                "Source, as the stored line names it:",
                "  who spoke: the user",
                "  session: ses-source",
                "  message: msg-source",
                '  quoted sentence: "Always run clippy."',
                "",
                "It can enter the block.",
                "This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.",
            ].join("\n");
            expect(drawn?.text).toBe(mode === "tui" ? text : undefined);
            expect(h.notified).toEqual(mode === "rpc" ? [[text, "info"]] : []);
            expect(stderr.mock.calls).toEqual(mode === "print" ? [[`${text}\n`]] : []);
            // The events of the JSON mode are its only output, and the session keeps each.
            const standIn =
                "## Eidnara Memory\n\nWhat show answered is not kept in the session, whose exports and shares would carry what it quotes. The terminal, print mode and RPC mode show it when the command runs, and JSON mode does not. To see it, run /eidnara-memory-mark show with the memory's id.";
            const kept = mode === "tui" || mode === "json" ? [standIn] : [];
            expect(h.entries.map((entry) => entry.text)).toEqual(kept);
            for (const word of ["mem_rule", "clippy", "ses-source", "msg-source"])
                expect(JSON.stringify(h.entries)).not.toContain(word);
            expect(h.transport.methods()).toEqual(["kernel.read"]);
        } finally {
            stderr.mockRestore();
        }
    });

    it("says of a stale memory that the user marked it, and in a session that names a person that it was marked", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Always run clippy.",
            labeled: false,
            disposition: "stale",
        });
        for (const [person, place, said] of [
            [undefined, "stale, not in block", "you marked it stale."],
            [ALICE, "stale, not in block, the project's", "it was marked stale."],
        ] as const) {
            h.transport.person = person;
            const { text } = await h.run("show mem_rule");
            expect(text).toStartWith(`## Eidnara Memory\n\n- mem_rule\n  ${place}: `);
            expect(text).toContain(`\nIt cannot enter the block: ${said}\n`);
        }
    });

    it("says of a memory that can enter the block that no session is given it, where the plugin loaded the block as off", async () => {
        const h = harness({ autoInject: false });
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Always run clippy.",
            labeled: false,
        });
        expect((await h.run("show mem_rule")).text).toContain(
            "\nIt can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.\n",
        );
    });

    it("answers a wrong line of the show form with the usage, and no line in a home directory without a project", async () => {
        const h = harness();
        for (const line of ["show", "show mem_rule --yes"]) {
            const wrong = await h.run(line);
            expect(wrong.level).toBe("error");
            expect(wrong.text).toStartWith("## Eidnara Memory: Invalid Arguments\n\nUsage: ");
        }
        const homeless = harness({ project: null });
        expect((await homeless.run("show mem_rule")).text).toContain("no project");
        expect([...h.transport.calls, ...homeless.transport.calls]).toEqual([]);
    });

    it("answers nowhere when the session's routes go while a memory is shown", async () => {
        const h = harness();
        const reply = h.transport.call.bind(h.transport);
        h.transport.call = async (args) => {
            const answer = await reply(args);
            h.releaseRoutes();
            return answer;
        };
        expect(await loggedBy(() => h.run(`show mem_${"a".repeat(32)}`))).toEqual([]);
        expect(h.transport.methods()).toEqual(["kernel.read"]);
        expect(h.entries).toEqual([]);
        expect(h.notified).toEqual([]);
    });

    for (const mode of ["tui", "rpc", "json"] as const) {
        it(`asks with the id alone in the entry that stands for a missing dialog: ${mode}`, async () => {
            const h = harness({ mode });
            h.kernel.seedDecision({
                object_id: "mem_rule",
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Always run clippy.",
                labeled: false,
                source_id: "memory_capture",
            });
            await h.run("mark_stale mem_rule", false);
            expect(h.notified).toEqual([]);
            expect(h.entries).toHaveLength(1);
            const [entry] = h.entries;
            expect(entry?.text).toStartWith(
                "## Eidnara Memory: Confirmation Needed\n\nNothing was written. To apply it, run:\n/eidnara-memory-mark mark_stale mem_rule --yes\n\nmark_stale on mem_rule changes what is served",
            );
            expect(entry?.text).toContain("- auto_inject: visible -> hidden");
            expect(JSON.stringify(entry)).not.toContain("clippy");
            expect(h.transport.methods()).toEqual(["kernel.commit"]);
            // The reach of a mark on the project's memory is told where no dialog asks and no memory is shown.
            h.transport.person = ALICE;
            await h.run("mark_stale mem_rule", false);
            expect(h.entries[1]?.text).toBe(`${entry?.text}\n${ALICE_REACH}`);
            expect(h.transport.methods().slice(1)).toEqual(["kernel.commit", "kernel.read"]);
        });
    }

    it.each([
        false,
        true,
    ])("writes the print list to stderr and changes no persisted entry, renderer refused: %s", async (rendererFails) => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-print-list-"));
        const stderr = spyOn(process.stderr, "write").mockImplementation(() => true);
        try {
            const sessionManager = SessionManager.create(dir, dir);
            sessionManager.appendMessage(userMessage("Already saved conversation", 1));
            const file = sessionManager.getSessionFile();
            if (!file) throw new Error("the print fixture must persist the session");
            const before = readFileSync(file, "utf8");
            expect(before).toContain("Already saved conversation");
            const h = harness({ mode: "print", sessionManager, rendererFails });
            h.kernel.seedDecision({
                object_id: "mem_print_rule",
                decision_kind: "PROJECT_RULES",
                summary: "Put the tools back on the shelf.",
                labeled: false,
            });
            expect(await loggedBy(() => h.run("list", false))).toEqual([
                ["pi-status", "/eidnara-memory-mark: listed stored memories"],
            ]);
            expect(stderr).toHaveBeenCalledTimes(1);
            expect(stderr.mock.calls[0]?.[0]).toContain(
                "- mem_print_rule\n  block: Put the tools back on the shelf.",
            );
            expect(h.entries).toEqual([]);
            expect(h.notified).toEqual([]);
            expect(readFileSync(file, "utf8")).toBe(before);
        } finally {
            stderr.mockRestore();
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it("keeps ids, words and evidence out of the log", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Always run clippy.",
            labeled: false,
            source_id: "memory_capture",
        });
        const evidence = "--path src/private.rs@0123456789abcdef0123456789abcdef01234567";
        for (const [args, kept, hasUI] of [
            ["", "listed stored memories", true],
            ["list clippy", "listed stored memories", true],
            [`contradict mem_rule ${evidence}`, "contradict: needs_confirmation", false],
            ["mark_stale mem_rule", "mark_stale: applied", true],
            ["mark_stale mem_gone", "mark_stale: refused at the preview, invalid:not_found", true],
            ["mark_stale --private", "invalid arguments", true],
        ] as const) {
            expect(await loggedBy(() => h.run(args, hasUI))).toEqual([
                ["pi-status", `/eidnara-memory-mark: ${kept}`],
            ]);
        }
    });

    it("asks about an id of any shape in the form that the command takes back", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "my\nrule",
            decision_kind: "PROJECT_RULES",
            summary: "v",
            labeled: false,
        });
        const applied = await h.run("quarantine --id=my%0Arule");
        expect(h.confirmations[0]?.title).toBe("Apply quarantine to --id=my%0Arule");
        for (const text of [h.confirmations[0]?.message, applied.text]) {
            expect(text).toContain("quarantine on --id=my%0Arule");
            expect(text).not.toContain("my\nrule");
        }
        expect(h.kernel.objects.get("my\nrule")?.disposition).toBe("quarantined");
    });

    it("shows its answers in a notification where Pi did not register the renderer, and stores none", async () => {
        const h = harness({ rendererFails: true });
        h.kernel.seedDecision({
            object_id: "mem_rule",
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Always run clippy.",
            labeled: false,
            source_id: "memory_capture",
        });
        await h.run("list");
        await h.run("mark_stale mem_rule");
        await h.run("mark_stale mem_rule");
        await h.run("stale");
        expect(h.notified).toEqual([
            [expect.stringContaining("- mem_rule\n  block: User stated: Always"), "info"],
            [expect.stringContaining("active -> stale"), "info"],
            [expect.stringContaining("mem_rule is stale already"), "info"],
            [expect.stringContaining("Invalid Arguments"), "error"],
        ]);
        expect(h.entries).toEqual([]);
    });

    it("reads and marks nothing in a home directory that is no project", async () => {
        const h = harness({ project: null });
        for (const args of ["list", "mark_stale mem_rule"]) {
            const entry = await h.run(args);
            expect(entry.level).toBe("warning");
            expect(entry.text).toContain('"allow_home_project": true');
        }
        const help = await h.run("help");
        expect(help.level).toBe("info");
        expect(help.text).toStartWith("## Eidnara Memory: Help\n\nUsage: ");
        for (const mark of [
            "mark_stale",
            "mark_disputed",
            "explicit_reject",
            "contradict",
            "quarantine",
        ])
            expect(help.text).toContain(`\n${mark}: `);
        expect(h.transport.calls).toEqual([]);
    });

    const contestReads = ["kernel.read", "kernel.read", "kernel.chain"];
    for (const [when, endsAt] of [
        ["after the read of the page", 1],
        ["after the read of the observation, before its mark check", 2],
        ["after the mark check", 3],
        ["never", 0],
    ] as const) {
        it(`asks and answers nothing more once the session's routes go: ${when}`, async () => {
            const h = harness();
            const capture = (object_id: string, summary: string, rationale: object) =>
                h.kernel.seedDecision({
                    object_id,
                    decision_kind: "PROJECT_RULES",
                    summary,
                    labeled: false,
                    rationale: JSON.stringify({
                        source: "memory_capture",
                        session: "s1",
                        ...rationale,
                    }),
                    source_id: "memory_capture",
                });
            const [rule, observed] = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
            capture(observed, "Assistant reported: The limit is 500.", {});
            const contested_by = { memory: observed, stated_seq: 1 };
            capture(rule, "User stated: The limit is 300.", { contested_by });
            // The page holds the rule alone, so what contests it takes a read of its own.
            h.kernel.readRowCap = 1;
            const reply = h.transport.call.bind(h.transport);
            h.transport.call = async (args) => {
                const answer = await reply(args);
                if (h.transport.calls.length === endsAt) h.releaseRoutes();
                return answer;
            };
            const logged = await loggedBy(() => h.run("list"));
            expect(h.transport.methods()).toStrictEqual(
                endsAt === 0 ? contestReads : contestReads.slice(0, endsAt),
            );
            if (endsAt === 0 || endsAt === 3) {
                expect(h.transport.calls[2]?.body).toMatchObject({ ids: [observed] });
            }
            expect(h.entries).toHaveLength(endsAt === 0 ? 1 : 0);
            expect(logged).toHaveLength(endsAt === 0 ? 1 : 0);
            expect(h.notified).toEqual([]);
        });
    }

    it.each([
        2, 3, 4, 0,
    ])("the mark preview asks and writes nothing after routes go in reply %i", async (endsAt) => {
        const h = harness();
        const [rule, observed] = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
        for (const [object_id, summary, contest] of [
            [observed, "Assistant reported: The limit is 500.", {}],
            [
                rule,
                "User stated: The limit is 300.",
                { contested_by: { memory: observed, stated_seq: 1 } },
            ],
        ] as const)
            h.kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary,
                labeled: false,
                rationale: JSON.stringify({
                    source: "memory_capture",
                    session: "s1",
                    ...contest,
                }),
                source_id: "memory_capture",
            });
        const reply = h.transport.call.bind(h.transport);
        h.transport.call = async (args) => {
            const answer = await reply(args);
            if (h.transport.calls.length === endsAt) h.releaseRoutes();
            return answer;
        };
        await h.run(`mark_stale ${rule}`);
        const asked = ["kernel.commit", ...contestReads, "kernel.commit"];
        expect(h.transport.methods()).toStrictEqual(endsAt === 0 ? asked : asked.slice(0, endsAt));
        if (endsAt === 0 || endsAt === 4) {
            expect(h.transport.calls[3]?.body).toMatchObject({ ids: [observed] });
        }
        expect(h.confirmations).toHaveLength(endsAt === 0 ? 1 : 0);
        for (const { message } of h.confirmations)
            expect(message).toContain(
                `\n  contested by ${observed}: "Assistant reported: The limit is 500."\n`,
            );
        expect(h.entries).toHaveLength(endsAt === 0 ? 1 : 0);
    });

    it.each([
        1, 2, 3,
    ])("looks for no newest version and answers nowhere once the routes go in reply %i", async (endsAt) => {
        const h = harness();
        const [earlier, newest] = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
        const rule = { decision_kind: "PROJECT_RULES", summary: "User stated: Use tabs." };
        h.kernel.seedDecision({ ...rule, object_id: earlier });
        h.kernel.seedCorrection(earlier, { ...rule, object_id: newest });
        const reply = h.transport.call.bind(h.transport);
        h.transport.call = async (args) => {
            const answer = await reply(args);
            if (h.transport.calls.length === endsAt) h.releaseRoutes();
            return answer;
        };
        await h.run(`mark_stale ${earlier}`);
        const asked = ["kernel.commit", "kernel.chain", "kernel.read"];
        expect(h.transport.methods()).toEqual(asked.slice(0, endsAt));
        expect(h.entries).toEqual([]);
    });

    it("commits nothing and answers nowhere when the routes go while the dialog is open", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "PROJECT_RULES",
            summary: "v",
            labeled: false,
        });
        h.setAnswer(true, h.releaseRoutes);
        await h.run("quarantine mem_verified");
        expect(h.confirmations).toHaveLength(1);
        expect(h.transport.methods()).toEqual(["kernel.commit", "kernel.commit", "kernel.read"]);
        expect(h.entries).toEqual([]);
        // The switch can be called off, and the session's next command is not held back.
        h.setAnswer(true);
        expect((await h.run("quarantine mem_verified")).text).toContain("active -> quarantined");
    });

    it.each([
        "list",
        "show mem_rule",
    ])("answers nowhere when the session is replaced while the memories are read: %s", async (line) => {
        const h = harness();
        const running = h.run(line);
        h.leaveSession();
        expect(await running).toBeUndefined();
        expect(h.entries).toEqual([]);
        expect(h.notified).toEqual([]);
    });

    it("with memory off, lists and takes out what is stored, and sends nothing else", async () => {
        const own = "/home/u/eidnara.jsonc";
        const path = `${PROJECT}/.eidnara/eidnara.jsonc`;
        const h = harness({
            memoryOffSources: [
                { tier: "user", shownPath: own },
                { tier: "project", shownPath: path },
            ],
        });
        const cause = `memory.enabled = false in your own file ${own} and in the project's file ${path}`;
        const memories = ["mem_a", "mem_b", "mem_c"];
        for (const object_id of memories) {
            h.kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: `User stated: Keep ${object_id}.`,
                labeled: false,
            });
        }
        const sent = () =>
            h.transport.calls.splice(0).map(({ method, body }) => {
                const { user_list, object_ids, preview } = body as Record<string, unknown>;
                return { method, user_list, object_ids, preview };
            });
        expect((await h.run("list")).text).toStartWith(
            `## Eidnara Memory\n\nMemory is off for this project: ${cause}. The 3 memories listed here are given to no session.\nThis folder lies in the checkout ${PROJECT} and shares its memory.\n3 memories of ${PROJECT}, page 1 of 1.\n`,
        );
        expect(sent()).toEqual([{ method: "kernel.read", user_list: true }]);
        const judged = { method: "kernel.commit", preview: true };
        const events = [
            ["mark_stale", "stale"],
            ["explicit_reject", "rejected"],
            ["quarantine", "quarantined"],
        ] as const;
        for (const [index, [event, disposition]] of events.entries()) {
            const id = memories[index] as string;
            expect((await h.run(`${event} ${id}`)).text).toContain(`active -> ${disposition}`);
            expect(h.confirmations.at(-1)?.message).toContain(`User stated: Keep ${id}.`);
            expect(sent()).toEqual([
                judged,
                // Whether `mark_stale` could take the mark back is a preview of its own.
                ...(event === "mark_stale" ? [] : [judged]),
                // The question's read by id is the only read of a mark's target.
                { method: "kernel.read", user_list: true, object_ids: [id] },
                { method: "kernel.commit" },
            ]);
            expect(h.kernel.objects.get(id)?.disposition).toBe(disposition);
        }

        const off = `Memory is disabled by configuration (${cause}). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.`;
        expect((await h.run("show mem_a")).text).toBe(
            `## Eidnara Memory: Unavailable\n\n${off} (disabled)`,
        );
        const cited = `--path src/a.ts@${"b".repeat(40)}`;
        for (const mark of [`mark_disputed mem_a ${cited}`, `contradict mem_a ${cited}`]) {
            expect((await h.run(mark)).text).toBe(
                `## Eidnara Memory: Preview Refused\n\n${off} A mark needs memory on. (disabled)`,
            );
        }
        expect([sent(), h.drops, h.statuses]).toEqual([[], [], []]);
        const unknown = (await harness().run("mark_stale mem_unknown")).text;
        expect(unknown).toContain("(invalid:not_found)");
        expect(unknown).not.toContain("needs memory on");
    });

    it("says how many messages wait where the list is empty, by a status on the session's route", async () => {
        const waiting_messages = { count: 3, oldest_at_ms: Date.UTC(2026, 11, 23, 12, 5) };
        const h = harness({ status: { waiting_messages } });
        const { text } = await h.run("list");
        expect(text).toStartWith(
            `## Eidnara Memory\n\nThis folder lies in the checkout ${PROJECT} and shares its memory.\n${PROJECT} has no memory to list yet: 3 messages wait to be read for memory, the oldest since `,
        );
        expect(text).not.toContain("The daemon may read memory");
        // Without `looks` it brings no look at the user's file for capture, and no write of what one found.
        expect(h.statuses).toEqual([
            {
                sessionId: "ses-1",
                projectRoot: PROJECT,
                method: "session.status",
                body: { method: "session.status", session_id: "ses-1" },
                timeoutMs: 2_000,
                signal: expect.any(AbortSignal),
            },
        ]);
    });

    it("ends the status that an empty list asks for with its session", async () => {
        const h = harness({ onStatus: (lifetimes) => lifetimes.end("ses-1") });
        await h.run("list");
        expect(h.statuses).toMatchObject([{ signal: { aborted: true } }]);
        expect(h.entries).toEqual([]);
    });

    it("tells the user of an empty project what memory waits for, and that it may be off only behind `off` or no answer", async () => {
        const hint =
            "The daemon may read memory, or capture alone, as off for this project. That goes by the configuration that the daemon read for this project, which can be another than the one this session loaded. The project's operator may have archived it as well.\n";
        const fails = () => {
            throw new Error("the daemon is gone");
        };
        for (const [answer, between] of [
            [{ status: {} }, ""],
            [{ status: { capture: "off" } }, hint],
            [{ onStatus: fails }, hint],
        ] as const) {
            const h = harness({
                memoryNotice: "Memory extraction waits for a summarizer model.",
                ...answer,
            });
            expect((await h.run("list")).text).toContain(
                `${PROJECT} has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.\n${between}Memory extraction waits for a summarizer model.\nTo store a rule`,
            );
        }
    });

    it("tells a refused session with no memory that it is refused only where the plugin hands its messages in", async () => {
        for (const offersCapture of [true, false]) {
            const h = harness({ status: { capture: "refused" }, offersCapture });
            const { text = "" } = await h.run("list");
            expect(text.includes("Capture is refused for this session: ")).toBe(offersCapture);
            expect(text.includes("To store a rule, state it")).toBe(!offersCapture);
        }
    });

    /** What Pi's list says first in this harness, whose session runs in a folder of the project. */
    const SHARED = `This folder lies in the checkout ${PROJECT} and shares its memory.`;
    /** The answers of Pi and of OpenCode over `count` rules, of which each 42nd is of amber. */
    function inBothHarnesses(count: number, autoInject?: boolean) {
        const h = harness({ autoInject });
        for (let n = 1; n <= count; n += 1)
            h.kernel.seedDecision({
                object_id: `mem_${n}`,
                decision_kind: "PROJECT_RULES",
                summary: `User stated: Rule ${n}${n % 42 === 0 ? " of amber" : ""}.`,
                labeled: false,
                projectRoot: PROJECT,
            });
        const { kernelClient, transport } = fakeKernelResolver(h.kernel);
        const openCode = createEidnaraCommandHandler({
            moduleClient: { call: async () => ({}) },
            isSubagentSession: () => false,
            researcherOffText: "",
            kernelClient,
            namedProjectRoot: async () => PROJECT,
            autoInject,
        });
        const inOpenCode = (args: string) => {
            const command = { command: "eidnara-memory-mark", sessionID: "ses-1", arguments: args };
            const parts = { parts: [{ type: "text", text: "" }] };
            return answerOf(openCode["command.execute.before"](command, parts, {}));
        };
        const inPi = async (args: string) => (await h.run(args)).text.replace(/^## /, "");
        return [
            { answer: inPi, transport: h.transport, lead: `${SHARED}\n` },
            { answer: inOpenCode, transport, lead: "" },
        ];
    }
    const idsOf = (text: string) => [...text.matchAll(/^- (\S+)$/gm)].map((match) => match[1]);

    it("list_all_prints_every_row_once_in_both_harnesses_with_one_read", async () => {
        const all = Array.from({ length: 300 }, (_, at) => `mem_${300 - at}`);
        const amber = [294, 252, 210, 168, 126, 84, 42].map((n) => `mem_${n}`);
        for (const { answer, transport, lead } of inBothHarnesses(300)) {
            const text = await answer("list --all");
            expect(transport.methods()).toEqual(["kernel.read"]);
            expect(text).toStartWith(
                `Eidnara Memory\n\n${lead}300 memories of ${PROJECT}.\n\n- mem_300\n`,
            );
            expect(idsOf(text)).toEqual(all);
            for (const once of [/^300 memories of /gm, /^"block": /gm, /^Hide one from /gm])
                expect(text.match(once)).toHaveLength(1);
            expect(text).not.toContain("Next page");

            transport.calls.length = 0;
            const held = await answer("list --all amber");
            expect(transport.methods()).toEqual(["kernel.read"]);
            expect(held).toContain(`\n7 of 300 memories of ${PROJECT} with "amber".\n`);
            expect(idsOf(held)).toEqual(amber);
            const first = await answer("list amber");
            expect(first).toContain(
                `\n7 of 300 memories of ${PROJECT} with "amber". The first 3 are listed; add a word to narrow them, or add \`--all\` to the words to list them all.\n`,
            );
            expect(idsOf(first)).toEqual(amber.slice(0, 3));
            expect(first).not.toContain("Next page");

            const missing = await answer("list 400");
            expect(missing).toStartWith(
                `Eidnara Memory\n\n${lead}300 memories of ${PROJECT}.\n\nNo page 400: there are 100 pages. To list the memories that hold "400", add \`--all\` to it.\n\n`,
            );
            expect(idsOf(missing)).toEqual([]);
            expect(missing).not.toContain("Next page");
        }
    });

    it("says in both harnesses whether a session begins with the block", async () => {
        const block = async (autoInject?: boolean) => {
            const said = inBothHarnesses(1, autoInject).map(async ({ answer }) =>
                (await answer("list")).split("\n").find((line) => line.startsWith('"block": ')),
            );
            return Promise.all(said);
        };
        const on =
            '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.';
        const off =
            '"block": it can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.';
        expect(await block()).toEqual([on, on]);
        expect(await block(false)).toEqual([off, off]);
    });

    it("a_page_of_the_list_holds_the_same_rows_in_both_harnesses", async () => {
        const both = inBothHarnesses(7);
        for (const [args, ids] of [
            ["list 2", ["mem_4", "mem_3", "mem_2"]],
            ["list rule", ["mem_7", "mem_6", "mem_5"]],
        ] as const) {
            for (const { answer } of both) expect(idsOf(await answer(args))).toEqual([...ids]);
        }
    });
});
