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
    const drain = mock(() => ({ state: "ready" }));
    const transport = moduleTransport.HostModuleTransport.prototype;
    const route = spyOn(transport, "hasSessionRoute").mockImplementation(
        (sessionId) => isServing && sessionId === SESSION,
    );
    const call = spyOn(transport, "call").mockImplementation(async ({ method, body }) => {
        if (method === "memory.capture.next") return drain();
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
    return Object.assign(held, { drain });
}

/** `ctx` as a turn ends with it. Behind `replace` its `hasUI` throws, as all of Pi's own does once Pi has replaced it. */
function replaceable(ctx: object) {
    let isReplaced = false;
    const ended = Object.defineProperty({ ...ctx }, "hasUI", {
        get: () => {
            if (isReplaced) throw new Error("Pi replaced this context");
            return true;
        },
    });
    const replace = () => {
        isReplaced = true;
    };
    return { ended, replace };
}

/** The sessions opened from now on have an eviction due at each idle `agent_end`. */
function evictionIsDue() {
    const { createPiTransform } = piTransform;
    const transform = spyOn(piTransform, "createPiTransform").mockImplementation((options) => ({
        ...createPiTransform(options),
        eviction: () => ({ summary: "folded" }) as never,
    }));
    undo.push(() => transform.mockRestore());
}

it("agent_end_returns_with_the_answer_where_the_daemon_is_not_connected", async () => {
    evictionIsDue();
    const pi = await openPi();
    const ended = pi.emit("agent_end").then(() => "returned");
    const waits = Bun.sleep(3_000).then(() => "waits for the daemon");
    expect(await Promise.race([ended, waits])).toBe("returned");
    await eventually(() => pi.ctx.compact.mock.calls.length === 1);
    // The checkpoint asked for the daemon and still waits for it.
    expect(pi.demandStart).toHaveBeenCalledTimes(1);
    expect(pi.footer()).toBeUndefined();
    pi.refuseStart();
    await eventually(() => pi.footer() !== undefined);
    expect(pi.footer()).toEqual(["eidnara-capture", UNCONFIRMED]);
});

it("with_the_daemon_up_agent_end_keeps_its_order", async () => {
    const order: string[] = [];
    evictionIsDue();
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
    const { ended, replace } = replaceable(pi.ctx);
    await pi.emit("agent_end", {}, ended);
    expect(pi.notify).not.toHaveBeenCalled();
    if (context === "replaced") replace();
    pi.refuseStart();
    if (context === "replaced") {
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

/** A message that Pi stores as it was typed, up to its model call where `isAsked`. */
async function type(pi: Awaited<ReturnType<typeof openPi>>, id: string, isAsked = true) {
    const text = `Statement ${id}.`;
    await pi.emit("input", { text, source: "interactive" });
    pi.branch.push(entry(id, "user", text));
    if (isAsked) await pi.emit("context", { type: "context", messages: [] });
}

it("a_second_turn_starts_no_second_checkpoint", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);

    // The second message is a template's, which Pi stores by its body. No model call paired it with what was typed.
    await pi.emit("input", { text: "/release v2", source: "interactive" });
    await pi.emit("agent_start");
    pi.branch.push(entry("second", "user", "Cut the release branch from main."));
    await pi.emit("agent_end");
    await pi.emit("agent_settled");
    await type(pi, "third", false);
    await pi.emit("agent_end");
    await Bun.sleep(20);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["first"]]);

    // One checkpoint reads what both turns left.
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => checkpoints.length === 2);
    expect(pi.footer()).toEqual(["eidnara-capture", UNCONFIRMED]);
    expect(checkpoints[1]).toMatchObject({
        ids: ["first", "second", "third"],
        texts: ["Production uses port 4567.", "/release v2", "Statement third."],
    });

    checkpoints.drain.mockClear();
    // The daemon has come up. The next turn waits for its own checkpoint, and that for the one that runs.
    spyOn(moduleTransport.HostModuleTransport.prototype, "hasSessionRoute").mockReturnValue(true);
    await type(pi, "fourth", false);
    let isOver = false;
    const ended = pi.emit("agent_end").then(() => {
        isOver = true;
    });
    await Bun.sleep(20);
    expect([checkpoints.length, isOver]).toEqual([2, false]);
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 3);
    // What the daemon accepted behind the turn is read as well.
    expect(checkpoints.drain).toHaveBeenCalled();
    expect(isOver).toBe(false);
    expect(checkpoints[2]?.ids).toEqual(["fourth"]);
    checkpoints[2]?.end.resolve({ state: "accepted" });
    await ended;
    expect(pi.footer()?.[1]).toBeUndefined();
});

