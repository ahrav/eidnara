import { afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxProvider, InMemoryCredentialStore } from "@earendil-works/pi-ai";
import { ModelRegistry, ModelRuntime } from "@earendil-works/pi-coding-agent";
import {
    __setProjectIdentityTestHooks,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import { createCountingPi } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import {
    isolatePiSessionKernelTokens,
    piSessionTokenCacheForTest,
    resetPiKernelClientsForTest,
} from "./kernel-client-pi";
import { MEMORY_STATUS_KEY } from "./status-line";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

/** A Pi virtual model as Pi 1.8's registry returns it, beside the physical model it routes to. */
async function virtualAndPhysicalModels() {
    const faux = fauxProvider({
        provider: "physical",
        models: [{ id: "m", contextWindow: 32_000, maxTokens: 16_000 }],
    });
    const runtime = await ModelRuntime.create({
        credentials: new InMemoryCredentialStore(),
        modelsPath: null,
        refreshOnCreate: false,
    });
    runtime.registerNativeProvider(faux.provider);
    runtime.registerVirtualModel({
        provider: "physical",
        id: "auto",
        name: "auto",
        route: () => ({ model: faux.getModel(), thinkingLevel: "off" }),
    });
    const registry = new ModelRegistry(runtime);
    const virtual = registry.find("physical", "auto");
    const physical = registry.find("physical", "m");
    if (!virtual || !physical) throw new Error("test models not registered");
    return { virtual, physical };
}

const tempRoots: string[] = [];
const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};

function restoreEnv() {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
}

function isolateXdgEnv() {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-release-test-"));
    tempRoots.push(root);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
}

type SessionHandler = (event: { reason: string }, ctx: unknown) => unknown;

function contextFor(sessionId: string) {
    return { sessionManager: { getSessionId: () => sessionId } };
}

