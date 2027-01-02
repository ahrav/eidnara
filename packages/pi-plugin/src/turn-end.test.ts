/** A turn's end beside a daemon that does not serve the session yet, and beside one that does. */
import { afterEach, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import { WaiterDetachedError } from "@eidnara/opencode/shared/host-lifecycle/policy";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { createCountingPi, eventually } from "./__tests__/test-utils";
import type { default as IndexExtension, __test as IndexTest } from "./index";
import { resetPiKernelClientsForTest } from "./kernel-client-pi";
import * as memoryCapture from "./memory-capture-native";
import { noteFile } from "./opened-sessions";
import * as subagentRunner from "./subagent-runner";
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
const closing: (() => unknown)[] = [];

afterEach(async () => {
    // Teardown keeps the daemon launcher fake in place until session shutdown completes.
    try {
        for (const close of closing.splice(0).reverse()) await close();
    } finally {
        for (const step of undo.splice(0).reverse()) step();
        resetPiKernelClientsForTest();
        for (const [key, value] of Object.entries(originalEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
    }
});

type Handler = (event: unknown, ctx: unknown) => unknown;
type Entry = { id: string; type: string; message: Record<string, unknown> };

function entry(id: string, role: string, text: string): Entry {
    const at = Date.now();
    const message = { role, content: [{ type: "text", text }], timestamp: at };
    return { id, type: "message", timestamp: new Date(at).toISOString(), message } as Entry;
}

/** Rejects once `signal` is aborted. */
function untilAborted(signal: AbortSignal | undefined, reason: () => unknown): Promise<never> {
    return new Promise((_resolve, reject) => {
        if (signal?.aborted) reject(reason());
        signal?.addEventListener("abort", () => reject(reason()), { once: true });
    });
}

let instances = 0;
/**
 * An instance of the extension of its own, since each announces a refusal once. Its transport is the real one, and the
 * start of its daemon, which each call waits for, is held until `refuseStart`.
 */
async function openPi(settings: object = {}) {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-turn-end-")));
    undo.push(() => rmSync(root, { recursive: true, force: true }));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({ history_summarizer: { model: "fixture/deterministic" }, ...settings }),
    );
    const start = Promise.withResolvers<unknown>();
    // As the policy has it, a caller leaves with its signal, and the start hears nothing of that.
    const demandStart = mock(({ signal }: { signal?: AbortSignal }) =>
        Promise.race([
            start.promise,
            untilAborted(signal, () => new WaiterDetachedError("aborted")),
        ]),
    );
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

    const module = (await import(`./index.ts?turn-end-${instances++}`)) as {
        default: typeof IndexExtension;
        __test: typeof IndexTest;
    };
    module.__test.clearPiEidnaraActive();
    undo.push(() => module.__test.clearPiEidnaraActive());

    const open = async (sessionId: string) => {
        const { pi, allHandlers, commandHandlers } = createCountingPi();
        const sendUserMessage = mock((_text: string) => undefined);
        await module.default(Object.assign(pi, { sendUserMessage }));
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
                getSessionId: () => sessionId,
                getLeafId: () => branch.at(-1)?.id ?? null,
                getEntry: (id: string) => {
                    const index = branch.findIndex((candidate) => candidate.id === id);
                    return index < 0
                        ? undefined
                        : { ...branch[index], parentId: branch[index - 1]?.id ?? null };
                },
            },
        };
        let closed: Promise<void> | undefined;
        const emit = (event: string, given: object = {}, context: unknown = ctx) => {
            const handled = (async () => {
                for (const handler of (allHandlers.get(event) ?? []) as Handler[])
                    await handler(given, context);
            })();
            if (event === "session_shutdown") closed = handled;
            return handled;
        };
        closing.push(() => {
            refuseStart();
            return closed ?? emit("session_shutdown", { reason: "quit" });
        });
        const footer = () =>
            setStatus.mock.calls.filter(([key]) => key === "eidnara-capture").at(-1);
        return { branch, commandHandlers, ctx, emit, footer, notify, root, sendUserMessage };
    };
    const { endWait } = module.__test;
    return { ...(await open(SESSION)), demandStart, endWait, open, refuseStart };
}

