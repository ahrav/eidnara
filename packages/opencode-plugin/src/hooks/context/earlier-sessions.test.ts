/** What was typed in OpenCode while no daemon served, offered as the project's next session opens. */
import { afterEach, beforeEach, expect, it, mock } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    utimesSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getEidnaraStorageDir } from "../../shared/data-path";
import { pluginFoldAuthority } from "../../shared/fold-authority-status";
import type { CaptureMessage } from "../../shared/memory-capture";
import { ALICE } from "../../testing/named-person";
import { __nameWaitForTest, createEidnaraHook, type EidnaraDeps } from "./hook";
import { configurePrincipal } from "./module-transport";
import type { RustModeModuleClient } from "./transform-session-client";

type Json = Record<string, unknown>;
type Part = Json & { metadata?: Json };
interface Stored {
    info: Json & { id: string; directory: string; time: { created: number; updated: number } };
    messages: { info: Json; parts: Part[] }[];
}

const MARK = "eidnara-capture";
const HOUR_MS = 60 * 60 * 1000;
const NAMES = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "OPENAI_API_KEY"];
const saved = NAMES.map((name) => [name, process.env[name]] as const);
const nameWait = { ...__nameWaitForTest };
const isMark = {
    salt: expect.stringMatching(/^[0-9a-f]{64}$/),
    digest: expect.stringMatching(/^[0-9a-f]{64}$/),
};

let root: string;
let project: string;
/** OpenCode's own store, which outlives each process. */
let store: Map<string, Stored>;
let ids: number;

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-earlier-")));
    project = join(root, "project");
    mkdirSync(project);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    process.env.OPENAI_API_KEY = "one person";
    store = new Map();
    ids = 0;
    __nameWaitForTest.stepMs = 1;
});

