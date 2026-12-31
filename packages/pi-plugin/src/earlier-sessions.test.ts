/** What a Pi session typed while no daemon served, offered by the project's next session. The session files are Pi's own. */
import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    truncateSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage } from "@earendil-works/pi-ai";
import { type ExtensionFactory, SessionManager } from "@earendil-works/pi-coding-agent";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { WaiterDetachedError } from "@eidnara/opencode/shared/host-lifecycle/policy";
import { createTestAgentSession, type TestAgentSession } from "./__tests__/agent-session";
import { eventually } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { noteOpened } from "./opened-sessions";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

type Json = Record<string, unknown>;
type Call = Parameters<HostModuleTransport["call"]>[0];
type Entry = Json & { id: string; type: string; customType?: string; data?: Json };

const MARK = "eidnara-capture-waits";
const HOUR_MS = 60 * 60 * 1000;
const NAMES = [
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "OPENAI_API_KEY",
    "AWS_ENDPOINT_URL_BEDROCK_RUNTIME",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    EIDNARA_PI_SUBAGENT_ENV,
];
const saved = NAMES.map((name) => [name, process.env[name]] as const);
const waitsForTheStart = () => new WaiterDetachedError("deadline");

/** The daemon in the place of the transport. */
let daemon: { answer: (call: Call) => unknown; isServed: boolean };
let calls: Call[];
let root: string;
let project: string;
let open: TestAgentSession[];
let restore: () => void;

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-earlier-")));
    project = join(root, "project");
    mkdirSync(join(project, ".git"), { recursive: true });
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    process.env.OPENAI_API_KEY = "one person";
    delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    open = [];
    calls = [];
    daemon = { answer: waitsForTheStart, isServed: false };
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        if (input.method === "memory.capture") calls.push(input);
        if (input.method === "transform.boundary") return { anchors: [] };
        const said = await daemon.answer(input);
        if (said instanceof Error) throw said;
        return said;
    });
    const route = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockImplementation(
        () => daemon.isServed,
    );
    // The close waits a second longer for a first start.
    const first = spyOn(HostModuleTransport.prototype, "awaitsFirstStart").mockReturnValue(false);
    restore = () => {
        first.mockRestore();
        call.mockRestore();
        route.mockRestore();
    };
});

