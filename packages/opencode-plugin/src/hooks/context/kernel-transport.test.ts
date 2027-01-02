import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { HostCallError, HostClient } from "../../shared/host-client";
import * as hostLifecycle from "../../shared/host-lifecycle";
import { connectionFilePath } from "../../shared/host-lifecycle/paths";
import { setSessionOutdated } from "../../shared/host-lifecycle/unconfirmed-daemon";
import {
    ConnectionIdentityChangedError,
    isAvailable,
    KernelClient,
    type KernelTransport,
    type KernelTransportCall,
    type MemoryState,
    renderToolStateText,
    stateKey,
    TokenCache,
} from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import * as logger from "../../shared/logger";
import { renderMemoryList } from "../../shared/memory-list";
import { runMemoryMarkCommand } from "../../shared/memory-mark-command";
import { ALICE } from "../../testing/named-person";
import { UPDATED_SENTENCE } from "../../testing/updated-package";
import { executeEidnaraMemory } from "../../tools/eidnara-memory/execute";
import { executeEidnaraSearch } from "../../tools/eidnara-search/execute";
import { summariesCall } from "../../tools/eidnara-search/session-summaries";
import {
    closeKernelSession,
    createKernelClient,
    createKernelTransport,
    MAX_CONNECTION_FILE_STATES,
    MAX_TOKEN_CACHE_PROJECTS,
    resetKernelClientsForTest,
    sharedConnectionFilesForTest,
    sharedStateForTest,
} from "./kernel-transport";
import {
    __moduleTransportTest,
    configureManagedDemandStart,
    createLazyManagedDemandStart,
    HostModuleTransport,
    type ManagedDemandStart,
} from "./module-transport";

const PROJECT = "/repo/project";
const SESSION = "session-a";
const MISSING_CONNECTION_FILE = "/tmp/kernel-transport-test-missing-connection.json";

const demandStartNeverInvoked: ManagedDemandStart = () => {
    throw new Error("demand start must not run during gating");
};

function managedTransport(): HostModuleTransport {
    return new HostModuleTransport({ demandStart: demandStartNeverInvoked });
}

function explicitTransport(): HostModuleTransport {
    return new HostModuleTransport({
        connectionFile: MISSING_CONNECTION_FILE,
        demandStart: demandStartNeverInvoked,
    });
}

/** Reuses the created transport's gate while scripting `call`, so the client exercises the real reachability answer. */
function recordingTransport(kernelTransport: KernelTransport): {
    transport: KernelTransport;
    calls: KernelTransportCall[];
} {
    const calls: KernelTransportCall[] = [];
    return {
        calls,
        transport: {
            ...kernelTransport,
            async call(args: KernelTransportCall): Promise<unknown> {
                calls.push(args);
                return {
                    state: { kind: "available" },
                    known_as_of: 1,
                    tip: 1,
                    gated: false,
                    rows: [],
                };
            },
        },
    };
}

function client(transport: KernelTransport): KernelClient {
    return new KernelClient({ transport, enabled: true, sessionId: SESSION, projectRoot: PROJECT });
}

