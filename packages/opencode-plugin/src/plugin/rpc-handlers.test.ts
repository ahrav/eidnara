/// <reference types="bun-types" />

import { afterAll, afterEach, describe, expect, setSystemTime, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { inspectPluginConfig } from "../config";
import type { ConfigAdmission } from "../config/fold-authority";
import type { LoadedOffSources } from "../config/project-security";
import { EidnaraConfigSchema } from "../config/schema/eidnara";
import {
    __setProjectIdentityTestHooks,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import { createEidnaraCommandHandler } from "../hooks/context/command-handler";
import { createEventHandler } from "../hooks/context/event-handler";
import { createEventHook } from "../hooks/context/hook-handlers";
import { resetKernelClientsForTest } from "../hooks/context/kernel-transport";
import { createLiveSessionState } from "../hooks/context/live-session-state";
import { configurePrincipal, HostModuleTransport } from "../hooks/context/module-transport";
import { closeReadOnlySessionDb } from "../hooks/context/read-session-db";
import { askRootAgain } from "../hooks/context/session-directory";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { userFileMark } from "../shared/asked-models";
import { BoundedSessionMap } from "../shared/bounded-session-map";
import type { ConflictWarning } from "../shared/conflict-detector";
import { type PluginFoldAuthority, pluginFoldAuthority } from "../shared/fold-authority-status";
import {
    setSessionOutdated,
    UNCONFIRMED_DAEMON,
} from "../shared/host-lifecycle/unconfirmed-daemon";
import { KernelClient, type KernelMemorySnapshot, unavailable } from "../shared/kernel-client";
import { ANTI_MEMORY_CATEGORY, renderAntiMemoryContent } from "../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../shared/kernel-client-testing/fake-kernel";
import { MEMORY_EXTRACTION_WAITS_NOTICE, SETTINGS_REFUSED_NOTICE } from "../shared/memory-capture";
import { refreshModelLimitsFromApi } from "../shared/models-dev-cache";
import type { NamedPerson } from "../shared/named-person";
import type { EidnaraRpcServer } from "../shared/rpc-server";
import {
    formatMemoryCount,
    formatMemoryStatus,
    type SidebarSnapshot,
    type StatusDetail,
} from "../shared/rpc-types";
import { Database } from "../shared/sqlite";
import { closeQuietly } from "../shared/sqlite-helpers";
import {
    CAPTURE_IS_OFF as CAPTURE_OFF,
    CAPTURE_OFF_FILES,
    saidWhileOff,
    switchesSaid,
    writeCaptureOffFiles,
} from "../testing/capture-off-files";
import { CAPTURE_QUEUE, ONE_RESTS } from "../testing/capture-queue-block";
import {
    asksOfFolder,
    checkoutTree,
    folderCounts,
    ownFolderSentence,
    sharedFolderSentence,
    youngCheckoutSentence,
} from "../testing/checkout-tree";
import { answerOf } from "../testing/command-answer";
import { gitEntryReads } from "../testing/git-entry-reads";
import { ALICE, ALICE_LINE, evenBlanks, memoryReadsAs } from "../testing/named-person";
import { SWITCHED_OFF_ROWS } from "../testing/switched-off-table";
import { UPDATED_SENTENCE } from "../testing/updated-package";
import {
    BoundedTtlCache,
    buildSidebarSnapshot,
    buildSidebarSnapshotRpcResponse,
    buildStatusDetail,
    CoalescedTtlCache,
    clearSessionPollCaches,
    clearWorkMetricsCarry,
    clearWorkMetricsCarryIfFolded,
    type RustSessionStatus,
    registerRpcHandlers,
} from "./rpc-handlers";
import { resetSidebarSnapshotCache } from "./sidebar-snapshot-cache";

type Handler = (params: Record<string, unknown>) => Promise<Record<string, unknown>>;
type Polls = { poll: () => Promise<SidebarSnapshot>; calls: string[] };

const MISSING_CONNECTION_FILE = "/nonexistent/eidnara-rpc-handlers-test/host.json";
const DAEMON_STATUS: RustSessionStatus = {
    usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
    boundary_present: true,
    coverage_ordinal: 17,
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

const ADMITTED = { status: "admitted" } as const;

/** Whether the daemon holds anything under the key of a folder below a checkout's root, and what its calls fail with. */
const folder: { isUsed: boolean; fails?: Error; limits: number[] } = { isUsed: false, limits: [] };

/** Registers against a handler map: the fake server captures registrations without starting a transport. */
function register(
    configOverrides: Record<string, unknown> = {},
    status: RustSessionStatus | Error = {},
    liveSessionState = createLiveSessionState(),
    foldAuthority?: PluginFoldAuthority,
    lifetime?: AbortSignal,
    directory = process.cwd(),
    /** The directory that OpenCode names for a session, by default this instance's; `null` where it names none. */
    named: (sessionId: string) => string | null = () => directory,
    admission: ConfigAdmission = ADMITTED,
    sources: LoadedOffSources = {},
    personOf?: (sessionId: string, projectRoot: string) => NamedPerson | undefined,
): {
    handlers: Map<string, Handler>;
    calls: string[];
    roots: string[];
    looks: unknown[];
    client: RustModeModuleClient;
} {
    const handlers = new Map<string, Handler>();
    const calls: string[] = [];
    const roots: string[] = [];
    const looks: unknown[] = [];
    const server = {
        handle(method: string, handler: Handler) {
            handlers.set(method, handler);
        },
    } as unknown as EidnaraRpcServer;
    const rustModeModuleClient: RustModeModuleClient = {
        personOf,
        async call(args) {
            if (asksOfFolder(args.method, args.body)) folder.limits.push(args.timeoutMs ?? 0);
            if (folder.fails) throw folder.fails;
            if (asksOfFolder(args.method, args.body))
                return folderCounts(args.method, folder.isUsed ? { memories: 1 } : {});
            calls.push(args.method);
            roots.push(args.projectRoot);
            looks.push((args.body as { looks?: unknown }).looks);
            if (status instanceof Error) throw status;
            return { ok: true, result: status };
        },
    };
    registerRpcHandlers(server, {
        directory,
        config: {
            ...EidnaraConfigSchema.parse({
                host: { connection_file: MISSING_CONNECTION_FILE },
                ...configOverrides,
            }),
            ...sources,
        },
        admission,
        client: naming(named),
        liveSessionState,
        rustModeModuleClient,
        foldAuthority,
        lifetime,
    });
    return { handlers, calls, roots, looks, client: rustModeModuleClient };
}

/** OpenCode's client as the polls use it: it answers with the session's record, or fails where `named` gives `null`. */
function naming(
    named: (sessionId: string) => string | null,
): NonNullable<Parameters<typeof registerRpcHandlers>[1]["client"]> {
    return {
        session: {
            async get({ path: { id } }: { path: { id: string } }) {
                const directory = named(id);
                if (directory === null) throw new Error("the session is not named");
                return { data: { id, directory } };
            },
        },
    } as never;
}

/** An instance whose reads of a session fail, so that each root is the fallback. */
function registerUnnamed(overrides: Record<string, unknown> = {}, status = DAEMON_STATUS) {
    const live = createLiveSessionState();
    return register(overrides, status, live, undefined, undefined, undefined, () => null);
}

function seedMemories(kernel: FakeKernel): void {
    kernel.seedDecision({
        object_id: `mem_${"a".repeat(32)}`,
        decision_kind: "PROJECT_RULES",
        summary: "Always use Bun for builds",
    });
    kernel.seedDecision({
        object_id: `mem_${"b".repeat(32)}`,
        decision_kind: "ARCHITECTURE",
        summary: "OpenCode source lives at ~/Work/OSS/opencode.",
    });
}

function seedAntiMemory(kernel: FakeKernel, idChar: string, expiresAt: number): void {
    kernel.seedDecision({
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

afterEach(() => {
    resetSidebarSnapshotCache();
    resetKernelClientsForTest();
});

describe("registerRpcHandlers", () => {
    test("registers exactly cancel-augmentation, sidebar-snapshot, status-detail, and toast-duration", async () => {
        const { handlers } = register({ toast_duration_ms: 1234 });
        expect([...handlers.keys()].sort()).toEqual([
            "cancel-augmentation",
            "sidebar-snapshot",
            "status-detail",
            "toast-duration",
        ]);
        expect(await handlers.get("toast-duration")?.({})).toEqual({ toastDurationMs: 1234 });
    });

    test("sidebar-snapshot maps the daemon status, and status-detail alone has the daemon look at the user's file", async () => {
        const { handlers, calls, looks } = register({}, DAEMON_STATUS);
        const sessionId = "ses-handler-sidebar";
        const snapshot = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;

        expect(calls).toEqual(["session.status"]);
        expect(snapshot.inputTokens).toBe(42_000);
        expect(snapshot.usagePercentage).toBe(42);
        expect(snapshot.contextLimit).toBe(100_000);
        expect(snapshot.history_segmentCount).toBe(4);
        expect(snapshot.pendingOpsCount).toBe(2);
        expect(snapshot.memoryCount).toBe(0);
        expect(snapshot.memoryState).toBe("unavailable:daemon_absent");

        const detail = (await handlers.get("status-detail")?.({
            sessionId,
        })) as unknown as StatusDetail;
        expect(calls).toEqual(["session.status", "session.status"]);
        expect(looks).toEqual([undefined, true]);
        expect(detail.history_segmentCount).toBe(4);
    });

    test("status-detail carries the daemon's AWS credential observation, unknown when absent or malformed", async () => {
        const cases = [
            ["absent", undefined, "unknown"],
            [
                "extra-key",
                { kind: "profile", state: "ready", profile: "canary-profile" },
                "unknown",
            ],
            [
                "closed",
                {
                    kind: "profile",
                    state: "login_required",
                    next_retry_in_seconds: 30,
                    consecutive_failures: 2,
                },
                "profile login_required, retry in 30s, 2 consecutive failures",
            ],
        ] as const;
        for (const [name, aws_credentials, line] of cases) {
            const { handlers } = register({}, { ...DAEMON_STATUS, aws_credentials });
            const detail = (await handlers.get("status-detail")?.({
                sessionId: `ses-handler-aws-${name}`,
            })) as unknown as StatusDetail;
            expect({ name, awsCredentials: detail.awsCredentials }).toEqual({
                name,
                awsCredentials: line,
            });
            expect(JSON.stringify(detail)).not.toContain("canary-profile");
        }
    });

    // Rejects a status that reads one route, a second name where both agree, none where memory is off, where the user's list and
    // three marks still go out under it, and one for a session of no instance here, where nobody knows whether the memory
    // commands refuse it.
    test("status-detail says the name that the session's route was opened with, or that there is none, and that of its memory commands where it is another", async () => {
        const sessionId = "ses-handler-person";
        const mallory = { ...ALICE, name: "mallory" };
        const off = { memory: { enabled: false } };
        try {
            // No route of the memory commands is open, so they read as the name of now.
            for (const [person, now, line, overrides = {}, named = () => process.cwd()] of [
                [ALICE, mallory, `${ALICE_LINE}\n${memoryReadsAs("mallory")}`],
                [ALICE, undefined, `${ALICE_LINE}\n${memoryReadsAs()}`],
                [undefined, mallory, `Name: none\n${memoryReadsAs("mallory")}`],
                [ALICE, { ...ALICE }, ALICE_LINE],
                [undefined, undefined, "Name: none"],
                [ALICE, mallory, `${ALICE_LINE}\n${memoryReadsAs("mallory")}`, off],
                [ALICE, mallory, ALICE_LINE, {}, () => null],
            ] as const) {
                configurePrincipal(now);
                const none = [undefined, undefined, undefined, undefined] as const;
                const asked: unknown[] = [];
                const { handlers } = register(
                    overrides,
                    DAEMON_STATUS,
                    ...none,
                    named,
                    undefined,
                    undefined,
                    (...session) => {
                        asked.push(session);
                        return person;
                    },
                );
                // The sidebar shows no name, so its poll looks for none.
                await handlers.get("sidebar-snapshot")?.({ sessionId });
                expect(asked).toEqual([]);
                const detail = (await handlers.get("status-detail")?.({
                    sessionId,
                })) as unknown as StatusDetail;
                expect(evenBlanks(detail.personLine ?? "")).toBe(line);
                expect(asked).toEqual([[sessionId, resolveProjectRootDirectory(process.cwd())]]);
            }
        } finally {
            configurePrincipal(undefined);
        }
    });

    // Rejects the name of the configuration in the place of the open route's, the route at the checkout's root, over which the
    // agent's memory tools go, and a line for a session that the memory commands refuse, whose directory is a fallback.
    test("status-detail says the name of the route that the memory commands go over, below the root of a checkout too", async () => {
        const tree = checkoutTree();
        const sessionId = "ses-handler-below";
        const names = new Map([
            [tree.first, "carol"],
            [tree.below, "bob"],
        ]);
        const personOf = spyOn(HostModuleTransport.prototype, "personOf").mockImplementation(
            (id, root) => ({ ...ALICE, name: (id === sessionId && names.get(root)) || "mallory" }),
        );
        try {
            // The folder is in use, so the session is held to it and its memory commands go over the folder's route.
            folder.isUsed = true;
            // The instance that owns the session has not looked for its directory in the last one, and another one polls.
            for (const [pinned, line, isNamed = pinned !== undefined] of [
                [tree.below, `${ALICE_LINE}\n${memoryReadsAs("bob")}`],
                [tree.first, ALICE_LINE],
                // A poll has the owner look for the directory, so only one that OpenCode names otherwise stays a fallback.
                [tree.first, ALICE_LINE, false],
                [undefined, `${ALICE_LINE}\n${memoryReadsAs("bob")}`],
            ] as const) {
                const live = createLiveSessionState();
                if (pinned !== undefined) live.sessionDirectoryBySession.set(sessionId, pinned);
                if (pinned !== undefined) live.projectRootBySession.set(sessionId, pinned);
                if (isNamed) live.namedDirectoryBySession.set(sessionId, tree.below);
                const lifetime = new AbortController();
                const of = (state: typeof live, directory: string) =>
                    register(
                        {},
                        DAEMON_STATUS,
                        state,
                        undefined,
                        lifetime.signal,
                        directory,
                        () => tree.below,
                        undefined,
                        undefined,
                        () => ALICE,
                    ).handlers;
                const own = of(live, tree.below);
                const handlers = isNamed ? own : of(createLiveSessionState(), tree.linked);
                const detail = await handlers.get("status-detail")?.({ sessionId });
                lifetime.abort();
                const { personLine } = detail as unknown as StatusDetail;
                expect(evenBlanks(personLine ?? "")).toBe(line);
            }
        } finally {
            folder.isUsed = false;
            personOf.mockRestore();
            tree.remove();
        }
    });

    test("status-detail carries the daemon's search admission only when the status reports it", async () => {
        const cases = [
            ["absent", undefined, undefined],
            ["admitted", { state: "admitted" }, "admitted"],
            [
                "refused",
                { state: "refused", reason: "evidence_failed" },
                "refused (evidence_failed)",
            ],
            ["malformed reason", { state: "refused", reason: "token=abc" }, "refused (unknown)"],
            ["unknown state", { state: "open" }, undefined],
        ] as const;
        for (const [name, search_admission, line] of cases) {
            const { handlers } = register({}, { ...DAEMON_STATUS, search_admission });
            const detail = (await handlers.get("status-detail")?.({
                sessionId: `ses-handler-search-${name.replace(" ", "-")}`,
            })) as unknown as StatusDetail;
            expect({ name, searchAdmission: detail.searchAdmission }).toEqual({
                name,
                searchAdmission: line,
            });
            expect(JSON.stringify(detail)).not.toContain("token=abc");
        }
    });

    test("status-detail carries the memory notice with no summarizer chain, and none under a chain", async () => {
        const refused = { status: "unresolved", reason: "eidnara.jsonc: a comma" } as const;
        for (const [chain, notice, admission] of [
            [{}, MEMORY_EXTRACTION_WAITS_NOTICE],
            [{}, SETTINGS_REFUSED_NOTICE, refused],
            [{ history_summarizer: { model: "provider/summarizer" } }, undefined],
        ] as const) {
            const none = [undefined, undefined, undefined, undefined, undefined] as const;
            const { handlers } = register(chain, DAEMON_STATUS, ...none, admission);
            const detail = (await handlers.get("status-detail")?.({
                sessionId: "ses-handler-memory-notice",
            })) as unknown as StatusDetail;
            expect(detail.memoryNotice).toBe(notice);
            expect(detail.awsCredentials).toBeDefined();
        }
    });

    test("status-detail says why the last reading brought nothing, as it stands when it is asked", async () => {
        const liveSessionState = createLiveSessionState();
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const { handlers } = register(chain, DAEMON_STATUS, liveSessionState);
        const noticeOf = async (sessionId: string) =>
            ((await handlers.get("status-detail")?.({ sessionId })) as unknown as StatusDetail)
                .memoryNotice;
        expect(await noticeOf("ses-none")).toBeUndefined();
        liveSessionState.unlistedReader = "OpenCode does not list that model.";
        expect(await noticeOf("ses-unlisted")).toBe("OpenCode does not list that model.");
        liveSessionState.unlistedReader = undefined;
        expect(await noticeOf("ses-read")).toBeUndefined();
    });

    test("status-detail says what a notice said of the session, ahead of what waits for a model", async () => {
        const liveSessionState = createLiveSessionState();
        liveSessionState.standingNotices.set("ses-stands", "Its requests go out without memory.");
        const { handlers } = register({}, DAEMON_STATUS, liveSessionState);
        const noticeOf = async (sessionId: string) =>
            ((await handlers.get("status-detail")?.({ sessionId })) as unknown as StatusDetail)
                .memoryNotice;
        expect(await noticeOf("ses-stands")).toBe(
            `Its requests go out without memory. ${MEMORY_EXTRACTION_WAITS_NOTICE}`,
        );
        expect(await noticeOf("ses-other")).toBe(MEMORY_EXTRACTION_WAITS_NOTICE);
    });

    test("status-detail counts the typed lines that were passed over, also where the daemon gives no status", async () => {
        const liveSessionState = createLiveSessionState();
        liveSessionState.unreadCommandLines.set("ses-one", new Map([["msg-1", "ship"]]));
        const two = new Map([
            ["msg-1", "ship"],
            ["msg-2", "ship"],
        ]);
        liveSessionState.unreadCommandLines.set("ses-two", two);
        const ONE = "1 typed line was passed over: its command is no longer listed.";
        const TWO = "2 typed lines were passed over: their commands are no longer listed.";
        for (const [status, member, behind] of [
            [DAEMON_STATUS, "memoryNotice", ` ${MEMORY_EXTRACTION_WAITS_NOTICE}`],
            [new Error("no answer"), "stillHolds", ""],
        ] as const) {
            const { handlers } = register({}, status, liveSessionState);
            const said = async (sessionId: string) =>
                ((await handlers.get("status-detail")?.({ sessionId })) as Record<string, unknown>)[
                    member
                ];
            expect(await said("ses-one")).toBe(`${ONE}${behind}`);
            expect(await said("ses-two")).toBe(`${TWO}${behind}`);
            expect(await said("ses-none")).toBe(behind.trim() || undefined);
        }
    });

    // The daemon that cannot read the file either says that capture is off, and a user has to hear why. Rejects a dialog
    // that says it under an answer alone.
    test("status-detail says that memory is off since a settings file cannot be read, or by the switch that somebody wrote", async () => {
        const capture = "Automatic capture is off";
        for (const [unread, said] of [
            [true, "Memory is off (Eidnara cannot read your own file /u/eidnara.jsonc; `eidnara"],
            [
                undefined,
                "Memory is off (memory.enabled = false in your own file /u/eidnara.jsonc), and nothing",
            ],
        ] as const) {
            const source = { tier: "user" as const, shownPath: "/u/eidnara.jsonc", unread };
            const answerTo = async (status: Parameters<typeof register>[1]) => {
                const { handlers } = register(
                    { memory: { enabled: false } },
                    status,
                    undefined,
                    undefined,
                    undefined,
                    undefined,
                    undefined,
                    undefined,
                    { memoryOffSources: [source] },
                );
                const sessionId = "ses-handler-memory-off";
                return (await handlers.get("status-detail")?.({ sessionId })) as never as {
                    memoryNotice?: string;
                    stillHolds?: string;
                };
            };
            const { memoryNotice } = await answerTo({ ...DAEMON_STATUS, capture: "off" });
            expect(memoryNotice).toStartWith(said);
            expect(memoryNotice).toContain(capture);
            const { stillHolds } = await answerTo(new Error("route closed"));
            expect(stillHolds).toStartWith(said);
        }
    });

    test.each(
        CAPTURE_OFF_FILES,
    )("the_status_under_a_projects_no_says_what_can_still_be_read: status-detail, $name", async (files) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-status-capture-off-"));
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = join(root, "config");
        try {
            const file = writeCaptureOffFiles(files, process.env.XDG_CONFIG_HOME, root);
            const { memory, ...sources } = inspectPluginConfig(root).config;
            const liveSessionState = createLiveSessionState();
            liveSessionState.subagentSessions.add("ses-handler-child");
            liveSessionState.subagentSessions.add("ses-handler-child-below");
            // A checkout, and a directory below its root in which no instance runs.
            const below = join(root, "below");
            for (const made of [join(root, ".git"), below]) mkdirSync(made);
            const { handlers } = register(
                { memory },
                { ...DAEMON_STATUS, capture: "off" },
                liveSessionState,
                undefined,
                undefined,
                root,
                (id) => (id.endsWith("below") ? below : root),
                undefined,
                sources,
            );
            const noticeOf = async (sessionId: string) =>
                ((await handlers.get("status-detail")?.({ sessionId })) as unknown as StatusDetail)
                    .memoryNotice;
            const user = join(root, "config", "eidnara", "eidnara.jsonc");
            const both = { user, project: file };
            for (const sessionId of ["ses-handler-capture-off", "ses-handler-below"])
                expect([sessionId, await noticeOf(sessionId)]).toEqual([
                    sessionId,
                    `${switchesSaid(files, both)} ${saidWhileOff(files, files.said(file), both)}`,
                ]);
            // A subagent's words are never taken, so nothing says that they can be read later, and its file is named.
            const own =
                "Automatic capture is off: it takes nothing from what you say in this session now.";
            for (const sessionId of ["ses-handler-child", "ses-handler-child-below"])
                expect([sessionId, await noticeOf(sessionId)]).toEqual([
                    sessionId,
                    `${switchesSaid(files, both)} ${saidWhileOff(files, own, both)}`,
                ]);
        } finally {
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status-detail says how many messages wait for a model, and since when", async () => {
        const waiting_messages = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const counts = " A long one counts as several.";
        for (const [config, said, admission] of [
            [
                chain,
                "One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.",
            ],
            [{}, MEMORY_EXTRACTION_WAITS_NOTICE],
            // The loader gives no chain for a file that is refused.
            [
                {},
                "Eidnara's settings are refused as they stand. `eidnara doctor` names the file and the reason. Put it right and start again.",
                { status: "unresolved", reason: "eidnara.jsonc: a comma" },
            ],
        ] as const) {
            const none = [undefined, undefined, undefined, undefined, undefined] as const;
            const status = { ...DAEMON_STATUS, waiting_messages };
            const { handlers } = register(config, status, ...none, admission);
            const detail = (await handlers.get("status-detail")?.({
                sessionId: "ses-handler-waiting-messages",
            })) as unknown as StatusDetail;
            expect(detail.memoryNotice).toStartWith(
                "2 messages wait to be read for memory, the oldest",
            );
            expect(detail.memoryNotice).toEndWith(`${counts} ${said}`);
        }
    });

    test("status-detail tells a session with a name what waits under none", async () => {
        const waiting_under_no_name = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const { handlers } = register(chain, { ...DAEMON_STATUS, waiting_under_no_name });
        const detail = (await handlers.get("status-detail")?.({
            sessionId: "ses-handler-under-no-name",
        })) as unknown as StatusDetail;
        expect(detail.memoryNotice).toStartWith("2 messages from sessions here with no name set (");
    });

    test("status-detail names an archive's end where the daemon calls capture off, as it does for an archived project", async () => {
        const waiting_under_no_name = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const status = { ...DAEMON_STATUS, waiting_under_no_name, capture: "off" };
        const { handlers } = register(chain, status);
        const detail = (await handlers.get("status-detail")?.({
            sessionId: "ses-handler-archived",
        })) as unknown as StatusDetail;
        expect(detail.memoryNotice).toEndWith(
            " No session reads them while capture is off. To have them read, turn capture on (or have the project's memory restored, if its operator archived it), take the name out, restart and open a session here; what comes of them is kept for the project.",
        );
    });

    test("status-detail tells what waits under no name of the folder that OpenCode named alone", async () => {
        const waiting_under_no_name = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const status = { ...DAEMON_STATUS, waiting_under_no_name };
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const elsewhere = () => "/named/elsewhere";
        const pinnedFirst = (sessionId: string) => {
            const live = createLiveSessionState();
            live.sessionDirectoryBySession.set(sessionId, "/pinned/first");
            return live;
        };
        const open = (live = createLiveSessionState(), named?: () => string) =>
            register(chain, status, live, undefined, undefined, undefined, named);
        for (const [sessionId, { handlers, calls }, isShown] of [
            ["ses-unnamed", registerUnnamed(chain, status), false],
            // A session of an instance here, and one of a folder that no instance here runs.
            ["ses-pinned", open(pinnedFirst("ses-pinned")), false],
            ["ses-pinned-away", open(pinnedFirst("ses-pinned-away"), elsewhere), false],
            ["ses-named-away", open(undefined, elsewhere), true],
        ] as const) {
            const detail = await handlers.get("status-detail")?.({ sessionId });
            expect(calls).toContain("session.status");
            const { memoryNotice = "" } = detail as unknown as StatusDetail;
            expect([sessionId, memoryNotice.includes("with no name set")]).toEqual([
                sessionId,
                isShown,
            ]);
        }
    });

    test("status-detail names what capture gave up on", async () => {
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const { handlers } = register(chain, { ...DAEMON_STATUS, given_up: 1 });
        const detail = (await handlers.get("status-detail")?.({
            sessionId: "ses-handler-loss",
        })) as unknown as StatusDetail;
        expect(detail.memoryNotice).toStartWith("Eidnara gave up on 1 message or part of a long");
    });

    test("status-detail says how many messages of all projects rest, and a poll of the sidebar asks for no queue", async () => {
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        const waiting_messages = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        const noticeWith = async (
            status: object,
            captureQueue?: RustModeModuleClient["captureQueue"],
        ) => {
            const { handlers, client } = register(chain, { ...DAEMON_STATUS, ...status });
            Object.assign(client, { captureQueue });
            const read = async (method: string) =>
                (await handlers.get(method)?.({
                    sessionId: "ses-rests",
                })) as unknown as StatusDetail;
            await read("sidebar-snapshot");
            const polled = asked;
            return { polled, notice: (await read("status-detail")).memoryNotice };
        };
        let asked = 0;
        const rests = async () => {
            asked += 1;
            return { ...CAPTURE_QUEUE, paused: 1 };
        };
        const today = await noticeWith({ waiting_messages });
        const resting = await noticeWith({ waiting_messages }, rests);
        expect([resting.polled, asked]).toEqual([0, 1]);
        expect(resting.notice).toBe(`${today.notice} ${ONE_RESTS}`);
        expect((await noticeWith({}, rests)).notice).toBe(ONE_RESTS);
        const late = await noticeWith({ waiting_messages }, async () => undefined);
        expect(late.notice).toBe(today.notice);
    });

    test("status-detail asks for the queue once the status has come, and not where that took two seconds", async () => {
        let now = 0;
        const clock = spyOn(performance, "now").mockImplementation(() => now);
        try {
            for (const [statusMs, order] of [
                [1_999, ["status", "queue"]],
                [2_000, ["status"]],
            ] as const) {
                const { handlers, client } = register({}, DAEMON_STATUS);
                const { call } = client;
                const came: string[] = [];
                Object.assign(client, {
                    call: async (...args: Parameters<typeof call>) => {
                        // The questions of the folder, which lies below this checkout's root, are no status.
                        if (asksOfFolder(args[0].method, args[0].body)) return call(...args);
                        await Bun.sleep(1);
                        now += statusMs;
                        came.push("status");
                        return call(...args);
                    },
                    captureQueue: async () => void came.push("queue"),
                });
                const detail = await handlers.get("status-detail")?.({ sessionId: "ses-late" });
                expect(detail?.error).toBeUndefined();
                expect(came).toEqual([...order]);
            }
        } finally {
            clock.mockRestore();
        }
    });

    test("status-detail reads the status again where an event of the session came while it asked for the queue", async () => {
        const { handlers, client, calls } = register({}, DAEMON_STATUS);
        const { call } = client;
        let segments = 4;
        Object.assign(client, {
            call: async (...args: Parameters<typeof call>) => {
                await call(...args);
                return { result: { ...DAEMON_STATUS, history_segment_count: segments } };
            },
            captureQueue: async () => {
                segments = 9;
                clearSessionPollCaches("ses-changed");
                return undefined;
            },
        });
        const detail = await handlers.get("status-detail")?.({ sessionId: "ses-changed" });
        expect([detail?.history_segmentCount, calls.length]).toEqual([9, 2]);
    });

    // A cache drops an answer two seconds after it came, so the second read can go to the daemon with no event at all. Here
    // the caches are emptied in place of that wait.
    test("status-detail keeps the status it holds where the second read is late or fails", async () => {
        let now = 0;
        const clock = spyOn(performance, "now").mockImplementation(() => now);
        const chain = { history_summarizer: { model: "provider/summarizer" } };
        try {
            for (const [sessionId, queueCame, second] of [
                ["ses-slow", 2_000, () => new Promise<never>(() => undefined)],
                ["ses-gone", 0, () => Promise.reject(new Error("the daemon is gone"))],
                // A second event of the session, during the second read.
                ["ses-twice", 0, async () => clearSessionPollCaches("ses-twice")],
            ] as const) {
                now = 0;
                const { handlers, client, calls } = register(chain, DAEMON_STATUS);
                const { call } = client;
                Object.assign(client, {
                    call: async (...args: Parameters<typeof call>) => {
                        const answer = await call(...args);
                        if (calls.length === 1 || asksOfFolder(args[0].method, args[0].body))
                            return answer;
                        await second();
                        return { result: { ...DAEMON_STATUS, history_segment_count: 9 } };
                    },
                    captureQueue: async () => {
                        now = queueCame;
                        clearSessionPollCaches(sessionId);
                        return { ...CAPTURE_QUEUE, paused: 1 };
                    },
                });
                const detail = await handlers.get("status-detail")?.({ sessionId });
                expect([detail?.error, detail?.history_segmentCount, calls.length]).toEqual([
                    undefined,
                    4,
                    2,
                ]);
                expect(detail?.memoryNotice).toBe(ONE_RESTS);
            }
        } finally {
            clock.mockRestore();
        }
    });

    // A memory read that fails rejects nothing: it answers with its state and no rows.
    test("status-detail keeps the memories it holds where the second read brings none, and takes the second status", async () => {
        const SEARCH = "explicit_search";
        const more = (kernel: FakeKernel) => {
            const third = { decision_kind: "PROJECT_RULES", summary: "Use tabs." };
            kernel.seedDecision({ object_id: `mem_${"c".repeat(32)}`, ...third });
        };
        const fails = (kernel: FakeKernel) =>
            kernel.surfaceStates.set(SEARCH, unavailable("store_unavailable"));
        const unjudged = (kernel: FakeKernel) => {
            more(kernel);
            kernel.gatedSurfaceStates.set(SEARCH, unavailable("no_required_consumer"));
        };
        for (const [sessionId, changes, shown] of [
            ["ses-store-failed", fails, [2, "available"]],
            // The second read is the one shown where it brings the memories, under this state too.
            ["ses-more", more, [3, "available"]],
            ["ses-unjudged", unjudged, [3, "unavailable:no_required_consumer"]],
        ] as const) {
            const kernel = new FakeKernel();
            seedMemories(kernel);
            const reads = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
                async (request) => kernel.reply(request),
            );
            try {
                const host = { connection_file: import.meta.path };
                const { handlers, client, calls } = register({ host }, DAEMON_STATUS);
                const { call } = client;
                let segments = 4;
                Object.assign(client, {
                    call: async (...args: Parameters<typeof call>) => {
                        await call(...args);
                        return { result: { ...DAEMON_STATUS, history_segment_count: segments } };
                    },
                    captureQueue: async () => {
                        segments = 9;
                        changes(kernel);
                        clearSessionPollCaches(sessionId);
                        return undefined;
                    },
                });
                const detail = await handlers.get("status-detail")?.({ sessionId });
                expect([detail?.memoryCount, detail?.memoryState]).toEqual([...shown]);
                expect([detail?.history_segmentCount, calls.length]).toEqual([9, 2]);
            } finally {
                clearSessionPollCaches(sessionId);
                reads.mockRestore();
            }
        }
    });

    test("status-detail says that capture is on, and not where this instance was started with it off", async () => {
        for (const auto_capture of [true, false]) {
            const config = {
                history_summarizer: { model: "provider/summarizer" },
                memory: { auto_capture },
            };
            const { handlers } = register(config, { ...DAEMON_STATUS, capture: "on" });
            const detail = (await handlers.get("status-detail")?.({
                sessionId: `ses-handler-capture-${auto_capture}`,
            })) as unknown as StatusDetail;
            expect(detail.captureStatus?.startsWith("Capture is on: ") === true).toBe(auto_capture);
            expect(detail.memoryNotice).toBe(auto_capture ? undefined : CAPTURE_OFF);
        }
    });

    test.each(
        SWITCHED_OFF_ROWS,
    )("status-detail names each switch that is off: $name", async (row) => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-status-switches-")));
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = join(root, "config");
        try {
            const directory = join(root, "project");
            mkdirSync(directory);
            const user = join(root, "config", "eidnara", "eidnara.jsonc");
            const project = join(directory, ".eidnara", "eidnara.jsonc");
            const edit = row.write({ user, project });
            const startMark = userFileMark();
            const loaded = inspectPluginConfig(directory);
            const { memory, compaction, history_summarizer } = loaded.config;
            const ask = async (status: RustSessionStatus | Error) => {
                const { handlers } = register(
                    { memory, compaction, history_summarizer },
                    status,
                    undefined,
                    pluginFoldAuthority(directory, loaded, () => {}),
                    undefined,
                    directory,
                    (id) => (id === "ses-elsewhere" ? root : directory),
                    undefined,
                    { ...loaded.config, startMark },
                );
                await handlers.get("status-detail")?.({ sessionId: "ses-before-the-edit" });
                edit?.();
                // No switch of this project's file is named in a session of another one.
                const elsewhere = await handlers.get("status-detail")?.({
                    sessionId: "ses-elsewhere",
                });
                expect(JSON.stringify(elsewhere)).not.toContain("Switched off in the project's");
                return await handlers.get("status-detail")?.({ sessionId: "ses-switches" });
            };
            const detail = (await ask({
                ...DAEMON_STATUS,
                ...row.status(user),
            })) as unknown as StatusDetail;
            const said = `${detail.captureStatus} ${detail.memoryNotice}`;
            const words = row.said({ user, project, harness: "OpenCode" });
            for (const word of words) expect(said).toContain(word);
            // No file is told of twice, and none that is not expected.
            const told = words.filter((it) => it.startsWith("Switched off in"));
            expect(said.split("Switched off in")).toHaveLength(told.length + 1);
            for (const word of row.unsaid) expect(said).not.toContain(word);
            // A daemon that gives no answer takes none of the files' words with it.
            const failed = await ask(new Error("the daemon gave no answer"));
            expect(failed?.error).toBeString();
            for (const word of told) expect(failed?.stillHolds).toContain(word);
        } finally {
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    // Rejects the answer of a moment before an edit, which says that capture is on beside the switch that the edit turned off.
    test.each([
        ["tells of its routes", 1],
        ["tells of none", 0],
    ])("status-detail has the daemon look again once the user's file was edited, and not before: a client that %s", async (_client, opening) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-status-edited-"));
        let clock: { mockRestore(): void } | undefined;
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = root;
        try {
            const file = join(root, "eidnara", "eidnara.jsonc");
            mkdirSync(join(root, "eidnara"));
            writeFileSync(file, "{}");
            const { handlers, looks, client } = register({}, { ...DAEMON_STATUS, capture: "on" });
            const ask = () =>
                handlers.get("status-detail")?.({ sessionId: `ses-looked-again-${opening}` });
            // The first question opens the session's route, and its two reads are one look all the same.
            if (opening) client.hasSessionRoute = () => looks.length > 0;
            client.captureQueue = async () => undefined;
            // The answer is kept for two seconds of the clock, which stands still here.
            const at = Date.now();
            clock = spyOn(Date, "now").mockImplementation(() => at);
            await ask();
            expect(looks).toEqual([true]);
            await ask();
            await ask();
            expect(looks).toHaveLength(1 + opening);
            writeFileSync(file, '{ "memory": { "auto_capture": false } }');
            await ask();
            expect(looks).toHaveLength(2 + opening);
        } finally {
            clock?.mockRestore();
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status-detail shows what else the daemon says where its summary is no text", async () => {
        const status = { ...DAEMON_STATUS, capture: "on", summary: { toString: null } } as never;
        const answer = await register({}, status).handlers.get("status-detail")?.({
            sessionId: "ses-summary-no-text",
        });
        expect((answer as unknown as StatusDetail).captureStatus).toStartWith("Capture is on");
    });

    const CAPTURE_ON =
        "Capture is on: Eidnara takes in what you say in this session for memory. No name is in force, so it is kept for the project, and any session of the project can be given it.";
    const UNANSWERED =
        "Eidnara cannot tell now whether capture is on, since your settings file gave no answer in time.";
    const REFUSED =
        "Capture is refused for this session: Eidnara took what was said in it earlier for another folder, or under another name than the one it has now, or under none. So its messages are not queued for new memory. To save memory here, start a new session.";
    const PROJECT_OFF =
        "Automatic capture is off for this project (FILE). What you say here can still be read into memory later, once that line is taken out of the file; a no in your own file keeps it out.";
    test.each<[string, string | undefined, string[], string[]]>([
        // The daemon's answer, and what the dialog says while the project's line stands and once it is out.
        ["the user's own", "on", [CAPTURE_OFF], [CAPTURE_ON]],
        [
            "the user's own with no summarizer model",
            "on",
            [CAPTURE_OFF],
            [CAPTURE_ON, MEMORY_EXTRACTION_WAITS_NOTICE],
        ],
        ["the user's own", "unanswered", [CAPTURE_OFF], [UNANSWERED]],
        ["the user's own", "refused", [CAPTURE_OFF], [REFUSED]],
        ["the user's own", "off", [PROJECT_OFF], [PROJECT_OFF]],
        ["the user's own", undefined, [], []],
        ["a subagent's", "on", [], []],
        ["a subagent's", "unanswered", [], []],
        ["a subagent's", "refused", [], []],
    ])("status-detail in a session of %s where the daemon says %s, as the project's file stands", async (whose, capture, under, out) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-status-capture-switch-"));
        const hostFlag = process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = join(root, "config");
        try {
            const model = whose.endsWith("no summarizer model") ? undefined : "provider/summarizer";
            const chain = model === undefined ? {} : { history_summarizer: { model } };
            const directory = join(root, "project");
            const file = writeCaptureOffFiles(
                {
                    name: "the project's line",
                    beside: chain,
                    project: { auto_capture: false },
                    said: () => "",
                },
                process.env.XDG_CONFIG_HOME,
                directory,
            );
            const { memory, memoryOffSources, captureOffSources, isOffByUser } =
                inspectPluginConfig(directory).config;
            const startMark = userFileMark();
            const sessionId = `ses-handler-switch-${whose}-${capture}`;
            const live = createLiveSessionState();
            if (whose === "a subagent's") live.subagentSessions.add(sessionId);
            const { handlers } = register(
                { memory, ...chain },
                { ...DAEMON_STATUS, capture },
                live,
                undefined,
                undefined,
                directory,
                undefined,
                undefined,
                { memoryOffSources, captureOffSources, isOffByUser, startMark },
            );
            const said = async () => {
                const answer = await handlers.get("status-detail")?.({ sessionId });
                const detail = answer as unknown as StatusDetail;
                // A status that failed says nothing of capture either.
                expect(detail.inputTokens).toBe(42_000);
                const texts = [detail.captureStatus, detail.memoryNotice];
                return texts.flatMap((text) => text?.replace(file, "FILE") ?? []);
            };
            expect(await said()).toEqual(under);
            rmSync(file);
            expect(await said()).toEqual(out);
            // Text that goes under another folder's route is held back, also where OpenCode names this one by now.
            live.sessionDirectoryBySession.set(sessionId, root);
            expect(await said()).toEqual(under);
            live.sessionDirectoryBySession.set(sessionId, directory);
            // Under the host's flag the plugin hands nothing in, whatever the files say.
            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "1";
            expect(await said()).toEqual(under);
            // So it is once the user's own file says no at its top.
            delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
            writeFileSync(
                join(root, "config", "eidnara", "eidnara.jsonc"),
                JSON.stringify({ ...chain, enabled: false }),
            );
            const own = `Switched off in your own file ${join(root, "config", "eidnara", "eidnara.jsonc")}: \`enabled: false\`.`;
            // With a no of the user's own, nothing tells what can be read later once the project's line is out.
            const behind = under.map((text) => (text === PROJECT_OFF ? CAPTURE_OFF : text));
            expect(await said()).toEqual([[own, ...behind].join(" ")]);
        } finally {
            if (hostFlag === undefined) delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
            else process.env.OPENCODE_DISABLE_PROJECT_CONFIG = hostFlag;
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    const USER_CONFIG = "/home/u/.config/eidnara/eidnara.jsonc";
    const statusWith = (summary: string): RustSessionStatus => ({ ...DAEMON_STATUS, summary });
    const foldAuthority = (
        raised: ConflictWarning[],
        onReadDisk: () => void = () => {},
    ): PluginFoldAuthority => ({
        startup: { kind: "native", reason: "no summarizer model is configured" },
        userConfigPath: USER_CONFIG,
        readDisk: () => {
            onReadDisk();
            return { kind: "native", reason: "no summarizer model is configured" };
        },
        publish: (conflict) => {
            if (conflict) raised.push(conflict);
        },
    });

    /** `foldAuthority()` with every call of its publisher recorded, also one that clears a warning. */
    function recordedAuthority() {
        const published: [ConflictWarning | undefined, string][] = [];
        const authority: PluginFoldAuthority = {
            ...foldAuthority([]),
            publish: (...call) => {
                published.push(call);
            },
        };
        return { authority, published };
    }

    // Rejects the sentence where no summary can come, and its loss where a model is asked.
    test("status-detail says that a session is still summarized while capture is off only where a summary can come", async () => {
        const summary = "fold authority eidnara; user config none; session ses: idle";
        const off =
            "Automatic capture is off: it takes nothing from what you say in this session now.";
        const both = `${off} A long session is still summarized by the summarizer model where summaries are on, and what you type is still kept with its history.`;
        const [here, nowhere] = [process.cwd(), join(tmpdir(), "eidnara-no-instance")];
        for (const [at, foldsNothing, startup, sessionId, said] of [
            [here, false, "eidnara", "ses-main", both],
            [here, true, "eidnara", "ses-main", off],
            [here, false, "native", "ses-main", off],
            [here, false, "eidnara", "ses-child", off],
            // The daemon that answers for a session of no instance is the one that this instance speaks with.
            [nowhere, false, "eidnara", "ses-elsewhere", both],
            [nowhere, true, "eidnara", "ses-elsewhere", off],
        ] as const) {
            const live = createLiveSessionState();
            live.foldsNothing = () => foldsNothing;
            live.subagentSessions.add("ses-child");
            const authority = {
                ...foldAuthority([]),
                startup: { kind: startup, reason: "a cause" },
            };
            const status = { ...DAEMON_STATUS, capture: "off" as const, summary };
            const { handlers } = register({}, status, live, authority, undefined, here, () => at);
            const detail = (await handlers.get("status-detail")?.({
                sessionId,
            })) as never as StatusDetail;
            expect([at, foldsNothing, startup, sessionId, detail.memoryNotice]).toEqual([
                at,
                foldsNothing,
                startup,
                sessionId,
                said,
            ]);
            // A daemon answers the same for a session with `compaction.edits` alone, which nothing summarizes: the
            // sentence names its condition, and none says flatly that the session is summarized.
            expect(detail.memoryNotice).not.toContain("summarized by the summarizer model,");
            if (said === both) expect(detail.memoryNotice).toContain("where summaries are on");
        }
        // A session of another instance goes by that one's.
        const [mine, theirs] = [createLiveSessionState(), createLiveSessionState()];
        mine.foldsNothing = () => true;
        const authority = {
            ...foldAuthority([]),
            startup: { kind: "eidnara" as const, reason: "a cause" },
        };
        const status = { ...DAEMON_STATUS, capture: "off" as const, summary };
        const ends = new AbortController();
        const there = tmpdir();
        register({}, status, theirs, authority, ends.signal, there, () => there);
        const { handlers } = register({}, status, mine, authority, undefined, here, () => there);
        const detail = await handlers.get("status-detail")?.({ sessionId: "ses-theirs" });
        expect((detail as never as StatusDetail).memoryNotice).toBe(both);
        ends.abort();
    });

    test("a pending authority reaches both RPCs, and the poll alone raises a warn conflict", async () => {
        const { authority, published } = recordedAuthority();
        const { handlers } = register(
            {},
            statusWith(
                `fold authority eidnara; fold authority pending native: another binding is open on this session; user config ${USER_CONFIG}; session ses (last active 0s ago): idle`,
            ),
            createLiveSessionState(),
            authority,
        );
        const sessionId = "ses-handler-fold-pending";

        const detail = (await handlers.get("status-detail")?.({
            sessionId,
        })) as unknown as StatusDetail;
        // The status that a user opens writes nothing. The poll raises the warning.
        expect(published).toEqual([]);
        const snapshot = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;

        expect(snapshot.inputTokens).toBe(42_000);
        expect(snapshot.fold_authority?.applied).toBe("eidnara");
        expect(snapshot.fold_authority?.pending?.target).toBe("native");
        expect(snapshot.fold_authority?.label).toBe(
            "fold authority pending native: restart other OpenCode instances",
        );
        expect(detail.fold_authority).toMatchObject(snapshot.fold_authority ?? {});
        expect(detail.foldAuthorityLines).toContain(
            "- Daemon applied (session.status): Eidnara folds",
        );
        expect(detail.foldAuthorityLines).toContain(
            "- Plugin startup: OpenCode's native compaction folds (no summarizer model is configured)",
        );
        expect(published).toEqual([[expect.objectContaining({ disposition: "warn" }), sessionId]]);
        expect(published[0]?.[0]?.reasons[0]).toStartWith(
            "authority pending: restart other OpenCode instances",
        );
    });

    test("the sidebar poll leaves the configuration on disk unread while the status detail shows it", async () => {
        let diskReads = 0;
        const { handlers } = register(
            {},
            statusWith(
                `fold authority native; user config ${USER_CONFIG}; session ses (last active 0s ago): idle`,
            ),
            createLiveSessionState(),
            foldAuthority([], () => {
                diskReads += 1;
            }),
        );
        const sessionId = "ses-handler-fold-disk";

        const snapshot = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;
        expect(diskReads).toBe(0);
        expect(snapshot.fold_authority?.disk).toBeUndefined();

        const detail = (await handlers.get("status-detail")?.({
            sessionId,
        })) as unknown as StatusDetail;
        expect(diskReads).toBe(1);
        expect(detail.foldAuthorityLines).toContain(
            "- Compaction is disabled: no summarizer model is configured; run `eidnara setup`, answer `Choose a summarizer model`, and restart",
        );
        expect(detail.foldAuthorityLines).toContain(
            "- On disk: OpenCode's native compaction folds (no summarizer model is configured)",
        );
    });

    test("says who compacts where the agent has its drops alone, and not that compaction is disabled", async () => {
        for (const [applied, isSaid] of [
            ["eidnara", true],
            ["native", false],
        ] as const) {
            const { handlers } = register(
                {},
                statusWith(`fold authority ${applied}; user config none; session ses: idle`),
                createLiveSessionState(),
                { ...foldAuthority([]), editsAlone: true },
            );
            const detail = (await handlers.get("status-detail")?.({
                sessionId: `ses-handler-edits-${applied}`,
            })) as unknown as StatusDetail;
            const lines = detail.foldAuthorityLines ?? [];
            const said =
                "- Eidnara makes no summary here; the agent can drop tool output, and OpenCode compacts.";
            expect(lines.includes(said)).toBe(isSaid);
            expect(lines.some((line) => line.startsWith("- Compaction is disabled"))).toBe(!isSaid);
        }
    });

    test("a stalled summarizer and an unknown daemon path render without a conflict", async () => {
        const { authority, published } = recordedAuthority();
        const { handlers } = register(
            {},
            statusWith(
                "fold authority eidnara, summarizer stalled (no models at the last pass); user config none; session ses (last active 0s ago): last history_summarizer: no fire: no_models, publish failures: 0",
            ),
            createLiveSessionState(),
            authority,
        );

        const sessionId = "ses-handler-fold-stalled";
        await handlers.get("status-detail")?.({ sessionId });
        expect(published).toEqual([]);
        const snapshot = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;

        expect(snapshot.fold_authority?.stalled).toBe(true);
        expect(snapshot.fold_authority?.pending).toBeUndefined();
        expect(snapshot.fold_authority?.daemon_user_config).toBeUndefined();
        expect(snapshot.fold_authority?.label).toBe(
            "summarizer stalled at the last pass: no summarizer model",
        );
        // The poll says that there is no warning, which takes an earlier one away.
        expect(published).toEqual([[undefined, sessionId]]);
    });

    test("a poll shows a session by the live state of its own directory, whichever terminal asks", async () => {
        const status = {
            usage: { current_total_input_tokens: 16_000, context_limit_tokens: 40_000 },
        };
        const open = (directory: string, contextLimit: number) => {
            const live = createLiveSessionState();
            live.modelLimits.table = new Map([["local/m", { contextLimit }]]);
            const lifetime = new AbortController();
            const named = (sessionId: string) =>
                sessionId === "ses-here" ? "/work/terminal" : "/work/other";
            const signal = lifetime.signal;
            const { handlers } = register({}, status, live, undefined, signal, directory, named);
            const poll = async (sessionId: string, of: string) => {
                const params = { sessionId, directory: of };
                const sidebar = await handlers.get("sidebar-snapshot")?.(params);
                const detail = await handlers.get("status-detail")?.(params);
                const { contextLimit: limit, usagePercentage } =
                    sidebar as never as SidebarSnapshot;
                const { windowGeometry } = detail as never as StatusDetail;
                return { limit, usagePercentage, window: windowGeometry?.usableSoft };
            };
            return { live, lifetime, poll };
        };
        const terminal = open("/work/terminal", 64_000);
        const other = open("/work/other", 32_000);
        const model = { providerID: "local", modelID: "m" };
        terminal.live.liveModelBySession.set("ses-here", model);
        other.live.liveModelBySession.set("ses-there", model);
        // The terminal's instance finds the model of any session in OpenCode's database.
        terminal.live.liveModelBySession.set("ses-there", model);
        terminal.live.liveModelBySession.set("ses-later", model);
        try {
            const here = await terminal.poll("ses-here", "/work/terminal");
            expect(here).toEqual({ limit: 40_000, usagePercentage: 40, window: 64_000 });
            const usage = { percentage: 50, inputTokens: 16_000 };
            other.live.contextUsageBySession.set("ses-there", { usage, updatedAt: 1, model });
            const there = await terminal.poll("ses-there", "/work/other");
            expect(there).toEqual({ limit: 32_000, usagePercentage: 50, window: 32_000 });
        } finally {
            other.lifetime.abort();
        }
        // No instance runs the directory any more: the daemon's own numbers, and not the terminal's.
        const gone = await terminal.poll("ses-later", "/work/other");
        expect(gone).toEqual({ limit: 40_000, usagePercentage: 40, window: undefined });
        terminal.lifetime.abort();
    });

    describe("a session of another directory than the terminal's", () => {
        const work = mkdtempSync(join(tmpdir(), "rpc-handlers-owner-"));
        const [terminalAt, otherAt, link] = ["terminal", "other", "link"].map((name) =>
            join(work, name),
        ) as [string, string, string];
        mkdirSync(terminalAt);
        mkdirSync(otherAt);
        symlinkSync(otherAt, link);
        afterAll(() => rmSync(work, { recursive: true, force: true }));

        /** The terminal's instance and the one of the session's directory, each with settings that the other lacks. */
        function two(
            named: (sessionId: string) => string | null,
            status: { summary?: string; capture?: "on" | "off" | "refused" } = {},
            /** With these the user's own file holds `memory.enabled` `false` too, or it or the terminal's project file is unread. */
            memoryOff?: { user: string; unread?: "user" | "project" },
        ) {
            const ends = new AbortController();
            const instance = (
                directory: string,
                percentage: number,
                settings: Record<string, unknown>,
            ) => {
                const shownPath = join(directory, "eidnara.jsonc");
                const live = createLiveSessionState();
                const { authority, published } = recordedAuthority();
                const { handlers, calls } = register(
                    { execute_threshold_percentage: percentage, ...settings },
                    { ...DAEMON_STATUS, summary: "", ...status },
                    live,
                    authority,
                    ends.signal,
                    directory,
                    named,
                    undefined,
                    {
                        captureOffSources: [{ tier: "project", shownPath }],
                        ...(memoryOff && {
                            isOffByUser: true,
                            memoryOffSources: [
                                {
                                    tier: "user",
                                    shownPath: memoryOff.user,
                                    ...(memoryOff.unread === "user" && { unread: true }),
                                },
                                {
                                    tier: "project",
                                    shownPath,
                                    ...(directory === terminalAt &&
                                        memoryOff.unread === "project" && { unread: true }),
                                },
                            ],
                        }),
                    },
                );
                return { live, handlers, calls, published };
            };
            const chain = { history_summarizer: { model: "provider/summarizer" } };
            const terminal = instance(terminalAt, 70, { memory: { enabled: false } });
            const other = instance(otherAt, 40, {
                ...chain,
                cache_ttl: "10m",
                ...(memoryOff && { memory: { enabled: false } }),
            });
            const poll = async (sessionId: string) => {
                const params = { sessionId, directory: terminalAt };
                const snapshot = await terminal.handlers.get("sidebar-snapshot")?.(params);
                const detail = await terminal.handlers.get("status-detail")?.(params);
                const { memoryState, fold_authority } = snapshot as never as SidebarSnapshot;
                const shown = detail as never as StatusDetail;
                return {
                    threshold: shown.executeThreshold,
                    ttl: shown.cacheTtl,
                    memory: memoryState,
                    notice: shown.memoryNotice,
                    child: shown.isSubagent,
                    authority: fold_authority !== undefined,
                    compaction: shown.compaction_enabled,
                };
            };
            return { terminal, other, poll, end: () => ends.abort() };
        }
        const OF_OTHER = {
            threshold: 40,
            ttl: "10m",
            memory: "unavailable:daemon_absent",
            notice: undefined,
            child: false,
            authority: true,
            compaction: true,
        };
        const OF_NOBODY = { ...OF_OTHER, threshold: 65, ttl: "5m", authority: false };

        test("is shown by the settings, the memory and the fold authority of its own, asked through a link too", async () => {
            for (const at of [otherAt, `${otherAt}/`, link]) {
                const { terminal, other, poll, end } = two(() => at);
                try {
                    const sessionId = `ses-owned-${at.length}`;
                    expect(await poll(sessionId)).toEqual(OF_OTHER);
                    const both = ["session.status", "session.status"];
                    expect([terminal.calls, other.calls]).toEqual([[], both]);
                    expect(terminal.published).toEqual([]);
                    expect(other.published).toEqual([[undefined, sessionId]]);
                } finally {
                    end();
                }
            }
        });

        test("is told of the file of its own project that turned capture off, and of none where no instance runs it", async () => {
            for (const [at, said] of [
                [
                    otherAt,
                    `Automatic capture is off for this project (${join(otherAt, "eidnara.jsonc")}).`,
                ],
                [join(work, "elsewhere"), "Automatic capture is off: it takes nothing"],
            ] as const) {
                const { poll, end } = two(() => at, { capture: "off" });
                expect((await poll(`ses-off-${at.length}`)).notice).toStartWith(said);
                end();
            }
            // Nothing that is said in a subagent's session is ever taken.
            const { terminal, other, poll, end } = two(() => otherAt, { capture: "off" });
            for (const { live } of [terminal, other]) live.subagentSessions.add("ses-off-child");
            expect((await poll("ses-off-child")).notice).toStartWith(
                "Automatic capture is off: it takes nothing",
            );
            end();
        });

        // Rejects the terminal's project file in the dialog of a session of another project, and a user's no that is lost there.
        test("is told of the user's own file that turned memory off wherever it runs, and of its own project's file alone", async () => {
            const user = "in your own file /u/eidnara.jsonc";
            const and = (at: string) =>
                `${user} and in the project's file ${join(at, "eidnara.jsonc")}`;
            // Below the root of the terminal's own project, where no instance runs.
            const beside = join(terminalAt, "beside");
            for (const made of [join(terminalAt, ".git"), beside]) mkdirSync(made);
            for (const [at, said, unread] of [
                [otherAt, `memory.enabled = false ${and(otherAt)}`],
                [beside, `memory.enabled = false ${and(terminalAt)}`],
                [join(work, "elsewhere"), `memory.enabled = false ${user}`],
                [null, `memory.enabled = false ${user}`],
                // Another project's file that cannot be read takes nothing from the user's own no.
                [join(work, "elsewhere"), `memory.enabled = false ${user}`, "project"],
                [
                    beside,
                    `Eidnara cannot read the project's file ${join(terminalAt, "eidnara.jsonc")}; \`eidnara doctor\` says why, and memory.enabled = false ${user}`,
                    "project",
                ],
                // The user's own file counts there also where it cannot be read.
                [
                    join(work, "elsewhere"),
                    "Eidnara cannot read your own file /u/eidnara.jsonc; `eidnara doctor` says why",
                    "user",
                ],
            ] as const) {
                const memoryOff = { user: "/u/eidnara.jsonc", ...(unread && { unread }) };
                const { poll, end } = two(() => at, { capture: "off" }, memoryOff);
                const { notice } = await poll(`ses-memory-off-${at?.length}`);
                expect(notice).toStartWith(`Memory is off (${said}), and`);
                end();
                // The daemon's "on" for the session ends what an instance that does not run it read, and so does its
                // "refused", which it says only where memory and capture were on at the bind. No word of it ends nothing.
                for (const status of [{ capture: "on" }, { capture: "refused" }, {}] as const) {
                    const now = two(() => at, status, memoryOff);
                    const later = await now.poll(`ses-memory-now-${at?.length}`);
                    const isSaid = at === otherAt || !("capture" in status);
                    expect(`${later.notice}`.startsWith(`Memory is off (${said})`)).toBe(isSaid);
                    now.end();
                }
            }
        });

        test("is said to be captured or not by the instance that runs it alone", async () => {
            for (const [at, said] of [
                [otherAt, CAPTURE_ON],
                [join(work, "elsewhere"), undefined],
            ] as const) {
                const { terminal, end } = two(() => at, { capture: "on" });
                const params = { sessionId: `ses-on-${at.length}`, directory: terminalAt };
                const answer = await terminal.handlers.get("status-detail")?.(params);
                const detail = answer as never as StatusDetail;
                expect(detail.inputTokens).toBe(42_000);
                expect([detail.captureStatus, detail.memoryNotice]).toEqual([said, undefined]);
                end();
            }
            // One that its own instance remembers as deleted is offered no more, whatever the daemon would take.
            const { terminal, other, end } = two(() => otherAt, { capture: "on" });
            other.live.deletedSessions.add("ses-on-deleted");
            const params = { sessionId: "ses-on-deleted", directory: terminalAt };
            const answer = await terminal.handlers.get("status-detail")?.(params);
            expect((answer as never as StatusDetail).captureStatus).toBeUndefined();
            end();
            // Nor is it told of the file of its project that turned capture off, whose sentence says that what is said can be read.
            const off = two(() => otherAt, { capture: "off" });
            off.other.live.deletedSessions.add("ses-off-deleted");
            expect((await off.poll("ses-off-deleted")).notice).toStartWith(
                "Automatic capture is off: it takes nothing",
            );
            off.end();
        });

        test("is shown with none of the terminal's settings where no instance runs its directory, or none is named", async () => {
            const elsewhere = two(() => join(work, "elsewhere"));
            expect(await elsewhere.poll("ses-elsewhere")).toEqual(OF_NOBODY);
            expect(elsewhere.terminal.calls).toEqual(["session.status", "session.status"]);
            expect(elsewhere.terminal.published).toEqual([]);
            elsewhere.end();

            // The read failed, so the directory that the terminal sent stands for the route alone.
            const unnamed = two(() => null);
            expect(await unnamed.poll("ses-unnamed")).toEqual(OF_NOBODY);
            unnamed.end();

            // The daemon says that it does not fold this session.
            const native = two(() => null, {
                summary: "fold authority native; user config none; session ses: idle",
            });
            expect(await native.poll("ses-native")).toEqual({ ...OF_NOBODY, compaction: false });
            native.end();
        });

        test("is found by what its own instance knows where the terminal's read failed", async () => {
            const { other, poll, end } = two(() => null);
            other.live.namedDirectoryBySession.set("ses-known-there", otherAt);
            expect(await poll("ses-known-there")).toEqual(OF_OTHER);
            end();
        });

        test("is a child wherever that is known", async () => {
            const { terminal, other, poll, end } = two(() => otherAt);
            terminal.live.subagentSessions.add("ses-child-here");
            other.live.subagentSessions.add("ses-child-there");
            for (const [sessionId, child] of [
                ["ses-child-here", true],
                ["ses-child-there", true],
                ["ses-child-nowhere", false],
            ] as const)
                expect(await poll(sessionId)).toEqual({ ...OF_OTHER, child });
            end();
        });
    });

    test("an empty requested directory falls back to the server's directory instead of pinning an empty root", async () => {
        const { handlers, roots } = registerUnnamed();
        const sessionId = "ses-handler-empty-dir";

        await handlers.get("sidebar-snapshot")?.({ sessionId, directory: "" });
        await handlers.get("status-detail")?.({ sessionId, directory: 7 });

        const root = resolveProjectRootDirectory(process.cwd());
        expect(roots).toEqual([root, root]);
    });

    test("a session keeps its first route root when a later poll supplies another directory", async () => {
        const { handlers, calls, roots } = registerUnnamed();
        const sessionId = "ses-handler-two-roots";
        const rootA = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-root-a-")));
        const rootB = process.cwd();
        mkdirSync(join(rootA, ".git"));

        await handlers.get("sidebar-snapshot")?.({ sessionId, directory: rootA });
        await handlers.get("sidebar-snapshot")?.({ sessionId, directory: rootB });
        await handlers.get("status-detail")?.({ sessionId, directory: rootB });

        // Every call routes to the pinned root, so the cached status answers the later poll. The detail asks for itself.
        expect(calls).toEqual(["session.status", "session.status"]);
        expect(roots).toEqual([rootA, rootA]);
        rmSync(rootA, { recursive: true });
    });

    test("the host-reported session directory routes the poll, not the caller's directory", async () => {
        const sessionId = "ses-handler-host-root";
        const rootA = process.cwd();
        const rootB = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-root-b-")));
        mkdirSync(join(rootB, ".git"));
        // Root B keeps root A's history_segment count so a wrong route would be visible only through the token totals.
        const statusByRoot = new Map<string, RustSessionStatus>([
            [rootA, DAEMON_STATUS],
            [
                rootB,
                {
                    usage: { current_total_input_tokens: 0, context_limit_tokens: 100_000 },
                    history_segment_count: DAEMON_STATUS.history_segment_count,
                },
            ],
        ]);
        const handlers = new Map<string, Handler>();
        const server = {
            handle(method: string, handler: Handler) {
                handlers.set(method, handler);
            },
        } as unknown as EidnaraRpcServer;
        const liveSessionState = createLiveSessionState();
        const roots: string[] = [];
        registerRpcHandlers(server, {
            directory: rootA,
            admission: ADMITTED,
            config: EidnaraConfigSchema.parse({
                host: { connection_file: MISSING_CONNECTION_FILE },
            }),
            client: {
                session: {
                    async get(args: { path: { id: string } }) {
                        return { data: { id: args.path.id, directory: rootB } };
                    },
                },
            } as unknown as NonNullable<Parameters<typeof registerRpcHandlers>[1]["client"]>,
            liveSessionState,
            rustModeModuleClient: {
                async call(args) {
                    roots.push(args.projectRoot);
                    return { ok: true, result: statusByRoot.get(args.projectRoot) ?? {} };
                },
            },
        });

        const snapshot = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
            directory: rootA,
        })) as unknown as SidebarSnapshot;
        expect(roots).toEqual([rootB]);
        expect(snapshot.inputTokens).toBe(0);
        expect(snapshot.usagePercentage).toBe(0);
        // The pin is shared with the hooks, so their daemon calls take the same route.
        expect(liveSessionState.sessionDirectoryBySession.get(sessionId)).toBe(rootB);
        rmSync(rootB, { recursive: true });
    });

    test("a daemon that cannot answer fails the poll instead of returning a zero snapshot", async () => {
        const { handlers, calls } = register({}, new Error("route closed"));
        const sessionId = "ses-handler-daemon-down";

        expect(await handlers.get("sidebar-snapshot")?.({ sessionId })).toEqual({
            error: "sidebar snapshot unavailable",
        });
        expect(await handlers.get("status-detail")?.({ sessionId })).toEqual({
            error: "status detail unavailable",
        });
        // A failure is not cached, so the next poll asks the daemon again.
        expect(calls).toEqual(["session.status", "session.status"]);

        const refused = Object.assign(new Error("a text"), {
            code: "incompatible_daemon",
            state: "running",
        });
        const behindAnUpdate = register({}, refused).handlers;
        expect(await behindAnUpdate.get("status-detail")?.({ sessionId })).toEqual({
            error: UNCONFIRMED_DAEMON,
        });
        expect(await behindAnUpdate.get("sidebar-snapshot")?.({ sessionId })).toEqual({
            error: "sidebar snapshot unavailable",
        });
        setSessionOutdated(true);
        try {
            for (const method of ["status-detail", "sidebar-snapshot"])
                expect(await behindAnUpdate.get(method)?.({ sessionId })).toEqual({
                    error: UPDATED_SENTENCE,
                });
            expect(await handlers.get("sidebar-snapshot")?.({ sessionId })).toEqual({
                error: "sidebar snapshot unavailable",
            });
        } finally {
            setSessionOutdated(false);
        }
    });

    test("status-detail classifies a restored child from host metadata before reporting isSubagent", async () => {
        const sessionId = "ses-restored-child";
        const liveSessionState = createLiveSessionState();
        const reads: string[] = [];
        const handlers = new Map<string, Handler>();
        const server = {
            handle(method: string, handler: Handler) {
                handlers.set(method, handler);
            },
        } as unknown as EidnaraRpcServer;
        registerRpcHandlers(server, {
            directory: process.cwd(),
            admission: ADMITTED,
            config: EidnaraConfigSchema.parse({
                host: { connection_file: MISSING_CONNECTION_FILE },
            }),
            client: {
                session: {
                    async get(args: { path: { id: string } }) {
                        reads.push(args.path.id);
                        return {
                            data: {
                                id: args.path.id,
                                parentID: "ses-parent",
                                directory: process.cwd(),
                            },
                        };
                    },
                },
            } as unknown as NonNullable<Parameters<typeof registerRpcHandlers>[1]["client"]>,
            liveSessionState,
            rustModeModuleClient: {
                async call() {
                    return { ok: true, result: DAEMON_STATUS };
                },
            },
        });
        expect(liveSessionState.subagentSessions.has(sessionId)).toBe(false);

        const detail = (await handlers.get("status-detail")?.({
            sessionId,
        })) as unknown as StatusDetail;
        expect(detail.isSubagent).toBe(true);
        expect(liveSessionState.subagentSessions.has(sessionId)).toBe(true);
        // Memory capture asks this map and reads the host no second time.
        expect(liveSessionState.sessionOrigins.peek(sessionId)).toBe("ses-parent");

        // The completed read is memoized; a second request does not read the host again.
        await handlers.get("status-detail")?.({ sessionId });
        expect(reads).toEqual([sessionId]);

        // The hooks and the polls share what the plugin remembers of deletions.
        liveSessionState.deletedSessions.add("ses-gone");
        await handlers.get("status-detail")?.({ sessionId: "ses-gone" });
        expect(reads).toEqual([sessionId]);
    });

    test("a daemon error response fails the poll the same way", async () => {
        const handlers = new Map<string, Handler>();
        const server = {
            handle(method: string, handler: Handler) {
                handlers.set(method, handler);
            },
        } as unknown as EidnaraRpcServer;
        registerRpcHandlers(server, {
            directory: process.cwd(),
            admission: ADMITTED,
            config: EidnaraConfigSchema.parse({
                host: { connection_file: MISSING_CONNECTION_FILE },
            }),
            client: null,
            liveSessionState: createLiveSessionState(),
            rustModeModuleClient: {
                async call() {
                    return { ok: false, error: { code: "store_load_failed", message: "io" } };
                },
            },
        });
        expect(await handlers.get("sidebar-snapshot")?.({ sessionId: "ses-daemon-error" })).toEqual(
            { error: "sidebar snapshot unavailable" },
        );
    });

    test("concurrent polls that miss the status cache share one daemon request", async () => {
        const sessionId = "ses-handler-inflight";
        let calls = 0;
        let release: (() => void) | undefined;
        const gate = new Promise<void>((resolve) => {
            release = resolve;
        });
        const handlers = new Map<string, Handler>();
        const server = {
            handle(method: string, handler: Handler) {
                handlers.set(method, handler);
            },
        } as unknown as EidnaraRpcServer;
        registerRpcHandlers(server, {
            directory: process.cwd(),
            admission: ADMITTED,
            config: EidnaraConfigSchema.parse({
                host: { connection_file: MISSING_CONNECTION_FILE },
            }),
            client: null,
            liveSessionState: createLiveSessionState(),
            rustModeModuleClient: {
                async call({ method, body }) {
                    if (asksOfFolder(method, body)) return folderCounts(method);
                    calls += 1;
                    await gate;
                    return { ok: true, result: DAEMON_STATUS };
                },
            },
        });

        const first = handlers.get("sidebar-snapshot")?.({ sessionId });
        const second = handlers.get("sidebar-snapshot")?.({ sessionId });
        release?.();
        const shown = (await Promise.all([first, second])) as unknown as SidebarSnapshot[];
        expect(calls).toBe(1);
        expect(shown.map((snapshot) => snapshot.history_segmentCount)).toEqual([4, 4]);
    });

    test("an assistant message.updated drops the cached status so the refresh it triggers reads the daemon", async () => {
        const sessionId = "ses-handler-status-turn";
        const live = createLiveSessionState();
        const { handlers, calls } = register({}, DAEMON_STATUS, live);
        const eventHook = createEventHook({
            eventHandler: createEventHandler({ contextUsageMap: live.contextUsageBySession }),
            contextUsageMap: live.contextUsageBySession,
            liveModelBySession: live.liveModelBySession,
            variantBySession: live.variantBySession,
            agentBySession: live.agentBySession,
            sessionDirectoryBySession: live.sessionDirectoryBySession,
            historyRefreshSessions: live.historyRefreshSessions,
            deferredHistoryRefreshSessions: live.deferredHistoryRefreshSessions,
            systemPromptRefreshSessions: live.systemPromptRefreshSessions,
            pendingMaterializationSessions: live.pendingMaterializationSessions,
            deferredMaterializationSessions: live.deferredMaterializationSessions,
            lastHeuristicsTurnId: new Map(),
            client: undefined as never,
            protectedTags: 5,
        });

        await handlers.get("sidebar-snapshot")?.({ sessionId });
        await handlers.get("sidebar-snapshot")?.({ sessionId });
        // Within the TTL the second poll reuses the cache.
        expect(calls).toEqual(["session.status"]);

        await eventHook({
            event: {
                type: "message.updated",
                properties: {
                    info: {
                        role: "assistant",
                        sessionID: sessionId,
                        id: "msg-turn",
                        providerID: "test-provider",
                        modelID: "test-model",
                        finish: "stop",
                        tokens: { input: 1_000, cache: { read: 0, write: 0 } },
                    },
                },
            },
        });
        await handlers.get("sidebar-snapshot")?.({ sessionId });
        expect(calls).toEqual(["session.status", "session.status"]);
    });

    test("clearSessionPollCaches forgets the cached status and fences a request in flight", async () => {
        const sessionId = "ses-handler-status-cleared";
        let calls = 0;
        let release: (() => void) | undefined;
        let onThirdCall: (() => void) | undefined;
        const gate = new Promise<void>((resolve) => {
            release = resolve;
        });
        const handlers = new Map<string, Handler>();
        const server = {
            handle(method: string, handler: Handler) {
                handlers.set(method, handler);
            },
        } as unknown as EidnaraRpcServer;
        registerRpcHandlers(server, {
            directory: process.cwd(),
            admission: ADMITTED,
            config: EidnaraConfigSchema.parse({
                host: { connection_file: MISSING_CONNECTION_FILE },
            }),
            client: null,
            liveSessionState: createLiveSessionState(),
            rustModeModuleClient: {
                async call({ method, body }) {
                    if (asksOfFolder(method, body)) return folderCounts(method);
                    calls += 1;
                    if (calls === 3) {
                        onThirdCall?.();
                        await gate;
                    }
                    return { ok: true, result: DAEMON_STATUS };
                },
            },
        });

        await handlers.get("sidebar-snapshot")?.({ sessionId });
        expect(calls).toBe(1);
        // Within the TTL a poll would reuse the cache; the clear forces a fresh daemon read.
        clearSessionPollCaches(sessionId);
        await handlers.get("sidebar-snapshot")?.({ sessionId });
        expect(calls).toBe(2);

        // A clear while a request is in flight discards its late answer: the waiting poll fails instead of rendering the invalidated session, and nothing is cached.
        clearSessionPollCaches(sessionId);
        let reached: (() => void) | undefined;
        const daemonReached = new Promise<void>((resolve) => {
            reached = resolve;
        });
        onThirdCall = () => reached?.();
        const pending = handlers.get("sidebar-snapshot")?.({ sessionId });
        await daemonReached;
        expect(calls).toBe(3);
        clearSessionPollCaches(sessionId);
        release?.();
        expect(await pending).toEqual({ error: "sidebar snapshot unavailable" });
        await handlers.get("sidebar-snapshot")?.({ sessionId });
        expect(calls).toBe(4);
    });

    test("a mark drops the count that the session's status keeps, and the answer of a read ahead of it", async () => {
        const kernel = new FakeKernel();
        seedMemories(kernel);
        let holdsRead: (() => void) | undefined;
        let release = () => {};
        let holdsCommit: (() => void) | undefined;
        let commit = () => {};
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (request) => {
                const answer = kernel.reply(request);
                if (holdsRead) {
                    const gate = new Promise<void>((resolve) => {
                        release = resolve;
                    });
                    holdsRead();
                    holdsRead = undefined;
                    await gate;
                }
                return answer;
            },
        );
        const sessionId = "ses-marked-status";
        const { handlers } = register({ host: { connection_file: import.meta.path } });
        const answer = async (method: string) => await handlers.get(method)?.({ sessionId });
        const memories = async (method: string) =>
            formatMemoryStatus((await answer(method)) as unknown as SidebarSnapshot);
        const { "command.execute.before": run } = createEidnaraCommandHandler({
            moduleClient: { call: async () => ({ ok: true }) },
            isSubagentSession: () => false,
            showToast: () => undefined,
            researcherOffText: "",
            namedProjectRoot: async () => "/repo/project",
            kernelClient: (scope) => {
                const transport = new FakeKernelTransport(kernel);
                const send = transport.call.bind(transport);
                transport.call = async (request) => {
                    const { method, body } = request;
                    const isCommit = method === "kernel.commit" && !("preview" in (body as object));
                    if (isCommit && holdsCommit) {
                        const gate = new Promise<void>((resolve) => {
                            commit = resolve;
                        });
                        holdsCommit();
                        holdsCommit = undefined;
                        await gate;
                    }
                    return send(request);
                };
                return new KernelClient({ transport, enabled: true, ...scope });
            },
        });
        const mark = (id: string) => {
            const asked = `mark_stale mem_${id.repeat(32)} --yes`;
            const command = { command: "eidnara-memory-mark", sessionID: sessionId };
            const parts = { parts: [{ type: "text", text: "" }] };
            return answerOf(run({ ...command, arguments: asked }, parts, {}));
        };
        // The clock stands still, so no kept count expires.
        setSystemTime(new Date());
        try {
            expect(await memories("sidebar-snapshot")).toBe("2 by search alone");
            expect(await mark("a")).toContain("active -> stale");
            for (const method of ["sidebar-snapshot", "status-detail"])
                expect(await memories(method)).toBe("2, 1 by search alone (1 marked stale)");

            clearSessionPollCaches(sessionId);
            const isHeld = new Promise<void>((resolve) => {
                holdsRead = resolve;
            });
            const ahead = answer("sidebar-snapshot");
            await isHeld;
            expect(await mark("b")).toContain("active -> stale");
            release();
            expect(await ahead).toEqual({ error: "sidebar snapshot unavailable" });
            expect(await memories("sidebar-snapshot")).toBe("2 (2 marked stale)");

            // A read that ends while the mark's commit is under way holds the count of before it, and the mark drops that one too.
            kernel.seedDecision({
                object_id: `mem_${"c".repeat(32)}`,
                decision_kind: "PROJECT_RULES",
                summary: "Use tabs.",
            });
            clearSessionPollCaches(sessionId);
            const isSending = new Promise<void>((resolve) => {
                holdsCommit = resolve;
            });
            const marking = mark("c");
            await isSending;
            expect(await memories("sidebar-snapshot")).toBe(
                "3, 1 by search alone (2 marked stale)",
            );
            commit();
            expect(await marking).toContain("active -> stale");
            expect(await memories("sidebar-snapshot")).toBe("3 (3 marked stale)");
        } finally {
            setSystemTime();
            clearSessionPollCaches(sessionId);
            call.mockRestore();
        }
    });

    test("what an instance reads as it ends is shown by no other, neither to a poll beside it nor to one behind it", async () => {
        const kernel = new FakeKernel();
        seedMemories(kernel);
        let reads = 0;
        // The first read is not answered, and ends with its caller.
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (request) => {
                reads += 1;
                if (reads > 1) return kernel.reply(request);
                return await new Promise((_, reject) => {
                    request.signal?.addEventListener("abort", () =>
                        reject(new Error("the call was cancelled")),
                    );
                });
            },
        );
        try {
            const ends = new AbortController();
            const [ending, staying] = [ends.signal, new AbortController().signal].map(
                (lifetime) => {
                    // A connection file has to exist, and nobody reads it.
                    const config = { host: { connection_file: import.meta.path } };
                    const { handlers, calls } = register(
                        config,
                        DAEMON_STATUS,
                        createLiveSessionState(),
                        undefined,
                        lifetime,
                    );
                    const poll = async (): Promise<SidebarSnapshot> =>
                        (await handlers.get("sidebar-snapshot")?.({
                            sessionId: "ses-instance-ends",
                        })) as unknown as SidebarSnapshot;
                    return { poll, calls };
                },
            ) as [Polls, Polls];
            const last = ending.poll();
            while (reads === 0) await Bun.sleep(1);
            const beside = staying.poll();
            await Bun.sleep(5);
            ends.abort();
            expect((await last).memoryState).toBe("unavailable:daemon_absent");
            const held = { memoryCount: 2, memoryState: "available" };
            expect(await beside).toMatchObject(held);
            expect(await staying.poll()).toMatchObject(held);
            // Each instance asks for its own status once in the time that an answer is kept.
            expect([ending.calls, staying.calls]).toEqual([["session.status"], ["session.status"]]);
        } finally {
            call.mockRestore();
        }
    });

    test("the snapshot carries the host's compaction ownership only while Eidnara compaction is off", async () => {
        const build = (
            configOverrides: Record<string, unknown>,
            nativeCompaction?: { auto: boolean; prune: boolean },
        ) => {
            const handlers = new Map<string, Handler>();
            const server = {
                handle(method: string, handler: Handler) {
                    handlers.set(method, handler);
                },
            } as unknown as EidnaraRpcServer;
            registerRpcHandlers(server, {
                directory: process.cwd(),
                admission: ADMITTED,
                config: EidnaraConfigSchema.parse({
                    host: { connection_file: MISSING_CONNECTION_FILE },
                    ...configOverrides,
                }),
                client: naming(() => process.cwd()),
                liveSessionState: createLiveSessionState(),
                rustModeModuleClient: {
                    async call() {
                        return { ok: true, result: DAEMON_STATUS };
                    },
                },
                nativeCompaction,
            });
            return handlers;
        };
        const call = async (handlers: Map<string, Handler>) => {
            const snapshot = (await handlers.get("sidebar-snapshot")?.({
                sessionId: "ses-compaction-owner",
            })) as unknown as SidebarSnapshot;
            const detail = (await handlers.get("status-detail")?.({
                sessionId: "ses-compaction-owner",
            })) as unknown as SidebarSnapshot;
            expect(detail.native_compaction_active).toBe(snapshot.native_compaction_active);
            return snapshot;
        };

        const neither = await call(
            build({ compaction: { enabled: false } }, { auto: false, prune: false }),
        );
        expect(neither.compaction_enabled).toBe(false);
        expect(neither.native_compaction_active).toBe(false);

        // `prune` is OpenCode's tool-output policy, not a fold, so it does not make native compaction active.
        const prune = await call(
            build({ compaction: { enabled: false } }, { auto: false, prune: true }),
        );
        expect(prune.native_compaction_active).toBe(false);

        const auto = await call(
            build({ compaction: { enabled: false } }, { auto: true, prune: false }),
        );
        expect(auto.native_compaction_active).toBe(true);

        // Without the host's resolved setting the field stays absent rather than guessing.
        const unknown = await call(build({ compaction: { enabled: false } }));
        expect(unknown.native_compaction_active).toBeUndefined();

        // Eidnara owns the window: the host's setting is irrelevant and not reported.
        const eidnara = await call(
            build(
                { history_summarizer: { model: "anthropic/claude-haiku-4-5" } },
                { auto: true, prune: true },
            ),
        );
        expect(eidnara.compaction_enabled).toBe(true);
        expect(eidnara.native_compaction_active).toBeUndefined();
    });

    test("sidebar-snapshot reports disabled memory and rejects an empty session id", async () => {
        const { handlers } = register({ memory: { enabled: false } });
        const snapshot = (await handlers.get("sidebar-snapshot")?.({
            sessionId: "ses-handler-disabled",
        })) as unknown as SidebarSnapshot;
        expect(snapshot.memoryState).toBe("disabled");
        expect(await handlers.get("sidebar-snapshot")?.({})).toEqual({ error: "unavailable" });
    });

    test("the live sample wins over the daemon's forwarded copy; the daemon fills in when no sample exists", async () => {
        const sessionId = "ses-handler-live-first";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const { handlers } = register({}, DAEMON_STATUS, live);

        // No live or persisted sample: the daemon's 42k is the only measurement.
        const daemonOnly = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;
        expect(daemonOnly.inputTokens).toBe(42_000);
        expect(daemonOnly.history_segmentCount).toBe(DAEMON_STATUS.history_segment_count);

        // A newer response measured 6.4k; the daemon still holds the sample a transform forwarded earlier.
        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 5, inputTokens: 6_400 },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
            model: { providerID: "test-provider", modelID: "test-model" },
        });
        clearSessionPollCaches(sessionId);
        const liveFirst = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;
        expect(liveFirst.inputTokens).toBe(6_400);

        // A sample measured against another model does not pair with the active model; the daemon's copy fills in.
        live.liveModelBySession.set(sessionId, { providerID: "other", modelID: "model" });
        clearSessionPollCaches(sessionId);
        const otherModel = (await handlers.get("sidebar-snapshot")?.({
            sessionId,
        })) as unknown as SidebarSnapshot;
        expect(otherModel.inputTokens).toBe(42_000);
    });
});

describe("buildSidebarSnapshot — daemon status", () => {
    test("maps pressure, boundary, coverage, history_segments, wrap-up, tail hygiene, and neutral fields", () => {
        const snapshot = buildSidebarSnapshot(
            "ses-sidebar-rust-status",
            process.cwd(),
            createLiveSessionState(),
            undefined,
            undefined,
            DAEMON_STATUS,
        );

        expect(snapshot.inputTokens).toBe(42_000);
        expect(snapshot.usagePercentage).toBe(42);
        expect(snapshot.contextLimit).toBe(100_000);
        expect(snapshot.history_segmentCount).toBe(4);
        expect(snapshot.history_segmentTokens).toBe(23);
        expect(snapshot.pendingOpsCount).toBe(2);
        expect(snapshot.boundaryPresent).toBe(true);
        expect(snapshot.coverageOrdinal).toBe(17);
        expect(snapshot.history_summarizerRunning).toBe(true);
        expect(snapshot.history_segmentInProgress).toBe(true);
        expect(snapshot.tailHygiene).toEqual({
            u: 65_100,
            t: 100_000,
            severity: 0.651,
            evaluable: true,
            generationInvalidated: false,
            baselineGeneration: 7,
            computedAt: 123,
        });

        // Every token bucket sums to inputTokens; the daemon's history_segment count is the only nonzero local bucket.
        const sum =
            snapshot.systemPromptTokens +
            snapshot.toolDefinitionTokens +
            snapshot.history_segmentTokens +
            snapshot.factTokens +
            snapshot.memoryTokens +
            snapshot.docsTokens +
            snapshot.profileTokens +
            snapshot.conversationTokens +
            snapshot.toolCallTokens;
        expect(sum).toBe(42_000);

        expect(snapshot.lastTransformError).toBeNull();
        expect(snapshot.factTokens).toBe(0);
        expect(snapshot.memoryTokens).toBe(0);
    });

    test("carries why the summarizer gave nothing, and nothing where it works", () => {
        const live = createLiveSessionState();
        const snapshot = (history_summarizer: Record<string, unknown>) =>
            buildSidebarSnapshot(
                "ses-sidebar-summarizer",
                process.cwd(),
                live,
                undefined,
                undefined,
                { ...DAEMON_STATUS, history_summarizer },
            );
        const failure = { model: "openai/gpt-6", cause: "refused" };
        expect(snapshot({ model_failures: [failure] }).summarizerNotice).toEqual({
            short: "Last summary failed: the call to openai/gpt-6 was refused",
            text: expect.stringContaining("Check the model's name in eidnara.jsonc"),
            first: expect.stringContaining("Check the model's name in eidnara.jsonc"),
        });
        expect(Object.hasOwn(snapshot({}), "summarizerNotice")).toBe(false);
        live.unservedAddresses = () => ({ openai: "https://gateway.example" });
        expect(snapshot({ model_failures: [failure] }).summarizerNotice?.short).toBe(
            "Last summary failed: the daemon does not call openai/gpt-6 at your address",
        );
        live.unservedAddresses = () => "unknown";
        expect(snapshot({}).summarizerNotice?.short).toStartWith("No summaries: OpenCode has");
    });

    test("an absent daemon yields a successful zero snapshot with idle progress flags", () => {
        const snapshot = buildSidebarSnapshot("ses-sidebar-no-daemon", process.cwd());
        expect(snapshot.inputTokens).toBe(0);
        expect(snapshot.usagePercentage).toBe(0);
        expect(snapshot.contextLimit).toBe(0);
        expect(snapshot.history_segmentCount).toBe(0);
        expect(snapshot.pendingOpsCount).toBe(0);
        expect(snapshot.history_summarizerRunning).toBe(false);
        expect(snapshot.history_segmentInProgress).toBe(false);
        expect(snapshot.tailHygiene).toBeUndefined();
        const response = buildSidebarSnapshotRpcResponse("ses-empty", process.cwd());
        expect(response).toMatchObject({ sessionId: "ses-empty", inputTokens: 0 });
    });

    test("reports the resolved compaction mode and leaves native usage unset without a model", () => {
        const snapshot = buildSidebarSnapshot(
            "ses-native-sidebar",
            process.cwd(),
            undefined,
            undefined,
            { execute_threshold_percentage: 65 },
            { usage: { current_total_input_tokens: 41_000, context_limit_tokens: 100_000 } },
            { enabled: false, nativeActive: false },
        );
        expect(snapshot.compaction_enabled).toBe(false);
        expect(snapshot.native_compaction_active).toBe(false);
        expect(snapshot.native_context_usage_percentage).toBeUndefined();
        expect(snapshot.usagePercentage).toBe(41);
        expect(snapshot.cacheTtl).toBe("5m");
    });

    test("native usage divides by the live model's unreserved window", () => {
        const sessionId = "ses-native-live";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const snapshot = buildSidebarSnapshot(
            sessionId,
            process.cwd(),
            live,
            undefined,
            undefined,
            {
                usage: { current_total_input_tokens: 64_000, context_limit_tokens: 100_000 },
            },
        );
        expect(snapshot.usagePercentage).toBe(64);
        expect(snapshot.native_context_usage_percentage).toBe(50);
    });

    test("usage divides by the model's limit when the daemon sends tokens without a limit", () => {
        const sessionId = "ses-usage-fallback-limit";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const snapshot = buildSidebarSnapshot(
            sessionId,
            process.cwd(),
            live,
            undefined,
            undefined,
            { usage: { current_total_input_tokens: 32_000 } },
        );
        expect(snapshot.inputTokens).toBe(32_000);
        expect(snapshot.contextLimit).toBe(128_000);
        expect(snapshot.usagePercentage).toBe(25);
    });

    test("the status divides by the limit that OpenCode gives the model in this directory", () => {
        const sessionId = "ses-directory-limit";
        const live = createLiveSessionState();
        live.modelLimits.table = new Map([["local/m", { contextLimit: 32_000 }]]);
        live.liveModelBySession.set(sessionId, { providerID: "local", modelID: "m" });
        const detail = buildStatusDetail(
            sessionId,
            process.cwd(),
            undefined,
            undefined,
            live,
            undefined,
            { usage: { current_total_input_tokens: 16_000 } },
        );
        expect(detail.contextLimit).toBe(32_000);
        expect(detail.usagePercentage).toBe(50);
        expect(detail.native_context_usage_percentage).toBe(50);
        expect(detail.windowGeometry?.usableSoft).toBe(32_000);
    });

    test("the status carries what OpenCode states for a model whose window is under the floor", async () => {
        const live = createLiveSessionState();
        const models = {
            under: { limit: { context: 12_000 } },
            floor: { limit: { context: 16_000 } },
            none: {},
        };
        const providers = async () => ({ data: { providers: [{ id: "local", models }] } });
        await refreshModelLimitsFromApi(live.modelLimits, { config: { providers } });
        const stated = Object.keys(models).map((modelID) => {
            live.liveModelBySession.set(modelID, { providerID: "local", modelID });
            const usage = { current_total_input_tokens: 8_000 };
            const root = process.cwd();
            const detail = buildStatusDetail(modelID, root, undefined, undefined, live, undefined, {
                usage,
            });
            return [modelID, detail.windowUnderFloor, detail.windowGeometry?.usableSoft];
        });
        expect(stated).toEqual([
            ["under", 12_000, undefined],
            ["floor", undefined, 16_000],
            ["none", undefined, undefined],
        ]);
    });

    test("without daemon usage the sidebar reports the live event usage", () => {
        const sessionId = "ses-live-usage";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 50, inputTokens: 64_000 },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
            model: { providerID: "test-provider", modelID: "test-model" },
        });
        const fromLive = buildSidebarSnapshot(sessionId, process.cwd(), live);
        expect(fromLive.inputTokens).toBe(64_000);
        expect(fromLive.contextLimit).toBe(128_000);
        expect(fromLive.usagePercentage).toBe(50);
        expect(fromLive.native_context_usage_percentage).toBe(50);

        // Live usage takes precedence over daemon usage.
        const withDaemon = buildSidebarSnapshot(
            sessionId,
            process.cwd(),
            live,
            undefined,
            undefined,
            {
                usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
            },
        );
        expect(withDaemon.inputTokens).toBe(64_000);
        expect(withDaemon.contextLimit).toBe(128_000);
        expect(withDaemon.usagePercentage).toBe(50);
    });

    test("live usage measured against a different model is not shown after a model switch", () => {
        const sessionId = "ses-live-usage-stale-model";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, { providerID: "test-provider", modelID: "large" });
        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 50, inputTokens: 64_000 },
            updatedAt: Date.now(),
            lastResponseTime: Date.now(),
            hasUsageTokens: true,
            model: { providerID: "test-provider", modelID: "small" },
        });
        const snapshot = buildSidebarSnapshot(sessionId, process.cwd(), live);
        expect(snapshot.inputTokens).toBe(0);
        expect(snapshot.usagePercentage).toBe(0);

        // An entry without a model cannot be matched to the active model either.
        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 50, inputTokens: 64_000 },
            updatedAt: Date.now(),
            hasUsageTokens: true,
        });
        expect(buildSidebarSnapshot(sessionId, process.cwd(), live).inputTokens).toBe(0);
    });

    test("surfaces the daemon's last transform rejection", () => {
        const rejected = buildSidebarSnapshot(
            "ses-rejected",
            process.cwd(),
            undefined,
            undefined,
            undefined,
            {
                ...DAEMON_STATUS,
                pass_trace: { last_reject_error: "wire page exceeded budget" },
            },
        );
        expect(rejected.lastTransformError).toBe("wire page exceeded budget");
        expect(
            buildStatusDetail(
                "ses-rejected",
                process.cwd(),
                undefined,
                undefined,
                undefined,
                undefined,
                {
                    ...DAEMON_STATUS,
                    pass_trace: { last_reject_error: "wire page exceeded budget" },
                },
            ).lastTransformError,
        ).toBe("wire page exceeded budget");

        const clean = buildSidebarSnapshot(
            "ses-clean",
            process.cwd(),
            undefined,
            undefined,
            undefined,
            {
                ...DAEMON_STATUS,
                pass_trace: { last_reject_error: null },
            },
        );
        expect(clean.lastTransformError).toBeNull();
    });

    test("falls back to the live model's context limit and per-model config when the daemon gives none", () => {
        const sessionId = "ses-sidebar-live-limit";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const snapshot = buildSidebarSnapshot(sessionId, process.cwd(), live, undefined, {
            execute_threshold_percentage: { default: 65, "test-provider/test-model": 50 },
            cache_ttl: { default: "5m", "test-provider/test-model": "10m" },
        });
        expect(snapshot.contextLimit).toBe(128_000);
        expect(snapshot.native_context_usage_percentage).toBe(0);
        expect(snapshot.executeThreshold).toBe(50);
        expect(snapshot.cacheTtl).toBe("10m");
    });
});