afterEach(() => {
    Object.assign(__nameWaitForTest, nameWait);
    configurePrincipal(undefined);
    for (const [name, value] of saved) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

/** A session that OpenCode's store holds, last changed `agoMs` ago. */
function session(id: string, { directory = project, agoMs = 0, ...more }: Json = {}): Stored {
    const at = Date.now() - Number(agoMs);
    const time = { created: at - 1_000, updated: at };
    const info = {
        id,
        projectID: "project",
        directory: String(directory),
        title: id,
        time,
        ...more,
    };
    const stored = { info, messages: [] };
    store.set(id, stored);
    return stored;
}

const starting = () =>
    Object.assign(new Error("managed daemon demand failed: lifecycle_busy"), {
        code: "lifecycle_busy",
    });

/** One process of OpenCode with the plugin in `directory`, and what `daemon.answer` has the daemon say to an offer. */
function openCode({
    config = {},
    directory = project,
}: {
    config?: Json;
    directory?: string;
} = {}) {
    const daemon = { answer: (): unknown => ({ state: "accepted" }) };
    const offers: { session: string; messages: CaptureMessage[] }[] = [];
    const drained: string[] = [];
    const closed: string[] = [];
    const list = mock(async (_given: unknown) => ({
        data: [...store.values()].map((s) => s.info),
    }));
    const get = mock(async ({ path }: { path: { id: string } }) => ({
        data: store.get(path.id)?.info,
    }));
    const client = {
        session: {
            get,
            list,
            messages: async ({ path }: { path: { id: string } }) => ({
                data: structuredClone(store.get(path.id)?.messages ?? []),
            }),
        },
        command: { list: async () => ({ data: [] }) },
        app: { agents: async () => ({ data: [] }) },
        tui: { showToast: async () => undefined },
    } as unknown as EidnaraDeps["client"];
    const moduleClient: RustModeModuleClient = {
        call: async ({ sessionId, method, body }) => {
            if (method !== "memory.capture") {
                drained.push(sessionId);
                return { state: "ready" };
            }
            const { messages } = body as { messages: CaptureMessage[] };
            offers.push({ session: sessionId, messages });
            const said = daemon.answer();
            if (said instanceof Error) throw said;
            return said;
        },
        deleteSession: async () => {
            throw starting();
        },
        closeSession: (id) => void closed.push(id),
        hasSessionRoute: () => false,
    };
    const whole = { protected_tags: 3, history_summarizer: { model: "openai/any" }, ...config };
    const admission = { status: "admitted" } as const;
    const loaded = { config: whole as EidnaraDeps["config"], admission };
    const hook = createEidnaraHook({
        client,
        directory,
        ...loaded,
        foldAuthority: pluginFoldAuthority(directory, loaded, () => undefined),
        rustModeModuleClient: moduleClient,
        processArgv: ["bun", "/$bunfs/root/src/cli/tui/worker.js"],
    } as EidnaraDeps);
    if (!hook) throw new Error("the hook was not made");
    return {
        hook,
        daemon,
        offers,
        drained,
        closed,
        list,
        get,
        event: (type: string, properties: Json) => hook.event({ event: { type, properties } }),
        /** The user types `text`: OpenCode stores the message as the hook has left it. */
        async type(id: string, text: string, more: Part[] = []) {
            const stored = store.get(id) as Stored;
            const created = Date.now();
            const info = { id: `msg-${++ids}`, role: "user", sessionID: id, time: { created } };
            const parts: Part[] = [{ id: `prt-${ids}`, type: "text", text }, ...more];
            await hook["chat.message"]({ sessionID: id }, { message: info, parts });
            stored.messages.push(structuredClone({ info, parts }));
            stored.info.time.updated = created;
            return parts;
        },
        /** A session is opened, and the daemon then answers a route of the plugin. */
        async open(id: string) {
            hook.drainForOpening(id);
            await hook.checkpointWaitingSessions();
            await hook.memoryCaptureDrain.settle();
        },
    };
}

/** Types `text` in a session of an earlier process that no daemon served. */
async function typedEarlier(id: string, text = "Always run clippy.", more: Json = {}) {
    const stored = session(id, more);
    const { updated } = stored.info.time;
    const { hook, daemon, type } = openCode({ directory: stored.info.directory });
    daemon.answer = starting;
    await type(id, text);
    await hook.closeMemoryCapture();
    stored.info.time.updated = updated;
    return stored;
}

const said = (offers: ReturnType<typeof openCode>["offers"]) =>
    offers.map(({ session: id, messages }) => [id, messages.map(({ text }) => text)]);

it("a_typed_message_is_marked_while_capture_is_on", async () => {
    session("ses-own");
    const attached = { type: "text", text: "a file's text", synthetic: true };
    const parts = await openCode().type("ses-own", "Always run clippy.", [{ ...attached }]);
    expect(parts[0]?.metadata).toEqual({ [MARK]: isMark });
    expect(JSON.stringify(parts[0]?.metadata)).not.toMatch(/clippy|one person/);
    // OpenCode's own part is none of the user's words.
    expect(parts[1]).toEqual(attached);
});

it.each([
    ["capture off", { memory: { auto_capture: false } }, {}],
    ["a subagent's session", {}, { parentID: "ses-parent" }],
])("a_typed_message_is_marked_while_capture_is_on: none with %s", async (_, config, more) => {
    session("ses-none", more);
    const [part] = await openCode({ config }).type("ses-none", "Always run clippy.");
    expect(part?.metadata).toBeUndefined();
});

it("a_typed_message_is_marked_while_capture_is_on: none in a deleted session", async () => {
    const stored = session("ses-deleted");
    const opened = openCode();
    await opened.event("session.deleted", { info: stored.info });
    const [part] = await opened.type("ses-deleted", "Always run clippy.");
    expect(part?.metadata).toBeUndefined();
});

it("a_typed_message_is_marked_while_capture_is_on: none for a subagent that is named behind its prompt", async () => {
    const stored = session("ses-late", { parentID: "ses-parent" });
    const opened = openCode();
    // OpenCode's answer to the read of the session stays away, and an event names the parent later.
    opened.get.mockImplementation(() => new Promise(() => {}));
    const [part] = await opened.type("ses-late", "Always run clippy.");
    expect(part?.metadata).toBeUndefined();
    await opened.event("session.updated", { sessionID: "ses-late", info: stored.info });
    await Bun.sleep(5);
    expect(opened.offers).toEqual([]);
});

it("the_opening_offers_earlier_sessions_marked_messages", async () => {
    await typedEarlier("ses-1", "Always run clippy.", { agoMs: 2_000 });
    await typedEarlier("ses-2", "Indent with tabs.", { agoMs: 1_000 });
    session("ses-next");
    const next = openCode();
    expect(next.offers).toEqual([]);
    await next.open("ses-next");
    expect(said(next.offers)).toEqual([
        ["ses-2", ["Indent with tabs."]],
        ["ses-1", ["Always run clippy."]],
    ]);
    const [message] = store.get("ses-1")?.messages ?? [];
    expect(next.offers[1]?.messages.map(({ id }) => id)).toEqual([message?.info.id as string]);
    // Their routes are given back, and what they left is read for the session that is open.
    expect(next.closed).toEqual(["ses-2", "ses-1"]);
    expect(new Set(next.drained)).toEqual(new Set(["ses-next"]));
    // A later opening in the same process finds nothing new in them, and reads what another one has typed since.
    session("ses-later");
    await next.open("ses-later");
    expect(next.offers).toHaveLength(2);
    await typedEarlier("ses-3", "Keep each commit to one topic.");
    session("ses-last");
    await next.open("ses-last");
    expect(said(next.offers.slice(2))).toEqual([["ses-3", ["Keep each commit to one topic."]]]);
});

it("the_opening_offers_earlier_sessions_marked_messages: and nothing else of the transcript", async () => {
    const { messages, info } = await typedEarlier("ses-1");
    const time = { created: Date.now(), completed: Date.now() };
    const own = { sessionID: "ses-1", time };
    const question = {
        id: "prt-asked",
        type: "tool",
        tool: "question",
        sessionID: "ses-1",
        messageID: "msg-answer",
        callID: "call",
        state: {
            status: "completed",
            input: { questions: [{ question: "Which port?", options: [{ label: "80" }] }] },
            metadata: { answers: [["Port 4567, always."]] },
            output: `User has answered your questions: "Which port?"="Port 4567, always.". You can now continue with the user's answers in mind.`,
            time: { end: Date.now() },
        },
    };
    const comment = { opencodeComment: { comment: "Never do that here." } };
    messages[0]?.parts.push({
        id: "prt-comment",
        type: "text",
        text: "",
        synthetic: true,
        metadata: comment,
    });
    messages.push(
        {
            info: { ...own, id: "msg-answer", role: "assistant" },
            parts: [{ type: "text", text: "Done." }, question],
        },
        // Typed ahead of the release that marks.
        {
            info: { ...own, id: "msg-unmarked", role: "user" },
            parts: [{ type: "text", text: "Write short commits." }],
        },
    );
    session("ses-next");
    const next = openCode();
    await next.open("ses-next");
    expect(said(next.offers)).toEqual([["ses-1", ["Always run clippy."]]]);
    // The control: the session's own checkpoint offers each of them.
    const again = openCode();
    await again.event("session.idle", { sessionID: info.id });
    expect(again.offers.flatMap(({ messages: sent }) => sent.map(({ text }) => text))).toEqual([
        "Always run clippy.",
        "Never do that here.",
        "Done.",
        "Port 4567, always.",
        "Write short commits.",
    ]);
});

/** Each makes a session that an opening passes over, newer than the one that it offers. */
const passedOver: [string, () => Promise<unknown>][] = [
    [
        "a subagent's",
        async () => {
            const stored = await typedEarlier("ses-not");
            stored.info.parentID = "ses-good";
        },
    ],
    [
        "one of another directory, which OpenCode lists alike",
        async () => {
            const directory = join(root, "other");
            mkdirSync(directory);
            await typedEarlier("ses-not", undefined, { directory });
        },
    ],
    [
        "one that was marked under other credentials",
        async () => {
            process.env.OPENAI_API_KEY = "another person";
            await typedEarlier("ses-not");
            process.env.OPENAI_API_KEY = "one person";
        },
    ],
    [
        "one of somebody with another name",
        async () => {
            configurePrincipal(ALICE);
            await typedEarlier("ses-not");
            configurePrincipal(undefined);
        },
    ],
    [
        "one that was last changed 48 hours ago",
        () => typedEarlier("ses-not", undefined, { agoMs: 48 * HOUR_MS + 60_000 }),
    ],
    [
        "one with nothing but the copies that a fork took along",
        async () => {
            const parent = await typedEarlier("ses-parent");
            await Bun.sleep(2);
            const fork = session("ses-not");
            fork.info.time.created = Date.now();
            fork.messages.push(...parent.messages);
            store.delete("ses-parent");
        },
    ],
    [
        "one whose deletion the daemon has not confirmed",
        async () => {
            const stored = await typedEarlier("ses-not");
            const { hook, event } = openCode();
            await event("session.deleted", { info: stored.info });
            await hook.closeMemoryCapture();
        },
    ],
];

it.each(
    passedOver,
)("the_opening_offers_earlier_sessions_marked_messages: but passes over %s", async (_, make) => {
    await typedEarlier("ses-good", "Indent with tabs.", { agoMs: HOUR_MS });
    await make();
    expect(store.has("ses-not")).toBe(true);
    session("ses-next");
    const next = openCode();
    await next.open("ses-next");
    expect(said(next.offers)).toEqual([["ses-good", ["Indent with tabs."]]]);
});

it("the_opening_offers_earlier_sessions_marked_messages: but passes over one kept under no name, once somebody is named", async () => {
    await typedEarlier("ses-nobodys");
    configurePrincipal(ALICE);
    await typedEarlier("ses-hers", "Indent with tabs.", { agoMs: HOUR_MS });
    session("ses-next");
    const next = openCode();
    await next.open("ses-next");
    expect(said(next.offers)).toEqual([["ses-hers", ["Indent with tabs."]]]);
});

it("the_opening_offers_earlier_sessions_marked_messages: of the eight newest beside the open one", async () => {
    for (let n = 0; n < 10; n += 1)
        await typedEarlier(`ses-${n}`, `Rule ${n}.`, { agoMs: n * 60_000 });
    const next = openCode();
    // The newest is the one that is open, and its own checkpoint offers what was typed in it.
    await next.open("ses-0");
    expect(said(next.offers)).toEqual(
        [1, 2, 3, 4, 5, 6, 7, 8].map((n) => [`ses-${n}`, [`Rule ${n}.`]]),
    );
});

it("the_opening_offers_earlier_sessions_marked_messages: but passes over one whose last checkpoint was answered disabled", async () => {
    const idle = (id: string) => ["session.idle", { sessionID: id }] as const;
    await typedEarlier("ses-off");
    const first = openCode();
    first.daemon.answer = () => ({ state: "disabled" });
    await first.event(...idle("ses-off"));
    await first.hook.closeMemoryCapture();
    const notes = join(getEidnaraStorageDir(), "capture-disabled");
    const [note] = readdirSync(notes);
    expect(readFileSync(join(notes, note as string), "utf8")).toBe('{"sessionId":"ses-off"}');

    session("ses-next");
    const next = openCode();
    await next.open("ses-next");
    expect(next.offers).toEqual([]);
    // Its own checkpoint is accepted, so nothing stands against it from then on.
    await openCode().event(...idle("ses-off"));
    expect(readdirSync(notes)).toEqual([]);
    const later = openCode();
    await later.open("ses-next");
    expect(said(later.offers)).toEqual([["ses-off", ["Always run clippy."]]]);
});

it("forgets that capture was off for a session with the session, and behind 48 hours", async () => {
    const off = openCode();
    off.daemon.answer = () => ({ state: "disabled" });
    for (const id of ["ses-deleted", "ses-old"]) {
        session(id);
        await off.type(id, "Always run clippy.");
    }
    const notes = join(getEidnaraStorageDir(), "capture-disabled");
    await off.hook.closeMemoryCapture();
    expect(readdirSync(notes)).toHaveLength(2);
    await openCode().event("session.deleted", { info: store.get("ses-deleted")?.info as Json });
    const [old, ...others] = readdirSync(notes);
    expect(others).toEqual([]);
    const at = new Date(Date.now() - 48 * HOUR_MS - 60_000);
    utimesSync(join(notes, old as string), at, at);
    session("ses-next");
    await openCode().open("ses-next");
    expect(readdirSync(notes)).toEqual([]);
});

it("the_opening_offers_earlier_sessions_marked_messages: once a late daemon answers, and still nothing unmarked", async () => {
    const stored = await typedEarlier("ses-1");
    const info = { id: "msg-unmarked", role: "user", sessionID: "ses-1", time: stored.info.time };
    stored.messages.push({ info, parts: [{ type: "text", text: "Write short commits." }] });
    await typedEarlier("ses-2", "Indent with tabs.", { agoMs: HOUR_MS });
    session("ses-next");
    const next = openCode();
    next.daemon.answer = starting;
    await next.open("ses-next");
    // What stands against the first offer stands against the others.
    expect(said(next.offers)).toEqual([["ses-1", ["Always run clippy."]]]);
    next.daemon.answer = () => ({ state: "accepted" });
    await next.hook.checkpointWaitingSessions();
    expect(said(next.offers.slice(1))).toEqual([
        ["ses-1", ["Always run clippy."]],
        ["ses-2", ["Indent with tabs."]],
    ]);
    // Each has its answer, so a later route brings no further offer.
    await next.hook.checkpointWaitingSessions();
    expect(next.offers).toHaveLength(3);
    expect(next.list).toHaveBeenCalledTimes(2);
});

it("leaves a session to its own checkpoints that this process has gone on with", async () => {
    await typedEarlier("ses-1");
    const next = openCode();
    await next.event("session.idle", { sessionID: "ses-1" });
    expect(next.offers).toHaveLength(1);
    session("ses-next");
    await next.open("ses-next");
    expect(next.offers).toHaveLength(1);
    expect(next.closed).toEqual([]);
});