describe("createKernelTransport reachability gate", () => {
    test("a managed Kernel gate leaves the publication selection to the connection attempt", () => {
        const transport = managedTransport();
        let selections = 0;
        Object.defineProperty(transport, "connectionFilePath", {
            get: () => {
                selections++;
                return null;
            },
        });
        expect(transport.canDemandStart()).toBe(true);
        expect(createKernelTransport(transport).connectionFileExists()).toBe(true);
        expect(selections).toBe(0);
    });

    test("an explicit connection file never demand-starts, so a missing file is unreachable", () => {
        const transport = explicitTransport();
        expect(transport.canDemandStart()).toBe(false);
        expect(createKernelTransport(transport).connectionFileExists()).toBe(false);
    });

    test.each([
        "confirmed refusal",
        "metadata I/O failure",
    ])("a passive default transport does not dial after %s", async (fault) => {
        const dir = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-root-gate-"));
        const real = join(dir, "real");
        const holder = join(dir, "holder");
        mkdirSync(real, { mode: 0o700 });
        mkdirSync(holder, { mode: 0o700 });
        const spelled = fault === "confirmed refusal" ? join(holder, "data") : real;
        if (fault === "confirmed refusal") {
            symlinkSync(real, spelled);
            execFileSync("chmod", ["1777", holder]);
        }
        const savedRoot = process.env.XDG_DATA_HOME;
        const savedDemand = __moduleTransportTest.currentManagedDemandStart();
        configureManagedDemandStart(undefined);
        process.env.XDG_DATA_HOME = spelled;
        let failLookup = fault === "metadata I/O failure";
        const lstat = fs.lstatSync;
        const lookup = spyOn(fs, "lstatSync").mockImplementation((file, options) => {
            if (failLookup && file === spelled) {
                throw Object.assign(new Error("failed metadata lookup"), { code: "EIO" });
            }
            return lstat(file, options);
        });
        const dial = spyOn(HostClient, "connect").mockRejectedValue(new Error("dial observed"));
        try {
            const module = new HostModuleTransport();
            const transport = createKernelTransport(module);
            const call = {
                sessionId: SESSION,
                projectRoot: dir,
                method: "kernel.read",
                body: { method: "kernel.read" },
            } as const;
            expect(module.canDemandStart()).toBe(false);
            expect(module.connectionFilePath).toBeNull();
            expect(transport.connectionFileExists()).toBe(false);
            await expect(transport.call(call)).rejects.toMatchObject({ code: "data_dir_insecure" });
            expect(dial).not.toHaveBeenCalled();

            failLookup = false;
            execFileSync("chmod", ["0700", holder]);
            let admitted = module;
            if (fault === "confirmed refusal") {
                expect(module.connectionFilePath).toBeNull();
                process.env.XDG_DATA_HOME = real;
                admitted = new HostModuleTransport();
            }
            expect(admitted.connectionFilePath).toBe(connectionFilePath(real));
            await expect(createKernelTransport(admitted).call(call)).rejects.toThrow(
                "dial observed",
            );
            expect(dial).toHaveBeenCalledTimes(1);
        } finally {
            dial.mockRestore();
            lookup.mockRestore();
            configureManagedDemandStart(savedDemand);
            if (savedRoot === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = savedRoot;
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a kernel call on a managed demand-start transport reaches the transport", async () => {
        const { transport, calls } = recordingTransport(createKernelTransport(managedTransport()));
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(isAvailable(result)).toBe(true);
        expect(calls.map((call) => call.method)).toEqual(["kernel.read"]);
    });

    test("a kernel call on an explicit origin with a missing file is daemon_absent without a dial", async () => {
        const { transport, calls } = recordingTransport(createKernelTransport(explicitTransport()));
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        expect(calls).toEqual([]);
    });
});

describe("createKernelTransport method guard", () => {
    test("a body whose encoded method differs from the checked method is refused before any dial", async () => {
        const transport = createKernelTransport(managedTransport());
        await expect(
            transport.call({
                sessionId: SESSION,
                projectRoot: PROJECT,
                method: "kernel.read",
                body: { method: "session.delete", session_id: SESSION },
            }),
        ).rejects.toThrow(/encoded method is not kernel\.read/);
        await expect(
            transport.call({
                sessionId: SESSION,
                projectRoot: PROJECT,
                method: "kernel.read",
                body: "not a record",
            }),
        ).rejects.toThrow(/encoded method is not kernel\.read/);
    });

    test("a non-kernel method is refused before any dial", async () => {
        const transport = createKernelTransport(managedTransport());
        await expect(
            transport.call({
                sessionId: SESSION,
                projectRoot: PROJECT,
                method: "session.delete",
                body: { method: "session.delete", session_id: SESSION },
            }),
        ).rejects.toThrow(/refuses non-kernel method session\.delete/);
    });
});

describe("createKernelTransport ranking route", () => {
    test("retrieval.query passes the method guard and reaches the module transport", async () => {
        const transport = createKernelTransport(managedTransport());
        const sent = transport.call({
            sessionId: SESSION,
            projectRoot: PROJECT,
            method: "retrieval.query",
            body: { method: "retrieval.query", session_id: SESSION, query: "x" },
        });
        // The fixture's demand start refuses to run, which proves the call got past the guard to the dial.
        await expect(sent).rejects.toThrow(/demand start must not run/);
    });
});

describe("createKernelTransport candidates route", () => {
    test("review.candidates passes the method guard and reaches the module transport", async () => {
        const transport = createKernelTransport(managedTransport());
        const sent = transport.call({
            sessionId: SESSION,
            projectRoot: PROJECT,
            method: "review.candidates",
            body: {
                method: "review.candidates",
                session_id: SESSION,
                project_root: PROJECT,
                decision_object_id: "obj-decision",
                after: null,
            },
        });
        // The demand-start error distinguishes transport execution from method-guard rejection.
        await expect(sent).rejects.toThrow(/demand start must not run/);
    });
});

describe("createKernelTransport chain route", () => {
    test("kernel.chain passes the method guard and reaches the module transport", async () => {
        const transport = createKernelTransport(managedTransport());
        const sent = transport.call({
            sessionId: SESSION,
            projectRoot: PROJECT,
            method: "kernel.chain",
            body: {
                method: "kernel.chain",
                session_id: SESSION,
                project_root: PROJECT,
                ids: ["obj-decision"],
            },
        });
        // A method outside the transport's set is refused with another message, before the dial.
        await expect(sent).rejects.toThrow(/demand start must not run/);
    });
});

describe("createKernelTransport store lifecycle translation", () => {
    function storageTransport(storage: "starting" | "unavailable"): HostModuleTransport {
        return new HostModuleTransport({
            demandStart: async () => ({ ok: true, reason: "ready", storage }),
        });
    }

    test("a managed daemon whose store is starting or unavailable reads as the matching unavailable reason", async () => {
        for (const storage of ["starting", "unavailable"] as const) {
            const result = await client(createKernelTransport(storageTransport(storage))).read({
                surface: "auto_inject",
            });
            expect(result.state).toEqual({ kind: "unavailable", reason: `store_${storage}` });
        }
    });

    test("the daemon's terminal store_unavailable answer while its store opens reads as unavailable:store_unavailable", async () => {
        const module = managedTransport();
        module.call = async () => {
            throw new HostCallError("terminal", "store is opening", "store_unavailable");
        };
        const result = await client(createKernelTransport(module)).read({
            surface: "auto_inject",
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "store_unavailable" });
    });
});

describe("createKernelTransport full lane translation", () => {
    const BUSY =
        "Memory is busy with other calls. Nothing is wrong: send this call again by itself.";
    const INTERNAL = "Memory hit an internal error; see the plugin log.";
    const told = ({ state }: { state: MemoryState }) => [
        stateKey(state),
        renderToolStateText(state),
    ];

    /** Its route opens for no call, so the first call of a session keeps the lane until its signal ends it. */
    function heldTransport(): HostModuleTransport {
        const ensureRoute = (
            _session: string,
            _root: string,
            _until: unknown,
            signal: AbortSignal,
        ) =>
            new Promise((_, reject) => {
                signal.addEventListener("abort", () => reject(signal.reason), { once: true });
            });
        return Object.assign(managedTransport(), { ensureRoute });
    }

    test("of twelve reads in one step, the three without a place read as busy", async () => {
        const module = heldTransport();
        const sends = spyOn(module, "call");
        const kernel = client(createKernelTransport(module));
        const caller = new AbortController();
        const { signal } = caller;
        const answers = Array.from({ length: 12 }, () =>
            kernel.read({ surface: "explicit_search", signal }).then(told),
        );
        const refused = await Promise.all(answers.slice(9));
        // No refused call is tried again behind the model's back.
        expect(sends).toHaveBeenCalledTimes(12);
        caller.abort();
        const placed = await Promise.all(answers.slice(0, 9));
        expect(refused).toEqual(Array(3).fill(["unavailable:lane_full", BUSY]));
        expect(placed.map(([key]) => key)).toEqual(Array(9).fill("cancelled"));
    });

    test("a write reads as busy too, also where other sessions hold the places that wait", async () => {
        const transport = createKernelTransport(heldTransport());
        const caller = new AbortController();
        const { signal } = caller;
        const of = (sessionId: string) =>
            new KernelClient({ transport, enabled: true, sessionId, projectRoot: PROJECT });
        // Two sessions of nine calls have sixteen that wait, and the third session has one that runs.
        const held = ["one", "two"].flatMap((session) =>
            Array.from({ length: 9 }, () => of(session).read({ surface: "auto_inject", signal })),
        );
        const third = of("three");
        held.push(third.read({ surface: "auto_inject", signal }));
        // With its token in hand, the write is the one call that is refused.
        const write = await third.commit({
            actor: "agent",
            operationId: "made-up",
            cause: "made up",
            tokens: [{ object_id: "mem_made_up", known_as_of: 1 }],
            operations: [{ op: "retire_decision", object_id: "mem_made_up" }],
        });
        caller.abort();
        const placed = await Promise.all(held);
        expect(placed.map(({ state }) => state.kind)).toEqual(Array(19).fill("cancelled"));
        expect(told(write)).toEqual(["unavailable:lane_full", BUSY]);
    });

    test("every other failed call keeps its state and its text", async () => {
        const absent = [
            "unavailable:daemon_absent",
            "Memory is unavailable because the daemon is not running.",
        ];
        const internal = ["invalid:internal", INTERNAL];
        const named = (name: string, code: string) =>
            Object.assign(new Error("made up"), { name, code });
        for (const [error, today] of [
            [new HostCallError("terminal", "made up", "internal_error"), internal],
            [Object.assign(new Error("made up"), { code: "EBUSY" }), internal],
            [named("MadeUpError", "EBUSY"), internal],
            [named("ModuleLaneFullError", "EIO"), internal],
            // The two further errors of a call out of place.
            [new HostCallError("not_sent", "made up", "ring_full"), absent],
            [
                new HostCallError("terminal", "made up", "authority_transform_page_in_progress"),
                internal,
            ],
        ] as const) {
            const module = managedTransport();
            module.call = () => Promise.reject(error);
            const read = await client(createKernelTransport(module)).read({
                surface: "explicit_search",
            });
            expect([error, told(read)]).toEqual([error, [...today]]);
        }
    });

    test("eight searches in one step are all answered", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: `mem_${"a".repeat(32)}`,
            decision_kind: "NAMING",
            summary: "Made-up handlers end in Handler.",
        });
        const daemon = new FakeKernelTransport(kernel);
        // The lane is the transport's own. Only the route and the daemon behind it are made up.
        const module = Object.assign(managedTransport(), {
            ensureRoute: async () => ({ client: null, generation: 0, projectRoot: PROJECT }),
            requestUntil: async (_route: unknown, body: { method: string }) =>
                daemon.call({
                    sessionId: SESSION,
                    projectRoot: PROJECT,
                    method: body.method,
                    body,
                }),
        });
        const memory = client(createKernelTransport(module));
        const found = await Promise.all(
            Array.from({ length: 8 }, () =>
                executeEidnaraSearch(
                    { kernelClient: () => memory, resolveProjectPath: () => PROJECT },
                    { query: "handlers", sources: ["memory"] },
                    { sessionID: SESSION, directory: "/tmp" },
                ),
            ),
        );
        for (const { status, text } of found) {
            expect([status, text]).toEqual([
                "complete",
                expect.stringContaining("Made-up handlers"),
            ]);
        }
    });

    test("the plugin's log names the full queue and holds no text of the query", async () => {
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        const kernel = client(createKernelTransport(heldTransport()));
        const caller = new AbortController();
        const ask = {
            query: "made-up words",
            destination: "local",
            signal: caller.signal,
        } as const;
        try {
            const held = Array.from({ length: 9 }, () => kernel.query(ask));
            await kernel.query(ask);
            caller.abort();
            await Promise.all(held);
            expect(warn.mock.calls).toEqual([
                [
                    SESSION,
                    "memory retrieval.query failed as unavailable:lane_full: module transport queue is full",
                ],
            ]);
        } finally {
            warn.mockRestore();
        }
    });
});