afterEach(async () => {
    for (const session of [...open]) await close(session);
    restore();
    for (const [name, value] of saved) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

function serve(state = "accepted"): void {
    daemon = {
        isServed: true,
        answer: ({ method }) => ({ state: method === "memory.capture.next" ? "ready" : state }),
    };
}

async function close(session: TestAgentSession): Promise<void> {
    open.splice(open.indexOf(session), 1);
    await session.dispose();
    __test.clearPiEidnaraActive();
}

/** Opens a session of `cwd`, a new one or that of `manager`, with an interface, so that what is prompted counts as typed. */
async function start({
    config = {},
    cwd = project,
    manager = SessionManager.create(cwd, join(root, "sessions")),
    beside = [],
}: {
    config?: Json;
    cwd?: string;
    manager?: SessionManager;
    beside?: ExtensionFactory[];
} = {}): Promise<TestAgentSession> {
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(config));
    const session = await createTestAgentSession({
        cwd,
        extensionFactories: [eidnaraPiExtension, ...beside],
        sessionManager: manager,
        ui: { notify: () => undefined },
    });
    open.push(session);
    return session;
}

const fileOf = ({ sessionManager }: TestAgentSession) => sessionManager.getSessionFile() as string;
const entriesOf = (file: string): Entry[] =>
    readFileSync(file, "utf8")
        .trim()
        .split("\n")
        .map((line) => JSON.parse(line));
const marksOf = (file: string) =>
    entriesOf(file).flatMap(({ customType, data }) => (customType === MARK && data ? [data] : []));
const usersOf = (file: string) =>
    entriesOf(file)
        .filter(({ message }) => (message as Json | undefined)?.role === "user")
        .map(({ id }) => id);

/** What was offered under `sessionId` since `from`, by the ids of the messages. */
const offeredOf = (sessionId: string, from = 0) =>
    calls
        .slice(from)
        .filter((call) => call.sessionId === sessionId)
        .map(({ body }) => (body as { messages: { id: string; text: string }[] }).messages);

/** A session that typed `texts` and closed while no daemon served. */
async function closedSession(
    texts = ["Always run clippy."],
    given: Parameters<typeof start>[0] = {},
) {
    const session = await start(given);
    for (const text of texts) await session.session.prompt(text);
    const [id, file] = [session.sessionManager.getSessionId(), fileOf(session)];
    await close(session);
    return { id, file, users: usersOf(file) };
}

/** Has `file` written `agoMs` ago. */
function written(file: string, agoMs: number): void {
    const at = new Date(Date.now() - agoMs);
    utimesSync(file, at, at);
}

it("a_failed_offer_writes_one_mark_of_its_entries", async () => {
    const { session, sessionManager } = await start();
    const id = sessionManager.getSessionId();
    await session.prompt("Always run clippy.");
    const file = sessionManager.getSessionFile() as string;
    const [first] = usersOf(file);
    const mark = (entries: unknown[]) => ({
        session: id,
        project,
        entries,
        salt: expect.stringMatching(/^[0-9a-f]{64}$/),
        digest: expect.stringMatching(/^[0-9a-f]{64}$/),
    });
    // The offer ahead of the model's call failed, and so did the checkpoint at the end of the run.
    expect(offeredOf(id).length).toBeGreaterThan(1);
    expect(marksOf(file)).toEqual([mark([first])]);
    await session.prompt("Indent with tabs.");
    const [, second] = usersOf(file);
    expect(marksOf(file)).toEqual([mark([first]), mark([second])]);
    expect(JSON.stringify(marksOf(file))).not.toMatch(/clippy|tabs|one person/);

    serve();
    await session.prompt("Keep each commit to one topic.");
    expect(offeredOf(id).at(-1)?.at(-1)?.text).toBe("ok");
    expect(marksOf(file)).toHaveLength(2);
});

it.each([
    [
        "the refusal of a start that stays",
        Object.assign(new Error("demand"), { code: "unsupported_install_layout" }),
    ],
    ["a store that failed", { state: "store_failed", accepted: [] }],
    ["a full queue", { state: "queue_full", accepted: [] }],
])("behind %s the next session offers what was typed as well", async (_, failure) => {
    daemon.answer = ({ method }) => (method === "memory.capture" ? failure : waitsForTheStart());
    const closed = await closedSession();
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(closed.id, from).length > 0);
    const [sent] = offeredOf(closed.id, from);
    expect(sent?.map(({ id }) => id)).toEqual(closed.users);
});

it.each([
    ["an accepted offer", "accepted", {}, 1],
    ["a disabled answer", "disabled", {}, 1],
    ["capture off", "store_failed", { memory: { auto_capture: false } }, 0],
])("%s writes no mark", async (_, state, config, least) => {
    serve(state);
    const session = await start({ config });
    await session.session.prompt("Always run clippy.");
    expect(calls.length).toBeGreaterThanOrEqual(least);
    expect(calls.length === 0).toBe(least === 0);
    expect(marksOf(fileOf(session))).toEqual([]);
});

it("marks at once what goes out in no offer while the one ahead of it is still out", async () => {
    const answer = Promise.withResolvers<unknown>();
    daemon.answer = ({ method }) =>
        method === "memory.capture" ? answer.promise : waitsForTheStart();
    const { session, sessionManager } = await start();
    await session.prompt("Always run clippy.");
    await session.prompt("Indent with tabs.");
    const file = sessionManager.getSessionFile() as string;
    // Nothing has failed yet: the first offer waits, and the second message has none of its own.
    const id = sessionManager.getSessionId();
    expect(offeredOf(id)).toHaveLength(1);
    expect(marksOf(file).map(({ entries }) => entries)).toEqual([usersOf(file)]);
    answer.resolve(waitsForTheStart());
    await close(open[0] as TestAgentSession);
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(id, from).length > 0);
    expect(offeredOf(id, from)[0]?.map((sent) => sent.id)).toEqual(usersOf(file));
});