describe("buildSidebarSnapshot — kernel memory", () => {
    test("counts a memory for the search alone where the user's file begins no session with any", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: `mem_${"d".repeat(32)}`,
            decision_kind: "NAMING",
            summary: "One memory.",
            labeled: false,
        });
        const read = kernel.snapshot("explicit_search");
        for (const [enabled, shown] of [
            [true, "1"],
            [false, "1 by search alone"],
        ] as const) {
            const config = { memory: { auto_inject: { enabled } } };
            const shownOf = buildSidebarSnapshot(
                "ses-begins",
                process.cwd(),
                undefined,
                read,
                config,
            );
            expect(formatMemoryStatus(shownOf)).toBe(shown);
        }
    });

    test("reports the kernel's row count, state, and truncation", () => {
        const kernel = new FakeKernel();
        seedMemories(kernel);
        // The sidebar count excludes decisions outside the memory domain.
        kernel.seedDecision({
            object_id: `mem_${"c".repeat(32)}`,
            decision_kind: "ARCHITECTURE",
            summary: "A foreign-domain decision.",
            domain_id: "notes",
        });

        const snapshot = buildSidebarSnapshot(
            "ses-memory",
            process.cwd(),
            undefined,
            kernel.snapshot("explicit_search"),
        );
        expect(snapshot.memoryCount).toBe(2);
        expect(snapshot.memoryState).toBe("available");
        expect(snapshot.memoryTruncated).toBeUndefined();
        expect(formatMemoryCount(snapshot)).toBe("2");
        kernel.readTruncated = true;
        const truncated = buildSidebarSnapshot(
            "ses-truncated",
            process.cwd(),
            undefined,
            kernel.snapshot("explicit_search"),
        );
        expect(truncated.memoryTruncated).toBe(true);
        expect(formatMemoryCount(truncated)).toBe("2+");

        const absent = buildSidebarSnapshot("ses-memory-absent", process.cwd(), undefined, {
            state: unavailable("daemon_absent"),
            rows: [],
            knownAsOf: null,
        });
        expect(absent.memoryCount).toBe(0);
        expect(absent.memoryState).toBe("unavailable:daemon_absent");
    });

    function kernelsOf(tree: ReturnType<typeof checkoutTree>) {
        const kernels = new Map([
            [tree.first, new FakeKernel()],
            [tree.below, new FakeKernel()],
        ]);
        for (const [root, kernel] of kernels) {
            const ids = root === tree.first ? ["a", "b"] : ["c"];
            for (const id of ids) {
                kernel.seedDecision({
                    object_id: `mem_${id.repeat(32)}`,
                    decision_kind: "PROJECT_RULES",
                    summary: `Rule ${id}.`,
                    labeled: false,
                });
            }
        }
        return kernels;
    }
    const CONFIG = { host: { connection_file: import.meta.path } };
    const isEndOf = (shown: string | undefined, root: string) => {
        expect(shown?.length).toBe(25);
        expect(shown).toStartWith("…");
        expect(root).toEndWith(shown?.slice(1) ?? "");
    };

    test("names the checkout's root and counts its memories, also below it, where the status alone says that the folder shares them", async () => {
        const tree = checkoutTree();
        const kernels = kernelsOf(tree);
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (request) => kernels.get(request.projectRoot)?.reply(request),
        );
        const read = async (method: string, directory: string, memory = {}) => {
            const config = { ...CONFIG, memory };
            const live = createLiveSessionState();
            const at = [undefined, undefined, directory] as const;
            const { handlers, roots } = register(config, DAEMON_STATUS, live, ...at);
            const sessionId = `ses-memory-root-${method}-${directory}`;
            const answer = await handlers.get(method)?.({ sessionId });
            const { memoryCount, memoryRoot, checkoutNotice } = answer as unknown as StatusDetail;
            clearSessionPollCaches(sessionId);
            expect(new Set(roots)).toEqual(new Set([tree.first]));
            return { memoryCount, memoryRoot, checkoutNotice };
        };
        try {
            for (const [method, young, shared] of [
                ["sidebar-snapshot", undefined, undefined],
                ["status-detail", youngCheckoutSentence("today"), sharedFolderSentence(tree.first)],
            ] as const) {
                const atRoot = await read(method, tree.first);
                expect(atRoot.memoryCount).toBe(2);
                isEndOf(atRoot.memoryRoot, tree.first);
                expect(atRoot.checkoutNotice).toBe(young);
                const checkoutNotice = young && `${shared}\n${young}`;
                expect(await read(method, tree.below)).toEqual({ ...atRoot, checkoutNotice });
                expect(await read(method, tree.below, { enabled: false })).toEqual({
                    memoryCount: 0,
                    memoryRoot: undefined,
                    checkoutNotice: shared,
                });
            }
        } finally {
            call.mockRestore();
            tree.remove();
        }
    });

    test("names two roots where a folder below the checkout's root keeps a memory of its own, and says so in the status", async () => {
        const tree = checkoutTree();
        const kernels = kernelsOf(tree);
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (request) => kernels.get(request.projectRoot)?.reply(request),
        );
        const at = [undefined, undefined, tree.below] as const;
        const live = createLiveSessionState();
        const { handlers, roots } = register(CONFIG, DAEMON_STATUS, live, ...at);
        folder.isUsed = true;
        try {
            for (const method of ["sidebar-snapshot", "status-detail"]) {
                const answer = await handlers.get(method)?.({ sessionId: "ses-used-folder" });
                const shown = answer as unknown as StatusDetail;
                expect(shown.memoryCount).toBe(2);
                isEndOf(shown.memoryRoot, tree.first);
                isEndOf(shown.blockRoot, tree.below);
                const isStatus = method === "status-detail";
                expect(shown.checkoutNotice).toBe(
                    isStatus ? ownFolderSentence(tree.first) : undefined,
                );
                folder.isUsed = false;
            }
            expect(new Set(roots)).toEqual(new Set([tree.below]));
            // While the daemon is not up a poll fails and names no root, and the next one asks again.
            const absent = Object.assign(new Error("absent"), { code: "ECONNREFUSED" });
            folder.fails = absent;
            const poll = (sessionId = "ses-not-up") =>
                handlers.get("sidebar-snapshot")?.({ sessionId });
            const asked = roots.length;
            for (const polls of [1, 2, 3]) {
                folder.limits.length = 0;
                // A message has asked for its five seconds ahead of the third poll, which so asks in both of its resolutions.
                if (polls === 3) askRootAgain(live, "ses-not-up");
                expect(await poll()).toHaveProperty("error");
                // The three questions of one try, and each poll of a daemon that stays away waits briefly, the first too.
                expect([polls, folder.limits.length]).toEqual([polls, polls === 3 ? 6 : 3]);
                for (const waits of folder.limits) expect(waits).toBeWithin(1, 1_001);
            }
            await poll("ses-away");
            expect(roots).toHaveLength(asked);
            folder.fails = undefined;
            folder.isUsed = true;
            const answered = (await poll()) as unknown as SidebarSnapshot;
            isEndOf(answered.blockRoot, tree.below);
            // Another instance asks for a session whose own instance has not run it yet.
            const elsewhere = [undefined, undefined, tree.first, () => tree.below] as const;
            const asks = register(CONFIG, DAEMON_STATUS, undefined, ...elsewhere);
            folder.isUsed = true;
            const detail = asks.handlers.get("status-detail");
            // The question that failed in the session's own instance a moment ago is asked again by a poll through this one.
            for (const sessionId of ["ses-away", "ses-elsewhere"])
                expect(await detail?.({ sessionId })).toMatchObject({
                    checkoutNotice: ownFolderSentence(tree.first),
                });
            // The session's own instance cannot read its record yet: it takes the folder that the other one was given.
            let reads = 0;
            const fails = () => (reads++ === 0 ? null : tree.below);
            const own = [undefined, undefined, tree.below, fails] as const;
            const { roots: ownRoots } = register(CONFIG, DAEMON_STATUS, undefined, ...own);
            await detail?.({ sessionId: "ses-unread-elsewhere" });
            expect(reads).toBe(1);
            expect(new Set(ownRoots)).toEqual(new Set([tree.below]));
        } finally {
            folder.isUsed = false;
            call.mockRestore();
            tree.remove();
        }
    });

    test("the status says when a young checkout with a memory for the block was made, and the sidebar never does", async () => {
        const tree = checkoutTree();
        const kernel = kernelsOf(tree).get(tree.first);
        if (!kernel) throw new Error("no kernel of the first checkout");
        const counted = kernel.snapshot("explicit_search");
        const detailOf = (directory: string, memory: KernelMemorySnapshot) =>
            buildStatusDetail("ses-young", directory, undefined, undefined, undefined, memory);
        const noticeOf = (directory: string, memory: KernelMemorySnapshot, root = tree.first) =>
            detailOf(directory, { ...memory, projectRoot: root }).checkoutNotice;
        try {
            const today = youngCheckoutSentence("today");
            expect(noticeOf(tree.first, counted)).toBe(today);
            expect(noticeOf(tree.linked, counted, tree.linked)).toBe(today);
            setSystemTime(Date.now() + 2 * 86_400_000);
            expect(noticeOf(tree.first, counted)).toBe(youngCheckoutSentence("2d ago"));
            setSystemTime();
            // A read also returns rows that are no memory, such as the files a session named.
            const files = counted.rows.map((row) => ({
                ...row,
                object: { ...row.object, domain_id: "named-files" },
            }));
            expect(noticeOf(tree.first, { ...counted, rows: files })).toBeUndefined();
            // OpenCode has not named the directory of this session, so its list can go by another root.
            expect(noticeOf(tree.first, { ...counted, blockRootUnknown: true })).toBeUndefined();
            // A snapshot that does not say which root its rows were read under dates no checkout.
            expect(detailOf(tree.first, counted).checkoutNotice).toBeUndefined();

            const read = { ...counted, projectRoot: tree.first };
            const reads = (run: () => unknown) => gitEntryReads(spyOn, tree.first, run);
            expect(await reads(() => detailOf(tree.first, read))).toBe(1);
            expect(await reads(() => detailOf(tree.first, { ...read, rows: files }))).toBe(0);
            const sidebar = () => buildSidebarSnapshot("ses-young", tree.first, undefined, read);
            expect(await reads(sidebar)).toBe(0);
            expect(sidebar()).not.toHaveProperty("checkoutNotice");

            for (const [id, left] of [
                ["a", today],
                ["b", undefined],
            ] as const) {
                kernel.seedDecision({
                    object_id: `mem_${id.repeat(32)}`,
                    decision_kind: "PROJECT_RULES",
                    summary: `Rule ${id}.`,
                    labeled: false,
                    disposition: "stale",
                });
                const marked = { ...kernel.snapshot("explicit_search"), projectRoot: tree.first };
                expect(detailOf(tree.first, marked)).toMatchObject({ memoryCount: 2 });
                expect(detailOf(tree.first, marked).checkoutNotice).toBe(left);
            }
        } finally {
            setSystemTime();
            tree.remove();
        }
    });

    test("a session keeps the root that its first route named when its directory becomes a checkout, and a new one goes by that", async () => {
        const tree = checkoutTree();
        const kernels = kernelsOf(tree);
        let atRead = () => {};
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (request) => {
                atRead();
                return kernels.get(request.projectRoot)?.reply(request);
            },
        );
        const live = createLiveSessionState();
        const { handlers } = register(
            CONFIG,
            DAEMON_STATUS,
            live,
            undefined,
            undefined,
            tree.below,
        );
        const poll = async (sessionId: string) =>
            (await handlers.get("sidebar-snapshot")?.({ sessionId })) as unknown as SidebarSnapshot;
        try {
            const before = await poll("ses-root-moves");
            atRead = () => mkdirSync(join(tree.below, ".git"), { recursive: true });
            const during = await poll("ses-root-moves-at-read");
            clearSessionPollCaches("ses-root-moves");
            for (const shown of [before, during, await poll("ses-root-moves")]) {
                expect(shown.memoryCount).toBe(2);
                isEndOf(shown.memoryRoot, tree.first);
            }
            const begun = await poll("ses-root-moved");
            expect(begun.memoryCount).toBe(1);
            isEndOf(begun.memoryRoot, tree.below);
            // A home directory that is a checkout is a project only where the settings allow it. Otherwise a folder there
            // goes by itself.
            rmSync(join(tree.below, ".git"), { recursive: true });
            atRead = () => {};
            __setProjectIdentityTestHooks({ homeDirectory: () => tree.first });
            for (const [allow_home_project, block] of [
                [false, tree.below],
                [true, undefined],
            ] as const) {
                const config = { ...CONFIG, allow_home_project };
                const at = [undefined, undefined, tree.below] as const;
                const home = register(config, DAEMON_STATUS, createLiveSessionState(), ...at);
                const sessionId = `ses-home-${allow_home_project}`;
                const shown = await home.handlers.get("sidebar-snapshot")?.({ sessionId });
                const { blockRoot } = shown as unknown as SidebarSnapshot;
                if (block) isEndOf(blockRoot, block);
                else expect(blockRoot).toBeUndefined();
            }
        } finally {
            __setProjectIdentityTestHooks({});
            call.mockRestore();
            tree.remove();
        }
    });

    test("does not say that the folder of a session shares memory where OpenCode has not named it", async () => {
        const tree = checkoutTree();
        const kernels = kernelsOf(tree);
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (request) => kernels.get(request.projectRoot)?.reply(request),
        );
        const elsewhere = createLiveSessionState();
        const unnamed = registerUnnamed(CONFIG).handlers;
        const named = register(
            CONFIG,
            DAEMON_STATUS,
            elsewhere,
            undefined,
            undefined,
            undefined,
            (sessionId) => (sessionId === "ses-named-below" ? tree.below : null),
        ).handlers;
        const roots = async (handlers: typeof named, sessionId: string) => {
            const at = { sessionId, directory: tree.below };
            const shown = [];
            for (const method of ["sidebar-snapshot", "status-detail"]) {
                const answer = await handlers.get(method)?.(at);
                shown.push(answer as unknown as StatusDetail);
            }
            return shown;
        };
        try {
            await roots(named, "ses-named-late");
            elsewhere.namedDirectoryBySession.set("ses-named-late", tree.linked);
            for (const [handlers, sessionId] of [
                [unnamed, "ses-unnamed-below"],
                [named, "ses-named-late"],
            ] as const) {
                for (const shown of await roots(handlers, sessionId)) {
                    expect(shown.memoryCount).toBe(2);
                    isEndOf(shown.memoryRoot, tree.first);
                    expect(shown.checkoutNotice).toBeUndefined();
                }
            }
            const [, detail] = await roots(named, "ses-named-below");
            expect(detail?.memoryCount).toBe(2);
            expect(detail?.checkoutNotice).toStartWith(sharedFolderSentence(tree.first));
        } finally {
            call.mockRestore();
            tree.remove();
        }
    });

    test("cuts a root of wide letters to the columns of a row", () => {
        const { memoryRoot } = buildSidebarSnapshot(
            "ses-memory-wide",
            `/srv/${"長い名前のディレクトリ".repeat(3)}`,
            undefined,
            new FakeKernel().snapshot("explicit_search"),
        );
        // The ellipsis takes 1 of the 25 columns, and each of the 12 letters takes 2.
        expect(memoryRoot).toBe("…リ長い名前のディレクトリ");
    });

    test("escapes what a root would draw on the terminal", () => {
        const { memoryRoot } = buildSidebarSnapshot(
            "ses-memory-escaped",
            "/repo/a\u001b[2Jb",
            undefined,
            new FakeKernel().snapshot("explicit_search"),
        );
        expect(memoryRoot).toBe("/repo/a\\u001b[2Jb");
    });

    test("an expired anti-memory stays out of the memory count", () => {
        const kernel = new FakeKernel();
        seedMemories(kernel);
        seedAntiMemory(kernel, "c", 1);
        seedAntiMemory(kernel, "d", Date.now() + 60_000);

        const snapshot = buildSidebarSnapshot(
            "ses-expired-anti",
            process.cwd(),
            undefined,
            kernel.snapshot("explicit_search"),
        );
        expect(snapshot.memoryCount).toBe(3);
    });
});