describe("a refused start", () => {
    // Written by hand from the start notice that the user reads.
    const SENTENCE =
        "The daemon that runs is not confirmed as this install's. It can be from before an upgrade. " +
        "Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` with the HOME, XDG variables, " +
        "API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. " +
        "If you updated Pi or OpenCode, or the restart answers `harness_unavailable`, run `eidnara daemon stop` instead. " +
        "Then open the harness. If this comes back and you use two harnesses, install the same release for both.";

    test.each([
        ["running", "native_payload_invalid", "as it was", SENTENCE],
        ["running", "incompatible_daemon", "as it was", SENTENCE],
        ["running", "authentication_failed", "as it was", undefined],
        ["stopped", "native_payload_invalid", "as it was", undefined],
        ["stopped", "incompatible_daemon", "as it was", undefined],
        ["running", "incompatible_daemon", "updated", UPDATED_SENTENCE],
        ["stopped", "native_payload_invalid", "updated", UPDATED_SENTENCE],
        ["stopped", "authentication_failed", "updated", undefined],
    ] as const)("is told by its cause to a caller, the tools and the list: %s, %s, package %s", async (state, reason, found, said) => {
        const isUpdated = found === "updated";
        const isUnconfirmed = said !== undefined;
        setSessionOutdated(isUpdated);
        let asked = 0;
        let now: string = state;
        // The pause is a second at first, and a slow host may take longer between two calls.
        const clock = spyOn(performance, "now").mockReturnValue(1_000);
        const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            hasLaunchTarget: true,
            demandStart: async () => {
                asked += 1;
                return {
                    result: { ok: false, state: now, reason, remediation: null },
                    storage: null,
                };
            },
            obstacle: () => undefined,
        } as never);
        try {
            const module = new HostModuleTransport({
                demandStart: createLazyManagedDemandStart({
                    declaringModuleUrl: import.meta.url,
                    parentPackageName: "@eidnara/opencode",
                }),
            });
            const failed = () =>
                module
                    .call({
                        sessionId: SESSION,
                        projectRoot: "/tmp",
                        method: "session.status",
                        body: { method: "session.status" },
                    })
                    .then(String, ({ code, message }) => [code, message]);
            const refused = said ?? `managed daemon demand failed: ${reason}`;
            expect(await failed()).toEqual([reason, refused]);
            // The second call meets the pause that the first one began.
            const [code, paused] = await failed();
            expect(code).toBe("EIDNARA_HOST_CONNECTION_BACKOFF");
            if (isUnconfirmed) expect(paused).toBe(said);
            else expect(paused).toStartWith("daemon connection backoff active for another ");
            expect(asked).toBe(1);

            const kernel = client(createKernelTransport(module));
            const read = async () => (await kernel.read({ surface: "explicit_search" })).state;
            const unconfirmed = { kind: "unavailable", reason: "daemon_unconfirmed" } as const;
            const absent = { kind: "unavailable", reason: "daemon_absent" } as const;
            expect(await read()).toEqual(isUnconfirmed ? unconfirmed : absent);
            module.endBackoff();
            expect(await read()).toEqual(
                isUnconfirmed ? unconfirmed : { kind: "invalid", reason: "internal" },
            );
            expect(asked).toBe(2);
            if (!isUnconfirmed) return;
            const list = await renderMemoryList({
                client: kernel,
                projectRoot: PROJECT,
                request: { page: 1, words: [] },
            });
            expect(list?.text).toBe(`${said} (unavailable:daemon_unconfirmed)`);
            const got = await executeEidnaraMemory({
                client: kernel,
                args: { action: "get", objectIds: ["mem_asked"] },
                action: "get",
                identity: { sessionId: SESSION, toolCallId: "call-get" },
                actor: "a test",
                disputeAdmitted: false,
            });
            expect(got).toBe(`Error: ${said}`);
            const found = await executeEidnaraSearch(
                { kernelClient: () => kernel, resolveProjectPath: () => PROJECT },
                { query: "tabs", sources: ["memory"] },
                { sessionID: SESSION, directory: "/tmp" },
            );
            expect(found).toEqual({ status: "invalid", text: `Error: ${said}` });
            const summaries = await executeEidnaraSearch(
                {
                    kernelClient: () => kernel,
                    resolveProjectPath: () => PROJECT,
                    summaries: (request) => module.call(summariesCall(request)),
                },
                { query: "tabs", sources: ["session"] },
                { sessionID: SESSION, directory: "/tmp" },
            );
            expect(summaries).toEqual({ status: "invalid", text: `Error: ${said}` });

            // Once the other daemon has ended, the same reason is told by its code again. An update lasts.
            now = "stopped";
            module.endBackoff();
            expect(await failed()).toEqual([
                reason,
                isUpdated ? said : `managed daemon demand failed: ${reason}`,
            ]);
        } finally {
            setSessionOutdated(false);
            clock.mockRestore();
            policy.mockRestore();
        }
    });
});