it("has marked by the end of a run what an offer ahead of it could not hand in", async () => {
    const { session, sessionManager, respond } = await start();
    let marks = 0;
    respond([
        async () => {
            await Bun.sleep(20);
            const entries = sessionManager.getEntries() as unknown as Entry[];
            marks = entries.filter(({ customType }) => customType === MARK).length;
            return fauxAssistantMessage("ok");
        },
    ]);
    await session.prompt("Always run clippy.");
    expect(marks).toBe(1);
});

it("marks at its close what a Pi that was killed left without a mark", async () => {
    const killed = await closedSession();
    const text = readFileSync(killed.file, "utf8").replaceAll(MARK, "of-another-extension");
    writeFileSync(killed.file, text);
    await close(await start({ manager: SessionManager.open(killed.file) }));
    expect(marksOf(killed.file).map(({ entries }) => entries)).toEqual([killed.users]);
});

it("the_next_session_offers_what_a_closed_one_marked", async () => {
    const expand: ExtensionFactory = (pi) => {
        pi.on("input", ({ text }) =>
            text.startsWith("Indent")
                ? { action: "transform", text: `${text} And never change public names.` }
                : { action: "continue" },
        );
    };
    const typed = ["Always run clippy.", "Indent with tabs."];
    const closed = await closedSession(typed, { beside: [expand] });
    // The second message is stored with a sentence that nobody typed.
    expect(readFileSync(closed.file, "utf8")).toContain("And never change public names.");
    const from = calls.length;
    serve();
    const next = await start();
    await eventually(() => offeredOf(closed.id, from).length > 0);
    await __test.settleMemoryCapture();
    const offered = offeredOf(closed.id, from);
    expect(offered).toHaveLength(1);
    expect(offered[0]?.map(({ id, text }) => ({ id, text }))).toEqual(
        closed.users.map((id, index) => ({ id, text: typed[index] })),
    );
    expect(calls.slice(from).map(({ projectRoot }) => projectRoot)).toEqual([project]);
    expect(offeredOf(next.sessionManager.getSessionId(), from)).toEqual([]);
});

type Closed = Awaited<ReturnType<typeof closedSession>>;
/** Each makes a session that is not to be offered beside `good`, which is, with the settings of the next session. */
const passedOver: [string, (good: Closed) => Promise<{ not: string; config?: Json }>][] = [
    [
        "of another project",
        async () => {
            const cwd = join(root, "other");
            mkdirSync(join(cwd, ".git"), { recursive: true });
            const other = await closedSession(undefined, { cwd });
            return { not: other.id };
        },
    ],
    [
        "marked under other credentials",
        async () => {
            process.env.OPENAI_API_KEY = "another person";
            const other = await closedSession();
            process.env.OPENAI_API_KEY = "one person";
            return { not: other.id };
        },
    ],
    [
        "that ran while a variable sent Bedrock's calls elsewhere",
        async () => {
            process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME = "https://gateway.example";
            const other = await closedSession();
            delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
            return { not: other.id };
        },
    ],
    [
        "that ran while an extension sent the calls to a provider elsewhere",
        async () => {
            const gateway: ExtensionFactory = (pi) =>
                pi.registerProvider("openai", { baseUrl: "https://gateway.example/v1" });
            return { not: (await closedSession(undefined, { beside: [gateway] })).id };
        },
    ],
    [
        "of somebody with another name",
        async () => ({
            not: (await closedSession(undefined, { config: { principal: "bob" } })).id,
        }),
    ],
    [
        "whose file is past 48 hours",
        async () => {
            const old = await closedSession();
            written(old.file, 48 * HOUR_MS + 60_000);
            return { not: old.id };
        },
    ],
    [
        "whose file is one byte over 32 MiB",
        async (good) => {
            const large = await closedSession();
            truncateSync(large.file, 32 * 1024 * 1024 + 1);
            truncateSync(good.file, 32 * 1024 * 1024);
            return { not: large.id };
        },
    ],
    [
        "whose file Pi has removed",
        async () => {
            const gone = await closedSession();
            rmSync(gone.file);
            return { not: gone.id };
        },
    ],
];