/** Puts a daemon in the transport's place that holds each checkpoint until the test ends it. */
function heldCheckpoints(isServing: boolean) {
    const held: {
        root: string;
        ids: string[];
        texts: string[];
        end: PromiseWithResolvers<unknown>;
    }[] = [];
    const drain = mock(() => ({ state: "ready" }));
    const checkpoints = Object.assign(held, { drain, isServing });
    let isOver = false;
    const transport = moduleTransport.HostModuleTransport.prototype;
    const route = spyOn(transport, "hasSessionRoute").mockImplementation(
        (sessionId) => checkpoints.isServing && sessionId === SESSION,
    );
    const call = spyOn(transport, "call").mockImplementation(async ({ method, body, signal }) => {
        if (method === "memory.capture.next") return drain();
        if (method !== "memory.capture") return { state: "ready" };
        const { project_root: root, messages } = body as {
            project_root: string;
            messages: { id: string; text: string }[];
        };
        const end = Promise.withResolvers<unknown>();
        held.push({
            root,
            ids: messages.map(({ id }) => id),
            texts: messages.map(({ text }) => text),
            end,
        });
        if (isOver) end.resolve({ state: "accepted" });
        return Promise.race([end.promise, untilAborted(signal, () => signal?.reason)]);
    });
    closing.push(() => {
        isOver = true;
        for (const { end } of held) end.resolve({ state: "accepted" });
    });
    undo.push(() => {
        call.mockRestore();
        route.mockRestore();
    });
    return checkpoints;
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
    const warned = spyOn(loggerModule.sessionLog, "info");
    const facts = spyOn(loggerModule, "logFact");
    undo.push(() => warned.mockRestore());
    undo.push(() => facts.mockRestore());
    const pi = await openPi();
    const order: string[] = [];
    pi.ctx.compact.mockImplementation(() => void order.push("eviction"));
    // The start is held until `refuseStart`, so an end that waits for the daemon gets to neither. A wait that
    // `endWait` bounds ends far behind the look for the eviction.
    pi.endWait.forMs = 30_000;
    void pi.emit("agent_end").then(() => order.push("returned"));
    await eventually(() => order.includes("eviction"));
    expect(order).toEqual(["returned", "eviction"]);
    // The checkpoint asked for the daemon and still waits for it.
    expect(pi.demandStart).toHaveBeenCalledTimes(1);
    expect(pi.footer()).toBeUndefined();
    expect(facts.mock.calls.filter(([kind]) => kind === "capture")).toEqual([]);
    pi.refuseStart();
    await eventually(() => pi.footer() !== undefined);
    expect(pi.footer()).toEqual(["eidnara-capture", UNCONFIRMED]);
    // The failure leaves the warning and the fact that it leaves behind a turn that Pi waits for.
    expect(warned.mock.calls).toContainEqual([
        SESSION,
        "WARN memory capture checkpoint pending:",
        expect.anything(),
    ]);
    expect(facts.mock.calls).toContainEqual([
        "capture",
        expect.objectContaining({ event: "pending" }),
        SESSION,
    ]);
    // Behind its limit a test goes on beside its teardown, where the end of the session asks for the daemon once more. The
    // limit leaves room for the first load of the extension on a busy host.
}, 60_000);

it("a_session_whose_file_pi_removed_is_deleted_by_the_command_and_by_nothing_else", async () => {
    const pi = await openPi();
    const transport = moduleTransport.HostModuleTransport.prototype;
    const route = spyOn(transport, "hasSessionRoute").mockReturnValue(true);
    const deleted: unknown[] = [];
    let isOff = true;
    const file = join(pi.root, `2026-12-28_${SESSION}.jsonl`);
    const call = spyOn(transport, "call").mockImplementation(async (sent) => {
        if (sent.method === "session.delete") {
            // The file is back in the moment ahead of the send, and gone again.
            writeFileSync(file, "{}\n");
            const mayGoThen = sent.mayGo?.();
            rmSync(file);
            deleted.push([sent.sessionId, sent.projectRoot, mayGoThen, sent.mayGo?.()]);
            if (isOff) throw new Error("the daemon is off");
            return { ok: true };
        }
        return { state: sent.method === "memory.capture" ? "accepted" : "ready" };
    });
    const goBy = (name: string) => ({ name, file: "", readAtMs: 0 });
    // The session goes by another name than the one that is configured, as where its route stands from before a change.
    let asking = "otto";
    // Its own route stands under `mira` from the second turn on. Rejects a runtime that keeps the first name it asked
    // for a session.
    let noting = "otto";
    // Pi runs the session's turns in a folder below the root of a checkout. Rejects a turn's end that asks for the session's
    // name at that folder, where no route stands: the client would say the configured name.
    const below = join(pi.root, "below");
    for (const made of [join(pi.root, ".git"), below]) mkdirSync(made);
    const root = resolveProjectRootDirectory(pi.root);
    const person = spyOn(transport, "personOf").mockImplementation((id, where) =>
        goBy(id === SESSION && where === root ? noting : asking),
    );
    undo.push(() => {
        call.mockRestore();
        route.mockRestore();
        person.mockRestore();
    });
    const { sessionManager, ui } = pi.ctx;
    const ofPi = { ...sessionManager, getSessionFile: () => file };
    const turn = { ...pi.ctx, cwd: below, sessionManager: ofPi };
    const forget = async (typed: string) => {
        const input = mock(async (_title: string) => typed);
        const another = { ...sessionManager, getSessionId: () => "another" };
        const ctx = { ...pi.ctx, ui: { ...ui, input }, sessionManager: another };
        await pi.commandHandlers.get("eidnara-forget")?.("", ctx);
        return input.mock.calls.length;
    };
    await pi.emit("agent_end", {}, turn);
    // Pi writes the file with the first message, and until then there is nothing to note. Asked under the name that the
    // turn went by, which a note would be under.
    expect(await forget("yes")).toBe(0);
    writeFileSync(file, "{}\n");
    noting = "mira";
    await pi.emit("agent_end", {}, turn);
    // The note holds the place and the name, and nothing else of what the client says of the person.
    const place = { sessionId: SESSION, projectRoot: root, sessionFile: file, name: "mira" };
    const noted = { ...place, resolvedFile: realpathSync(file) };
    expect(JSON.parse(readFileSync(noteFile(noted), "utf8"))).toStrictEqual(noted);
    // Under the name that noted it, which the file alone holds back.
    asking = "mira";
    expect(await forget("yes")).toBe(0);
    asking = "otto";
    rmSync(file);
    await pi.emit("agent_end");
    // The turn noted the name that its session goes by.
    expect(await forget("yes")).toBe(0);
    asking = "mira";
    expect(await forget("no")).toBe(1);
    expect(deleted).toEqual([]);
    expect(await forget("yes")).toBe(1);
    expect(deleted).toEqual([[SESSION, root, false, true]]);
    // Nothing is sent again by itself, and the session is shown until the daemon says that it is gone.
    isOff = false;
    for (let turn = 0; turn < 2; turn += 1) await pi.emit("agent_end");
    await Bun.sleep(20);
    expect(deleted).toHaveLength(1);
    expect(await forget("yes")).toBe(1);
    expect(deleted).toHaveLength(2);
    expect(await forget("yes")).toBe(0);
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

const noAnswer = () => new HostCallError("outcome_unknown", "no answer", "request_deadline");
const coded = (code: string, more: object = {}) =>
    Object.assign(new Error("made up"), { code, ...more });
const inPause = (behind: unknown) => coded(moduleTransport.CONNECTION_BACKOFF_CODE, { behind });

/** Sends one request for each of `ends`, an error that its pass fails with or what the daemon answers it, and holds that it
 * got that. */
async function passes(pi: Awaited<ReturnType<typeof openPi>>, ends: unknown[]) {
    const call = spyOn(moduleTransport.HostModuleTransport.prototype, "call");
    const other = call.getMockImplementation();
    for (const end of ends) {
        const given: unknown[] = [];
        call.mockImplementation(async (asked) => {
            if (!asked.method.startsWith("transform")) return other?.(asked);
            if (!(end instanceof Error) && asked.method === "transform.boundary")
                return { anchors: [] };
            given.push(end);
            if (end instanceof Error) throw end;
            return end;
        });
        await pi.emit("context", { type: "context", messages: messagesOf(pi) });
        expect(given).toEqual([end]);
    }
}
const messagesOf = ({ branch }: { branch: Entry[] }) => branch.map(({ message }) => message);

// Rejects a turn that waits for the checkpoint of a daemon that gives no answer, and one that drops the checkpoint.
it.each([
    ["behind_the_sending", noAnswer()],
    [
        "in_the_pause_behind_a_start_check_that_got_none",
        inPause(coded("startup_timeout", { state: "running", isUnanswered: true })),
    ],
])("a_turn_whose_pass_got_no_answer_ends_ahead_of_its_checkpoint: %s", async (_when, end) => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    pi.branch.splice(0);
    await type(pi, "one", false);
    await passes(pi, [end]);
    // The offer at the message's own model call is held first, and the turn's checkpoint waits for that.
    await eventually(() => checkpoints.length === 1);
    const ended = pi.emit("agent_end").then(() => "returned");
    const waits = Bun.sleep(3_000).then(() => "waits for the checkpoint");
    expect(await Promise.race([ended, waits])).toBe("returned");
    expect(checkpoints).toHaveLength(1);
    checkpoints[0]?.end.reject(noAnswer());
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["one"], ["one"]]);
});