describe("the lifetime of a kernel client", () => {
    test("a route that the daemon refuses is not dropped for an instance that has ended meanwhile", async () => {
        for (const ends of [true, false]) {
            const lifetime = new AbortController();
            let dropped = 0;
            const client = createKernelClient({
                sessionId: "ses",
                projectRoot: "/repo",
                config: {},
                lifetime: lifetime.signal,
                transport: {
                    connectionFileExists: () => true,
                    call: async () => {
                        if (ends) lifetime.abort();
                        throw new HostCallError("terminal", "no binding", "route_unbound");
                    },
                    ensureRoute: async () => {
                        dropped += 1;
                    },
                },
            });
            const { state } = await client.read({ surface: "explicit_search" });
            expect(state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
            expect(dropped).toBe(ends ? 0 : 1);
        }
    });

    test("leaves a transport that is an instance of a class each of its members, and asks it nothing behind the end", async () => {
        class Counted extends FakeKernelTransport {
            asked = 0;
            override connectionFileExists(): boolean {
                this.asked += 1;
                return super.connectionFileExists();
            }
        }
        class Named extends Counted {
            daemon = "first";
            connectionIdentity(): string {
                return this.daemon;
            }
        }
        for (const transport of [new Counted(), new Named()]) {
            const lifetime = new AbortController();
            const client = createKernelClient({
                sessionId: SESSION,
                projectRoot: PROJECT,
                config: {},
                transport,
                lifetime: lifetime.signal,
            });
            const read = () => client.read({ surface: "explicit_search" });
            expect(isAvailable(await read())).toBe(true);
            if (transport instanceof Named) transport.daemon = "second";
            expect(isAvailable(await read())).toBe(true);
            const named = transport.calls.map((call) => call.connectionIdentity);
            expect(named).toEqual(
                transport instanceof Named ? ["first", "second"] : [undefined, undefined],
            );
            const { asked } = transport;
            expect(asked).toBeGreaterThan(0);

            lifetime.abort();
            const { state } = await read();
            expect(state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
            expect(transport.calls).toHaveLength(2);
            expect(transport.asked).toBe(asked);
        }
    });
});

describe("shared transport eviction", () => {
    afterEach(() => {
        resetKernelClientsForTest();
    });

    const files = Array.from(
        { length: MAX_CONNECTION_FILE_STATES + 1 },
        (_, index) => `/tmp/kernel-transport-test-missing-${index}.json`,
    );
    const config = (file: string) => ({ host: { connection_file: file } });
    const keyOf = (file: string) => `explicit:${file}`;

    test("a client that outlives its shared state's eviction re-resolves through the map instead of redialing outside the cap", async () => {
        const stale = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: config(files[0] as string),
        });
        for (const file of files.slice(1)) {
            createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: config(file) });
        }
        expect(sharedConnectionFilesForTest()).toEqual(files.slice(1).map(keyOf));

        const result = await stale.read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        // The stale client's call recreated its connection file's state through the map, so the cap evicted the next-oldest entry rather than a ninth transport living on outside it.
        expect(sharedConnectionFilesForTest()).toEqual(
            [...files.slice(2), files[0] as string].map(keyOf),
        );
    });

    test("a retained client's token view follows every replacement state, so no token crosses from one daemon to the next", async () => {
        const stale = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: config(files[0] as string),
        });
        stale.tokens.rememberTokens(PROJECT, [{ object_id: "mem_a", known_as_of: 1 }], 1);
        expect(stale.tokens.get(PROJECT, "mem_a")).toBeDefined();

        // First eviction: the retained client sees the replacement state's empty cache.
        for (const file of files.slice(1)) {
            createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: config(file) });
        }
        expect(stale.tokens.get(PROJECT, "mem_a")).toBeUndefined();

        // The retained client's use recreates its state; a fresh client for the same file shares that cache.
        stale.tokens.rememberTokens(PROJECT, [{ object_id: "mem_b", known_as_of: 2 }], 2);
        const fresh = createKernelClient({
            sessionId: "session-b",
            projectRoot: PROJECT,
            config: config(files[0] as string),
        });
        expect(fresh.tokens.get(PROJECT, "mem_b")).toEqual({ object_id: "mem_b", known_as_of: 2 });

        // Second eviction of the same connection file: the retained client still holds nothing from the evicted daemon.
        for (const file of files.slice(1)) {
            createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: config(file) });
        }
        expect(sharedConnectionFilesForTest()).not.toContain(keyOf(files[0] as string));
        expect(stale.tokens.get(PROJECT, "mem_b")).toBeUndefined();
        expect(fresh.tokens.get(PROJECT, "mem_b")).toBeUndefined();
        const result = await stale.read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
    });

    test("a client that is resolved behind the end of its instance takes no state, and drops none that another has", async () => {
        const last = files.at(-1) as string;
        for (const file of files.slice(0, -1)) {
            createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: config(file) });
        }
        const resolve = (lifetime: AbortSignal) =>
            createKernelClient({
                sessionId: SESSION,
                projectRoot: PROJECT,
                config: config(last),
                lifetime,
            });
        const late = resolve(AbortSignal.abort());
        expect(late.connectionIdentity()).toBe("ended");
        const { state } = await late.read({ surface: "explicit_search" });
        expect(state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        expect(sharedConnectionFilesForTest()).toEqual(files.slice(0, -1).map(keyOf));

        const instance = new AbortController();
        const off = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: { ...config(last), memory: { enabled: false } },
            lifetime: instance.signal,
        }).forUserList();
        instance.abort();
        off.connectionIdentity();
        expect(sharedConnectionFilesForTest()).toEqual(files.slice(0, -1).map(keyOf));

        // One of a live instance takes the place of the oldest.
        resolve(new AbortController().signal);
        expect(sharedConnectionFilesForTest()).toEqual(files.slice(1).map(keyOf));
    });

    test("the managed default and an explicit empty path never share a state", () => {
        createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: {} });
        createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: { host: { connection_file: "" } },
        });
        expect(sharedConnectionFilesForTest()).toEqual(["managed-default", "explicit:"]);
    });

    test("tokens minted before the transport reconnects are discarded, since the daemon behind the connection file may have changed", () => {
        const cfg = config(files[0] as string);
        const first = createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: cfg });
        first.tokens.rememberTokens(PROJECT, [{ object_id: "mem_a", known_as_of: 7 }], 7);
        expect(first.tokens.knownAsOfFor(PROJECT)).toBe(7);

        const shared = sharedStateForTest(cfg)?.module;
        if (!shared) throw new Error("the resolved client must have a shared transport");
        // The same invalidation a daemon restart triggers inside the transport.
        shared.disconnect();

        expect(first.tokens.get(PROJECT, "mem_a")).toBeUndefined();
        expect(first.tokens.knownAsOfFor(PROJECT)).toBeUndefined();
        // A lower position from the new daemon is accepted rather than being shadowed by the stale higher one.
        first.tokens.rememberTokens(PROJECT, [{ object_id: "mem_a", known_as_of: 2 }], 2);
        expect(first.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 2 });
        const second = createKernelClient({
            sessionId: "session-b",
            projectRoot: PROJECT,
            config: cfg,
        });
        expect(second.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 2 });
    });

    test("disabled clients occupy no shared-state slot and answer disabled", async () => {
        const live = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: config(files[0] as string),
        });
        for (const file of files.slice(1)) {
            createKernelClient({
                sessionId: SESSION,
                projectRoot: PROJECT,
                config: { ...config(file), memory: { enabled: false } },
            });
        }
        expect(sharedConnectionFilesForTest()).toEqual([keyOf(files[0] as string)]);
        expect(live.tokens).toBe(
            createKernelClient({
                sessionId: "session-b",
                projectRoot: PROJECT,
                config: config(files[0] as string),
            }).tokens,
        );

        const disabled = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: { ...config(files[1] as string), memory: { enabled: false } },
        });
        const result = await disabled.read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "disabled" });
        expect(disabled.connectionIdentity()).toBeUndefined();
        expect(sharedConnectionFilesForTest()).toEqual([keyOf(files[0] as string)]);

        // The list that a user asks for goes out over the shared state of the file, which it takes at that call.
        const listed = await disabled.forUserList().read({ surface: "explicit_search" });
        expect(listed.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        expect(sharedConnectionFilesForTest()).toEqual(files.slice(0, 2).map(keyOf));
    });

    test("a client that reads memory as off names the directory that its root led to when it was made", async () => {
        const base = realpathSync(mkdtempSync(join(tmpdir(), "off-root-")));
        try {
            const [first, second, link] = ["first/in", "second/in", "link"].map((name) =>
                join(base, name),
            ) as [string, string, string];
            for (const directory of [first, second]) mkdirSync(directory, { recursive: true });
            symlinkSync(first, link);
            const tokens = new TokenCache();
            tokens.rememberTokens(first, [{ object_id: "mem_a", known_as_of: 7 }], 7);
            const make = (projectRoot: string, enabled = false) =>
                createKernelClient({
                    sessionId: SESSION,
                    projectRoot,
                    config: { ...config(files[0] as string), memory: { enabled } },
                    tokens,
                });
            const off = make(link);
            for (const root of [link, `${link}/..`, join(base, "none")]) {
                expect(make(root).projectRoot).toBe(make(root, true).projectRoot);
            }
            expect(off.tokens.get(first, "mem_a")).toBeUndefined();
            const answer = { state: { kind: "available" }, known_as_of: 1, tip: 1, gated: false };
            const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
                async () => ({ ...answer, truncated: false, rows: [] }),
            );
            const reaches = spyOn(HostModuleTransport.prototype, "canDemandStart").mockReturnValue(
                true,
            );
            try {
                const read = { surface: "explicit_search" } as const;
                await off.forUserList().read(read);
                rmSync(link);
                symlinkSync(second, link);
                await off.forUserList().read(read);
                expect(call.mock.calls.map(([sent]) => sent.projectRoot)).toEqual([first, first]);

                const kernel = new FakeKernel();
                kernel.memoryOff = true;
                kernel.seedDecision({
                    object_id: "mem_a",
                    decision_kind: "PROJECT_RULES",
                    summary: "a",
                });
                let isLost = true;
                call.mockImplementation(async (sent) => {
                    const reply = kernel.reply(sent);
                    if (!isLost || (sent.body as Record<string, unknown>).preview) return reply;
                    throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
                });
                const mark = (client: KernelClient) =>
                    runMemoryMarkCommand({
                        client,
                        operationId: "mark-1",
                        repeats: true,
                        actor: "user:opencode",
                        args: { event: "mark_stale", objectId: "mem_a", confirmed: true },
                    });
                expect(await mark(make(second))).toMatchObject({ kind: "refused", open: "sent" });
                isLost = false;
                expect(await mark(make(link))).toMatchObject({ kind: "applied", replayed: true });
                expect(kernel.receipts.size).toBe(1);
            } finally {
                call.mockRestore();
                reaches.mockRestore();
            }
        } finally {
            rmSync(base, { recursive: true });
        }
    });

    test("buckets a retained client fills in a replacement state stay under the project cap", () => {
        const roots = Array.from(
            { length: MAX_TOKEN_CACHE_PROJECTS + 1 },
            (_, index) => `/repo/retained-${index}`,
        );
        const retained = roots.map((root) =>
            createKernelClient({
                sessionId: SESSION,
                projectRoot: root,
                config: config(files[0] as string),
            }),
        );
        // Evict the state every retained client was resolved against.
        for (const file of files.slice(1)) {
            createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: config(file) });
        }
        // Each retained client's write recreates and fills the replacement state through its view, never through `createKernelClient`.
        retained.forEach((client, index) => {
            client.tokens.rememberTokens(
                roots[index] as string,
                [{ object_id: "mem", known_as_of: index + 1 }],
                index + 1,
            );
        });
        // The oldest bucket was tracked and evicted when the cap was exceeded; the newest survives.
        expect(retained[0]?.tokens.get(roots[0] as string, "mem")).toBeUndefined();
        expect(
            retained[MAX_TOKEN_CACHE_PROJECTS]?.tokens.get(
                roots[MAX_TOKEN_CACHE_PROJECTS] as string,
                "mem",
            ),
        ).toEqual({ object_id: "mem", known_as_of: MAX_TOKEN_CACHE_PROJECTS + 1 });
    });
});