describe("buildStatusDetail", () => {
    test("derives dialog fields from the live model, the daemon, and config; storage-only fields stay neutral", () => {
        const sessionId = "ses-status-detail";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        live.subagentSessions.add(sessionId);
        const detail = buildStatusDetail(
            sessionId,
            process.cwd(),
            "test-provider/test-model",
            { execute_threshold_percentage: 65, toast_duration_ms: 2500, cache_ttl: "never" },
            live,
            undefined,
            DAEMON_STATUS,
        );

        expect(detail.contextLimit).toBe(100_000);
        expect(detail.compaction_enabled).toBe(true);
        expect(detail.isSubagent).toBe(true);
        expect(detail.toastDurationMs).toBe(2500);
        expect(detail.cacheTtl).toBe("never");
        expect(detail.cacheTtlMs).toBe(-1);
        expect(detail.cacheRemainingMs).toBe(-1);
        expect(detail.cacheNeverExpires).toBe(true);
        expect(detail.cacheExpired).toBe(false);
        expect(detail.totalTags).toBe(0);
        expect(detail.executeThreshold).toBe(65);
        expect(detail.executeThresholdMode).toBe("percentage");
        expect(detail.historyBlockTokens).toBe(detail.history_segmentTokens);
        expect(detail.compressionBudget).toBe(Math.floor(100_000 * 0.65 * 0.15));
        expect(detail.loggerDiagnostics).toEqual({
            swallowedWriteCount: 0,
            lastErrorMessage: null,
            lastErrorTime: null,
        });

        expect(detail.compactionTiming).toBeUndefined();
        expect(detail.modelUsage).toBeUndefined();
        const tokens = { input: 5_000, output: 900, cache_read: 0, cache_write: 0 };
        const row = { kind: "summary", calls: 2, ...tokens };
        const timed = buildStatusDetail(
            "ses-status-timed",
            process.cwd(),
            "test-provider/test-model",
            undefined,
            live,
            undefined,
            {
                ...DAEMON_STATUS,
                model_usage: { session: [row] },
                history_summarizer: {
                    recent_firings: [
                        {
                            firing_seq: 3,
                            source: "wrapup",
                            clock: "daemon_wall_ms",
                            fired_at_ms: 1_000,
                            published_at_ms: 2_500,
                            outcome: { kind: "published", sequence: 3 },
                        },
                    ],
                },
            },
        );
        // The TUI dialog renders exactly the lines the text status prints.
        expect(timed.compactionTiming).toEqual([
            "### Compaction Timing",
            "- Last summary #3 (wrapup): published, not yet activated",
            "- Waited to start unknown, ran 1.5s, sat unactivated still",
            "- Publish to activation: max unknown over 0 (none), 1 pending",
        ]);
        expect(timed.modelUsage?.slice(0, 2)).toEqual([
            "### Model calls of Eidnara since its daemon started",
            "- Summaries of this session: 2 calls, 5,000 tokens read, 900 output tokens, with the model's reasoning.",
        ]);
        const project = [{ ...row, kind: "sorting" }];
        const usageWith = (memory: KernelMemorySnapshot | undefined) =>
            buildStatusDetail(
                "ses-status-project",
                process.cwd(),
                undefined,
                undefined,
                undefined,
                memory,
                { ...DAEMON_STATUS, model_usage: { session: [row], project } },
            ).modelUsage?.join("\n");
        const memory: KernelMemorySnapshot = {
            state: { kind: "available" },
            rows: [],
            knownAsOf: null,
        };
        expect(usageWith(memory)).toContain("- Sorting of memories, for the whole project: ");
        // OpenCode has not named the folder of this session, so the daemon was asked for another one perhaps.
        for (const unknown of [{ ...memory, blockRootUnknown: true }, undefined]) {
            expect(usageWith(unknown)).toContain("- Summaries of this session: ");
            expect(usageWith(unknown)).not.toContain("for the whole project");
        }

        const bare = buildStatusDetail("ses-status-neutral", process.cwd());
        expect(bare.isSubagent).toBe(false);
        expect(bare.lastResponseTime).toBe(0);
        // The default "5m" TTL normalizes to milliseconds; no response has been seen, so nothing counts down.
        expect(bare.cacheTtl).toBe("5m");
        expect(bare.cacheTtlMs).toBe(300_000);
        expect(bare.cacheRemainingMs).toBe(0);
        expect(bare.cacheExpired).toBe(false);
        expect(bare.cacheNeverExpires).toBe(false);
    });

    test("cache countdown and tag totals follow the live response time and daemon status", () => {
        const sessionId = "ses-status-countdown";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const now = Date.now();
        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 10, inputTokens: 10_000 },
            updatedAt: now,
            lastResponseTime: now - 60_000,
            hasUsageTokens: true,
            model: { providerID: "test-provider", modelID: "test-model" },
        });
        const detail = buildStatusDetail(
            sessionId,
            process.cwd(),
            undefined,
            { cache_ttl: "5m" },
            live,
            undefined,
            { ...DAEMON_STATUS, tag_count: 12 },
        );
        expect(detail.totalTags).toBe(12);
        expect(detail.lastResponseTime).toBe(now - 60_000);
        expect(detail.cacheTtlMs).toBe(300_000);
        expect(detail.cacheRemainingMs).toBeGreaterThan(230_000);
        expect(detail.cacheRemainingMs).toBeLessThanOrEqual(240_000);
        expect(detail.cacheExpired).toBe(false);

        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 10, inputTokens: 10_000 },
            updatedAt: now,
            lastResponseTime: now - 600_000,
            hasUsageTokens: true,
            model: { providerID: "test-provider", modelID: "test-model" },
        });
        const expired = buildStatusDetail(
            sessionId,
            process.cwd(),
            undefined,
            { cache_ttl: "5m" },
            live,
        );
        expect(expired.cacheRemainingMs).toBe(0);
        expect(expired.cacheExpired).toBe(true);

        // A response recorded for another model does not start the new model's countdown.
        const switched = buildStatusDetail(
            sessionId,
            process.cwd(),
            "test-provider/other-model",
            { cache_ttl: "5m" },
            live,
        );
        expect(switched.lastResponseTime).toBe(0);
        expect(switched.cacheRemainingMs).toBe(0);
        expect(switched.cacheExpired).toBe(false);
    });

    test("an unparseable cache TTL falls back to the daemon's five-minute default", () => {
        const sessionId = "ses-status-bad-ttl";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const now = Date.now();
        live.contextUsageBySession.set(sessionId, {
            usage: { percentage: 10, inputTokens: 10_000 },
            updatedAt: now,
            lastResponseTime: now - 60_000,
            hasUsageTokens: true,
            model: { providerID: "test-provider", modelID: "test-model" },
        });
        for (const cacheTtl of ["5d", ""]) {
            const detail = buildStatusDetail(
                sessionId,
                process.cwd(),
                undefined,
                { cache_ttl: cacheTtl },
                live,
            );
            expect(detail.cacheTtl).toBe(cacheTtl);
            expect(detail.cacheTtlMs).toBe(300_000);
            expect(detail.cacheRemainingMs).toBeGreaterThan(230_000);
            expect(detail.cacheNeverExpires).toBe(false);
        }
    });

    test("the compression budget applies the effective threshold without an extra cap", () => {
        const detail = buildStatusDetail(
            "ses-status-budget-90",
            process.cwd(),
            undefined,
            { execute_threshold_percentage: 90 },
            undefined,
            undefined,
            DAEMON_STATUS,
        );
        expect(detail.executeThreshold).toBe(90);
        // Mirrors resolveHistoryBudgetTokens: 100k * 0.90 * 0.15.
        expect(detail.compressionBudget).toBe(13_500);
    });

    test("a request without modelKey resolves per-model config from the live model", () => {
        const sessionId = "ses-status-live-model";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model",
        });
        const config = {
            execute_threshold_percentage: { default: 65, "test-provider/test-model": 50 },
            cache_ttl: { default: "5m", "test-provider/test-model": "10m" },
            toast_duration_ms: 1500,
        };

        const fromLive = buildStatusDetail(sessionId, process.cwd(), undefined, config, live);
        expect(fromLive.executeThreshold).toBe(50);
        expect(fromLive.cacheTtl).toBe("10m");
        expect(fromLive.toastDurationMs).toBe(1500);

        // An explicit request key wins over the live model.
        const requested = buildStatusDetail(
            sessionId,
            process.cwd(),
            "other-provider/other-model",
            config,
            live,
        );
        expect(requested.executeThreshold).toBe(65);
        expect(requested.cacheTtl).toBe("5m");
    });

    test("the dialog's cache TTL matches the sidebar's base-model lookup", () => {
        const sessionId = "ses-status-derived-model";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, {
            providerID: "test-provider",
            modelID: "test-model-fast",
        });
        const config = { cache_ttl: { default: "5m", "test-provider/test-model": "10m" } };

        const snapshot = buildSidebarSnapshot(sessionId, process.cwd(), live, undefined, config);
        const detail = buildStatusDetail(sessionId, process.cwd(), undefined, config, live);
        expect(snapshot.cacheTtl).toBe("10m");
        expect(detail.cacheTtl).toBe("10m");
    });

    test("a requested modelKey drives the base snapshot when live state has no model", () => {
        const sessionId = "ses-status-requested-model";
        const detail = buildStatusDetail(
            sessionId,
            process.cwd(),
            "test-provider/test-model",
            { execute_threshold_tokens: { "test-provider/test-model": 50_000 } },
            createLiveSessionState(),
            undefined,
            { usage: { current_total_input_tokens: 64_000, context_limit_tokens: 100_000 } },
        );
        expect(detail.contextLimit).toBe(100_000);
        expect(detail.native_context_usage_percentage).toBe(50);
        expect(detail.executeThresholdMode).toBe("tokens");
        expect(detail.executeThresholdTokens).toBe(50_000);

        const noDaemon = buildStatusDetail(
            sessionId,
            process.cwd(),
            "test-provider/test-model",
            undefined,
            createLiveSessionState(),
        );
        expect(noDaemon.contextLimit).toBe(128_000);
    });

    test("a requested modelKey overrides a stale live model without rewriting live state", () => {
        const sessionId = "ses-status-stale-live";
        const live = createLiveSessionState();
        live.liveModelBySession.set(sessionId, { providerID: "stale", modelID: "model" });
        const config = {
            execute_threshold_percentage: { default: 65, "test-provider/test-model": 50 },
            cache_ttl: { default: "5m", "test-provider/test-model": "10m" },
        };
        const detail = buildStatusDetail(
            sessionId,
            process.cwd(),
            "test-provider/test-model",
            config,
            live,
        );
        expect(detail.executeThreshold).toBe(50);
        expect(detail.cacheTtl).toBe("10m");
        expect(live.liveModelBySession.get(sessionId)).toEqual({
            providerID: "stale",
            modelID: "model",
        });
    });
});

