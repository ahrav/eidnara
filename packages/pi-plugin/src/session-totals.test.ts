/** Pi's own session totals beside a daemon that counts the session's summaries, and beside a reading of this Pi. */
import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import {
    appendFileSync,
    closeSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    openSync,
    readFileSync,
    renameSync,
    rmSync,
    truncateSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
    type ExtensionFactory,
    ModelRegistry,
    SessionManager,
} from "@earendil-works/pi-coding-agent";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { tryLockFile } from "@eidnara/shm-native";
import { createTestAgentSession, type TestAgentSession } from "./__tests__/agent-session";
import { eventually } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import * as memoryCapture from "./memory-capture-native";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const SINCE = Date.UTC(2027, 0, 1, 15, 12, 52, 564);
const FOLDS = { history_summarizer: { model: "fixture/deterministic" } };
/** Whether the built addon is there, whose lock the tests of two Pi need: the addon's stand-in locks nothing. */
const hasLock = process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET === "1";
const keys = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV];
const saved = keys.map((key) => [key, process.env[key]] as const);
type Counts = [input: number, output: number, cacheRead: number, cacheWrite: number];
type Usage = { input: number; output: number; cacheRead: number; cacheWrite: number };

let root: string;
let harness: TestAgentSession | undefined;
/**
 * What the daemon answers to `session.status`, how often it was asked, what its answer waits for, and the work of its
 * capture queue.
 */
let daemon: {
    rows: unknown[];
    status?: Error;
    asked: number;
    held?: Promise<void>;
    work: unknown[];
};
/** Whether the transport says that a daemon serves the session. */
let isServed: boolean;
const undo: (() => void)[] = [];

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-totals-"));
    mkdirSync(join(root, ".git"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    daemon = { rows: [], asked: 0, work: [] };
    isServed = true;
    const project = [
        { kind: "sorting", calls: 2, unreported: 0, refused: 0, ...tokens([9, 9, 9, 9]) },
    ];
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (sent) => {
        if (sent.method === "transform.boundary") return { anchors: [] };
        if (sent.method === "memory.capture.next") return daemon.work.shift() ?? { state: "ready" };
        if (sent.method !== "session.status") return { state: "accepted" };
        daemon.asked += 1;
        await daemon.held;
        if (daemon.status) throw daemon.status;
        return { model_usage: { since_ms: SINCE, session: daemon.rows, project } };
    });
    const route = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockImplementation(
        () => isServed,
    );
    undo.push(
        () => call.mockRestore(),
        () => route.mockRestore(),
    );
});

async function close(): Promise<void> {
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
}

afterEach(async () => {
    await close();
    for (const step of undo.splice(0)) step();
    for (const [key, value] of saved) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const tokens = ([input, output, cache_read, cache_write]: Counts) => ({
    input,
    output,
    cache_read,
    cache_write,
});
const row = (model: string, calls: number, counts: Counts) => ({
    kind: "summary",
    model,
    calls,
    unreported: 0,
    refused: 0,
    ...tokens(counts),
});

/** A Pi with the extension on `manager`, or on a new session with a file of its own. */
async function open(
    manager = SessionManager.create(root, join(root, "sessions")),
    factory: ExtensionFactory = eidnaraPiExtension,
    config: object = FOLDS,
) {
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(config));
    const ui = { notify: () => undefined };
    harness = await createTestAgentSession({
        cwd: root,
        extensionFactories: [factory],
        sessionManager: manager,
        ui,
    });
    return harness;
}

/** The usage entries of Eidnara among `entries`: kind, provider, model and the four counts of each. */
function added(entries: readonly unknown[]) {
    return (
        entries as { type: string; kind: string; provider: string; model: string; usage: Usage }[]
    )
        .filter(({ type, kind }) => type === "usage" && kind.startsWith("eidnara_"))
        .map(({ kind, provider, model, usage: { input, output, cacheRead, cacheWrite } }) => [
            kind,
            `${provider}/${model}`,
            [input, output, cacheRead, cacheWrite],
        ]);
}
const isAnswer = (entry: { type: string; message?: { role: string } }) =>
    entry.type === "message" && entry.message?.role === "assistant";
/** The entries of the session's file as it stands on disk. */
const onDisk = (manager: SessionManager) =>
    readFileSync(manager.getSessionFile() as string, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line));