describe("closeKernelSession", () => {
    afterEach(() => {
        resetKernelClientsForTest();
    });

    test("releases the shared transport's routes for the session and is a no-op for an unresolved connection file", () => {
        const config = { host: { connection_file: MISSING_CONNECTION_FILE } };
        createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
        const shared = sharedStateForTest(config)?.module;
        if (!shared) throw new Error("the resolved client must have a shared transport");
        const closed: string[] = [];
        shared.closeSession = (sessionId: string) => {
            closed.push(sessionId);
        };

        closeKernelSession(config, SESSION);
        closeKernelSession({ host: { connection_file: "/tmp/never-resolved.json" } }, SESSION);

        expect(closed).toEqual([SESSION]);
    });
});

describe("createKernelTransport connection identity", () => {
    test("reports the module's generation and refuses a body built under an older one before any dial", async () => {
        const module = managedTransport();
        const transport = createKernelTransport(module);
        expect(transport.connectionIdentity?.()).toBe("0");
        module.disconnect();
        expect(transport.connectionIdentity?.()).toBe("1");
        await expect(
            transport.call({
                sessionId: SESSION,
                projectRoot: PROJECT,
                method: "kernel.read",
                body: { method: "kernel.read" },
                connectionIdentity: "0",
            }),
        ).rejects.toBeInstanceOf(ConnectionIdentityChangedError);
    });

    test("sends generation-sensitive with the expected generation and turns the module's generation-changed answer into a refusal", async () => {
        const module = managedTransport();
        const seen: Array<{ generationSensitive?: boolean; expectedGeneration?: number }> = [];
        module.call = async (args) => {
            seen.push({
                generationSensitive: args.generationSensitive,
                expectedGeneration: args.expectedGeneration,
            });
            return {
                transport_status: "connection_generation_changed",
                previous_generation: 0,
                current_generation: 1,
            };
        };
        const transport = createKernelTransport(module);
        await expect(
            transport.call({
                sessionId: SESSION,
                projectRoot: PROJECT,
                method: "kernel.read",
                body: { method: "kernel.read" },
            }),
        ).rejects.toBeInstanceOf(ConnectionIdentityChangedError);
        expect(seen).toEqual([{ generationSensitive: true, expectedGeneration: 0 }]);
    });
});