describe("clearWorkMetricsCarry", () => {
    const originalXdgDataHome = process.env.XDG_DATA_HOME;
    let dataHome: string | undefined;

    afterEach(() => {
        closeReadOnlySessionDb();
        if (originalXdgDataHome === undefined) delete process.env.XDG_DATA_HOME;
        else process.env.XDG_DATA_HOME = originalXdgDataHome;
        if (dataHome) rmSync(dataHome, { recursive: true, force: true });
        dataHome = undefined;
    });

    function openTempOpenCodeDb(): Database {
        dataHome = mkdtempSync(join(tmpdir(), "rpc-handlers-carry-"));
        const dbPath = join(dataHome, "opencode", "opencode.db");
        mkdirSync(dirname(dbPath), { recursive: true });
        const db = new Database(dbPath);
        db.exec(
            "CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, time_created INTEGER NOT NULL, data TEXT NOT NULL)",
        );
        process.env.XDG_DATA_HOME = dataHome;
        return db;
    }

    function insertAssistantRow(
        db: Database,
        sessionId: string,
        id: string,
        timeCreated: number,
        inputTokens: number,
    ): void {
        db.prepare(
            "INSERT INTO message (id, session_id, time_created, data) VALUES (?, ?, ?, ?)",
        ).run(
            id,
            sessionId,
            timeCreated,
            JSON.stringify({
                id,
                role: "assistant",
                agent: "build",
                providerID: "test-provider",
                modelID: "test-model",
                time: { created: timeCreated, completed: timeCreated + 5 },
                tokens: { input: inputTokens, output: 10, cache: { read: 0, write: 0 } },
            }),
        );
    }

    test("usage lost from memory is recovered from the newest persisted response", () => {
        const sessionId = "ses-usage-recovered";
        const db = openTempOpenCodeDb();
        insertAssistantRow(db, sessionId, "a", 1, 10_000);
        insertAssistantRow(db, sessionId, "b", 2, 64_000);
        closeQuietly(db);

        // No live model and no live usage: both come back from the database.
        const live = createLiveSessionState();
        const snapshot = buildSidebarSnapshot(sessionId, process.cwd(), live);
        expect(snapshot.inputTokens).toBe(64_000);
        expect(snapshot.usagePercentage).toBe(50);
        const recovered = live.contextUsageBySession.get(sessionId);
        expect(recovered?.messageID).toBe("b");
        expect(recovered?.model).toEqual({ providerID: "test-provider", modelID: "test-model" });
        expect(recovered?.lastResponseTime).toBe(7);

        // The recovered entry is cached, so the dialog's countdown starts from the persisted response time.
        const detail = buildStatusDetail(sessionId, process.cwd(), undefined, undefined, live);
        expect(detail.lastResponseTime).toBe(7);
    });

    test("without the state of its instance a session is shown by the newest answer in the database, against the limit that the daemon was told", () => {
        const sessionId = "ses-usage-without-instance";
        const db = openTempOpenCodeDb();
        const usage = { current_total_input_tokens: 9_000, context_limit_tokens: 200_000 };
        const shown = () => {
            const detail = buildStatusDetail(
                sessionId,
                process.cwd(),
                undefined,
                undefined,
                undefined,
                undefined,
                { usage },
            );
            const { inputTokens, contextLimit, usagePercentage, windowGeometry } = detail;
            const native = detail.native_context_usage_percentage;
            return { inputTokens, contextLimit, usagePercentage, windowGeometry, native };
        };
        const unknown = { windowGeometry: undefined, native: undefined };
        const limit = { contextLimit: 200_000, ...unknown };
        insertAssistantRow(db, sessionId, "a", 1, 50_000);
        expect(shown()).toEqual({ inputTokens: 50_000, usagePercentage: 25, ...limit });
        // No event of the session comes here, so the next poll reads the database again.
        insertAssistantRow(db, sessionId, "b", 2, 100_000);
        closeQuietly(db);
        expect(shown()).toEqual({ inputTokens: 100_000, usagePercentage: 50, ...limit });
    });

    test("recovery ignores responses at or before the newest compaction summary", () => {
        const sessionId = "ses-usage-compacted";
        const db = openTempOpenCodeDb();
        insertAssistantRow(db, sessionId, "a", 1, 90_000);
        // The compaction summary is an assistant row flagged `summary`; its own tokens describe the compaction call.
        db.prepare(
            "INSERT INTO message (id, session_id, time_created, data) VALUES (?, ?, ?, ?)",
        ).run(
            "s",
            sessionId,
            2,
            JSON.stringify({
                id: "s",
                role: "assistant",
                summary: true,
                finish: "stop",
                providerID: "test-provider",
                modelID: "test-model",
                tokens: { input: 95_000, output: 500, cache: { read: 0, write: 0 } },
            }),
        );

        const live = createLiveSessionState();
        expect(buildSidebarSnapshot(sessionId, process.cwd(), live).inputTokens).toBe(0);
        expect(live.contextUsageBySession.has(sessionId)).toBe(false);

        // The daemon still holds the pre-compaction sample a transform forwarded; a compacted session with no later response reports zero, not that copy.
        expect(
            buildSidebarSnapshot(
                sessionId,
                process.cwd(),
                createLiveSessionState(),
                undefined,
                undefined,
                {
                    usage: { current_total_input_tokens: 90_000, context_limit_tokens: 100_000 },
                },
            ).inputTokens,
        ).toBe(0);

        insertAssistantRow(db, sessionId, "b", 3, 12_000);
        closeQuietly(db);
        expect(buildSidebarSnapshot(sessionId, process.cwd(), live).inputTokens).toBe(12_000);
        // The persisted post-compaction sample wins over the daemon's copy even from a fresh process.
        expect(
            buildSidebarSnapshot(
                sessionId,
                process.cwd(),
                createLiveSessionState(),
                undefined,
                undefined,
                {
                    usage: { current_total_input_tokens: 90_000, context_limit_tokens: 100_000 },
                },
            ).inputTokens,
        ).toBe(12_000);
    });

    test("recovery orders the compaction boundary by (time_created, id) and tolerates malformed rows", () => {
        const sessionId = "ses-usage-boundary-tuple";
        const db = openTempOpenCodeDb();
        const insert = db.prepare(
            "INSERT INTO message (id, session_id, time_created, data) VALUES (?, ?, ?, ?)",
        );
        insert.run("bad", sessionId, 1, "{not json");
        insert.run(
            "s",
            sessionId,
            5,
            JSON.stringify({
                role: "assistant",
                summary: true,
                providerID: "test-provider",
                modelID: "test-model",
                tokens: { input: 95_000, output: 500, cache: { read: 0, write: 0 } },
            }),
        );
        // Same millisecond as the summary, id sorts after it: this response is post-compaction.
        insertAssistantRow(db, sessionId, "t", 5, 7_000);
        closeQuietly(db);

        const live = createLiveSessionState();
        const snapshot = buildSidebarSnapshot(sessionId, process.cwd(), live);
        expect(snapshot.inputTokens).toBe(7_000);
        expect(live.contextUsageBySession.get(sessionId)?.messageID).toBe("t");
    });

    test("a retained carry survives row deletion until the session is cleared", () => {
        const sessionId = "ses-carry-clear";
        const db = openTempOpenCodeDb();
        insertAssistantRow(db, sessionId, "a", 1, 1_000);
        insertAssistantRow(db, sessionId, "b", 2, 2_000);

        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(2_000);

        // The carry holds row `a` as its watermark, so the next poll still reports `a` after the rows vanish.
        db.exec("DELETE FROM message");
        closeQuietly(db);
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(1_000);

        clearWorkMetricsCarry(sessionId);
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(0);
    });

    test("message.removed clears the carry so the next poll re-reads the session", async () => {
        const sessionId = "ses-carry-removed";
        const db = openTempOpenCodeDb();
        // A prompt drop at `b` closes a 3k phase, so the total is 3k + 2k while `a` exists and 2k once it is gone.
        insertAssistantRow(db, sessionId, "a", 1, 3_000);
        insertAssistantRow(db, sessionId, "b", 2, 1_000);
        insertAssistantRow(db, sessionId, "c", 3, 2_000);
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(5_000);

        db.exec("DELETE FROM message WHERE id = 'a'");
        closeQuietly(db);
        // The carry already folded `a`, so a poll without the event still reports the closed phase.
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(5_000);

        const handle = createEventHandler({ contextUsageMap: new BoundedSessionMap(8) });
        await handle({
            event: {
                type: "message.removed",
                properties: { sessionID: sessionId, messageID: "a" },
            },
        });
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(2_000);
    });

    test("an update to a folded row clears the carry; an update to the held-back newest row keeps it", () => {
        const sessionId = "ses-carry-updated";
        const db = openTempOpenCodeDb();
        insertAssistantRow(db, sessionId, "a", 1, 3_000);
        insertAssistantRow(db, sessionId, "b", 2, 1_000);
        insertAssistantRow(db, sessionId, "c", 3, 2_000);
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(5_000);

        // Row `a` shrinks to 1.5k, so the phase `b` closes is worth 1.5k once re-read.
        db.prepare("UPDATE message SET data = ? WHERE id = 'a'").run(
            JSON.stringify({
                id: "a",
                role: "assistant",
                agent: "build",
                tokens: { input: 1_500, output: 10, cache: { read: 0, write: 0 } },
            }),
        );
        closeQuietly(db);

        // `c` is the held-back newest row (watermark is `b`), so an update to it leaves the carry alone.
        clearWorkMetricsCarryIfFolded(sessionId, "c");
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(5_000);

        clearWorkMetricsCarryIfFolded(sessionId, "a");
        expect(buildSidebarSnapshot(sessionId, process.cwd()).totalInputTokens).toBe(3_500);
    });
});