/** Loads the extension under an isolated user tier, which holds `userConfig` when one is given. */
async function registeredHandlers(userConfig?: unknown) {
    isolateXdgEnv();
    if (userConfig !== undefined) {
        const configDir = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
        mkdirSync(configDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.jsonc"), JSON.stringify(userConfig));
    }
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
    const registrations = createCountingPi();
    await eidnaraPiExtension(registrations.pi);
    const shutdown = registrations.handlers.get("session_shutdown") as SessionHandler | undefined;
    const beforeSwitch = registrations.handlers.get("session_before_switch") as
        | SessionHandler
        | undefined;
    if (!shutdown || !beforeSwitch) throw new Error("session handlers not registered");
    return { shutdown, beforeSwitch, registrations };
}

afterEach(() => {
    restoreEnv();
    __setProjectIdentityTestHooks({});
    __test.clearPiEidnaraActive();
    resetPiKernelClientsForTest();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi fork token caches across session lifecycle events", () => {
    it("survives a reload shutdown, which re-creates the extension for the same session", async () => {
        const { shutdown } = await registeredHandlers();
        isolatePiSessionKernelTokens("ses-fork");

        await shutdown({ reason: "reload" }, contextFor("ses-fork"));

        expect(piSessionTokenCacheForTest("ses-fork")).toBeDefined();
    });

    it("is released when the session ends for any other reason", async () => {
        const { shutdown } = await registeredHandlers();
        for (const reason of ["quit", "new", "resume", "fork"]) {
            isolatePiSessionKernelTokens(`ses-${reason}`);
            await shutdown({ reason }, contextFor(`ses-${reason}`));
            expect(piSessionTokenCacheForTest(`ses-${reason}`)).toBeUndefined();
        }
    });

    it("survives a switch away, so a return to the fork keeps its isolation", async () => {
        const { beforeSwitch } = await registeredHandlers();
        isolatePiSessionKernelTokens("ses-fork");

        await beforeSwitch({ reason: "resume" }, contextFor("ses-fork"));

        expect(piSessionTokenCacheForTest("ses-fork")).toBeDefined();
    });
});

/**
 * A session manager whose branch is `branch` in order; it reads the array on every call, and
 * `getBranch` throws, since memory capture reads only new entries.
 */
function branchReader(branch: unknown[]) {
    const entries = branch as { id: string }[];
    return {
        getBranch: () => {
            throw new Error("memory capture called getBranch");
        },
        getLeafId: () => entries.at(-1)?.id ?? null,
        getEntry: (id: string) => {
            const index = entries.findIndex((entry) => entry.id === id);
            if (index < 0) return undefined;
            return { ...entries[index], parentId: index > 0 ? entries[index - 1]?.id : null };
        },
    };
}

describe("Pi daemon transport across runtime teardown", () => {
    const DAY_MS = 24 * 60 * 60 * 1000;

    function captureContext(args: {
        model?: { provider: string; id: string; api?: string };
        branch?: unknown[];
        setStatus?: ReturnType<typeof mock>;
    }) {
        return {
            cwd: process.cwd(),
            model: args.model,
            sessionManager: {
                getSessionId: () => "capture-status",
                ...branchReader(
                    args.branch ?? [
                        {
                            type: "message",
                            id: "source-1",
                            message: { role: "user", content: "Production uses port 4567." },
                        },
                    ],
                ),
            },
            hasUI: true,
            ui: {
                setStatus: args.setStatus ?? mock(() => undefined),
                notify: mock(() => undefined),
            },
        };
    }

    async function agentEndHandler() {
        const { registrations } = await registeredHandlers();
        const agentEnd = registrations.handlers.get("agent_end");
        if (typeof agentEnd !== "function") throw new Error("agent_end not registered");
        return { agentEnd, registrations };
    }

    it.each([
        true,
        false,
    ])("shows pending capture until the drain reports ready, initial model present: %s", async (hasModel) => {
        let ready = false;
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                return {
                    state:
                        input.method === "memory.capture"
                            ? "accepted"
                            : ready
                              ? "ready"
                              : "pending",
                };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({
                model: hasModel ? { provider: "openai", id: "test" } : undefined,
                setStatus,
            });
            await agentEnd({}, ctx);
            expect(methods).toEqual(["memory.capture", "memory.capture.next"]);
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith(
                "eidnara-capture",
                "Memory capture: pending",
            );
            ready = true;
            ctx.model = { provider: "openai", id: "test" };
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith("eidnara-capture", undefined);
            expect(methods).toEqual([
                "memory.capture",
                "memory.capture.next",
                "memory.capture.next",
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["names the summarizer setup with no summarizer chain", undefined, true],
        [
            "clears the key under a summarizer chain",
            { history_summarizer: { model: "provider/summarizer" } },
            false,
        ],
    ] as const)("the footer's memory key at session start %s", async (_name, userConfig, named) => {
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async () => ({
            state: "disabled",
        }));
        try {
            const { registrations, shutdown } = await registeredHandlers(userConfig);
            const setStatus = mock((_key: string, _text: string | undefined) => undefined);
            const ctx = {
                ...captureContext({ setStatus }),
                modelRegistry: { find: () => undefined },
            };
            for (const handler of registrations.allHandlers.get("session_start") ?? []) {
                await (handler as SessionHandler)({ reason: "startup" }, ctx);
            }
            expect(setStatus.mock.calls.filter(([key]) => key === MEMORY_STATUS_KEY)).toEqual([
                [MEMORY_STATUS_KEY, named ? MEMORY_EXTRACTION_WAITS_NOTICE : undefined],
            ]);
            await shutdown({ reason: "quit" }, ctx);
        } finally {
            call.mockRestore();
        }
    });

    // Stage 1, which the classifier decides, runs under the per-memory review: `review: memory`, or
    // `apply: propose` under either `review`. A session review asks no classifier.
    it.each([
        ["a registry that can call the named classifier", { review: "memory" }, true, true],
        ["a Pi from before the classifier surface", { review: "memory" }, false, false],
        ["a session review whose proposals wait for a reader", { apply: "propose" }, true, true],
        ["a session review that writes its changes", {}, true, false],
    ] as const)("asks for classifier work from session_start only with %s", async (_name, mode, classifies, asks) => {
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                return { state: "disabled" };
            },
        );
        try {
            const { registrations, shutdown } = await registeredHandlers({
                memory_reviewer: { enabled: true, classifier: "typesafe/jev-latest", ...mode },
            });
            const sessionStart = registrations.handlers.get("session_start");
            if (typeof sessionStart !== "function") throw new Error("session_start not registered");
            const ctx = {
                ...captureContext({}),
                modelRegistry: classifies
                    ? {
                          getModelOfType: () => ({}),
                          hasConfiguredAuth: () => true,
                          classify: async () => ({}),
                      }
                    : { find: () => undefined },
            };
            await sessionStart({ reason: "startup" }, ctx);
            await shutdown({ reason: "quit" }, ctx);
            expect(methods.includes("memory.review.classify.next")).toBe(asks);
        } finally {
            call.mockRestore();
        }
    });

    it("stops asking for classifier work once the classifier's credential is gone", async () => {
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                return { state: "ready" };
            },
        );
        try {
            const { registrations, shutdown } = await registeredHandlers({
                memory_reviewer: {
                    enabled: true,
                    classifier: "typesafe/jev-latest",
                    review: "memory",
                },
            });
            const sessionStart = registrations.handlers.get("session_start");
            if (typeof sessionStart !== "function") throw new Error("session_start not registered");
            let configured = true;
            const ctx = {
                ...captureContext({}),
                modelRegistry: {
                    getModelOfType: () => ({}),
                    hasConfiguredAuth: () => configured,
                    classify: async () => ({}),
                },
            };
            await sessionStart({ reason: "startup" }, ctx);
            configured = false;
            await sessionStart({ reason: "startup" }, ctx);
            // The loop's pause between two calls is two seconds; a stopped loop makes no second call.
            await new Promise((resolve) => setTimeout(resolve, 2_300));
            const asked = methods.filter((method) => method === "memory.review.classify.next");
            expect(asked).toHaveLength(1);
            await shutdown({ reason: "quit" }, ctx);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["answers classifier work while the session stays in its project", false],
        ["leaves classifier work unanswered once the session is in a root with no project", true],
    ] as const)("%s", async (_name, moves) => {
        const asked: string[] = [];
        const pulled = Promise.withResolvers<unknown>();
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (!input.method.startsWith("memory.review.classify.")) return { state: "ready" };
                asked.push(input.method);
                return asked.length === 1 ? pulled.promise : { state: "ready" };
            },
        );
        try {
            const { registrations, shutdown } = await registeredHandlers({
                memory_reviewer: {
                    enabled: true,
                    classifier: "typesafe/jev-latest",
                    review: "memory",
                },
            });
            const sessionStart = registrations.handlers.get("session_start");
            if (typeof sessionStart !== "function") throw new Error("session_start not registered");
            let classified = 0;
            const ctx = {
                ...captureContext({}),
                modelRegistry: {
                    getModelOfType: () => ({}),
                    hasConfiguredAuth: () => true,
                    classify: async () => {
                        classified += 1;
                        return { stopReason: "stop", answers: {} };
                    },
                },
            };
            await sessionStart({ reason: "startup" }, ctx);
            let current = ctx;
            if (moves) {
                // The user's home directory is a root with no project unless allow_home_project opts in.
                const created = mkdtempSync(join(tmpdir(), "eidnara-pi-home-"));
                tempRoots.push(created);
                const home = resolveProjectRootDirectory(created);
                __setProjectIdentityTestHooks({ homeDirectory: () => home });
                current = { ...ctx, cwd: home };
            }
            await sessionStart({ reason: "startup" }, current);
            // The daemon answers the pull that was in flight across the session's second start.
            pulled.resolve({
                state: "work",
                lease: "a".repeat(32),
                classifier: "typesafe/jev-latest",
                request: JSON.stringify({ state: {}, questions: {} }),
                max_duration_ms: 10_000,
            });
            await new Promise((resolve) => setTimeout(resolve, 50));
            expect(classified).toBe(moves ? 0 : 1);
            expect(asked.includes("memory.review.classify.submit")).toBe(!moves);
            await shutdown({ reason: "quit" }, ctx);
        } finally {
            call.mockRestore();
        }
    });

    it("returns from agent_end while the drain is still waiting on the daemon", async () => {
        const next = Promise.withResolvers<unknown>();
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) =>
                input.method === "memory.capture.next" ? next.promise : { state: "accepted" },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            expect(setStatus).not.toHaveBeenCalled();
            next.resolve({ state: "ready" });
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith("eidnara-capture", undefined);
        } finally {
            call.mockRestore();
        }
    });

    it("marks capture unconfirmed when the drain fails", async () => {
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => ({
                state: input.method === "memory.capture" ? "accepted" : "store_failed",
            }),
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith(
                "eidnara-capture",
                "Memory capture: unconfirmed",
            );
        } finally {
            call.mockRestore();
        }
    });

    // A virtual model routes each request to a physical model, so a capture lease cannot name it.
    it.each([
        ["a virtual model sends no capture model", "virtual", undefined],
        ["a physical model sends its provider/id", "physical", "physical/m"],
    ] as const)("on the session's model, %s", async (_name, selected, hint) => {
        const models = await virtualAndPhysicalModels();
        const sent: Record<string, unknown>[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (input.method === "memory.capture" || input.method === "memory.capture.next")
                    sent.push({ method: input.method, ...JSON.parse(JSON.stringify(input.body)) });
                return { state: input.method === "memory.capture" ? "accepted" : "ready" };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            await agentEnd({}, captureContext({ model: models[selected] }));
            await __test.settleMemoryCapture();
            expect(sent.map((body) => [body.method, body.model])).toEqual([
                ["memory.capture", hint],
                ["memory.capture.next", hint],
            ]);
            expect(
                sent.every((body) => Object.hasOwn(body, "model") === (hint !== undefined)),
            ).toBe(true);
        } finally {
            call.mockRestore();
        }
    });

    it("offers only recent branch entries for capture", async () => {
        const bodies: unknown[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (input.method === "memory.capture") bodies.push(input.body);
                return { state: input.method === "memory.capture" ? "accepted" : "ready" };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const now = Date.now();
            const ctx = captureContext({
                model: { provider: "openai", id: "test" },
                branch: [
                    {
                        type: "message",
                        id: "stale",
                        timestamp: now - 3 * DAY_MS,
                        message: { role: "user", content: "An old port." },
                    },
                    {
                        type: "message",
                        id: "recent",
                        timestamp: now,
                        message: { role: "user", content: "Production uses port 4567." },
                    },
                ],
            });
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(bodies).toEqual([
                expect.objectContaining({
                    messages: [{ id: "recent", role: "user", text: "Production uses port 4567." }],
                }),
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("offers only entries appended after the last stored leaf, and rescans after a branch switch", async () => {
        const bodies: Array<{ messages: Array<{ id: string }> }> = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (input.method === "memory.capture")
                    bodies.push(input.body as { messages: Array<{ id: string }> });
                return { state: input.method === "memory.capture" ? "accepted" : "ready" };
            },
        );
        const entry = (id: string) => ({
            type: "message",
            id,
            message: { role: "user", content: `Fact ${id}.` },
        });
        try {
            const { agentEnd } = await agentEndHandler();
            const branch = [entry("one"), entry("two")];
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, branch });
            await agentEnd({}, ctx);
            // A stored entry is never read again, even when its object changes in place.
            branch[0].message.content = "Rewritten.";
            branch.push(entry("three"));
            await agentEnd({}, ctx);
            // The stored leaf "three" is gone, so the whole branch is offered; "one" is a
            // repeat of the accepted digest only when its content is unchanged.
            branch.splice(0, branch.length, entry("one"), entry("four"));
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(bodies.map((body) => body.messages.map((message) => message.id))).toEqual([
                ["one", "two"],
                ["three"],
                ["four"],
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("offers a fork only the entries appended after the fork point", async () => {
        const reason = "fork";
        const bodies: Array<{ messages: Array<{ id: string }> }> = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (input.method === "memory.capture")
                    bodies.push(input.body as { messages: Array<{ id: string }> });
                return { state: input.method === "memory.capture" ? "accepted" : "ready" };
            },
        );
        const entry = (id: string) => ({
            type: "message",
            id,
            message: { role: "user", content: `Fact ${id}.` },
        });
        try {
            const { agentEnd, registrations } = await agentEndHandler();
            const sessionStart = registrations.handlers.get("session_start") as SessionHandler;
            // The parent offered these entries, possibly under another project, and retries any
            // the daemon refused; the fork inherits them under a new session id.
            const branch = [entry("one"), entry("two")];
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, branch });
            await sessionStart({ reason }, ctx);
            branch.push(entry("three"));
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(bodies.map((body) => body.messages.map((message) => message.id))).toEqual([
                ["three"],
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("offers a resumed session's branch again, so refused entries stay available for retry", async () => {
        const bodies: Array<{ messages: Array<{ id: string }> }> = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (input.method === "memory.capture")
                    bodies.push(input.body as { messages: Array<{ id: string }> });
                return { state: input.method === "memory.capture" ? "accepted" : "ready" };
            },
        );
        const entry = (id: string) => ({
            type: "message",
            id,
            message: { role: "user", content: `Fact ${id}.` },
        });
        try {
            const { agentEnd, registrations } = await agentEndHandler();
            const sessionStart = registrations.handlers.get("session_start") as SessionHandler;
            const branch = [entry("one"), entry("two")];
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, branch });
            await sessionStart({ reason: "resume" }, ctx);
            branch.push(entry("three"));
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(bodies.map((body) => body.messages.map((message) => message.id))).toEqual([
                ["one", "two", "three"],
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("offers the same entries again after a checkpoint the daemon did not accept", async () => {
        let accept = false;
        const bodies: Array<{ messages: Array<{ id: string }> }> = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                // The drain runs after the refused checkpoint too and finds nothing pending;
                // its `ready` must not clear the warning for the entries that were never stored.
                if (input.method !== "memory.capture") return { state: "ready" };
                bodies.push(input.body as { messages: Array<{ id: string }> });
                return { state: accept ? "accepted" : "store_failed" };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith(
                "eidnara-capture",
                "Memory capture: unconfirmed",
            );
            accept = true;
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith("eidnara-capture", undefined);
            expect(bodies.map((body) => body.messages.map((message) => message.id))).toEqual([
                ["source-1"],
                ["source-1"],
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("offers the same entries again after a checkpoint the daemon reported disabled", async () => {
        let enabled = false;
        const bodies: Array<{ messages: Array<{ id: string }> }> = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                if (input.method !== "memory.capture") return { state: "ready" };
                bodies.push(input.body as { messages: Array<{ id: string }> });
                return { state: enabled ? "accepted" : "disabled" };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            // A disabled daemon wrote nothing; that is not a failure to report.
            expect(setStatus).not.toHaveBeenCalledWith(
                "eidnara-capture",
                "Memory capture: unconfirmed",
            );
            enabled = true;
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(bodies.map((body) => body.messages.map((message) => message.id))).toEqual([
                ["source-1"],
                ["source-1"],
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("keeps the unconfirmed status through a later disabled checkpoint", async () => {
        let state = "store_failed";
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => ({ state: input.method === "memory.capture" ? state : "disabled" }),
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            // A disabled daemon stored nothing either; the refused entries are still unconfirmed.
            state = "disabled";
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(setStatus).toHaveBeenLastCalledWith(
                "eidnara-capture",
                "Memory capture: unconfirmed",
            );
        } finally {
            call.mockRestore();
        }
    });

    it("drains after a checkpoint the daemon refused, so a full queue can make progress", async () => {
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                return { state: input.method === "memory.capture" ? "queue_full" : "ready" };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const ctx = captureContext({ model: { provider: "openai", id: "test" } });
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(methods).toEqual(["memory.capture", "memory.capture.next"]);
        } finally {
            call.mockRestore();
        }
    });

    it("captures nothing from the home directory unless allow_home_project opts in", async () => {
        // The session's checkout root is the user's home directory; the default config keeps it
        // opted out.
        const home = resolveProjectRootDirectory(process.cwd());
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                return { state: "accepted" };
            },
        );
        try {
            const { agentEnd } = await agentEndHandler();
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            await __test.settleMemoryCapture();
            expect(methods).toEqual([]);
            expect(setStatus).not.toHaveBeenCalled();
        } finally {
            call.mockRestore();
        }
    });

    it("disconnects the runtime's transport on session_shutdown, for a reload and for a quit", async () => {
        for (const reason of ["reload", "quit"]) {
            const disconnect = spyOn(
                HostModuleTransport.prototype,
                "disconnect",
            ).mockImplementation(() => undefined);
            try {
                const { shutdown } = await registeredHandlers();
                expect(disconnect).not.toHaveBeenCalled();
                await shutdown({ reason }, contextFor(`ses-${reason}`));
                expect(disconnect).toHaveBeenCalledTimes(1);
            } finally {
                disconnect.mockRestore();
            }
        }
    });

    it("stops an in-flight capture drain on session_shutdown so nothing dials the disconnected transport", async () => {
        const next = Promise.withResolvers<unknown>();
        const calls: Array<{ method: string; afterDisconnect: boolean; error?: unknown }> = [];
        let disconnected = false;
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                calls.push({
                    method: input.method,
                    afterDisconnect: disconnected,
                    error: (input.body as { error?: unknown } | undefined)?.error,
                });
                if (input.method === "memory.capture.next") return next.promise;
                return { state: "accepted" };
            },
        );
        const disconnect = spyOn(HostModuleTransport.prototype, "disconnect").mockImplementation(
            () => {
                disconnected = true;
            },
        );
        try {
            const { agentEnd, registrations } = await agentEndHandler();
            const shutdown = registrations.handlers.get("session_shutdown") as SessionHandler;
            const setStatus = mock(() => undefined);
            const ctx = captureContext({ model: { provider: "openai", id: "test" }, setStatus });
            await agentEnd({}, ctx);
            const closing = shutdown({ reason: "reload" }, ctx);
            // Shutdown waits for the drain to stop, so the daemon's late reply lands while the
            // transport is still connected; the returned lease is released, never executed.
            await new Promise((resolve) => setTimeout(resolve, 0));
            expect(disconnect).not.toHaveBeenCalled();
            next.resolve({
                state: "work",
                lease: "a".repeat(32),
                model: "openai/test",
                system: "Extract facts.",
                prompt: "A fact.",
                max_output_tokens: 8192,
                max_output_bytes: 131072,
                max_duration_ms: 90000,
            });
            await closing;
            expect(disconnect).toHaveBeenCalledTimes(1);
            await __test.settleMemoryCapture();
            expect(calls.filter((entry) => entry.afterDisconnect)).toEqual([]);
            expect(
                calls
                    .filter((entry) => entry.method === "memory.capture.submit")
                    .map((e) => e.error),
            ).toEqual(["cancelled"]);
            expect(setStatus).not.toHaveBeenCalledWith(
                "eidnara-capture",
                "Memory capture: unconfirmed",
            );
        } finally {
            call.mockRestore();
            disconnect.mockRestore();
        }
    });

    it("keeps the transport connected across a session switch", async () => {
        const disconnect = spyOn(HostModuleTransport.prototype, "disconnect").mockImplementation(
            () => undefined,
        );
        try {
            const { beforeSwitch } = await registeredHandlers();
            await beforeSwitch({ reason: "resume" }, contextFor("ses-switch"));
            expect(disconnect).not.toHaveBeenCalled();
        } finally {
            disconnect.mockRestore();
        }
    });
});

describe("Pi paid commands across session_shutdown", () => {
    type Select = (
        title: string,
        options: string[],
        opts?: { signal?: AbortSignal },
    ) => Promise<string | undefined>;
    type Handler = (event: unknown, ctx: unknown) => unknown;

    function terminalContext(select: Select) {
        return {
            cwd: process.cwd(),
            mode: "tui",
            hasUI: true,
            sessionManager: { getSessionId: () => "ses-paid-shutdown" },
            ui: { select, setStatus: () => undefined, notify: () => undefined },
            getContextUsage: () => undefined,
        };
    }

    for (const [command, method, disposition] of [
        ["eidnara-recomp", "session.recomp", "started"],
        ["eidnara-wrapup", "session.wrapup", "completed"],
    ] as const) {
        it(`closes an open /${command} question in the first shutdown callback, and its Yes sends no ${method}`, async () => {
            const methods: string[] = [];
            const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
                async (input) => {
                    methods.push(input.method);
                    return { result: { disposition } };
                },
            );
            try {
                const { registrations } = await registeredHandlers({
                    history_summarizer: { model: "fixture/deterministic" },
                });
                const handler = (
                    registrations.commandDefinitions.get(command) as {
                        handler: (args: string, ctx: unknown) => Promise<void>;
                    }
                ).handler;
                await handler(
                    "",
                    terminalContext(async () => "Yes"),
                );
                expect(methods).toEqual([method]);
                methods.length = 0;

                let questionSignal: AbortSignal | undefined;
                const pending = handler(
                    "",
                    terminalContext((_title, _options, opts) => {
                        questionSignal = opts?.signal;
                        return new Promise((resolve) => {
                            opts?.signal?.addEventListener("abort", () => resolve("Yes"), {
                                once: true,
                            });
                        });
                    }),
                );
                const callbacks = (registrations.allHandlers.get("session_shutdown") ??
                    []) as Handler[];
                expect(callbacks.length).toBeGreaterThan(1);
                const abortedBeforeEach: boolean[] = [];
                const shutdownContext = terminalContext(async () => undefined);
                for (const callback of callbacks) {
                    abortedBeforeEach.push(questionSignal?.aborted === true);
                    await callback({ reason: "quit" }, shutdownContext);
                }
                await pending;
                expect(abortedBeforeEach).toEqual([false, ...callbacks.slice(1).map(() => true)]);
                expect(methods.filter((recorded) => recorded === method)).toEqual([]);
            } finally {
                call.mockRestore();
            }
        });
    }
});