const sessionBusy = { status: "session_busy" };
// Rejects a turn that goes on ahead of its checkpoint behind each pass that failed, or behind one ahead of its last.
it.each<[string, unknown[]]>([
    ["a_refusal_of_the_daemons_own", [new HostCallError("terminal", "no", "internal_error")]],
    ["a_busy_daemon", [new HostCallError("terminal", "busy", "server_busy")]],
    ["the_answer_that_the_session_is_busy", [sessionBusy]],
    ["a_full_lane", [coded("EBUSY", { name: "ModuleLaneFullError" })]],
    ["a_full_ring", [new HostCallError("not_sent", "full", "ring_full")]],
    [
        "the_pages_of_another_pass",
        [new HostCallError("terminal", "pages", "authority_transform_page_in_progress")],
    ],
    [
        "a_connection_that_was_lost_behind_the_sending",
        [new HostCallError("outcome_unknown", "lost", "generation_retired")],
    ],
    ["a_wait_that_ran_out_while_queued", [coded("ETIMEDOUT")]],
    [
        "a_time_that_ran_out_ahead_of_the_sending",
        [new HostCallError("not_sent", "late", "deadline_expired")],
    ],
    ["a_daemon_on_its_way_up", [new WaiterDetachedError("deadline")]],
    ["a_dial_that_nothing_took_up", [coded("ECONNREFUSED")]],
    ["the_pause_behind_such_a_dial", [inPause(coded("ECONNREFUSED"))]],
    ["a_full_daemon", [coded("connections_full")]],
    ["a_start_that_failed_for_a_reason_that_stays", [coded("native_payload_missing")]],
    ["an_answer_behind_a_pass_that_got_none", [noAnswer(), sessionBusy]],
])("a_turn_waits_for_its_checkpoint_behind_%s", async (_cause, ends) => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    await passes(pi, ends);
    const order: string[] = [];
    const ended = pi.emit("agent_end").then(() => order.push("returned"));
    await eventually(() => checkpoints.length === 1);
    order.push("released");
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await ended;
    expect(order).toEqual(["released", "returned"]);
});

