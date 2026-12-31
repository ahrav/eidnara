/** What was typed in OpenCode while no daemon served, offered as the project's next session opens. */
import { afterEach, beforeEach, expect, it, mock } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    utimesSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "../../features/context/project-identity";
import { getEidnaraStorageDir } from "../../shared/data-path";
import { pluginFoldAuthority } from "../../shared/fold-authority-status";
import { _resetProcessAwsSourceForTesting } from "../../shared/host-client/aws-source";
import type { CaptureMessage } from "../../shared/memory-capture";
import {
    _resetAddressesForTesting,
    type AddressSource,
    watchAddresses,
} from "../../shared/provider-address";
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
const NAMES = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "OPENAI_API_KEY", "AWS_PROFILE", "AWS_REGION"];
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
/** Where OpenCode says that it sends its calls. */
let addresses: AddressSource;

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-earlier-")));
    project = join(root, "project");
    mkdirSync(project);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    process.env.OPENAI_API_KEY = "one person";
    store = new Map();
    ids = 0;
    addresses = { current: () => ({}) };
    _resetAddressesForTesting();
    watchAddresses(root, { ...addresses, current: () => addresses.current() });
    __nameWaitForTest.stepMs = 1;
});

afterEach(() => {
    Object.assign(__nameWaitForTest, nameWait);
    configurePrincipal(undefined);
    _resetAddressesForTesting();
    for (const [name, value] of saved) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    _resetProcessAwsSourceForTesting();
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

/** What a process that starts now selects of AWS. */
function awsProfile(name: string | undefined, region = "us-east-1") {
    if (name === undefined) delete process.env.AWS_PROFILE;
    else Object.assign(process.env, { AWS_PROFILE: name, AWS_REGION: region });
    _resetProcessAwsSourceForTesting();
}

/** One process of OpenCode with the plugin in `directory`, and what `daemon.answer` has the daemon say to an offer. */
function openCode({
    config = {},
    directory = project,
    commands = async () => ({ data: [] }),
    deleteSession = async () => {
        throw starting();
    },
    ...more
}: {
    config?: Json;
    directory?: string;
    commands?: () => Promise<{ data: { name: string }[] }>;
    deleteSession?: () => Promise<never>;
    addresses?: AddressSource;
    processArgv?: string[];
} = {}) {
    const daemon = { answer: (): unknown => ({ state: "accepted" }) };
    const offers: { session: string; messages: CaptureMessage[] }[] = [];
    const roots: string[] = [];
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
        command: { list: commands },
        app: { agents: async () => ({ data: [] }) },
        tui: { showToast: async () => undefined },
    } as unknown as EidnaraDeps["client"];
    const moduleClient: RustModeModuleClient = {
        call: async ({ sessionId, projectRoot, method, body }) => {
            if (method !== "memory.capture") {
                drained.push(sessionId);
                return { state: "ready" };
            }
            const { messages } = body as { messages: CaptureMessage[] };
            offers.push({ session: sessionId, messages });
            roots.push(projectRoot);
            const said = daemon.answer();
            if (said instanceof Error) throw said;
            return said;
        },
        deleteSession,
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
        ...more,
    } as EidnaraDeps);
    if (!hook) throw new Error("the hook was not made");
    return {
        hook,
        daemon,
        offers,
        roots,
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

it("a_typed_message_is_marked_while_capture_is_on: ahead of OpenCode's first word on where it sends its calls", async () => {
    session("ses-first");
    let said: Record<string, string> | undefined;
    const known = Bun.sleep(20).then(() => {
        said = {};
    });
    const opened = openCode({ addresses: { current: () => said, known } });
    const [part] = await opened.type("ses-first", "Always run clippy.");
    expect(part?.metadata).toEqual({ [MARK]: isMark });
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
    // Their routes are given back, and the queue is asked for the opening alone.
    expect(next.closed).toEqual(["ses-2", "ses-1"]);
    expect(next.drained).toEqual(["ses-next"]);
    const query = { directory: project, roots: true, start: expect.any(Number) };
    expect(next.list.mock.calls).toEqual([[{ query }]]);
    // A later opening in the same process leaves them alone, but for one that another process has gone on with.
    session("ses-later");
    await next.open("ses-later");
    expect(next.closed).toHaveLength(2);
    const other = openCode();
    other.daemon.answer = starting;
    await other.type("ses-1", "Keep each commit to one topic.");
    session("ses-last");
    await next.open("ses-last");
    expect(said(next.offers.slice(2))).toEqual([["ses-1", ["Keep each commit to one topic."]]]);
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
    // The control: the session's own checkpoint offers the rest, also behind that offer.
    await next.event("session.idle", { sessionID: info.id });
    expect(
        next.offers.slice(1).flatMap(({ messages: sent }) => sent.map(({ text }) => text)),
    ).toEqual(["Never do that here.", "Done.", "Port 4567, always.", "Write short commits."]);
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
        "one that was marked under another AWS profile",
        async () => {
            awsProfile("work");
            await typedEarlier("ses-not");
            awsProfile(undefined);
        },
    ],
    [
        "one that was typed behind a gateway",
        async () => {
            addresses = { current: () => ({ openai: "https://gateway.example/v1" }) };
            await typedEarlier("ses-not");
            addresses = { current: () => ({}) };
        },
    ],
    [
        "one that was typed behind a gateway in the instance of another folder",
        async () => {
            const behind = { current: () => ({ openai: "https://gateway.example/v1" }) };
            session("ses-not");
            const other = openCode({ directory: root, addresses: behind });
            other.daemon.answer = starting;
            await other.type("ses-not", "Always run clippy.");
            await other.hook.closeMemoryCapture();
        },
    ],
    [
        "one that came from another project",
        async () => {
            const directory = join(root, "colleague");
            mkdirSync(directory);
            const stored = await typedEarlier("ses-not", undefined, { directory });
            stored.info.directory = project;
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
        "one that was gone on with, but typed in 48 hours ago",
        async () => {
            const stored = await typedEarlier("ses-not");
            stored.info.time.created -= 72 * HOUR_MS;
            const [message] = stored.messages;
            Object.assign(message?.info ?? {}, { time: { created: Date.now() - 49 * HOUR_MS } });
        },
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

it("the_opening_offers_earlier_sessions_marked_messages: behind the same gateway alone, and under the same key there", async () => {
    const behind = (host: string): AddressSource => ({
        current: () => ({ openai: `https://${host}.example/v1` }),
    });
    addresses = behind("one");
    await typedEarlier("ses-1");
    session("ses-next");
    const offered = async (at: AddressSource) => {
        const next = openCode({ addresses: at });
        await next.open("ses-next");
        return said(next.offers) as unknown[];
    };
    expect(await offered(behind("another"))).toEqual([]);
    process.env.OPENAI_API_KEY = "another person";
    expect(await offered(behind("one"))).toEqual([]);
    process.env.OPENAI_API_KEY = "one person";
    // The order in which OpenCode lists its providers says nothing either.
    const [openai, anthropic] = ["https://one.example/v1", "https://two.example"];
    addresses = { current: () => ({ openai, anthropic }) };
    await typedEarlier("ses-2", "Indent with tabs.");
    expect(await offered({ current: () => ({ anthropic, openai }) })).toEqual([
        ["ses-2", ["Indent with tabs."]],
    ]);
    // An instance of a folder below with an address of its own says nothing of this one.
    watchAddresses(join(project, "sub"), behind("another"));
    expect(await offered(behind("one"))).toEqual([["ses-1", ["Always run clippy."]]]);
});

it("marks nothing while the credentials cannot be read", async () => {
    awsProfile("work", "");
    session("ses-none");
    const [part] = await openCode().type("ses-none", "Always run clippy.");
    expect(part?.metadata).toBeUndefined();
});

it("offers nothing in opencode run", async () => {
    await typedEarlier("ses-1");
    session("ses-next");
    const next = openCode({ processArgv: ["bun", "opencode", "run", "Say ok."] });
    await next.open("ses-next");
    expect(next.offers).toEqual([]);
});

it("keeps a session to its project where the read of it failed at the offer", async () => {
    await typedEarlier("ses-1");
    session("ses-next");
    const next = openCode({ directory: root });
    let fails = 1;
    next.get.mockImplementation(async ({ path }) => {
        if (path.id === "ses-1" && fails-- > 0) throw new Error("busy");
        return { data: store.get(path.id)?.info };
    });
    await next.open("ses-next");
    await next.event("session.idle", { sessionID: "ses-1" });
    expect(next.roots.length).toBeGreaterThan(0);
    expect(new Set(next.roots)).toEqual(new Set([project]));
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
    // Newer ones of a subagent and of another directory take no place of theirs, and a link names the same project.
    for (let n = 0; n < 8; n += 1) session(`ses-child-${n}`, { parentID: "ses-0" });
    for (let n = 0; n < 8; n += 1) session(`ses-other-${n}`, { directory: root });
    symlinkSync(project, join(root, "link"));
    Object.assign(store.get("ses-5")?.info ?? {}, { directory: join(root, "link") });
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
    await typedEarlier("ses-on", "Indent with tabs.", { agoMs: HOUR_MS });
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
    expect(said(next.offers)).toEqual([["ses-on", ["Indent with tabs."]]]);
    // Its own checkpoint is accepted, so nothing stands against it from then on.
    await openCode().event(...idle("ses-off"));
    expect(readdirSync(notes)).toEqual([]);
    const later = openCode();
    await later.open("ses-next");
    expect(said(later.offers)[0]).toEqual(["ses-off", ["Always run clippy."]]);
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

it("reads an earlier session again at the next opening whose offer was answered disabled", async () => {
    await typedEarlier("ses-1");
    session("ses-next");
    const next = openCode();
    next.daemon.answer = () => ({ state: "disabled" });
    await next.open("ses-next");
    expect(next.offers).toHaveLength(1);
    // The answer is of the time of the offer, and says nothing of the time at which the message was typed.
    const later = openCode();
    await later.open("ses-next");
    expect(said(later.offers)).toEqual([["ses-1", ["Always run clippy."]]]);
});

it("offers nothing, and forgets no opening, until OpenCode has said where it sends its calls", async () => {
    await typedEarlier("ses-1");
    session("ses-next");
    addresses = { current: () => undefined };
    // With no model that reads it an opening asks the queue nothing, and what waits is handed in all the same.
    const next = openCode({ config: { history_summarizer: {} } });
    const [part] = await next.type("ses-next", "Indent with tabs.");
    expect(part?.metadata).toBeUndefined();
    await next.open("ses-next");
    expect(next.offers.map(({ session: id }) => id)).toEqual(["ses-next"]);
    addresses = { current: () => ({}) };
    await next.hook.checkpointWaitingSessions();
    expect(said(next.offers.slice(1))).toEqual([["ses-1", ["Always run clippy."]]]);
});

it.each([
    ["a full queue", { state: "queue_full", accepted: [] }],
    ["a store that could not write", { state: "store_failed", accepted: [] }],
])("offers again behind the open session's accepted checkpoint what met %s", async (_, answer) => {
    await typedEarlier("ses-1");
    session("ses-next");
    const next = openCode();
    next.daemon.answer = () => answer;
    await next.open("ses-next");
    expect(next.offers).toHaveLength(1);
    next.daemon.answer = () => ({ state: "accepted" });
    await next.type("ses-next", "Indent with tabs.");
    await next.event("session.idle", { sessionID: "ses-next" });
    await Bun.sleep(5);
    expect(said(next.offers.slice(1))).toEqual([
        ["ses-next", ["Indent with tabs."]],
        ["ses-1", ["Always run clippy."]],
    ]);
});

it("serves the opening of another project that comes while an earlier one is served", async () => {
    const directory = join(root, "other");
    mkdirSync(directory);
    await typedEarlier("ses-1");
    await typedEarlier("ses-2", "Indent with tabs.", { directory });
    session("ses-next");
    session("ses-there", { directory });
    const next = openCode();
    const answer = Promise.withResolvers<unknown>();
    next.daemon.answer = () => answer.promise;
    const first = next.open("ses-next");
    while (next.offers.length === 0) await Bun.sleep(1);
    await next.open("ses-there");
    answer.resolve({ state: "accepted" });
    await first;
    await Bun.sleep(5);
    expect(said(next.offers)).toEqual([
        ["ses-1", ["Always run clippy."]],
        ["ses-2", ["Indent with tabs."]],
    ]);
    // One look for each: the second opening began none beside the first.
    expect(next.list).toHaveBeenCalledTimes(2);
});

it("goes on to the next session behind one that is refused or cannot be read, and tries that again at a later opening", async () => {
    await typedEarlier("ses-1");
    await typedEarlier("ses-2", "Indent with tabs.", { agoMs: HOUR_MS });
    await typedEarlier("ses-3", "Keep each commit to one topic.", { agoMs: 2 * HOUR_MS });
    session("ses-next");
    const next = openCode();
    const { messages } = store.get("ses-1") as Stored;
    Object.defineProperty(store.get("ses-1"), "messages", {
        configurable: true,
        get: () => {
            throw new Error("busy");
        },
    });
    next.daemon.answer = () => ({
        state: next.offers.at(-1)?.session === "ses-2" ? "invalid" : "accepted",
    });
    await next.open("ses-next");
    expect(next.offers.map(({ session: id }) => id)).toEqual(["ses-2", "ses-3"]);
    Object.defineProperty(store.get("ses-1"), "messages", { value: messages });
    next.daemon.answer = () => ({ state: "accepted" });
    session("ses-later");
    await next.open("ses-later");
    expect(next.offers.slice(2).map(({ session: id }) => id)).toEqual(["ses-1", "ses-2"]);
});

it.each([
    [false, []],
    [true, [["ses-1", ["Always run clippy."]]]],
])("offers what was typed in the home folder where the user allows it as a project: %s", async (allow_home_project, offered) => {
    await typedEarlier("ses-1");
    __setProjectIdentityTestHooks({ homeDirectory: () => project });
    try {
        session("ses-next");
        const directory = join(root, "elsewhere");
        mkdirSync(directory);
        const next = openCode({ directory, config: { allow_home_project } });
        await next.open("ses-next");
        expect(said(next.offers) as unknown[]).toEqual(offered);
    } finally {
        __setProjectIdentityTestHooks({});
    }
});

it("leaves a session of this process that waits for the daemon to its own round, which hands in all of it", async () => {
    const next = openCode();
    next.daemon.answer = starting;
    for (const id of ["ses-1", "ses-2", "ses-3"]) {
        const stored = session(id);
        await next.type(id, "Always run clippy.");
        const time = { created: Date.now(), completed: Date.now() };
        const info = { id: `msg-${id}`, role: "assistant", sessionID: id, time };
        stored.messages.push({ info, parts: [{ type: "text", text: "Done." }] });
        await next.event("session.idle", { sessionID: id });
    }
    session("ses-next");
    next.hook.drainForOpening("ses-next");
    const before = next.offers.length;
    next.daemon.answer = () => ({ state: "accepted" });
    await next.hook.checkpointWaitingSessions();
    expect(said(next.offers.slice(before)).sort()).toEqual([
        ["ses-1", ["Always run clippy.", "Done."]],
        ["ses-2", ["Always run clippy.", "Done."]],
        ["ses-3", ["Always run clippy.", "Done."]],
    ]);
});

it("leaves a session to a checkpoint of its own that has no answer yet", async () => {
    await typedEarlier("ses-1");
    session("ses-next");
    const next = openCode();
    const answer = Promise.withResolvers<unknown>();
    next.daemon.answer = () => answer.promise;
    const idle = next.event("session.idle", { sessionID: "ses-1" });
    while (next.offers.length === 0) await Bun.sleep(1);
    const opening = next.open("ses-next");
    await Bun.sleep(10);
    expect(next.offers).toHaveLength(1);
    answer.resolve({ state: "accepted" });
    await Promise.all([idle, opening]);
});

it("leaves the route of a session that is deleted during its offer to the deletion", async () => {
    const { info } = await typedEarlier("ses-1");
    session("ses-next");
    const deletion = Promise.withResolvers<never>();
    const next = openCode({ deleteSession: () => deletion.promise });
    const answer = Promise.withResolvers<unknown>();
    next.daemon.answer = () => answer.promise;
    const opening = next.open("ses-next");
    while (next.offers.length === 0) await Bun.sleep(1);
    const deleted = next.event("session.deleted", { info });
    await Bun.sleep(5);
    const { length } = next.closed;
    answer.resolve({ state: "accepted" });
    await opening;
    expect(next.closed).toHaveLength(length);
    deletion.reject(starting());
    await deleted;
});

it("offers a command's line at a later opening where OpenCode's list of commands failed at the first", async () => {
    const stored = await typedEarlier("ses-1", "Deploy the usual way.");
    const [part] = stored.messages[0]?.parts ?? [];
    Object.assign(part?.metadata ?? {}, { "eidnara-typed": "/deploy the usual way" });
    session("ses-next");
    let fails = true;
    const commands = async () => {
        if (fails) throw new Error("busy");
        return { data: [{ name: "deploy" }] };
    };
    const next = openCode({ commands });
    await next.open("ses-next");
    expect(next.offers).toEqual([]);
    fails = false;
    session("ses-later");
    await next.open("ses-later");
    expect(said(next.offers)).toEqual([["ses-1", ["the usual way"]]]);
});

it("ends no wait of a session that the user goes on with while its earlier message is offered", async () => {
    const stored = await typedEarlier("ses-1");
    session("ses-next");
    const next = openCode();
    const answer = Promise.withResolvers<unknown>();
    next.daemon.answer = () => answer.promise;
    const opening = next.open("ses-next");
    while (next.offers.length === 0) await Bun.sleep(1);
    const time = { created: Date.now(), completed: Date.now() };
    const info = { id: "msg-answer", role: "assistant", sessionID: "ses-1", time };
    stored.messages.push({ info, parts: [{ type: "text", text: "Done." }] });
    next.daemon.answer = starting;
    await next.event("session.idle", { sessionID: "ses-1" });
    next.daemon.answer = () => ({ state: "accepted" });
    answer.resolve({ state: "accepted" });
    await opening;
    await next.hook.checkpointWaitingSessions();
    expect(said(next.offers).at(-1)).toEqual(["ses-1", ["Done."]]);
    // Its route is its own again.
    expect(next.closed).toEqual([]);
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

it("offers once what a session of this process holds, and what another process typed in it since", async () => {
    await typedEarlier("ses-1");
    const next = openCode();
    await next.event("session.idle", { sessionID: "ses-1" });
    expect(next.offers).toHaveLength(1);
    session("ses-next");
    await next.open("ses-next");
    expect(next.offers).toHaveLength(1);
    const other = openCode();
    other.daemon.answer = starting;
    await other.type("ses-1", "Indent with tabs.");
    session("ses-later");
    await next.open("ses-later");
    expect(said(next.offers.slice(1))).toEqual([["ses-1", ["Indent with tabs."]]]);
    // Its route stays, since the user has it open here.
    expect(next.closed).toEqual([]);
});