describe("BoundedTtlCache", () => {
    test("get drops an expired entry and set sweeps every expired entry", () => {
        const cache = new BoundedTtlCache<string>(2_000, 32);
        cache.set("a", "alpha", 1_000);
        expect(cache.get("a", 2_500)).toBe("alpha");
        expect(cache.get("a", 3_000)).toBeUndefined();
        expect(cache.size).toBe(0);
        cache.set("a", "alpha", 1_000);
        cache.set("b", "beta", 1_000);
        cache.set("c", "gamma", 5_000);
        expect(cache.size).toBe(1);
        expect(cache.get("c", 5_000)).toBe("gamma");
    });

    test("a full cache evicts its oldest entry on insert but refreshes a live key in place", () => {
        const cache = new BoundedTtlCache<string>(60_000, 2);
        cache.set("a", "alpha", 1_000);
        cache.set("b", "beta", 2_000);
        cache.set("b", "beta-2", 2_500);
        expect(cache.size).toBe(2);
        expect(cache.get("a", 2_500)).toBe("alpha");
        expect(cache.get("b", 2_500)).toBe("beta-2");
        cache.set("c", "gamma", 3_000);
        expect(cache.size).toBe(2);
        expect(cache.get("a", 3_000)).toBeUndefined();
        expect(cache.get("b", 3_000)).toBe("beta-2");
        expect(cache.get("c", 3_000)).toBe("gamma");
    });
});