// Rejects an early offer and a later turn that take what a silent turn left to the project of now, and a call for each prompt.
it("what_silent_turns_leave_goes_to_the_project_that_each_was_typed_in", async () => {
    for (const end of ["ahead of", "behind"]) {
        const pi = await openPi();
        const checkpoints = heldCheckpoints(true);
        const outer = pi.ctx.cwd;
        pi.ctx.cwd = join(outer, "nested");
        mkdirSync(join(outer, ".git"));
        mkdirSync(pi.ctx.cwd);
        pi.branch.splice(0);
        await type(pi, "one", false);
        await passes(pi, [noAnswer()]);
        await pi.emit("agent_end");
        expect(checkpoints.map(({ root, ids }) => [root, ids])).toEqual([[outer, ["one"]]]);
        // The folder becomes a repository of its own, and capture follows it.
        mkdirSync(join(pi.ctx.cwd, ".git"));
        await type(pi, "two", false);
        await passes(pi, [noAnswer()]);
        // This turn waits for what the one before it left to the earlier project.
        let ended: Promise<unknown> | undefined;
        if (end === "ahead of") ended = pi.emit("agent_end");
        checkpoints[0]?.end.reject(noAnswer());
        await eventually(() => checkpoints.length === 2);
        ended ??= pi.emit("agent_end");
        const waits = Bun.sleep(20).then(() => "waits");
        expect(await Promise.race([ended, waits])).toBe("waits");
        checkpoints[1]?.end.resolve({ state: "accepted" });
        await eventually(() => checkpoints.length === 3);
        expect([end, checkpoints.slice(1).map(({ root, ids }) => [root, ids])]).toEqual([
            end,
            [
                [outer, ["one"]],
                [pi.ctx.cwd, ["two"]],
            ],
        ]);
        checkpoints[2]?.end.resolve({ state: "accepted" });
        await ended;
        await Promise.all(
            closing
                .splice(0)
                .reverse()
                .map((close) => close()),
        );
        for (const step of undo.splice(0).reverse()) step();
    }
});

// Rejects a later turn that hides the hand-in of a silent one from the prompts behind it.
it("the_hand_in_of_a_silent_turn_is_overtaken_by_no_prompt_of_another_project_behind_a_later_turn_that_was_answered", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    const outer = pi.ctx.cwd;
    pi.ctx.cwd = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(pi.ctx.cwd);
    pi.branch.splice(0);
    await type(pi, "one", false);
    await passes(pi, [noAnswer()]);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    checkpoints[0]?.end.reject(noAnswer());
    await eventually(() => checkpoints.length === 2);
    mkdirSync(join(pi.ctx.cwd, ".git"));
    checkpoints.isServing = false;
    await type(pi, "two", false);
    await pi.emit("agent_end");
    checkpoints.isServing = true;
    await type(pi, "three");
    await Bun.sleep(5);
    expect(checkpoints.map(({ root, ids }) => [root, ids])).toEqual([
        [outer, ["one"]],
        [outer, ["one"]],
    ]);
});

// Rejects a hold that keeps back a prompt of the same project, which could lose its project by its turn's end.
it("a_prompt_behind_a_silent_turn_is_offered_ahead_of_its_answer_and_holds_a_switch_for_one_call", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    pi.branch.splice(0);
    await type(pi, "one");
    await eventually(() => checkpoints.length === 1);
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await passes(pi, [noAnswer()]);
    pi.branch.push(entry("reply", "assistant", "An answer."));
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 2);
    await type(pi, "two");
    await eventually(() => checkpoints.length === 3);
    expect(checkpoints[2]).toMatchObject({ root: pi.ctx.cwd, ids: ["reply", "two"] });
    await type(pi, "three");
    const switched = pi.emit("session_before_switch", { reason: "new" });
    checkpoints[2]?.end.resolve({ state: "accepted" });
    await switched;
    expect(checkpoints).toHaveLength(3);
});

// Rejects a hand-in that works out the project as the turn ends, for a prompt that was held back as it was typed.
it("a_prompt_that_waits_behind_an_offer_with_no_answer_goes_to_the_project_that_its_turn_began_in", async () => {
    for (const isServing of [true, false]) {
        const pi = await openPi();
        const checkpoints = heldCheckpoints(isServing);
        const outer = pi.ctx.cwd;
        pi.ctx.cwd = join(outer, "nested");
        mkdirSync(join(outer, ".git"));
        mkdirSync(pi.ctx.cwd);
        pi.branch.splice(0);
        const ask = async (id: string) => {
            await type(pi, id, !isServing);
            if (isServing) await passes(pi, [noAnswer()]);
        };
        await ask("one");
        await pi.emit("agent_end");
        await ask("two");
        mkdirSync(join(pi.ctx.cwd, ".git"));
        let isOver = false;
        const ended = pi.emit("agent_end").then(() => {
            isOver = true;
        });
        const answer = async (n: number) => {
            await eventually(() => checkpoints.length > n);
            checkpoints[n]?.end.resolve({ state: "accepted" });
        };
        // With a route the turn holds the next prompt, which is typed for the new project, until both are in.
        if (isServing) {
            await answer(0);
            await eventually(() => checkpoints.length > 1);
            expect(isOver).toBe(false);
            await answer(1);
        }
        await ended;
        expect(checkpoints).toHaveLength(isServing ? 2 : 1);
        await ask("three");
        await pi.emit("agent_end");
        for (const n of [0, 1, 2]) await answer(n);
        expect([isServing, checkpoints.map(({ root, ids }) => [root, ids])]).toEqual([
            isServing,
            [
                [outer, ["one"]],
                [outer, ["two"]],
                [pi.ctx.cwd, ["three"]],
            ],
        ]);
        for (const close of closing.splice(0).reverse()) await close();
        for (const step of undo.splice(0).reverse()) step();
    }
});

