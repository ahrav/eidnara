import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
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
            const result = await context({ messages: [userMessage("hello")] }, ctx);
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

            expect(await context({ messages: [userMessage("hello")] }, ctx)).toBeUndefined();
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

    it("starts no transform for a pass whose session was released during the wait", async () => {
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
            await Bun.sleep(20);
            for (const release of all("session_before_switch")) await release({}, ctx);
            expect(signal?.aborted).toBe(true);
            finish?.();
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
