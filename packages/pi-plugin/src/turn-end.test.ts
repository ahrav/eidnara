/** A turn's end beside a daemon that does not serve the session yet, and beside one that does. */
import { afterEach, expect, it, mock, spyOn } from "bun:test";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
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

/** Ends what the test opened, as the end of a test does, ahead of its next row. */
async function closeAll() {
    for (const close of closing.splice(0).reverse()) await close();
    for (const step of undo.splice(0).reverse()) step();
}

let customs = 0;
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
        const branch: Entry[] = [entry("first", "user", "Production uses port 4567.")];
        const appendEntry = (customType: string, data: unknown) =>
            branch.push({ type: "custom", id: `custom-${customs++}`, customType, data } as never);
        await module.default(Object.assign(pi, { sendUserMessage, appendEntry }));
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

// Rejects an early offer and a checkpoint for each prompt that a silent daemon leaves without an answer.
it("silent_turns_hold_a_switch_for_one_call", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(true);
    for (const id of ["one", "two", "three"]) {
        await type(pi, id, false);
        await passes(pi, [noAnswer()]);
        await pi.emit("agent_end");
    }
    await type(pi, "four", false);
    await passes(pi, [new HostCallError("terminal", "no", "internal_error")]);
    await pi.emit("agent_end");
    await type(pi, "five", false);
    await passes(pi, [noAnswer()]);
    expect(checkpoints).toHaveLength(1);
    const switched = pi.emit("session_before_switch", { reason: "new" });
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await switched;
    expect(checkpoints).toHaveLength(1);
});

/** A daemon that is away, or up, as it is told. It holds a session to the project that it takes the first message from, and
 * keeps each call's root and message ids. */
function projectDaemon() {
    const daemon = {
        isAway: false,
        upFrom: Infinity,
        sent: [] as [string, string[]][],
        taken: [] as [string, string][],
    };
    const transport = moduleTransport.HostModuleTransport.prototype;
    const homes = new Map<string, string>();
    const route = spyOn(transport, "hasSessionRoute").mockReturnValue(false);
    const call = spyOn(transport, "call").mockImplementation(async ({ method, body }) => {
        if (method !== "memory.capture") return { state: "ready" };
        const { session_id, project_root, messages } = body as {
            session_id: string;
            project_root: string;
            messages: { id: string }[];
        };
        const ids = messages.map(({ id }) => id);
        daemon.sent.push([project_root, ids]);
        if (daemon.isAway && daemon.sent.length < daemon.upFrom) throw noAnswer();
        const home = homes.get(session_id) ?? project_root;
        homes.set(session_id, home);
        if (home !== project_root) return { state: "project_mismatch", accepted: [] };
        for (const id of ids) daemon.taken.push([project_root, id]);
        return { state: "accepted" };
    });
    undo.push(() => {
        call.mockRestore();
        route.mockRestore();
    });
    const roots = () => {
        const byId = new Map<string, Set<string>>();
        for (const [root, ids] of daemon.sent)
            for (const id of ids) byId.set(id, (byId.get(id) ?? new Set()).add(root));
        return Object.fromEntries([...byId].map(([id, at]) => [id, [...at]]));
    };
    return Object.assign(daemon, { roots, homes });
}

/** A session in a folder of a checkout. */
async function openPiBelow() {
    const pi = await openPi();
    const outer = pi.ctx.cwd;
    const nested = join(outer, "nested");
    mkdirSync(join(outer, ".git"));
    mkdirSync(nested);
    pi.ctx.cwd = nested;
    pi.branch.splice(0);
    const turn = async (id: string) => {
        await type(pi, id);
        await pi.emit("agent_end");
        await Bun.sleep(5);
    };
    return { pi, outer, nested, turn };
}