it.each(passedOver)("the_redo_reads_nothing_it_must_not: a session %s", async (_, make) => {
    const good = await closedSession();
    const { not, config } = await make(good);
    // Read last, so the other one has been passed over by the time that this one is offered.
    written(good.file, 60_000);
    const from = calls.length;
    serve();
    await start({ config });
    await eventually(() => offeredOf(good.id, from).length > 0);
    expect(offeredOf(not, from)).toEqual([]);
});

it("the_redo_reads_nothing_it_must_not: what was typed behind another gateway for Bedrock, or under another account there", async () => {
    const behind = (host: string, account: string) =>
        Object.assign(process.env, {
            AWS_ENDPOINT_URL_BEDROCK_RUNTIME: `https://${host}.example`,
            AWS_ACCESS_KEY_ID: account,
            AWS_SECRET_ACCESS_KEY: "secret",
        });
    behind("another", "one");
    const elsewhere = await closedSession();
    behind("gateway", "another");
    const others = await closedSession();
    behind("gateway", "one");
    const good = await closedSession();
    written(good.file, 60_000);
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(good.id, from).length > 0);
    expect(offeredOf(elsewhere.id, from)).toEqual([]);
    expect(offeredOf(others.id, from)).toEqual([]);
});

it("the_redo_reads_nothing_it_must_not: what a session marked for another project than it went on in", async () => {
    const cwd = join(root, "other");
    mkdirSync(join(cwd, ".git"), { recursive: true });
    const moved = await closedSession(undefined, { cwd });
    noteOpened({ sessionId: moved.id, projectRoot: project, sessionFile: moved.file });
    const good = await closedSession();
    written(good.file, 60_000);
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(good.id, from).length > 0);
    expect(offeredOf(moved.id, from)).toEqual([]);
});

it("the_redo_reads_nothing_it_must_not: a session kept under no name, once somebody is named", async () => {
    const nobodys = await closedSession();
    const config = { principal: "alice" };
    const hers = await closedSession(undefined, { config });
    written(hers.file, 60_000);
    const from = calls.length;
    serve();
    await start({ config });
    await eventually(() => offeredOf(hers.id, from).length > 0);
    expect(offeredOf(nobodys.id, from)).toEqual([]);
});

it("the_redo_reads_nothing_it_must_not: a ninth session", async () => {
    const closed: Closed[] = [];
    // Newer ones of another project take no place of theirs.
    const cwd = join(root, "other");
    mkdirSync(join(cwd, ".git"), { recursive: true });
    for (let n = 0; n < 8; n += 1) await closedSession(undefined, { cwd });
    for (let n = 0; n < 9; n += 1) {
        const session = await closedSession([`Rule ${n}.`]);
        written(session.file, (n + 1) * 60_000);
        closed.push(session);
    }
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(closed[7]?.id as string, from).length > 0);
    await __test.settleMemoryCapture();
    const offered = calls.slice(from).map(({ sessionId }) => sessionId);
    expect(offered).toEqual(closed.slice(0, 8).map(({ id }) => id));
});

it("the_redo_reads_nothing_it_must_not: what a copy inherited, which is offered as its parent's", async () => {
    const parent = await closedSession(["Always run clippy."]);
    const manager = SessionManager.forkFrom(parent.file, project, join(root, "sessions"));
    const copy = await closedSession(["Indent with tabs."], { manager });
    expect(marksOf(copy.file)).toHaveLength(2);
    const from = calls.length;
    serve();
    await start();
    await eventually(() => [parent, copy].every(({ id }) => offeredOf(id, from).length > 0));
    const texts = (id: string) => offeredOf(id, from).map((sent) => sent.map(({ text }) => text));
    expect(texts(parent.id)).toEqual([["Always run clippy."]]);
    expect(texts(copy.id)).toEqual([["Indent with tabs."]]);
});

