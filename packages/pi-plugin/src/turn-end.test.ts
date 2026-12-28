/** A turn's end beside a daemon that does not serve the session yet, and beside one that does. */
import { afterEach, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import type { default as IndexExtension, __test as IndexTest } from "./index";
import { resetPiKernelClientsForTest } from "./kernel-client-pi";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";
import * as piTransform from "./transform/pi-transform";

const SESSION = "turn-end";
const UNCONFIRMED = "Memory capture: unconfirmed";
const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
/** What each test undoes, the latest first. */
const undo: (() => void)[] = [];

afterEach(() => {
    for (const step of undo.splice(0).reverse()) step();
    resetPiKernelClientsForTest();
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
});

type Handler = (event: unknown, ctx: unknown) => unknown;
type Entry = { id: string; type: string; message: Record<string, unknown> };

function entry(id: string, role: string, text: string): Entry {
    const at = Date.now();
    const message = { role, content: [{ type: "text", text }], timestamp: at };
    return { id, type: "message", timestamp: new Date(at).toISOString(), message } as Entry;
}

/** Waits for what the work behind a turn does, for as long as the test may run. */
async function eventually(holds: () => boolean): Promise<void> {
    while (!holds()) await Bun.sleep(1);
}

let instances = 0;
/**
 * An instance of the extension of its own, since each announces a refusal once. Its transport is the real one, and the
 * start of its daemon, which each call waits for, is held until `refuseStart`.
 */
async function openPi() {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-turn-end-"));
    undo.push(() => rmSync(root, { recursive: true, force: true }));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({ history_summarizer: { model: "fixture/deterministic" } }),
    );
    const start = Promise.withResolvers<unknown>();
    const demandStart = mock(() => start.promise);
    const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
        demandStart,
        obstacle: () => undefined,
    } as never);
    undo.push(() => policy.mockRestore());
    const refuseStart = () =>
        start.resolve({
            result: { ok: false, reason: "unsupported_install_layout", remediation: null },
            storage: null,
        });
    undo.push(refuseStart);

    const module = (await import(`./index.ts?turn-end-${instances++}`)) as {
        default: typeof IndexExtension;
        __test: typeof IndexTest;
    };
    module.__test.clearPiEidnaraActive();
    undo.push(() => module.__test.clearPiEidnaraActive());
    const handlers = new Map<string, Handler[]>();
    const register = () => undefined;
    await module.default({
        on: (event: string, handler: Handler) =>
            handlers.set(event, [...(handlers.get(event) ?? []), handler]),
        registerTool: register,
        registerFlag: register,
        registerCommand: register,
        registerEntryRenderer: register,
        appendEntry: register,
        sendMessage: register,
        sendUserMessage: register,
    } as unknown as ExtensionAPI);

    const branch: Entry[] = [entry("first", "user", "Production uses port 4567.")];
    const notify = mock((_text: string, _level: string) => undefined);
    const setStatus = mock((_key: string, _text: string | undefined) => undefined);
    const ctx = {
        cwd: root,
        hasUI: true,
        ui: { setStatus, notify, setWidget: () => undefined },
        isIdle: () => true,
        hasPendingMessages: () => false,
        compact: mock(() => undefined),
        sessionManager: {
            getSessionId: () => SESSION,
            getLeafId: () => branch.at(-1)?.id ?? null,
            getEntry: (id: string) => {
                const index = branch.findIndex((candidate) => candidate.id === id);
                return index < 0
                    ? undefined
                    : { ...branch[index], parentId: branch[index - 1]?.id ?? null };
            },
        },
    };
    const emit = async (event: string, given: object = {}, context: unknown = ctx) => {
        for (const handler of handlers.get(event) ?? []) await handler(given, context);
    };
    const footer = () => setStatus.mock.calls.filter(([key]) => key === "eidnara-capture").at(-1);
    return { branch, ctx, demandStart, emit, footer, notify, refuseStart };
}

/** Puts a daemon in the transport's place that holds each checkpoint until the test ends it. */
function heldCheckpoints(isServing: boolean) {
    const held: { ids: string[]; texts: string[]; end: PromiseWithResolvers<unknown> }[] = [];
    const transport = moduleTransport.HostModuleTransport.prototype;
    const route = spyOn(transport, "hasSessionRoute").mockReturnValue(isServing);
    const call = spyOn(transport, "call").mockImplementation(async ({ method, body }) => {
        if (method !== "memory.capture") return { state: "ready" };
        const { messages } = body as { messages: { id: string; text: string }[] };
        const end = Promise.withResolvers<unknown>();
        held.push({
            ids: messages.map(({ id }) => id),
            texts: messages.map(({ text }) => text),
            end,
        });
        return end.promise;
    });
    undo.push(() => {
        for (const { end } of held) end.resolve({ state: "accepted" });
        call.mockRestore();
        route.mockRestore();
    });
    return held;
}