// Rejects a sender that works out the project as it sends: with a route or none, behind a hand-in that fails or is taken, and
// where the next turn ends ahead of that or behind it.
it("what_was_typed_ahead_of_a_git_init_goes_to_the_checkout_and_what_was_typed_behind_it_to_the_new_project", async () => {
    for (const isServing of [false, true])
        for (const end of ["ahead of", "behind"])
            for (const isTaken of [true, false]) {
                const row = [isServing, end, isTaken];
                const { pi, outer, nested } = await openPiBelow();
                const checkpoints = heldCheckpoints(isServing);
                await type(pi, "one", false);
                await passes(pi, [noAnswer()]);
                await pi.emit("agent_end");
                expect(checkpoints.map(({ root, ids }) => [root, ids])).toEqual([[outer, ["one"]]]);
                mkdirSync(join(nested, ".git"));
                await type(pi, "two", false);
                await passes(pi, [noAnswer()]);
                if (end === "ahead of") await pi.emit("agent_end");
                checkpoints[0]?.end.reject(noAnswer());
                await eventually(() => checkpoints.length === 2);
                if (end === "behind") await pi.emit("agent_end");
                if (isTaken) checkpoints[1]?.end.resolve({ state: "accepted" });
                else checkpoints[1]?.end.reject(noAnswer());
                let isDone = false;
                const answers = (async () => {
                    while (!isDone) {
                        for (const { end } of checkpoints) end.resolve({ state: "accepted" });
                        await Bun.sleep(1);
                    }
                })();
                if (isTaken)
                    await eventually(() => checkpoints.some(({ ids }) => ids.includes("two")));
                await type(pi, "three", false);
                await passes(pi, [noAnswer()]);
                await pi.emit("agent_end");
                const sent = () =>
                    checkpoints.flatMap(({ root, ids }) => ids.map((id) => [id, root]));
                const ids = () => sent().map(([id]) => id);
                await eventually(
                    () =>
                        ids().includes("three") &&
                        ids().filter((id) => id === "one").length === (isTaken ? 2 : 3),
                );
                isDone = true;
                await answers;
                expect([row, new Set(sent().map(String))]).toEqual([
                    row,
                    new Set([`one,${outer}`, `two,${nested}`, `three,${nested}`]),
                ]);
                await closeAll();
            }
});

// Rejects a root that the process alone knows, one that a start puts on what stands in the session's file, and a place in the
// branch that one project's hand-in moves for another.
it("a_session_that_goes_on_in_another_folder_or_behind_a_restart_hands_each_message_in_where_it_was_typed", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    await pi.emit("session_shutdown", { reason: "quit" });
    const stored = pi.branch.splice(0);
    mkdirSync(join(nested, ".git"));
    const next = await pi.open(SESSION);
    next.ctx.cwd = nested;
    next.branch.splice(0, 1, ...stored);
    const goOn = async (id: string) => {
        await type(next as never, id);
        await next.emit("agent_end");
        await Bun.sleep(5);
    };
    await goOn("two");
    next.ctx.cwd = outer;
    await goOn("three");
    daemon.isAway = false;
    next.ctx.cwd = nested;
    await goOn("four");
    expect(daemon.roots()).toEqual({
        one: [outer],
        two: [nested],
        three: [outer],
        four: [nested],
    });
    expect(daemon.taken.map(([, id]) => id)).toEqual(["one", "three"]);
    expect(next.notify.mock.calls.flat().join()).toContain("earlier for another folder");
});