describe("shared-path connection identity", () => {
    let connectionFile = "";

    beforeEach(() => {
        connectionFile = join(
            mkdtempSync(join(tmpdir(), "kernel-transport-identity-")),
            "connection.json",
        );
        writeFileSync(connectionFile, "{}");
    });

    afterEach(() => {
        resetKernelClientsForTest();
        if (connectionFile) rmSync(dirname(connectionFile), { recursive: true, force: true });
    });

    test("a daemon turnover discovered inside a call is refused, and the client's retry is built under the new generation", async () => {
        const config = { host: { connection_file: connectionFile } };
        const kernel = createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
        const shared = sharedStateForTest(config);
        if (!shared) throw new Error("the resolved client must have a shared transport");
        const { module } = shared;
        const generationsSeen: number[] = [];
        module.call = async () => {
            generationsSeen.push(module.generation);
            if (module.generation === 0) {
                module.disconnect();
                return {
                    transport_status: "connection_generation_changed",
                    previous_generation: 0,
                    current_generation: 1,
                };
            }
            return { state: { kind: "available" }, known_as_of: 1, tip: 1, gated: false, rows: [] };
        };

        const result = await kernel.read({ surface: "auto_inject" });

        expect(result.state).toEqual({ kind: "available" });
        expect(generationsSeen).toEqual([0, 1]);
    });

    test("a state with a call in flight is never evicted; the cap trims it once the call settles", async () => {
        const config = { host: { connection_file: connectionFile } };
        const kernel = createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
        const shared = sharedStateForTest(config);
        if (!shared) throw new Error("the resolved client must have a shared transport");
        const { module } = shared;
        let settle: ((value: unknown) => void) | undefined;
        module.call = () => new Promise((resolve) => (settle = resolve));

        const pending = kernel.read({ surface: "auto_inject" });
        await Bun.sleep(0);
        expect(settle).toBeDefined();

        for (let index = 0; index < MAX_CONNECTION_FILE_STATES; index += 1) {
            createKernelClient({
                sessionId: SESSION,
                projectRoot: PROJECT,
                config: {
                    host: { connection_file: `/tmp/kernel-transport-test-missing-${index}.json` },
                },
            });
        }
        // The busy state is skipped and the next idle one is evicted instead, so the busy module stays connected and reachable for a session close.
        expect(sharedStateForTest(config)?.module).toBe(module);
        expect(sharedConnectionFilesForTest()).toHaveLength(MAX_CONNECTION_FILE_STATES);
        expect(sharedConnectionFilesForTest()).not.toContain(
            "explicit:/tmp/kernel-transport-test-missing-0.json",
        );
        expect(module.generation).toBe(0);

        settle?.({
            state: { kind: "available" },
            known_as_of: 4,
            tip: 4,
            gated: false,
            rows: [
                {
                    object: {
                        object_id: "mem_a",
                        object_kind: "decision",
                        domain_id: "memory",
                        source_kind: "assistant",
                        source_id: "memory-lineage",
                        source_revision: 1,
                        created_commit_seq: 1,
                        invalidated_commit_seq: null,
                        superseded_by: null,
                        sensitivity: "normal",
                    },
                    visibility: "labeled",
                    labeled: true,
                    scope_id: "project:x",
                    token: { object_id: "mem_a", known_as_of: 4 },
                    decision: { decision_kind: "memory", payload: { summary: "s", rationale: "" } },
                },
            ],
        });
        const result = await pending;
        expect(result.state).toEqual({ kind: "available" });
        // The response's tokens landed in the state that served the call.
        expect(kernel.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 4 });

        // The next resolution trims the now-idle state.
        createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: { host: { connection_file: "/tmp/kernel-transport-test-missing-extra.json" } },
        });
        expect(sharedStateForTest(config)).toBeUndefined();
        expect(sharedConnectionFilesForTest()).toHaveLength(MAX_CONNECTION_FILE_STATES);
        expect(module.generation).toBe(1);
    });

    // Rejects a view of the shared transport, or one of an instance's lifetime, that drops the name on its way.
    test("the name that a commit expects reaches the shared transport of each client", async () => {
        const config = { host: { connection_file: connectionFile } };
        const identity = { sessionId: SESSION, projectRoot: PROJECT, config };
        const lifetime = new AbortController().signal;
        const clients = [
            createKernelClient(identity),
            createKernelClient({ ...identity, lifetime }),
        ];
        const module = sharedStateForTest(config)?.module as HostModuleTransport;
        const call = spyOn(module, "call").mockImplementation(async () => ({ state: "none" }));
        for (const kernel of clients)
            await kernel.commit({
                actor: "user:test",
                operationId: "mark",
                cause: "a test",
                operations: [{ op: "disposition", object_id: "mem_a", event: "mark_stale" }],
                expectedPerson: { name: "alice" },
            });
        const sent = call.mock.calls.map(([{ method, expectedPerson }]) => [
            method,
            expectedPerson,
        ]);
        const commit = ["kernel.commit", { name: "alice" }];
        expect(sent as unknown[]).toEqual([commit, commit]);
    });

    test("a client says whose name its session's route on the shared transport was opened with", () => {
        const config = { host: { connection_file: connectionFile } };
        const identity = { sessionId: SESSION, projectRoot: PROJECT, config };
        const lifetime = new AbortController().signal;
        const clients = [
            createKernelClient(identity),
            createKernelClient({ ...identity, lifetime }),
        ];
        const personOf = spyOn(
            sharedStateForTest(config)?.module as HostModuleTransport,
            "personOf",
        ).mockReturnValue(ALICE);
        try {
            expect(clients.map((client) => client.person())).toEqual([ALICE, ALICE]);
            const session = [SESSION, clients[0]?.projectRoot];
            expect(personOf.mock.calls as unknown[]).toEqual([session, session]);
        } finally {
            personOf.mockRestore();
        }
    });

    test("a held client takes the answers of one route on the shared transport, and throws in the place of any other", async () => {
        const config = { host: { connection_file: connectionFile } };
        const identity = { sessionId: SESSION, projectRoot: PROJECT, config };
        const lifetime = new AbortController().signal;
        const changed = new Error("another route");
        for (const client of [
            createKernelClient(identity),
            createKernelClient({ ...identity, lifetime }),
        ]) {
            const module = sharedStateForTest(config)?.module as HostModuleTransport;
            const routeOf = spyOn(module, "routeOf").mockReturnValue("alice's");
            let served = "alice's";
            const call = spyOn(module, "call").mockImplementation(async ({ onServed }) => {
                onServed?.(served);
                return { state: { kind: "unavailable", reason: "store_busy" } };
            });
            try {
                const route = client.routeNow("/asked/for");
                expect(routeOf.mock.calls.at(-1)).toEqual([SESSION, "/asked/for"]);
                const held = client.heldTo(route, changed);
                const read = () => held.read({ surface: "explicit_search" });
                expect((await read()).state).toMatchObject({ reason: "store_busy" });
                served = "bob's";
                await expect(read()).rejects.toBe(changed);
                // The client that it was made of is held to none.
                expect((await client.read({ surface: "explicit_search" })).state).toMatchObject({
                    reason: "store_busy",
                });
            } finally {
                call.mockRestore();
                routeOf.mockRestore();
            }
        }
    });

    test("a client tells its route behind the look that lets go of an ended connection, and none where memory is off", () => {
        const asked: string[] = [];
        const transport = {
            connectionIdentity: () => String(asked.push("connection")),
            routeOf: () => String(asked.push("route")),
        } as unknown as KernelTransport;
        const identity = { sessionId: SESSION, projectRoot: PROJECT, transport };
        const client = createKernelClient({ ...identity, config: {} });
        expect(client.routeNow(PROJECT)).toEqual({ connection: "1", reader: "2" });
        expect(asked).toEqual(["connection", "route"]);
        const off = createKernelClient({ ...identity, config: { memory: { enabled: false } } });
        expect(off.routeNow(PROJECT)).toBeUndefined();
        expect(asked).toHaveLength(2);
    });

    test("a token write that names a superseded connection identity is dropped", () => {
        const config = { host: { connection_file: connectionFile } };
        const kernel = createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
        const shared = sharedStateForTest(config);
        if (!shared) throw new Error("the resolved client must have a shared transport");
        const before = shared.transport.connectionIdentity?.();
        shared.module.disconnect();
        const after = shared.transport.connectionIdentity?.();
        expect(after).not.toBe(before);

        kernel.tokens.rememberTokens(PROJECT, [{ object_id: "stale", known_as_of: 9 }], 9, before);
        kernel.tokens.rememberTokens(PROJECT, [{ object_id: "fresh", known_as_of: 1 }], 1, after);

        expect(kernel.tokens.get(PROJECT, "stale")).toBeUndefined();
        expect(kernel.tokens.get(PROJECT, "fresh")).toEqual({ object_id: "fresh", known_as_of: 1 });
    });

    test("a state resolved while every other state is busy is kept, so the map overflows the cap instead of dropping it", async () => {
        const dir = dirname(connectionFile);
        const files = Array.from({ length: MAX_CONNECTION_FILE_STATES }, (_, index) =>
            join(dir, `busy-${index}.json`),
        );
        const settlers: Array<(value: unknown) => void> = [];
        const pending: Promise<unknown>[] = [];
        for (const file of files) {
            writeFileSync(file, "{}");
            const config = { host: { connection_file: file } };
            const kernel = createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
            const shared = sharedStateForTest(config);
            if (!shared) throw new Error("the resolved client must have a shared transport");
            shared.module.call = () => new Promise((resolve) => settlers.push(resolve));
            pending.push(kernel.read({ surface: "auto_inject" }));
        }
        await Bun.sleep(0);
        expect(settlers).toHaveLength(MAX_CONNECTION_FILE_STATES);

        const config = { host: { connection_file: connectionFile } };
        createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
        expect(sharedStateForTest(config)).toBeDefined();
        expect(sharedConnectionFilesForTest()).toHaveLength(MAX_CONNECTION_FILE_STATES + 1);

        for (const settle of settlers) {
            settle({
                state: { kind: "available" },
                known_as_of: 1,
                tip: 1,
                gated: false,
                rows: [],
            });
        }
        await Promise.all(pending);
        // The next new state trims back to the cap by dropping idle older states; the kept state survives.
        createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: { host: { connection_file: join(dir, "extra.json") } },
        });
        expect(sharedConnectionFilesForTest()).toHaveLength(MAX_CONNECTION_FILE_STATES);
        expect(sharedStateForTest(config)).toBeDefined();
    });

    test("a view's identity changes when its state is evicted and replaced, so a body built before the eviction is refused", async () => {
        const config = { host: { connection_file: connectionFile } };
        createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config });
        const shared = sharedStateForTest(config);
        if (!shared) throw new Error("the resolved client must have a shared transport");
        const view = shared.transport;
        const identityBefore = view.connectionIdentity?.();
        expect(identityBefore).toMatch(/^\d+:0$/);

        for (let index = 0; index < MAX_CONNECTION_FILE_STATES; index += 1) {
            createKernelClient({
                sessionId: SESSION,
                projectRoot: PROJECT,
                config: {
                    host: { connection_file: `/tmp/kernel-transport-test-missing-${index}.json` },
                },
            });
        }
        expect(sharedStateForTest(config)).toBeUndefined();

        // The replacement module also starts at generation zero; only the epoch tells the two apart.
        const identityAfter = view.connectionIdentity?.();
        expect(identityAfter).toMatch(/^\d+:0$/);
        expect(identityAfter).not.toBe(identityBefore);
        await expect(
            view.call({
                sessionId: SESSION,
                projectRoot: PROJECT,
                method: "kernel.read",
                body: { method: "kernel.read" },
                connectionIdentity: identityBefore as string,
            }),
        ).rejects.toBeInstanceOf(ConnectionIdentityChangedError);
    });
});