// Rejects a silent turn that lets go of the next prompt while an offer for the folder's earlier project is out: a daemon
// that takes that offer as it comes back refuses the session's words for the new project.
it("a_prompt_behind_a_silent_turn_in_which_the_folder_became_another_project_is_taken_for_that_project", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    const outer = pi.ctx.cwd;
    pi.ctx.cwd = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(pi.ctx.cwd);
    pi.branch.splice(0);
    await type(pi, "one", false);
    await passes(pi, [noAnswer()]);
    await eventually(() => checkpoints.length === 1);
    mkdirSync(join(pi.ctx.cwd, ".git"));
    // Pi takes the next prompt once the turn has ended. Each call that the turn waits for runs out meanwhile.
    let isOver = false;
    const ended = pi.emit("agent_end").then(() => {
        isOver = true;
    });
    let answered = 0;
    for (; ; answered += 1) {
        await eventually(() => isOver || checkpoints.length > answered);
        await Bun.sleep(20);
        if (isOver) break;
        checkpoints[answered]?.end.reject(noAnswer());
    }
    await ended;
    await type(pi, "two", false);
    await passes(pi, [noAnswer()]);
    const closes = pi.emit("agent_end");
    // The daemon is back. It takes the calls that are still out, and holds the session to the project of the first.
    const taken: [string, string][] = [];
    const back = setInterval(() => {
        for (; answered < checkpoints.length; answered += 1) {
            const { root, ids, end } = checkpoints[answered] as (typeof checkpoints)[number];
            const isTaken = taken.every(([held]) => held === root);
            if (isTaken) taken.push(...ids.map((id): [string, string] => [root, id]));
            end.resolve({ state: isTaken ? "accepted" : "project_mismatch" });
        }
    }, 1);
    await closes;
    await pi.emit("session_shutdown", { reason: "quit" });
    clearInterval(back);
    expect(taken).toEqual([
        [pi.ctx.cwd, "one"],
        [pi.ctx.cwd, "two"],
    ]);
    expect(JSON.stringify(pi.notify.mock.calls)).not.toContain("for another folder");
});

// Rejects a wait that goes by what is out as the turn ends alone, and not by this turn's own hand-in.
it("a_silent_turn_waits_for_the_hand_in_of_its_held_back_prompt_where_the_folder_became_another_project", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    const outer = pi.ctx.cwd;
    pi.ctx.cwd = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(pi.ctx.cwd);
    pi.branch.splice(0);
    await type(pi, "one", false);
    await pi.emit("context", { type: "context", messages: messagesOf(pi) });
    await type(pi, "two", false);
    checkpoints.isServing = false;
    await pi.emit("context", { type: "context", messages: messagesOf(pi) });
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await Bun.sleep(5);
    checkpoints.isServing = true;
    await passes(pi, [noAnswer()]);
    mkdirSync(join(pi.ctx.cwd, ".git"));
    const ended = pi.emit("agent_end");
    await eventually(() => checkpoints.length === 2);
    const waits = Bun.sleep(20).then(() => "waits");
    expect(await Promise.race([ended, waits])).toBe("waits");
    expect(checkpoints[1]).toMatchObject({ root: outer, ids: ["two"] });
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await ended;
});

// Rejects a project that a stopped turn leaves standing for the one behind it.
it("a_stopped_turn_leaves_the_project_of_its_held_back_prompt_to_no_later_turn", async () => {
    const pi = await openPi();
    pi.endWait.forMs = 5;
    const checkpoints = heldCheckpoints(true);
    const outer = pi.ctx.cwd;
    pi.ctx.cwd = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(pi.ctx.cwd);
    pi.branch.splice(0);
    await type(pi, "one", false);
    await passes(pi, [noAnswer()]);
    await pi.emit("agent_end");
    await type(pi, "two", false);
    const stopped = { ...pi.ctx, signal: AbortSignal.abort() };
    await pi.emit("context", { type: "context", messages: messagesOf(pi) }, stopped);
    await pi.emit("agent_end", {}, stopped);
    mkdirSync(join(pi.ctx.cwd, ".git"));
    await type(pi, "three", false);
    await passes(pi, [noAnswer()]);
    const ended = pi.emit("agent_end");
    for (let n = 0; n < 3; n += 1) {
        await eventually(() => checkpoints.length > n);
        checkpoints[n]?.end.resolve({ state: "accepted" });
    }
    await ended;
    expect(checkpoints.map(({ root, ids }) => [root, ids])).toEqual([
        [outer, ["one"]],
        [outer, ["two"]],
        [pi.ctx.cwd, ["three"]],
    ]);
});

// Rejects a later prompt of the turn that takes the held-back one to its own project.
it("two_prompts_of_one_turn_go_to_the_project_that_it_began_in_where_the_first_was_held_back", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    const outer = pi.ctx.cwd;
    pi.ctx.cwd = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(pi.ctx.cwd);
    pi.branch.splice(0);
    await type(pi, "one");
    await pi.emit("agent_end");
    await type(pi, "two");
    mkdirSync(join(pi.ctx.cwd, ".git"));
    await type(pi, "three");
    await pi.emit("agent_end");
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]).toMatchObject({ root: outer, ids: ["two", "three"] });
});

// Rejects a prompt that is offered at its turn's end alone for good, once one turn was silent.
it("a_prompt_is_offered_ahead_of_its_answer_again_once_the_checkpoint_of_a_silent_turn_has_ended", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    await passes(pi, [noAnswer()]);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.drain.mock.calls.length > 0);
    await Bun.sleep(0);
    pi.ctx.cwd = join(pi.ctx.cwd, "other");
    mkdirSync(join(pi.ctx.cwd, ".git"), { recursive: true });
    await type(pi, "second");
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]).toMatchObject({ root: pi.ctx.cwd, ids: ["second"] });
});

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
    checkpoints.isServing = true;
    await type(pi, "fourth", false);
    let isOver = false;
    const ended = pi.emit("agent_end").then(() => {
        isOver = true;
    });
    await Bun.sleep(20);
    expect([checkpoints.length, isOver]).toEqual([2, false]);
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 3);
    // What the daemon accepted behind the turn is read as well, and clears what the failed one left.
    expect(checkpoints.drain).toHaveBeenCalled();
    await eventually(() => pi.footer()?.[1] === undefined);
    expect(isOver).toBe(false);
    expect(checkpoints[2]?.ids).toEqual(["fourth"]);
    checkpoints[2]?.end.resolve({ state: "accepted" });
    await ended;
    expect(pi.footer()?.[1]).toBeUndefined();
});