// Rejects a message that goes to the checkout that a link has put in its folder's place, or to the one around a project that is
// gone, and one that is given up while its project is away.
it.each([
    "a link to another checkout",
    "a folder without its repository",
])("a_message_whose_project_has_given_way_to_%s_goes_nowhere_until_it_is_back", async (what) => {
    const { outer, nested, turn } = await openPiBelow();
    mkdirSync(join(nested, ".git"));
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    const other = join(outer, "other");
    mkdirSync(join(other, ".git"), { recursive: true });
    if (what.startsWith("a link")) {
        renameSync(nested, join(outer, "moved"));
        symlinkSync(other, nested);
    } else renameSync(join(nested, ".git"), join(nested, "git"));
    await turn("two");
    daemon.isAway = false;
    await turn("three");
    const now = what.startsWith("a link") ? other : outer;
    expect(daemon.roots()).toEqual({ one: [nested], two: [now], three: [now] });
    daemon.sent.length = 0;
    if (what.startsWith("a link")) {
        rmSync(nested);
        renameSync(join(outer, "moved"), nested);
    } else renameSync(join(nested, "git"), join(nested, ".git"));
    await turn("four");
    expect(daemon.roots()).toEqual({ one: [nested], four: [nested] });
});

// Rejects the checkout around a folder that cannot be read as the project of what was typed there.
it("what_was_typed_in_a_folder_that_cannot_be_read_waits_until_it_can_be_and_the_footer_says_so", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    mkdirSync(join(nested, ".git"));
    const daemon = projectDaemon();
    await turn("one");
    chmodSync(nested, 0);
    try {
        await turn("two");
        expect(pi.footer()).toEqual(["eidnara-capture", UNCONFIRMED]);
        expect(daemon.roots()).toEqual({ one: [nested] });
    } finally {
        chmodSync(nested, 0o700);
    }
    // Another folder's project is a guess as well.
    const other = join(outer, "other");
    mkdirSync(join(other, ".git"), { recursive: true });
    pi.ctx.cwd = other;
    await turn("three");
    expect(daemon.roots()).toEqual({ one: [nested], three: [other] });
    pi.ctx.cwd = nested;
    await turn("four");
    expect(daemon.roots()).toEqual({
        one: [nested],
        two: [nested],
        three: [other],
        four: [nested],
    });
    expect(JSON.stringify(daemon.sent)).not.toContain(`"${outer}"`);
});

// Rejects a compaction and a close that hand in under the project of now alone, or that one first.
it.each([
    "session_before_compact",
    "session_shutdown",
])("%s_hands_each_message_in_where_it_was_typed", async (event) => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    mkdirSync(join(nested, ".git"));
    await turn("two");
    daemon.sent.length = 0;
    daemon.isAway = false;
    await pi.emit(event, { reason: event === "session_shutdown" ? "quit" : "manual" });
    expect(daemon.sent).toEqual([
        [outer, ["one"]],
        [nested, ["two"]],
    ]);
});

// Rejects a waiting checkpoint that gives way to a turn on a branch that has not its messages.
it("a_checkpoint_that_waits_keeps_its_place_behind_a_turn_on_a_branch_without_its_messages", async () => {
    const pi = await openPi();
    const checkpoints = heldCheckpoints(false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    await type(pi, "left", false);
    await pi.emit("agent_end");
    pi.branch.splice(
        pi.branch.findIndex(({ id }) => id === "left"),
        1,
    );
    await type(pi, "right", false);
    await pi.emit("agent_end");
    checkpoints[0]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]?.ids).toEqual(["left"]);
    checkpoints[1]?.end.resolve({ state: "accepted" });
    await eventually(() => checkpoints.length === 3);
    expect(checkpoints[2]?.ids).toEqual(["right"]);
});

// Rejects a word to the user that the project of now takes nothing, where it is an earlier one that refuses.
it("a_refusal_of_what_waits_for_an_earlier_project_is_not_told_as_one_of_the_project_of_now", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    mkdirSync(join(nested, ".git"));
    daemon.homes.set(SESSION, nested);
    daemon.isAway = false;
    await turn("two");
    await turn("three");
    expect(daemon.roots()).toEqual({ one: [outer], two: [nested], three: [nested] });
    expect(daemon.taken).toEqual([
        [nested, "two"],
        [nested, "three"],
    ]);
    expect(pi.notify.mock.calls.flat().join()).not.toContain("earlier for another folder");
});