describe("shared-path project root canonicalization", () => {
    let dir = "";

    beforeEach(() => {
        dir = mkdtempSync(join(tmpdir(), "kernel-transport-canonical-"));
        mkdirSync(join(dir, "real"));
        symlinkSync(join(dir, "real"), join(dir, "link"));
    });

    afterEach(() => {
        resetKernelClientsForTest();
        if (dir) rmSync(dir, { recursive: true, force: true });
    });

    test("a symlinked spelling resolves to the same token bucket as the resolved spelling", () => {
        const resolved = realpathSync.native(join(dir, "real"));
        const link = join(dir, "link");
        const config = { host: { connection_file: MISSING_CONNECTION_FILE } };
        const tokens = createKernelClient({
            sessionId: SESSION,
            projectRoot: resolved,
            config,
        }).tokens;
        tokens.rememberTokens(resolved, [{ object_id: "mem_a", known_as_of: 1 }], 1);
        for (let index = 1; index < MAX_TOKEN_CACHE_PROJECTS; index += 1) {
            createKernelClient({ sessionId: SESSION, projectRoot: `/repo/other-${index}`, config });
        }
        // Resolving through the symlink must touch the resolved root's bucket rather than open a new one; a new one would push the cache past the cap and evict the resolved root.
        createKernelClient({ sessionId: SESSION, projectRoot: link, config });
        expect(tokens.get(resolved, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 1 });
    });
});