it("a_turn_that_waits_behind_a_running_checkpoint_pairs_what_was_typed_as_it_ends", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    // Both runs are stopped, and behind a stopped run Pi waits this long for the checkpoint.
    pi.endWait.forMs = 20;
    const stopped = { ...pi.ctx, signal: AbortSignal.abort() };
    await pi.emit("agent_end", {}, stopped);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["first"]]);

    // A template's message, which Pi stores by its body, is stopped ahead of its model call.
    await pi.emit("input", { text: "/release v2", source: "interactive" });
    await pi.emit("agent_start");
    pi.branch.push(entry("second", "user", "Cut the release branch from main."));
    await pi.emit("agent_end", {}, stopped);
    // Pi's settle drops what the plugin knows of the typing, while the first checkpoint still runs.
    await pi.emit("agent_settled");
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]).toMatchObject({ ids: ["second"], texts: ["/release v2"] });
});

it("a_later_turn_returns_too_while_the_first_checkpoint_waits_for_the_start", async () => {
    const pi = await openPi();
    await pi.emit("agent_end");
    await eventually(() => pi.demandStart.mock.calls.length === 1);
    await type(pi, "second", false);
    // A wait that `endWait` bounds ends far behind the look for the return.
    pi.endWait.forMs = 30_000;
    const returned = mock(() => undefined);
    void pi.emit("agent_end").then(returned);
    await eventually(() => returned.mock.calls.length === 1);
    // The limit leaves room for the first load of the extension, which this test pays where it runs alone.
}, 60_000);

it.each([
    ["a daemon serves the session", true],
    ["the client cannot say whether one does", false],
] as const)("the_starting_heads_path_stands_where_%s", async (_where, canSay) => {
    const { createHostModuleClient } = moduleTransport;
    const create = spyOn(moduleTransport, "createHostModuleClient").mockImplementation(
        (...given) => {
            const { hasSessionRoute, ...client } = createHostModuleClient(...given);
            return canSay ? { ...client, hasSessionRoute } : client;
        },
    );
    undo.push(() => create.mockRestore());
    const pi = await openPi();
    // Where the client cannot say, the transport itself would answer that no daemon serves.
    const checkpoints = heldCheckpoints(canSay);
    pi.branch.splice(0);

    // Each typed message starts its offer behind the one that waits.
    await type(pi, "one");
    await type(pi, "two");
    await eventually(() => checkpoints.length === 1);
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["one"], ["two"]]);

    // The turn's end waits for its checkpoint, and that for the offer.
    let isOver = false;
    const ended = pi.emit("agent_end").then(() => {
        isOver = true;
    });
    await Bun.sleep(20);
    expect([checkpoints.length, isOver]).toEqual([2, false]);
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await ended;
    // The daemon holds both messages, and the checkpoint offers neither again.
    expect(checkpoints).toHaveLength(2);
});

it("one_checkpoint_covers_all_turns_that_wait_also_where_it_fails", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    for (const id of ["second", "third"]) {
        await type(pi, id, false);
        await pi.emit("agent_end");
    }
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => checkpoints.length === 2);
    checkpoints[1]?.end.reject(new Error("no daemon runs"));
    await Bun.sleep(20);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["first"], ["first", "second", "third"]]);
});

it("a_cancelled_switch_leaves_the_entries_of_a_waiting_turn_to_the_next", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    pi.branch.splice(0);
    await type(pi, "one");
    await eventually(() => checkpoints.length === 1);
    await pi.emit("agent_end");
    const asked = pi.emit("session_before_switch", { reason: "new" });
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await asked;
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(1);
    await type(pi, "two", false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]?.ids).toEqual(["one", "two"]);
});

/** Each daemon call takes at most 32 messages, so the 33rd requires a second batch. */
async function openPiWithTwoBatches(isServing = false) {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(isServing);
    const ids = Array.from({ length: 33 }, (_, index) => `message-${index}`);
    pi.branch.splice(0, 1, ...ids.map((id) => entry(id, "user", `Statement ${id}.`)));
    const ended = pi.emit("agent_end");
    if (!isServing) await ended;
    await eventually(() => checkpoints.length === 1);
    expect(checkpoints[0]?.ids).toEqual(ids.slice(0, 32));
    return { pi, checkpoints };
}

it.each([
    false,
    true,
])("a_switch_ends_the_running_checkpoint_behind_its_call, a daemon serves: %p", async (isServing) => {
    const { pi, checkpoints } = await openPiWithTwoBatches(isServing);
    await pi.emit("session_before_switch", { reason: "new" });
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(1);
    const closed = pi.emit("session_shutdown", { reason: "new" });
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]?.ids).toEqual(["message-32"]);
    checkpoints[1]?.end.reject(new Error("no daemon runs"));
    await closed;
});