it.each([
    ["session_shutdown", { reason: "quit" }],
    ["session_before_switch", { reason: "new" }],
] as const)("messages_typed_behind_a_waiting_offer_go_with_the_one_checkpoint_of_the_end: %s", async (event, given) => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    pi.branch.splice(0);
    await type(pi, "one");
    // The first is offered ahead of its model call.
    await eventually(() => checkpoints.length === 1);
    await pi.emit("agent_end");
    for (const id of ["two", "three"]) {
        await type(pi, id);
        await pi.emit("agent_end");
    }
    await Bun.sleep(20);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["one"]]);

    // The turns' checkpoints wait for the offer, and the end's takes their place.
    const left = pi.emit(event, given);
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    if (event === "session_before_switch") {
        await left;
        await Bun.sleep(20);
        expect(checkpoints).toHaveLength(1);
        void pi.emit("session_shutdown", given);
    }
    await eventually(() => checkpoints.length === 2);
    await Bun.sleep(20);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["one"], ["one", "two", "three"]]);
    // It is the last one, also where it fails.
    checkpoints[1]?.end.reject(new Error("no daemon runs"));
    await left;
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(2);
});

it.each([
    "quit",
    "new",
])("the_close_makes_an_attempt_with_its_whole_time_behind_the_turns_checkpoint: %s", async (reason) => {
    const pi = await openPi();
    // The lanes are the real ones, and a call's time runs while it waits in one. The daemon stands below them.
    const requests: { leftMs: number; end: PromiseWithResolvers<unknown> }[] = [];
    const client = {
        isClosed: false,
        closeRoute: async () => undefined,
        request: (
            _route: unknown,
            _body: unknown,
            { sendBy }: { sendBy: { remainingMs(): number } },
        ) => {
            const end = Promise.withResolvers<unknown>();
            requests.push({ leftMs: sendBy.remainingMs(), end });
            return end.promise;
        },
    };
    const transport = moduleTransport.HostModuleTransport.prototype as unknown as {
        ensureRoute(sessionId: string, projectRoot: string): Promise<unknown>;
    };
    const below = spyOn(transport, "ensureRoute").mockImplementation(async function (
        this: { client: unknown; connectionGeneration: number },
        _sessionId,
        projectRoot,
    ) {
        this.client = client;
        const generation = this.connectionGeneration;
        return { client, route: { channel: 7, epoch: 1 }, routeKey: "", projectRoot, generation };
    });
    undo.push(() => below.mockRestore());
    await pi.emit("agent_end");
    await eventually(() => requests.length === 1);

    if (reason === "new") await pi.emit("session_before_switch", { reason });
    const closed = pi.emit("session_shutdown", { reason });
    await Bun.sleep(20);
    const now = performance.now.bind(performance);
    const clock = spyOn(performance, "now").mockImplementation(() => now() + 14_000);
    undo.push(() => clock.mockRestore());
    requests[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => requests.length === 2);
    // A call has 15 seconds. One that had waited in the lane would have less than one left.
    expect(requests[1]?.leftMs).toBeGreaterThan(5_000);
    requests[1]?.end.resolve({ state: "accepted" });
    await closed;
});

it("a_checkpoint_that_throws_behind_its_turn_costs_the_next_turn_nothing", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    const { ended, replace } = replaceable(pi.ctx);
    await pi.emit("agent_end", {}, ended);
    await eventually(() => checkpoints.length === 1);
    replace();
    // The notice of this refusal reads the context. A rejection that nobody handles fails the test.
    checkpoints[0]?.end.reject(Object.assign(new Error("refused"), { code: "project_mismatch" }));
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 2);
    checkpoints[1]?.end.resolve({ state: "accepted" });
});

it("a_refusal_raised_while_a_session_ends_waits_for_the_next", async () => {
    const pi = await openPi();
    await pi.emit("agent_end");
    const closed = pi.emit("session_shutdown", { reason: "new" });
    pi.refuseStart();
    await closed;
    expect(pi.notify).not.toHaveBeenCalled();
    await pi.emit("session_start", { reason: "new" });
    expect(pi.notify).toHaveBeenCalledTimes(1);
});
