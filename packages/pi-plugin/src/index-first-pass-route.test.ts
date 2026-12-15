import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { createCountingPi, userMessage } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test, FIRST_PASS_ROUTE_WAIT_MS } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

type Handler = (event: unknown, ctx: unknown) => unknown;

const tempRoots: string[] = [];
const originalEnv = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
    [EIDNARA_PI_SUBAGENT_ENV]: process.env[EIDNARA_PI_SUBAGENT_ENV],
};

afterEach(() => {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    __test.clearPiEidnaraActive();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

async function handlers(options: { compaction?: boolean } = {}) {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-first-pass-"));
    tempRoots.push(root);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    if (options.compaction) {
        mkdirSync(join(root, "config", "eidnara"), { recursive: true });
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "fixture/deterministic" } }),
        );
    }
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
    const { pi } = createCountingPi();
    const registered = new Map<string, Handler[]>();
    const counting = pi as unknown as { on: (event: string, handler: Handler) => void };
    counting.on = (event, handler) => {
        registered.set(event, [...(registered.get(event) ?? []), handler]);
    };
    await eidnaraPiExtension(pi);
    const all = (event: string) => registered.get(event) ?? [];
    const [context] = all("context");
    if (!context) throw new Error("context handler not registered");
    return { all, context };
}

function sessionContext(sessionId: string) {
    return {
        cwd: process.cwd(),
        hasUI: false,
        ui: { setStatus: () => undefined, setWidget: () => undefined, notify: () => undefined },
        sessionManager: {
            getSessionId: () => sessionId,
            getLeafId: () => null,
            getEntry: () => undefined,
            getBranch: () => [],
            getEntries: () => [],
            buildSessionProjection: () => ({ messages: [] }),
        },
        getSystemPrompt: () => "",
    };
}