it("a_switch_has_ended_the_running_checkpoint_while_it_waits_for_a_typed_offer", async () => {
    const { pi, checkpoints } = await openPiWithTwoBatches();
    await type(pi, "typed");
    await eventually(() => checkpoints.length === 2);
    const switched = pi.emit("session_before_switch", { reason: "new" });
    checkpoints[0]?.end.resolve({ state: "accepted" });
    // The switch still waits for the offer, and the checkpoint makes no second call meanwhile.
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(2);
    checkpoints[1]?.end.reject(new Error("no daemon runs"));
    await switched;
});

it("a_checkpoint_that_fails_behind_a_switch_asks_for_no_work_of_the_session_left", async () => {
    const { pi, checkpoints } = await openPiWithTwoBatches();
    await pi.emit("session_before_switch", { reason: "new" });
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => pi.footer() !== undefined);
    await Bun.sleep(20);
    expect(checkpoints.drain).not.toHaveBeenCalled();
});

it("the_close_ends_the_running_checkpoint_and_offers_each_of_its_messages_once", async () => {
    const { pi, checkpoints } = await openPiWithTwoBatches();
    const closed = pi.emit("session_shutdown", { reason: "quit" });
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]?.ids).toEqual(checkpoints[0]?.ids);
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 3);
    expect(checkpoints[2]?.ids).toEqual(["message-32"]);
    checkpoints[2]?.end.resolve({ state: "accepted" });
    await closed;
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(3);
    expect(checkpoints.drain).not.toHaveBeenCalled();
});

it("a_turn_behind_which_pi_goes_on_is_offered_as_it_ended", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    const outer = pi.ctx.cwd;
    pi.ctx.cwd = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(pi.ctx.cwd);
    pi.branch.splice(0);
    await type(pi, "one");
    await eventually(() => checkpoints.length === 1);
    await pi.emit("agent_end");
    mkdirSync(join(pi.ctx.cwd, ".git"));
    await type(pi, "two");
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]).toMatchObject({ ids: ["one"], root: outer });

    // The next turn ends in the new project while that one waits. What it leaves is not sent there again.
    await pi.emit("agent_end");
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 3);
    expect(checkpoints[2]).toMatchObject({ ids: ["two"], root: pi.ctx.cwd });
});

it("a_turn_that_cannot_be_read_keeps_the_next_behind_the_checkpoint_that_runs", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    const getLeafId = () => {
        throw new Error("the branch cannot be read");
    };
    const sessionManager = { ...pi.ctx.sessionManager, getLeafId };
    await pi.emit("agent_end", {}, { ...pi.ctx, sessionManager });
    await type(pi, "third", false);
    await pi.emit("agent_end");
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(1);
});

it("a_turn_whose_branch_the_user_leaves_is_still_offered", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await type(pi, "one");
    await eventually(() => checkpoints.length === 1);
    await pi.emit("agent_end");
    pi.branch.pop();
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]?.ids).toEqual(["first", "one"]);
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
    let left = pi.emit(event, given);
    checkpoints[0]?.end.reject(new Error("no daemon runs"));
    if (event === "session_before_switch") {
        await left;
        await Bun.sleep(20);
        expect(checkpoints).toHaveLength(1);
        left = pi.emit("session_shutdown", given);
    }
    await eventually(() => checkpoints.length === 2);
    await Bun.sleep(20);
    expect(checkpoints.map(({ ids }) => ids)).toEqual([["one"], ["one", "two", "three"]]);
    // It is the last one, also where it fails.
    checkpoints[1]?.end.reject(new Error("no daemon runs"));
    await Bun.sleep(20);
    expect(checkpoints).toHaveLength(2);
    await left;
    expect(checkpoints).toHaveLength(2);
});

it.each([
    "quit",
    "new",
])("the_close_asks_for_a_held_start_itself_and_ends_at_its_deadline: %s", async (reason) => {
    const pi = await openPi();
    await pi.emit("agent_end");
    await eventually(() => pi.demandStart.mock.calls.length === 1);
    pi.endWait.forMs = 400;
    const generations = join(process.env.XDG_DATA_HOME ?? "", "eidnara/lifecycle/generations");
    mkdirSync(join(generations, "9f".repeat(32)), { recursive: true });
    if (reason === "new") await pi.emit("session_before_switch", { reason });
    const closed = pi.emit("session_shutdown", { reason });
    // The turn's call holds the lane that the close's own needs, on the transport's real lanes.
    await eventually(() => pi.demandStart.mock.calls.length === 2);
    const aborted = () => pi.demandStart.mock.calls.map(([{ signal }]) => signal?.aborted);
    expect(aborted()).toEqual([true, false]);
    await closed;
    expect(aborted()).toEqual([true, true]);
    expect(pi.demandStart).toHaveBeenCalledTimes(2);
});

it("a_checkpoint_that_throws_behind_its_turn_costs_the_next_turn_nothing", async () => {
    const logged = spyOn(loggerModule.sessionLog, "info");
    undo.push(() => logged.mockRestore());
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    const { ended, replace } = replaceable(pi.ctx);
    await pi.emit("agent_end", {}, ended);
    await eventually(() => checkpoints.length === 1);
    replace();
    // The notice of this refusal reads the context. A rejection that nobody handles fails the test.
    checkpoints[0]?.end.reject(Object.assign(new Error("refused"), { code: "project_mismatch" }));
    await eventually(() =>
        logged.mock.calls.some(([, text]) => text.includes("memory checkpoint of a turn failed")),
    );
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 2);
});