// Rejects a later project's call behind one with no answer, where the daemon comes up between the two.
it("a_daemon_that_comes_up_within_a_hand_in_takes_the_earlier_project_first", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    mkdirSync(join(nested, ".git"));
    daemon.upFrom = daemon.sent.length + 2;
    await turn("two");
    await turn("three");
    expect(daemon.taken).toEqual([[outer, "one"]]);
    expect(pi.notify.mock.calls.flat().join()).toContain("earlier for another folder");
});

// Rejects the project of now as the last one wherever the session first came to it.
it("a_session_that_comes_back_to_its_first_project_hands_that_one_in_first", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    mkdirSync(join(nested, ".git"));
    await turn("two");
    pi.ctx.cwd = outer;
    await turn("three");
    daemon.isAway = false;
    await turn("four");
    await turn("five");
    expect(daemon.taken.map(([, id]) => id)).toEqual(["one", "three", "four", "five"]);
    expect(daemon.roots()).toEqual({
        one: [outer],
        two: [nested],
        three: [outer],
        four: [outer],
        five: [outer],
    });
});

// Rejects a root that is read off the place at which Pi writes a queued line.
it("two_lines_queued_during_a_run_keep_the_project_of_each_where_the_run_makes_a_repository_between_them", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    await turn("zero");
    await pi.emit("agent_start");
    const queue = async (id: string) => {
        await pi.emit("input", { text: `Statement ${id}.`, source: "interactive" });
        await Bun.sleep(3);
    };
    await queue("one");
    mkdirSync(join(nested, ".git"));
    await queue("two");
    for (const id of ["one", "two"]) {
        pi.branch.push(entry(id, "user", `Statement ${id}.`));
        await pi.emit("context", { type: "context", messages: [] });
    }
    await pi.emit("agent_end");
    await Bun.sleep(5);
    expect(daemon.roots()).toEqual({ zero: [outer], one: [outer], two: [nested] });
});

// Rejects a hand-in that looks up the projects of its messages behind its waits, on a branch that has lost them.
it.each([
    ["the session's start", 0],
    ["the first message", 1],
])("a_step_back_to_%s_while_hand_ins_wait_leaves_each_message_its_project", async (_to, kept) => {
    const { pi, outer, nested } = await openPiBelow();
    const checkpoints = heldCheckpoints(false);
    await type(pi, "one", false);
    await pi.emit("agent_end");
    await eventually(() => checkpoints.length === 1);
    mkdirSync(join(nested, ".git"));
    await type(pi, "two", false);
    await pi.emit("agent_end");
    pi.branch.splice(kept === 0 ? 0 : pi.branch.findIndex(({ id }) => id === "one") + 1);
    await type(pi, "three", false);
    await pi.emit("agent_end");
    for (let n = 0; n < 3; n += 1) {
        await eventually(() => checkpoints.length > n);
        checkpoints[n]?.end.resolve({ state: "accepted" });
    }
    await Bun.sleep(5);
    expect(checkpoints.map(({ root, ids }) => [root, ids])).toEqual([
        [outer, ["one"]],
        [nested, ["two"]],
        [nested, ["three"]],
    ]);
});

// Rejects a record of the branch's projects that a step back leaves as it was.
it("a_message_behind_a_step_back_in_the_tree_goes_by_no_project_that_the_branch_has_left", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    await turn("one");
    mkdirSync(join(nested, ".git"));
    await turn("two");
    pi.branch.splice(pi.branch.findIndex(({ id }) => id === "one") + 1);
    pi.ctx.cwd = outer;
    for (const id of ["three", "four", "five"]) await turn(id);
    expect(pi.branch.filter(({ type }) => type === "custom")).toHaveLength(1);
    const at = { one: [outer], two: [nested], three: [outer], four: [outer], five: [outer] };
    expect(daemon.roots()).toEqual(at);
});