// Rejects an entry at each turn's end, also behind a `/tree` that left the entries on another branch, the whole row in the
// place of what it grew by, an entry for the project's rows, a second question to the daemon in one turn, and a figure of
// Pi's that leaves the entries out. A session without a file has its entries in memory alone, where the branch is no
// record either.
it.each([
    ["with a file", () => SessionManager.create(root, join(root, "sessions"))],
    ["in memory alone", () => SessionManager.inMemory(root)],
])("adds each summary row once at a turn's end and then what it grew by, in a session %s", async (_, manager) => {
    daemon.rows = [
        row("faux/faux-model", 1, [1_000, 50, 200, 30]),
        row("other/unlisted", 1, [7, 5, 0, 0]),
    ];
    const { session, sessionManager } = await open(manager());
    await session.prompt("first");
    const first = [
        ["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]],
        ["eidnara_summary", "other/unlisted", [7, 5, 0, 0]],
    ];
    expect(added(sessionManager.getEntries())).toEqual(first);
    // As `/tree` does: back to the answer, ahead of the entries, which the branch no longer holds.
    const answer = sessionManager
        .getEntries()
        .find((entry) => entry.type === "message" && entry.message.role === "assistant");
    await session.navigateTree(answer?.id as string, { summarize: false });
    expect(added(sessionManager.getBranch())).toEqual([]);
    const asked = daemon.asked;
    await session.prompt("second");
    expect([daemon.asked - asked, added(sessionManager.getEntries())]).toEqual([1, first]);
    daemon.rows = [row("faux/faux-model", 2, [1_500, 80, 200, 30]), daemon.rows[1]];
    await session.prompt("third");
    const grown = [...first, ["eidnara_summary", "faux/faux-model", [500, 30, 0, 0]]];
    expect(added(sessionManager.getEntries())).toEqual(grown);
    const kept = sessionManager.getSessionFile()
        ? onDisk(sessionManager)
        : sessionManager.getEntries();
    expect(added(kept)).toEqual(grown);
    // Pi's own figures: what its answers took, and 1,507 + 80 + 5 + 200 + 30 tokens of the summaries.
    const own = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 };
    for (const entry of sessionManager.getEntries()) {
        const spent =
            entry.type === "message" && entry.message.role === "assistant" && entry.message.usage;
        for (const count of Object.keys(own) as (keyof Usage)[])
            own[count] += spent ? spent[count] : 0;
    }
    const { input, output, cacheRead, cacheWrite } = session.getSessionStats().tokens;
    expect([
        input - own.input,
        output - own.output,
        cacheRead - own.cacheRead,
        cacheWrite - own.cacheWrite,
    ]).toEqual([1_507, 85, 200, 30]);
});