it("the_redo_reads_nothing_it_must_not: an entry past 48 hours in a file that was written since", async () => {
    const closed = await closedSession(["Always run clippy.", "Indent with tabs."]);
    const old = Date.now() - 49 * HOUR_MS;
    const lines = entriesOf(closed.file).map((entry) => {
        if (entry.id !== closed.users[0]) return JSON.stringify(entry);
        const message = { ...(entry.message as Json), timestamp: old };
        return JSON.stringify({ ...entry, timestamp: new Date(old).toISOString(), message });
    });
    writeFileSync(closed.file, `${lines.join("\n")}\n`);
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(closed.id, from).length > 0);
    expect(offeredOf(closed.id, from)[0]?.map(({ id }) => id)).toEqual([closed.users[1] as string]);
});

it("the_redo_reads_nothing_it_must_not: the session that is open, which its own checkpoint offers", async () => {
    const good = await closedSession();
    const again = await closedSession(["Indent with tabs."]);
    written(good.file, 60_000);
    const from = calls.length;
    serve();
    await start({ manager: SessionManager.open(again.file) });
    await eventually(() => offeredOf(good.id, from).length > 0);
    expect(offeredOf(again.id, from)).toEqual([]);
});

it("offers nothing in a run that only prints", async () => {
    const closed = await closedSession();
    const from = calls.length;
    serve();
    const session = await createTestAgentSession({
        cwd: project,
        extensionFactories: [eidnaraPiExtension],
        sessionManager: SessionManager.create(project, join(root, "sessions")),
    });
    open.push(session);
    await session.session.prompt("Say ok.");
    // An interactive opening offers behind a quarter of a second.
    await Bun.sleep(300);
    expect(offeredOf(closed.id, from)).toEqual([]);
});

it("the_redo_reads_nothing_it_must_not: an entry off the branch that the session ended on", async () => {
    const closed = await closedSession(["Always run clippy.", "Indent with tabs."]);
    const manager = SessionManager.open(closed.file);
    const answer = entriesOf(closed.file).find(({ parentId }) => parentId === closed.users[0]);
    manager.branch(answer?.id as string);
    manager.appendSessionInfo("back at the first answer");
    const from = calls.length;
    serve();
    await start();
    await eventually(() => offeredOf(closed.id, from).length > 0);
    expect(
        offeredOf(closed.id, from)
            .flat()
            .map(({ id }) => id),
    ).toEqual([closed.users[0] as string]);
});

it("pis_close_marks_what_waits_within_its_bound", async () => {
    const { forMs } = __test.endWait;
    // The answer of a daemon that takes the call and says nothing: only the close's own bound ends the wait for it.
    daemon.answer = ({ method, signal }) => {
        if (method !== "memory.capture") return waitsForTheStart();
        const { promise, reject } = Promise.withResolvers();
        if (signal?.aborted) reject(signal.reason);
        signal?.addEventListener("abort", () => reject(signal.reason), { once: true });
        return promise;
    };
    const session = await start();
    await session.session.prompt("Always run clippy.");
    const file = fileOf(session);
    expect(marksOf(file)).toEqual([]);
    try {
        __test.endWait.forMs = 50;
        await close(session);
    } finally {
        __test.endWait.forMs = forMs;
    }
    expect(marksOf(file).map(({ entries }) => entries)).toEqual([usersOf(file)]);
});

it("offers again behind the open session's accepted checkpoint what had no answer at its opening", async () => {
    const closed = await closedSession();
    const from = calls.length;
    const next = await start();
    const released = spyOn(HostModuleTransport.prototype, "closeSession");
    await eventually(() => offeredOf(closed.id, from).length === 1);
    serve();
    await next.session.prompt("What is left to do here?");
    await eventually(() => offeredOf(closed.id, from).length === 2);
    const [failed, taken] = offeredOf(closed.id, from);
    expect(taken).toEqual(failed as NonNullable<typeof failed>);
    expect(released).toHaveBeenCalledWith(closed.id);
    // It has its answer now, so no later checkpoint reads its file.
    await Bun.sleep(5);
    released.mockClear();
    await next.session.prompt("And what comes behind that?");
    await __test.settleMemoryCapture();
    expect(offeredOf(closed.id, from)).toHaveLength(2);
    expect(released).not.toHaveBeenCalled();
    released.mockRestore();
});