// Rejects a hand-in that knows the project of now alone, where the session was let go of or has just been opened.
it("a_switch_and_a_resumed_session_hand_in_what_waits_for_every_project", async () => {
    for (const isResumed of [false, true]) {
        const { pi, outer, nested, turn } = await openPiBelow();
        const daemon = projectDaemon();
        daemon.isAway = true;
        await turn("one");
        mkdirSync(join(nested, ".git"));
        await turn("two");
        let last = pi;
        if (isResumed) {
            await pi.emit("session_shutdown", { reason: "quit" });
            last = { ...pi, ...(await pi.open(SESSION)) };
            last.ctx.cwd = nested;
            last.branch.splice(0, 1, ...pi.branch);
        } else await pi.emit("session_before_switch", { reason: "new" });
        daemon.sent.length = 0;
        daemon.isAway = false;
        await last.emit("session_shutdown", { reason: isResumed ? "quit" : "new" });
        expect([isResumed, daemon.sent]).toEqual([
            isResumed,
            [
                [outer, ["one"]],
                [nested, ["two"]],
            ],
        ]);
        await closeAll();
    }
});

// Rejects a root of one session that stands for another one.
it("two_sessions_of_two_folders_in_one_process_each_have_their_own_project", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    daemon.isAway = true;
    await turn("one");
    mkdirSync(join(nested, ".git"));
    const goOn = async (sessionId: string, cwd: string, stored: Entry[], id: string) => {
        const next = await pi.open(sessionId);
        next.ctx.cwd = cwd;
        next.branch.splice(0, 1, ...stored);
        await type(next as never, id);
        await next.emit("agent_end");
        await next.emit("session_shutdown", { reason: "resume" });
        return next.branch.splice(0);
    };
    await pi.emit("session_shutdown", { reason: "new" });
    const beside = await goOn("beside", nested, [], "two");
    daemon.isAway = false;
    await goOn(SESSION, outer, pi.branch.splice(0), "three");
    await goOn("beside", nested, beside, "four");
    const at = { one: [outer], two: [nested], three: [outer], four: [nested] };
    expect(daemon.roots()).toEqual(at);
    expect(daemon.taken.map(([, id]) => id)).toEqual(["one", "three", "two", "four"]);
});

// Rejects an entry with no project of its own that goes again to each project that the session comes to.
it("what_an_earlier_version_stored_goes_by_the_folder_that_the_session_goes_on_in_and_by_no_later_one", async () => {
    const { pi, outer, nested, turn } = await openPiBelow();
    const daemon = projectDaemon();
    pi.branch.push(entry("stored", "user", "Production uses port 4567."));
    await turn("one");
    mkdirSync(join(nested, ".git"));
    await turn("two");
    expect(daemon.roots()).toEqual({ stored: [outer], one: [outer], two: [nested] });
});

// Rejects a reading of the branch that an entry of another version's ends or changes.
it("a_version_that_does_not_know_an_entry_of_the_session_sends_what_it_sends_without_it", async () => {
    const all: unknown[] = [];
    for (const isThere of [false, true]) {
        const { pi, outer, turn } = await openPiBelow();
        const daemon = projectDaemon();
        await turn("one");
        if (isThere)
            pi.branch.push({
                type: "custom",
                id: "unknown",
                customType: "eidnara-of-a-later-version",
                data: { root: "/elsewhere" },
            } as never);
        pi.branch.push(entry("two", "user", "Statement two."));
        await pi.emit("agent_end");
        await Bun.sleep(5);
        all.push(daemon.sent.map(([root, ids]) => [root === outer, ids]));
        await closeAll();
    }
    expect(all[1]).toEqual(all[0]);
    expect(all[0]).toEqual([
        [true, ["one"]],
        [true, ["two"]],
    ]);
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
    await type(pi, "second");
    await eventually(() => checkpoints.length === 2);
    expect(checkpoints[1]?.ids).toEqual(["second"]);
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