/** A transport that never dials; token-cache scoping is decided before any call. */
function inertTransport(): KernelTransport {
    return {
        connectionFileExists: () => true,
        call: () => Promise.reject(new Error("no call expected")),
        ensureRoute: async () => {},
    };
}

describe("createKernelClient token-cache scoping", () => {
    afterEach(() => {
        resetKernelClientsForTest();
    });

    test("a custom transport without explicit tokens gets a fresh cache per client", () => {
        const transport = inertTransport();
        const first = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: {},
            transport,
        });
        const second = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: {},
            transport,
        });
        expect(first.tokens).not.toBe(second.tokens);
    });

    test("explicit tokens keep continuity across clients on one custom transport", () => {
        const transport = inertTransport();
        const tokens = new TokenCache();
        const first = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: {},
            transport,
            tokens,
        });
        const second = createKernelClient({
            sessionId: "session-b",
            projectRoot: PROJECT,
            config: {},
            transport,
            tokens,
        });
        expect(first.tokens).toBe(tokens);
        expect(second.tokens).toBe(tokens);
    });

    test("explicit tokens on the shared transport stay apart from the shared cache", () => {
        const tokens = new TokenCache();
        const isolated = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: {},
            tokens,
        });
        const shared = createKernelClient({
            sessionId: "session-b",
            projectRoot: PROJECT,
            config: {},
        });
        isolated.tokens.rememberTokens(PROJECT, [{ object_id: "mem_a", known_as_of: 7 }], 7);
        expect(tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 7 });
        expect(shared.tokens.get(PROJECT, "mem_a")).toBeUndefined();
        shared.tokens.rememberTokens(PROJECT, [{ object_id: "mem_b", known_as_of: 3 }], 3);
        expect(isolated.tokens.get(PROJECT, "mem_b")).toBeUndefined();
    });

    test("explicit tokens on the shared transport are emptied when the connection is replaced", () => {
        const tokens = new TokenCache();
        const client = createKernelClient({
            sessionId: SESSION,
            projectRoot: PROJECT,
            config: {},
            tokens,
        });
        client.tokens.rememberTokens(PROJECT, [{ object_id: "mem_a", known_as_of: 7 }], 7);
        expect(client.tokens.knownAsOfFor(PROJECT)).toBe(7);

        const shared = sharedStateForTest({})?.module;
        if (!shared) throw new Error("the resolved client must have a shared transport");
        // The same invalidation a daemon restart triggers inside the transport.
        shared.disconnect();

        expect(client.tokens.get(PROJECT, "mem_a")).toBeUndefined();
        expect(client.tokens.knownAsOfFor(PROJECT)).toBeUndefined();
        expect(tokens.knownAsOfFor(PROJECT)).toBeUndefined();
        // A lower position from the new daemon is accepted rather than being shadowed by the stale higher one.
        client.tokens.rememberTokens(PROJECT, [{ object_id: "mem_a", known_as_of: 2 }], 2);
        expect(client.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 2 });
    });

    test("shared-path clients for one connection file share one token cache", () => {
        const first = createKernelClient({ sessionId: SESSION, projectRoot: PROJECT, config: {} });
        const second = createKernelClient({
            sessionId: "session-b",
            projectRoot: "/repo/other",
            config: {},
        });
        expect(first.tokens).toBe(second.tokens);
    });

    test("the shared cache drops the least-recently-resolved project's tokens past the cap", () => {
        const roots = Array.from(
            { length: MAX_TOKEN_CACHE_PROJECTS + 1 },
            (_, index) => `/repo/project-${index}`,
        );
        const tokens = createKernelClient({
            sessionId: SESSION,
            projectRoot: roots[0],
            config: {},
        }).tokens;
        tokens.rememberTokens(roots[0], [{ object_id: "mem_a", known_as_of: 1 }], 1);
        createKernelClient({ sessionId: SESSION, projectRoot: roots[1], config: {} });
        tokens.rememberTokens(roots[1], [{ object_id: "mem_b", known_as_of: 2 }], 2);
        for (let index = 2; index < MAX_TOKEN_CACHE_PROJECTS; index += 1) {
            createKernelClient({ sessionId: SESSION, projectRoot: roots[index], config: {} });
        }
        // Re-resolving the first root marks it most recent, so overflow evicts the second.
        createKernelClient({ sessionId: SESSION, projectRoot: roots[0], config: {} });
        createKernelClient({
            sessionId: SESSION,
            projectRoot: roots[MAX_TOKEN_CACHE_PROJECTS],
            config: {},
        });
        expect(tokens.get(roots[0], "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 1 });
        expect(tokens.get(roots[1], "mem_b")).toBeUndefined();
    });
});