describe("CoalescedTtlCache", () => {
    test("concurrent misses share one load, a settled value is cached, and a failure is not", async () => {
        const cache = new CoalescedTtlCache<number>(60_000, 8);
        let loads = 0;
        let release: ((value: number) => void) | undefined;
        const load = () =>
            new Promise<number>((resolve) => {
                loads += 1;
                release = resolve;
            });

        const first = cache.getOrLoad("k", load);
        const second = cache.getOrLoad("k", load);
        expect(loads).toBe(1);
        release?.(7);
        expect(await Promise.all([first, second])).toEqual([7, 7]);
        expect(await cache.getOrLoad("k", load)).toBe(7);
        expect(loads).toBe(1);

        await expect(
            cache.getOrLoad("bad", () => Promise.reject(new Error("boom"))),
        ).rejects.toThrow("boom");
        let recovered = 0;
        await cache.getOrLoad("bad", async () => {
            recovered += 1;
            return 1;
        });
        expect(recovered).toBe(1);
    });

    test("invalidate drops cached and in-flight entries under a prefix and rejects the late load", async () => {
        const cache = new CoalescedTtlCache<number>(60_000, 8);
        await cache.getOrLoad("ses\u001f/a", async () => 1);
        await cache.getOrLoad("other\u001f/a", async () => 2);
        let release: ((value: number) => void) | undefined;
        const pending = cache.getOrLoad(
            "ses\u001f/b",
            () =>
                new Promise<number>((resolve) => {
                    release = resolve;
                }),
        );

        cache.invalidate("ses\u001f");
        release?.(3);
        await expect(pending).rejects.toThrow("invalidated");

        let reloaded = 0;
        expect(
            await cache.getOrLoad("ses\u001f/a", async () => {
                reloaded += 1;
                return 4;
            }),
        ).toBe(4);
        expect(reloaded).toBe(1);
        expect(await cache.getOrLoad("other\u001f/a", async () => 99)).toBe(2);
    });
});