it("agent_end_returns_with_the_answer_where_the_daemon_is_not_connected", async () => {
    const pi = await openPi();
    const ended = pi.emit("agent_end").then(() => "returned");
    const waits = Bun.sleep(3_000).then(() => "waits for the daemon");
    expect(await Promise.race([ended, waits])).toBe("returned");
    // The checkpoint asked for the daemon and still waits for it.
    expect(pi.demandStart).toHaveBeenCalledTimes(1);
    expect(pi.footer()).toBeUndefined();
    pi.refuseStart();
    await eventually(() => pi.footer() !== undefined);
    expect(pi.footer()).toEqual(["eidnara-capture", UNCONFIRMED]);
});

it("with_the_daemon_up_agent_end_keeps_its_order", async () => {
    const order: string[] = [];
    const { createPiTransform } = piTransform;
    const transform = spyOn(piTransform, "createPiTransform").mockImplementation((options) => ({
        ...createPiTransform(options),
        eviction: () => ({ summary: "folded" }) as never,
    }));
    undo.push(() => transform.mockRestore());
    const configure = spyOn(moduleTransport, "configureManagedDemandStart");
    undo.push(() => configure.mockRestore());
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    pi.notify.mockImplementation(() => void order.push("notice"));
    pi.ctx.compact.mockImplementation(() => void order.push("eviction"));

    const ended = pi.emit("agent_end").then(() => order.push("returned"));
    await eventually(() => checkpoints.length === 1);
    pi.refuseStart();
    await configure.mock.calls.at(-1)?.[0]?.({ origin: "managed-default", capability: "context" });
    // Time for the timer of an eviction that did not wait.
    await Bun.sleep(20);
    expect(order).toEqual([]);
    order.push("checkpoint");
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await ended;
    await eventually(() => order.includes("eviction"));
    expect(order).toEqual(["checkpoint", "notice", "returned", "eviction"]);
});

it.each([
    "live",
    "replaced",
])("a_refusal_raised_behind_the_turn_is_still_shown_once: %s context", async (context) => {
    const pi = await openPi();
    let isReplaced = false;
    const ended = Object.defineProperty({ ...pi.ctx }, "hasUI", {
        get: () => {
            if (isReplaced) throw new Error("Pi replaced this context");
            return true;
        },
    });
    await pi.emit("agent_end", {}, ended);
    expect(pi.notify).not.toHaveBeenCalled();
    isReplaced = context === "replaced";
    pi.refuseStart();
    if (isReplaced) {
        // Behind the refusal the checkpoint has ended, and its turn's context can show nothing.
        await Bun.sleep(20);
        expect(pi.notify).not.toHaveBeenCalled();
        await pi.emit("agent_end");
    }
    await eventually(() => pi.notify.mock.calls.length > 0);
    await pi.emit("agent_end");
    await Bun.sleep(20);
    expect(pi.notify.mock.calls).toEqual([
        [expect.stringContaining("unsupported_install_layout"), "warning"],
    ]);
});

it("a_second_turn_starts_no_second_checkpoint", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);

    // The second message is a template's, which Pi stores by its body. No model call paired it with what was typed.
    await pi.emit("agent_start");
    await pi.emit("input", { text: "/release v2", source: "interactive" });
    pi.branch.push(entry("second", "user", "Cut the release branch from main."));
    await pi.emit("agent_end");
    await pi.emit("agent_settled");
    await Bun.sleep(20);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["first"]]);

    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => checkpoints.length === 2);
    expect(pi.footer()).toEqual(["eidnara-capture", UNCONFIRMED]);
    expect(checkpoints[1]).toMatchObject({
        ids: ["first", "second"],
        texts: ["Production uses port 4567.", "/release v2"],
    });
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await eventually(() => pi.footer()?.[1] === undefined);
});

it("a checkpoint that waits behind another begins no more once Pi closes", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    await pi.emit("agent_end");
    const closed = pi.emit("session_shutdown", { reason: "quit" });
    // The close makes its one attempt beside the checkpoint in flight.
    await eventually(() => checkpoints.length === 2);
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await closed;
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(2);
});