describe("a session's first context pass and the route its start prepares", () => {
    it("starts the transform only after the route preparation settles", async () => {
        let finish: (() => void) | undefined;
        const prepared: string[] = [];
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (sessionId: string) => {
                prepared.push(sessionId);
                return new Promise<void>((resolve) => {
                    finish = resolve;
                });
            },
        );
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                throw new Error("no daemon in this test");
            },
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("first-pass-wait");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            expect(prepared).toEqual(["first-pass-wait"]);

            const pass = context({ messages: [userMessage("hello")] }, ctx);
            await Bun.sleep(50);
            expect(methods).toEqual([]);
            finish?.();
            await pass;
            expect(methods).toContain("transform.boundary");
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("serves the host's messages once the wait passes with the route still opening", async () => {
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            () => new Promise<void>(() => {}),
        );
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                throw new Error("no daemon in this test");
            },
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("first-pass-timeout");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);

            const startedAt = performance.now();
            const event = { messages: [userMessage("first"), userMessage("second")] };
            const original = structuredClone(event.messages);
            const result = await context(event, ctx);
            expect(event.messages).toEqual(original);
            const waitedMs = performance.now() - startedAt;
            expect(result).toBeUndefined();
            expect(methods).toEqual([]);
            expect(waitedMs).toBeGreaterThanOrEqual(FIRST_PASS_ROUTE_WAIT_MS - 20);
            expect(waitedMs).toBeLessThan(FIRST_PASS_ROUTE_WAIT_MS + 500);

            await context({ messages: [userMessage("hello")] }, ctx);
            expect(methods).toContain("transform.boundary");
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("hands a threshold compaction back to Pi after the wait serves the host's messages", async () => {
        let signal: AbortSignal | undefined;
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (_sessionId: string, _projectRoot: string, abort?: AbortSignal) => {
                signal = abort;
                return new Promise<void>(() => {});
            },
        );
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                throw new Error("no daemon in this test");
            },
        );
        try {
            const { all, context } = await handlers({ compaction: true });
            const ctx = sessionContext("first-pass-handback");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            const [compact] = all("session_before_compact");
            if (!compact) throw new Error("session_before_compact handler not registered");
            const threshold = { reason: "threshold", preparation: { tokensBefore: 1_000 } };
            expect(await compact(threshold, ctx)).toEqual({ cancel: true });

            const event = { messages: [userMessage("first"), userMessage("second")] };
            const original = structuredClone(event.messages);
            expect(await context(event, ctx)).toBeUndefined();
            expect(event.messages).toEqual(original);
            expect(methods.filter((method) => method.startsWith("transform"))).toEqual([]);
            expect(await compact(threshold, ctx)).toBeUndefined();
            expect(signal?.aborted).toBe(false);
            for (const release of all("session_before_switch")) await release({}, ctx);
            expect(signal?.aborted).toBe(true);
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("declines when the bind settles past the monotonic deadline before the timer fires", async () => {
        const completed = Promise.withResolvers<void>();
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockReturnValue(
            completed.promise,
        );
        const call = spyOn(HostModuleTransport.prototype, "call").mockRejectedValue(
            new Error("no daemon in this test"),
        );
        const now = performance.now.bind(performance);
        let elapsed = 0;
        const clock = spyOn(performance, "now").mockImplementation(() => now() + elapsed);
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("late-bind");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            const pass = context({ messages: [userMessage("hello")] }, ctx);
            elapsed = FIRST_PASS_ROUTE_WAIT_MS + 1;
            completed.resolve();
            expect(await pass).toBeUndefined();
            expect(call).not.toHaveBeenCalled();
        } finally {
            clock.mockRestore();
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("withdraws an old bind when the same session starts in an excluded root", async () => {
        const prepared: Array<AbortSignal | undefined> = [];
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (_session, _root, signal) => {
                prepared.push(signal);
                return new Promise(() => {});
            },
        );
        try {
            const { all } = await handlers();
            const ctx = sessionContext("same-session");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            expect(prepared).toHaveLength(1);
            expect(prepared[0]?.aborted).toBe(false);
            for (const start of all("session_start")) {
                await start({ reason: "startup" }, { ...ctx, cwd: homedir() });
            }
            expect(prepared).toHaveLength(1);
            expect(prepared[0]?.aborted).toBe(true);
        } finally {
            prepare.mockRestore();
        }
    });

    it("withdraws the bind before shutdown awaits the checkpoint", async () => {
        let signal: AbortSignal | undefined;
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (_session, _root, abort) => {
                signal = abort;
                return new Promise(() => {});
            },
        );
        try {
            const { all } = await handlers();
            const ctx = sessionContext("shutdown-during-bind");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            expect(signal?.aborted).toBe(false);
            const done = all("session_shutdown").map((shutdown) =>
                shutdown({ reason: "quit" }, ctx),
            );
            expect(signal?.aborted).toBe(true);
            await Promise.all(done);
        } finally {
            prepare.mockRestore();
        }
    });

    it("keeps a replacement preparation when the old bind settles", async () => {
        const first = Promise.withResolvers<void>();
        const second = Promise.withResolvers<void>();
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession")
            .mockReturnValueOnce(first.promise)
            .mockReturnValueOnce(second.promise);
        const call = spyOn(HostModuleTransport.prototype, "call").mockRejectedValue(
            new Error("no daemon in this test"),
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("replacement");
            const start = async () => {
                for (const hook of all("session_start")) await hook({ reason: "startup" }, ctx);
            };
            await start();
            const old = context({ messages: [userMessage("old")] }, ctx);
            await start();
            first.resolve();
            expect(await old).toBeUndefined();
            const current = context({ messages: [userMessage("current")] }, ctx);
            await Promise.resolve();
            expect(call).not.toHaveBeenCalled();
            second.resolve();
            await current;
            expect(call.mock.calls.map(([input]) => input.method)).toContain("transform.boundary");
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("a cancelled first turn leaves the prepared route available to the next turn", async () => {
        const route = Promise.withResolvers<void>();
        let prep: AbortSignal | undefined;
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (_id, _root, signal) => {
                prep = signal;
                return route.promise;
            },
        );
        const call = spyOn(HostModuleTransport.prototype, "call").mockRejectedValue(
            new Error("no daemon in this test"),
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("cancel-turn");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            const turn = new AbortController();
            const event = { messages: [userMessage("first"), userMessage("second")] };
            const original = structuredClone(event.messages);
            const pass = context(event, { ...ctx, signal: turn.signal });
            turn.abort();
            const detached = Symbol("still waiting");
            expect(await Promise.race([pass, Bun.sleep(75).then(() => detached)])).toBeUndefined();
            route.resolve();
            expect(event.messages).toEqual(original);
            expect(call).not.toHaveBeenCalled();
            expect(prep?.aborted).toBe(false);
            await context(event, ctx);
            expect(call.mock.calls.map(([input]) => input.method)).toContain("transform.boundary");
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("withdraws a settled preparation before dispatch in the new project", async () => {
        const rootB = mkdtempSync(join(tmpdir(), "eidnara-second-project-"));
        tempRoots.push(rootB);
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockResolvedValue(
            undefined,
        );
        const dispatch: Array<{ root: string; aborted: boolean | undefined }> = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (args) => {
                if (args.method === "transform.boundary") {
                    dispatch.push({
                        root: args.projectRoot,
                        aborted: prepare.mock.calls[0]?.[2]?.aborted,
                    });
                }
                throw new Error("no daemon in this test");
            },
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("settled-root-change");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            expect(prepare).toHaveBeenCalledTimes(1);
            expect(prepare.mock.calls[0]?.[2]?.aborted).toBe(false);
            await context({ messages: [userMessage("new root")] }, { ...ctx, cwd: rootB });
            expect(dispatch).toEqual([{ root: rootB, aborted: true }]);
            expect(prepare.mock.calls[0]?.[2]?.aborted).toBe(true);
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("withdraws a pending route before skipping a context event in an excluded root", async () => {
        let signal: AbortSignal | undefined;
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (_id, _root, abort) => {
                signal = abort;
                return new Promise(() => {});
            },
        );
        const call = spyOn(HostModuleTransport.prototype, "call").mockRejectedValue(
            new Error("no daemon in this test"),
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("context-root-change");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            expect(signal?.aborted).toBe(false);
            expect(
                await context({ messages: [userMessage("hello")] }, { ...ctx, cwd: homedir() }),
            ).toBeUndefined();
            expect(signal?.aborted).toBe(true);
            expect(call).not.toHaveBeenCalled();
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it("starts the transform at once after a rejected preparation", async () => {
        const prepared: string[] = [];
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (sessionId: string) => {
                prepared.push(sessionId);
                return Promise.reject(new Error("route refused"));
            },
        );
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                throw new Error("no daemon in this test");
            },
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("first-pass-rejected");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            expect(prepared).toEqual(["first-pass-rejected"]);
            const startedAt = performance.now();
            await context({ messages: [userMessage("hello")] }, ctx);
            expect(methods).toContain("transform.boundary");
            expect(performance.now() - startedAt).toBeLessThan(FIRST_PASS_ROUTE_WAIT_MS / 2);
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });

    it.each([
        "before",
        "after",
    ] as const)("starts no transform after release %s bind settlement", async (when) => {
        let finish: (() => void) | undefined;
        let signal: AbortSignal | undefined;
        const prepare = spyOn(HostModuleTransport.prototype, "prepareSession").mockImplementation(
            (_sessionId: string, _projectRoot: string, abort?: AbortSignal) => {
                signal = abort;
                return new Promise<void>((resolve) => {
                    finish = resolve;
                });
            },
        );
        const methods: string[] = [];
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                methods.push(input.method);
                throw new Error("no daemon in this test");
            },
        );
        try {
            const { all, context } = await handlers();
            const ctx = sessionContext("first-pass-released");
            for (const start of all("session_start")) await start({ reason: "startup" }, ctx);
            const pass = context({ messages: [userMessage("hello")] }, ctx);
            if (when === "after") {
                finish?.();
                await Promise.resolve();
                await Promise.resolve();
            }
            for (const release of all("session_before_switch")) await release({}, ctx);
            expect(signal?.aborted).toBe(true);
            if (when === "before") finish?.();
            expect(await pass).toBeUndefined();
            expect(methods).not.toContain("transform.boundary");

            await context({ messages: [userMessage("hello")] }, ctx);
            expect(methods).toContain("transform.boundary");
        } finally {
            prepare.mockRestore();
            call.mockRestore();
        }
    });
});