// Rejects a file past 128 MiB that is not read, which the build of 2 January 2027 did: a Pi that had the session open
// ahead of another's entry then added the row again behind its own next turn. Rejects as well a reader that loses the
// entry behind a line of 136 MiB, where it stands across the end of a piece of 8 MiB, or where another program has
// written it again with spaces.
it("adds nothing that another Pi has added to a file of more than 128 MiB", async () => {
    const written = await open();
    await written.session.prompt("first");
    const file = written.sessionManager.getSessionFile() as string;
    await close();
    const second = SessionManager.open(file, join(root, "sessions"), root);
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    const opened = await open(SessionManager.open(file, join(root, "sessions"), root));
    await eventually(() => added(opened.sessionManager.getEntries()).length > 0);
    await close();
    const [ahead = "", entry = ""] = readFileSync(file, "utf8").split(/(?=\{"type":"usage")/);
    writeFileSync(file, ahead);
    truncateSync(file, 17 * 8 * 1024 * 1024 - 100);
    appendFileSync(file, `\n${entry.replace('"type":"usage"', '"type" : "usage"')}`);
    const other = await open(second);
    await other.session.prompt("second");
    const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
    // What stands behind the long line.
    const kept = async () => {
        const written = Bun.file(file);
        const lines = (await written.slice(written.size - 65_536).text()).split("\n");
        const summaries = lines.filter((line) => line.includes("eidnara_summary"));
        return added(summaries.map((line) => JSON.parse(line)));
    };
    expect([added(second.getEntries()), await kept()]).toEqual([[], once]);
    // What the row grows by is still added to such a file, by a Pi that holds no entry of the row and by one that does.
    daemon.rows = [row("faux/faux-model", 2, [1_600, 80, 200, 30])];
    await other.session.prompt("third");
    daemon.rows = [row("faux/faux-model", 3, [1_700, 80, 200, 30])];
    await other.session.prompt("fourth");
    const grown = [
        ["eidnara_summary", "faux/faux-model", [600, 30, 0, 0]],
        ["eidnara_summary", "faux/faux-model", [100, 0, 0, 0]],
    ];
    expect([added(second.getEntries()), await kept()]).toEqual([grown, [...once, ...grown]]);
}, 30_000);

/** Starts a Pi of its own on the session's `file`, and gives what it says, a word at a time. */
function another(file: string, holds: boolean) {
    const child = Bun.spawn({
        cmd: [process.execPath, join(import.meta.dir, "__tests__", "session-totals-child.ts")],
        env: {
            PATH: "/usr/bin",
            HOME: root,
            XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
            XDG_DATA_HOME: process.env.XDG_DATA_HOME,
            EIDNARA_TEST_SESSION: file,
            EIDNARA_TEST_ROW: JSON.stringify(row("faux/faux-model", 1, [1_000, 50, 200, 30])),
            ...(holds ? { EIDNARA_TEST_HOLDS: "1" } : {}),
        },
        stdin: "pipe",
        stdout: "pipe",
        stderr: "ignore",
    });
    undo.push(() => child.kill("SIGKILL"));
    const reader = child.stdout.getReader();
    const said = async () => new TextDecoder().decode((await reader.read()).value).trim();
    return { child, said };
}

// Each Pi is a process of its own, and the first stands between its look at the file and its entry. Rejects the entry
// that the second then writes as well, as the build of 2 January 2027 did, also where the two have data homes of their
// own, and a first that ended there by a kill and keeps every later one from adding.
it.skipIf(!hasLock)(
    "adds a row once where two Pi processes are at it in the same instant, and behind one that was killed there",
    async () => {
        const written = await open();
        await written.session.prompt("first");
        const file = written.sessionManager.getSessionFile() as string;
        await close();
        const first = another(file, true);
        expect(await first.said()).toBe("holds");
        process.env.XDG_DATA_HOME = join(root, "another-data");
        expect(await another(file, false).said()).toBe("quiet");
        first.child.stdin.write("\n");
        await first.child.stdin.flush();
        expect(await first.said()).toBe("added");
        const entries = () => added(onDisk(written.sessionManager));
        const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
        expect(entries()).toEqual(once);
        expect(await first.child.exited).toBe(0);

        const lines = readFileSync(file, "utf8").split("\n");
        writeFileSync(file, lines.filter((line) => !line.includes("eidnara_summary")).join("\n"));
        const killed = another(file, true);
        expect(await killed.said()).toBe("holds");
        killed.child.kill("SIGKILL");
        await killed.child.exited;
        expect(entries()).toEqual([]);
        expect(await another(file, false).said()).toBe("added");
        expect(entries()).toEqual(once);
    },
    30_000,
);

/** Holds the lock for the session's `file` as another Pi does, until the call that it gives back. */
function hold(file: string): () => void {
    const fd = openSync(dirname(file), "r");
    expect(tryLockFile(fd)).toBe(true);
    return () => closeSync(fd);
}

// Rejects a look that gives up where another Pi is at the file as it comes, and leaves the row to the next turn's end.
// Rejects as well a turn that waits for as long as the other Pi is there, and a later turn that no longer adds.
it.skipIf(!hasLock)(
    "adds a row a moment later where another Pi was at the file, or at the next turn's end",
    async () => {
        const written = await open();
        await written.session.prompt("first");
        const file = written.sessionManager.getSessionFile() as string;
        await close();
        daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
        const [held, asked] = [Promise.withResolvers<void>(), daemon.asked];
        daemon.held = held.promise;
        const { session, sessionManager } = await open(
            SessionManager.open(file, join(root, "sessions"), root),
        );
        await eventually(() => daemon.asked === asked + 1);
        const release = hold(file);
        held.resolve();
        await Bun.sleep(1);
        release();
        const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
        await eventually(() => added(sessionManager.getEntries()).length > 0);
        expect([added(onDisk(sessionManager)), daemon.asked]).toEqual([once, asked + 1]);

        daemon.rows = [row("faux/faux-model", 2, [1_500, 80, 200, 30])];
        const end = hold(file);
        await session.prompt("second");
        end();
        // Longer than the longest wait between two tries.
        await Bun.sleep(300);
        expect(added(sessionManager.getEntries())).toEqual(once);
        await session.prompt("third");
        const grown = [...once, ["eidnara_summary", "faux/faux-model", [500, 30, 0, 0]]];
        expect([added(sessionManager.getEntries()), added(onDisk(sessionManager))]).toEqual([
            grown,
            grown,
        ]);
    },
);

/** The lines of `file` with the entry of another Pi for the one summary of these tests ahead of the last. */
function withTheirs(file: string, sessionId: string): string {
    const lines = readFileSync(file, "utf8").trimEnd().split("\n");
    const usage = { input: 1_000, output: 50, cacheRead: 200, cacheWrite: 30 };
    const note = `session ${sessionId}, counted since ${new Date(SINCE).toISOString()}`;
    const entry = { type: "usage", id: "theirs01", kind: "eidnara_summary", provider: "faux" };
    lines.splice(-1, 0, JSON.stringify({ ...entry, model: "faux-model", usage, note }));
    return `${lines.join("\n")}\n`;
}

// Rejects an entry for a session whose file is not there as the daemon answers, which Pi would make anew with that entry
// alone. The file is gone ahead of the question in each turn here, and comes back with another Pi's entry ahead of the
// second answer: rejects as well a look that goes by whether the file was there when it asked.
it("adds nothing where the session's file is gone, and nothing twice where it comes back", async () => {
    const away = join(root, "away.jsonl");
    let atEnd = () => {};
    const { session, sessionManager } = await open(undefined, (pi) => {
        pi.on("agent_end", () => atEnd());
        return eidnaraPiExtension(pi);
    });
    await session.prompt("first");
    const file = sessionManager.getSessionFile() as string;
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    atEnd = () => renameSync(file, away);
    await session.prompt("second");
    expect([added(sessionManager.getEntries()), existsSync(file)]).toEqual([[], false]);
    renameSync(away, file);
    const held = Promise.withResolvers<void>();
    daemon.held = held.promise;
    const asked = daemon.asked;
    const turn = session.prompt("third");
    await eventually(() => daemon.asked === asked + 1);
    expect(existsSync(file)).toBe(false);
    writeFileSync(file, withTheirs(away, sessionManager.getSessionId()));
    held.resolve();
    await turn;
    const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
    expect([added(sessionManager.getEntries()), added(onDisk(sessionManager))]).toEqual([[], once]);
});

// Rejects an entry in a file that took the place of the one that was read, behind the read. The next turn's end adds to
// it what it lacks. Rejects as well an entry in a file that has lost its session's header.
it("adds nothing to a file that was replaced behind the look, or has no header", async () => {
    const { session, sessionManager } = await open();
    await session.prompt("first");
    const file = sessionManager.getSessionFile() as string;
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    const held = Promise.withResolvers<void>();
    daemon.held = held.promise;
    const asked = daemon.asked;
    const turn = session.prompt("second");
    await eventually(() => daemon.asked === asked + 1);
    // The look asks for Pi's entries ahead of the file's and again behind them.
    const entries = sessionManager.getEntries.bind(sessionManager);
    let looks = 0;
    sessionManager.getEntries = () => {
        looks += 1;
        if (looks === 2) {
            const other = join(root, "other.jsonl");
            writeFileSync(other, withTheirs(file, sessionManager.getSessionId()));
            renameSync(other, file);
        }
        return entries();
    };
    held.resolve();
    await turn;
    sessionManager.getEntries = entries;
    const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
    expect([added(entries()), added(onDisk(sessionManager))]).toEqual([[], once]);

    daemon.rows = [row("faux/faux-model", 2, [1_500, 80, 200, 30])];
    const [header, ...headless] = readFileSync(file, "utf8").split("\n");
    writeFileSync(file, headless.join("\n"));
    await session.prompt("third");
    expect([added(entries()), added(onDisk(sessionManager))]).toEqual([[], once]);
    writeFileSync(file, `${header}\n${readFileSync(file, "utf8")}`);
    await session.prompt("fourth");
    const grown = [["eidnara_summary", "faux/faux-model", [500, 30, 0, 0]]];
    expect([added(entries()), added(onDisk(sessionManager))]).toEqual([grown, [...once, ...grown]]);
});

// Rejects a summary at no price though Pi lists its model, under the provider that Pi's own name for it means.
it("prices a summary by the model that Pi lists under the provider that ran it", async () => {
    const { session, sessionManager, modelRuntime } = await open();
    const listed = new ModelRegistry(modelRuntime)
        .getAll()
        .find(({ provider, cost }) => provider === "google" && cost.input > 0 && cost.output > 0);
    daemon.rows = [row(`google-antigravity/${listed?.id}`, 1, [1_000, 50, 200, 0])];
    await session.prompt("first");
    const { input, output, cacheRead } = listed?.cost ?? { input: 0, output: 0, cacheRead: 0 };
    const price = (1_000 * input + 50 * output + 200 * cacheRead) / 1_000_000;
    const [entry] = sessionManager.getEntries().filter(({ type }) => type === "usage");
    expect(entry).toMatchObject({ provider: "google-antigravity", model: listed?.id });
    expect((entry as { usage: { cost: { total: number } } }).usage.cost.total).toBeCloseTo(
        price,
        9,
    );
    // The answers of the test's own model cost nothing.
    expect(session.getSessionStats().cost).toBeCloseTo(price, 9);
});

// Rejects an opening that asks nothing, also with memory capture off, one that adds the row again at the first turn's
// end, and a second Pi on the session's file that goes by the entries in its own memory.
it("adds at an opening what the file lacks, and nothing that another Pi on the file has added", async () => {
    const written = await open();
    await written.session.prompt("first");
    const file = written.sessionManager.getSessionFile() as string;
    await close();
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    // A second Pi that has read the file by now, as its memory stands when the first one adds the row.
    const second = SessionManager.open(file, join(root, "sessions"), root);
    const quiet = { ...FOLDS, memory: { auto_capture: false } };
    const reopened = SessionManager.open(file, join(root, "sessions"), root);
    const opened = await open(reopened, eidnaraPiExtension, quiet);
    const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
    await eventually(() => added(opened.sessionManager.getEntries()).length > 0);
    await opened.session.prompt("second");
    expect(added(opened.sessionManager.getEntries())).toEqual(once);
    await close();
    const other = await open(second);
    const asked = daemon.asked;
    await other.session.prompt("third");
    expect(daemon.asked).toBeGreaterThan(asked);
    expect([added(second.getEntries()), added(onDisk(second))]).toEqual([[], once]);
});

// Rejects a part that one Pi adds twice where the file has lost the line of an earlier entry of its own and then got
// new lines: the entry in memory still stands for what it added.
it("adds what a row grew by where the file has lost the row's earlier entry", async () => {
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    const { session, sessionManager } = await open();
    await session.prompt("first");
    const file = sessionManager.getSessionFile() as string;
    const lines = readFileSync(file, "utf8").split("\n");
    writeFileSync(file, lines.filter((line) => !line.includes("eidnara_summary")).join("\n"));
    daemon.rows = [row("faux/faux-model", 2, [1_500, 80, 200, 30])];
    await session.prompt("second");
    expect(added(sessionManager.getEntries())).toEqual([
        ["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]],
        ["eidnara_summary", "faux/faux-model", [500, 30, 0, 0]],
    ]);
});

// Rejects a difference that two looks add twice which wait for the daemon together, as a wait between a look's read of
// the entries and its append would have it.
it("adds a row once where the opening's look and a turn's end have asked the daemon together", async () => {
    const written = await open();
    await written.session.prompt("first");
    const file = written.sessionManager.getSessionFile() as string;
    await close();
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    const [held, asked] = [Promise.withResolvers<void>(), daemon.asked];
    daemon.held = held.promise;
    const reopened = SessionManager.open(file, join(root, "sessions"), root);
    const { session, sessionManager } = await open(reopened);
    await eventually(() => daemon.asked === asked + 1);
    const turn = session.prompt("second");
    await eventually(() => daemon.asked === asked + 2);
    held.resolve();
    await turn;
    const once = [["eidnara_summary", "faux/faux-model", [1_000, 50, 200, 30]]];
    expect([added(sessionManager.getEntries()), added(onDisk(sessionManager))]).toEqual([
        once,
        once,
    ]);
});

// Rejects a question to the daemon that no door could use, one where Eidnara folds nothing, one at the end of a turn
// while no daemon serves the session, one at the opening of a session that has no file yet, and a failed answer that
// fails the turn's end or adds something. The end of the next turn that a daemon serves adds the row.
it("asks the daemon nothing without Pi's door, folds or a daemon, and adds nothing behind a failed answer", async () => {
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    const doorless: ExtensionFactory = (pi) =>
        eidnaraPiExtension(
            new Proxy(pi, {
                get: (api, key) => (key === "appendUsage" ? undefined : Reflect.get(api, key)),
            }),
        );
    for (const [factory, config, status, served, asks] of [
        [doorless, FOLDS, undefined, true, false],
        [eidnaraPiExtension, {}, undefined, true, false],
        [eidnaraPiExtension, FOLDS, undefined, false, false],
        [eidnaraPiExtension, FOLDS, new Error("no answer"), true, true],
    ] as const) {
        daemon = { ...daemon, status, asked: 0 };
        isServed = served;
        const { session, sessionManager } = await open(undefined, factory, config);
        const thrown: unknown[] = [];
        session.extensionRunner.onError((error) => thrown.push(error));
        // Past the opening's first look, which is 250 ms behind it.
        if (asks) await Bun.sleep(300);
        expect(daemon.asked).toBe(0);
        await session.prompt("first");
        expect([daemon.asked > 0, added(sessionManager.getEntries())]).toEqual([asks, []]);
        isServed = true;
        await session.prompt("second");
        const isAdded = factory === eidnaraPiExtension && config === FOLDS && !status;
        expect(added(sessionManager.getEntries())).toHaveLength(isAdded ? 1 : 0);
        expect(thrown).toEqual([]);
        await close();
    }
});

// Rejects a reading that Pi's totals never get through the door that the executor is given. Rejects as well an entry
// for a session whose file is gone, which Pi would make anew with the entry alone; one behind an entry that another Pi
// wrote, or at an earlier answer to which a `/tree` has led this Pi, from either of which a resume would then go on at
// the older place; and one that would join a line that was cut. In each of these the file stays as it was.
type Change = (file: string, manager: SessionManager) => void;
it.each<[string, Change, boolean]>([
    ["stands as this Pi wrote it", () => undefined, true],
    ["is gone", (file) => rmSync(file), false],
    ["ends in another Pi's entry", (file) => appendFileSync(file, '{"id":"another1"}\n'), false],
    ["ends in a line that was cut", (file) => appendFileSync(file, '{"id":"cu'), false],
    [
        "stands whole while Pi stands at an earlier answer",
        (_file, manager) => manager.branch(manager.getEntries().find(isAnswer)?.id as string),
        false,
    ],
])("adds a reading of this Pi to the open session whose file %s", async (_, change, isAdded) => {
    const usage = { input: 31, output: 17, cacheRead: 5, cacheWrite: 2, totalTokens: 55 };
    const cost = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };
    const record = {
        kind: "eidnara_extraction",
        provider: "faux",
        model: "faux-model",
        usage: { ...usage, cost },
    };
    let booked: unknown;
    const executor = spyOn(memoryCapture, "piMemoryCaptureExecutor").mockImplementation(
        (ctx, book) => async () => {
            const manager = ctx.sessionManager as SessionManager;
            const file = manager.getSessionFile() as string;
            change(file, manager);
            const bytes = () => existsSync(file) && readFileSync(file, "utf8");
            const kept = bytes();
            book?.(record);
            booked = [added(manager.getEntries()), bytes() === kept];
            return { model: "faux/faux-model", text: "{}" };
        },
    );
    undo.push(() => executor.mockRestore());
    const limits = { max_output_tokens: 100, max_output_bytes: 1_000, max_duration_ms: 60_000 };
    const work = {
        state: "work",
        lease: "a".repeat(32),
        model: "faux/faux-model",
        system: "s",
        prompt: "p",
    };
    const { session } = await open();
    // The session has an answer, and so a file, from the first turn on, and an earlier answer from the second.
    await session.prompt("first");
    await session.prompt("second");
    daemon.work = [{ ...work, ...limits }];
    await session.prompt("third");
    await __test.settleMemoryCapture();
    const reading = ["eidnara_extraction", "faux/faux-model", [31, 17, 5, 2]];
    expect(booked).toEqual(isAdded ? [[reading], false] : [[], true]);
});