it("an_open_session_hands_nothing_in_once_its_projects_line_is_out_and_does_so_once_it_is_opened_again", async () => {
    const pi = await openPi();
    const line = join(pi.root, ".eidnara", "eidnara.jsonc");
    mkdirSync(join(pi.root, ".eidnara"));
    writeFileSync(line, JSON.stringify({ memory: { auto_capture: false } }));
    const checkpoints = heldCheckpoints(true);
    await pi.emit("session_start", { reason: "startup" });
    await pi.emit("agent_end");
    rmSync(line);
    await pi.emit("agent_end");
    await pi.emit("session_shutdown", { reason: "quit" });
    expect(checkpoints).toHaveLength(0);
    // The same session, with the message that was said under the line in its branch.
    const again = await pi.open(SESSION);
    await again.emit("session_start", { reason: "resume" });
    const ended = again.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    expect(checkpoints[0]?.ids).toEqual(["first"]);
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await ended;
});

it("a_refusal_raised_while_a_session_ends_waits_for_the_next", async () => {
    const pi = await openPi();
    await pi.emit("session_start", { reason: "startup" });
    // The turn's checkpoint waits for the typed offer, which waits for the start.
    void type(pi, "typed");
    await eventually(() => pi.demandStart.mock.calls.length > 0);
    await pi.emit("agent_end");
    const closed = pi.emit("session_shutdown", { reason: "new" });
    await Bun.sleep(20);
    pi.refuseStart();
    await closed;
    const next = await pi.open("turn-end-next");
    await next.emit("session_start", { reason: "new" });
    expect(pi.notify).not.toHaveBeenCalled();
    expect(next.notify.mock.calls).toEqual([
        [expect.stringContaining("unsupported_install_layout"), "warning"],
    ]);
});

it("a_reading_goes_on_behind_a_stopped_turn_and_the_daemon_is_told_nothing_of_the_stop", async () => {
    const work = {
        state: "work",
        lease: "a".repeat(32),
        model: "provider/model",
        system: "Extract facts.",
        prompt: "Production uses port 4567.",
        max_output_tokens: 100,
        max_output_bytes: 1_000,
        max_duration_ms: 60_000,
    };
    const begun = Promise.withResolvers<AbortSignal>();
    const reading = Promise.withResolvers<{ model: string; text: string }>();
    const executor = spyOn(memoryCapture, "piMemoryCaptureExecutor").mockReturnValue(
        (_work, signal) => {
            begun.resolve(signal);
            return reading.promise;
        },
    );
    undo.push(() => executor.mockRestore());
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    checkpoints.drain.mockReturnValueOnce(work);
    const { call } = moduleTransport.HostModuleTransport.prototype;
    const sent = () => (call as ReturnType<typeof mock>).mock.calls.map(([given]) => given);
    const ended = pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await ended;
    const signal = await begun.promise;

    await type(pi, "second", false);
    const stopped = pi.emit("agent_end", {}, { ...pi.ctx, signal: AbortSignal.abort() });
    await eventually(() => checkpoints.length === 2);
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await stopped;
    expect(signal.aborted).toBe(false);

    reading.resolve({ model: work.model, text: "{}" });
    await eventually(() => sent().some(({ method }) => method === "memory.capture.submit"));
    const submitted = sent().find(({ method }) => method === "memory.capture.submit");
    expect(submitted?.body).toMatchObject({ lease: work.lease, output: "{}" });
    expect([...new Set(sent().map(({ method }) => method))].toSorted()).toEqual([
        "memory.capture",
        "memory.capture.next",
        "memory.capture.submit",
    ]);
});

it("the_end_of_a_session_ends_its_eidnara_aug_with_no_word_and_sends_nothing", async () => {
    const run = mock(
        ({ signal }: { signal: AbortSignal }) =>
            new Promise((resolve) => {
                // The answer comes with the end, so its kind keeps nothing back.
                const found = { ok: true, assistantText: "It is in src/teapot.ts.", durationMs: 1 };
                signal.addEventListener("abort", () => resolve(found), { once: true });
            }),
    );
    const runner = spyOn(subagentRunner, "PiSubagentRunner").mockImplementation(
        () => ({ run }) as never,
    );
    undo.push(() => runner.mockRestore());
    const pi = await openPi({ context_researcher: { model: "test/model" } });
    const checkpoints = heldCheckpoints(false);
    const onTerminalInput = () => () => undefined;
    const getBranch = () => pi.branch;
    const typed = {
        ...pi.ctx,
        mode: "tui",
        ui: { ...pi.ctx.ui, onTerminalInput },
        sessionManager: { ...pi.ctx.sessionManager, getBranch },
    };
    let isReplaced = false;
    const ctx = new Proxy(typed, {
        get(target, key, receiver) {
            if (isReplaced) throw new Error("Pi replaced this context");
            return Reflect.get(target, key, receiver);
        },
    });
    const done = pi.commandHandlers.get("eidnara-aug")?.("Paint the teapot blue.", ctx);
    await eventually(() => run.mock.calls.length === 1);
    const said = pi.notify.mock.calls.length;

    const closed = pi.emit("session_shutdown", { reason: "new" });
    isReplaced = true;
    // The end of a session waits for its last checkpoint. An answer that came meanwhile would still send the prompt.
    await eventually(() => checkpoints.length === 1);
    expect(run.mock.calls[0]?.[0].signal.aborted).toBe(true);
    await done;
    expect(pi.sendUserMessage).not.toHaveBeenCalled();
    expect(pi.notify.mock.calls).toHaveLength(said);
    // What the end of the session offers for memory is the session's own message.
    expect(checkpoints[0]?.texts).toEqual(["Production uses port 4567."]);
    for (const { end } of checkpoints) end.resolve({ state: "accepted" });
    pi.refuseStart();
    await closed;
});
