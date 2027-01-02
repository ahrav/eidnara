/** A turn's end beside a daemon that does not serve the session yet, and beside one that does. */
import { afterEach, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import { WaiterDetachedError } from "@eidnara/opencode/shared/host-lifecycle/policy";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { piTypedRecordData, TYPED_RECORD } from "@eidnara/opencode/shared/memory-capture";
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

it("the_word_that_a_deleted_session_is_back_hands_in_again_what_was_answered_with_nothing_stored", async () => {
    // Fails where the command leaves what this process has offered, or offers it ahead of the daemon's yes.
    const pi = await openPi();
    const transport = moduleTransport.HostModuleTransport.prototype;
    const route = spyOn(transport, "hasSessionRoute").mockReturnValue(true);
    const sent: unknown[] = [];
    const call = spyOn(transport, "call").mockImplementation(async ({ method, body }) => {
        if (method === "memory.capture.return") {
            sent.push(body);
            return { state: "returned", session_id: SESSION };
        }
        if (method !== "memory.capture") return { state: "ready" };
        sent.push((body as { messages: { id: string }[] }).messages.map(({ id }) => id));
        return { state: "accepted", jobs: [] };
    });
    undo.push(() => {
        call.mockRestore();
        route.mockRestore();
    });
    for (let turn = 0; turn < 2; turn += 1) await pi.emit("agent_end");
    expect(sent).toEqual([["first"]]);
    await pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    const word = { method: "memory.capture.return", session_id: SESSION };
    expect(sent).toEqual([["first"], word, ["first"]]);
    await pi.emit("agent_end");
    expect(sent).toHaveLength(3);
});

/** The transport with a daemon that answers each checkpoint and each word that a session is back from `answers`, in order.
 * Gives the ids of each checkpoint and `word` for each word, and `onOffer` its messages. */
function answering(answers: unknown[], onOffer?: (messages: { text: string }[]) => void) {
    const sent: (string[] | "word")[] = [];
    const transport = moduleTransport.HostModuleTransport.prototype;
    const route = spyOn(transport, "hasSessionRoute").mockReturnValue(true);
    const call = spyOn(transport, "call").mockImplementation(async ({ method, body }) => {
        const isWord = method === "memory.capture.return";
        if (!isWord && method !== "memory.capture") return { state: "ready" };
        const { messages } = body as { messages: { id: string; text: string }[] };
        if (!isWord) onOffer?.(messages);
        sent.push(isWord ? "word" : messages.map(({ id }) => id));
        const answer = await answers.shift();
        if (answer instanceof Error) throw answer;
        return answer ?? { state: "accepted", jobs: [] };
    });
    undo.push(() => {
        call.mockRestore();
        route.mockRestore();
    });
    return sent;
}

const HOURS_MS = 60 * 60 * 1000;

it("the_word_offers_the_whole_branch_also_past_an_old_entry_and_goes_on_to_at_the_next_turn", async () => {
    // The entries of a branch need not stand in the order of their times. Fails for a read that ends at the first entry of
    // before the last 48 hours, for one that offers that entry, and where a hand-in that failed leaves the next turn to a
    // read of that kind. What the agent said recently goes with the word and waits for no request.
    const pi = await openPi();
    const at = (id: string, role: string, hours: number) => {
        const made = entry(id, role, `${id} has port 4567.`);
        const time = Date.now() - hours * HOURS_MS;
        Object.assign(made, { timestamp: new Date(time).toISOString() });
        Object.assign(made.message, { timestamp: time, stopReason: "stop" });
        return made;
    };
    pi.branch.push(at("old", "user", 72), at("said", "assistant", 1), at("last", "user", 1));
    const returned = { state: "returned", session_id: SESSION };
    const sent = answering([undefined, returned, { state: "disabled" }]);
    const takeBack = () => pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    await pi.emit("agent_end");
    expect(sent.splice(0)).toEqual([["said", "last"]]);
    await takeBack();
    const whole = ["first", "said", "last"];
    expect(sent.splice(0)).toEqual(["word", whole]);
    for (let turn = 0; turn < 2; turn += 1) await pi.emit("agent_end");
    expect(sent).toEqual([whole]);
});

it("the_word_offers_no_text_that_the_user_did_not_type_where_the_record_of_it_is_old", async () => {
    // A clock that was set back dates the record of what was typed below its message. Fails for a read that leaves out each
    // entry of before the last 48 hours, records too: the stored bodies are then offered as the user's own words.
    const pi = await openPi();
    const old = new Date(Date.now() - 72 * HOURS_MS).toISOString();
    const record = (id: string, text: string | null) => ({
        id: `record-${id}`,
        type: "custom",
        customType: TYPED_RECORD,
        timestamp: old,
        data: piTypedRecordData(id, text),
    });
    pi.branch.push(
        entry("expanded", "user", "The whole body of a template."),
        record("expanded", "Ship on Tuesdays.") as never,
        entry("sent-by-a-tool", "user", "Not typed."),
        record("sent-by-a-tool", null) as never,
    );
    const texts: string[][] = [];
    answering([{ state: "returned", session_id: SESSION }], (messages) =>
        texts.push(messages.map(({ text }) => text)),
    );
    await pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    expect(texts).toEqual([["Production uses port 4567.", "Ship on Tuesdays."]]);
});

it("the_early_offer_behind_the_word_holds_the_backlog_also_where_the_last_entry_read_is_old", async () => {
    // A clock that was set back dates the last entry that the pairing read below the 48 hours. Fails for an offer that looks
    // for that entry in a read that leaves it out, and then hands in the new line alone.
    const pi = await openPi();
    const old = entry("old", "user", "An old rule.");
    const time = Date.now() - 72 * HOURS_MS;
    Object.assign(old, { timestamp: new Date(time).toISOString() });
    Object.assign(old.message, { timestamp: time });
    pi.branch.push(old);
    const sent = answering([{ state: "returned", session_id: SESSION }, { state: "disabled" }]);
    await pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    await pi.emit("input", { text: "Ship on Tuesdays.", source: "interactive" });
    pi.branch.push(entry("typed", "user", "Ship on Tuesdays."));
    await pi.emit("context", { messages: [] });
    await eventually(() => sent.length === 3);
    expect(sent).toEqual(["word", ["first"], ["first", "typed"]]);
});

it("a_checkpoint_in_another_folder_ends_no_read_of_the_folder_of_the_word", async () => {
    // The hand-in behind the word failed, and the session goes on in another folder ahead of the next one. Fails for a
    // mark of the session alone, and for a read that begins behind what the other folder was handed.
    const pi = await openPi();
    const returned = { state: "returned", session_id: SESSION };
    const sent = answering([returned, { state: "disabled" }]);
    await pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    const home = pi.ctx.cwd;
    const other = join(home, "other");
    mkdirSync(join(other, ".git"), { recursive: true });
    for (const cwd of [other, home, home]) {
        pi.ctx.cwd = cwd;
        await pi.emit("agent_end");
    }
    expect(sent).toEqual(["word", ["first"], ["first"], ["first"]]);
});

it("a_checkpoint_that_was_under_way_at_the_word_ends_no_read_behind_it", async () => {
    // Fails where its late answer stores how far the branch was read, or what was offered.
    const pi = await openPi();
    const late = Promise.withResolvers<unknown>();
    const returned = { state: "returned", session_id: SESSION };
    const sent = answering([late.promise, returned, { state: "disabled" }]);
    const turn = pi.emit("agent_end");
    await eventually(() => sent.length === 1);
    await pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    late.resolve({ state: "accepted", jobs: [] });
    await turn;
    await pi.emit("agent_end");
    expect(sent).toEqual([["first"], "word", ["first"], ["first"]]);
});

it("a_second_line_offers_the_session_again_where_the_answer_to_the_first_was_lost", async () => {
    const pi = await openPi();
    const sent = answering([
        undefined,
        new Error("the connection ended"),
        { state: "not_deleted" },
    ]);
    await pi.emit("agent_end");
    for (let line = 0; line < 2; line += 1)
        await pi.commandHandlers.get("eidnara-memory-mark")?.("returned", pi.ctx);
    expect(sent).toEqual([["first"], "word", "word", ["first"]]);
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
