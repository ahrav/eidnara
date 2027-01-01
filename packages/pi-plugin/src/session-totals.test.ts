/** Pi's own session totals beside a daemon that counts the session's summaries, and beside a reading of this Pi. */
import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type ExtensionFactory, SessionManager } from "@earendil-works/pi-coding-agent";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { createTestAgentSession, type TestAgentSession } from "./__tests__/agent-session";
import { eventually } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import * as memoryCapture from "./memory-capture-native";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const SINCE = Date.UTC(2027, 0, 1, 15, 12, 52, 564);
const FOLDS = { history_summarizer: { model: "fixture/deterministic" } };
const keys = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV];
const saved = keys.map((key) => [key, process.env[key]] as const);
type Counts = [input: number, output: number, cacheRead: number, cacheWrite: number];
type Usage = { input: number; output: number; cacheRead: number; cacheWrite: number };

let root: string;
let harness: TestAgentSession | undefined;
/** What the daemon answers to `session.status`, how often it was asked, and the work of its capture queue. */
let daemon: { rows: unknown[]; status?: Error; asked: number; work: unknown[] };
const undo: (() => void)[] = [];

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-totals-"));
    mkdirSync(join(root, ".git"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    daemon = { rows: [], asked: 0, work: [] };
    const project = [
        { kind: "sorting", calls: 2, unreported: 0, refused: 0, ...tokens([9, 9, 9, 9]) },
    ];
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (sent) => {
        if (sent.method === "transform.boundary") return { anchors: [] };
        if (sent.method === "memory.capture.next") return daemon.work.shift() ?? { state: "ready" };
        if (sent.method !== "session.status") return { state: "accepted" };
        daemon.asked += 1;
        if (daemon.status) throw daemon.status;
        return { model_usage: { since_ms: SINCE, session: daemon.rows, project } };
    });
    const route = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockReturnValue(true);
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

// Rejects an opening that asks nothing, one that adds the row again at the first turn's end, and a second Pi on the
// session's file that goes by the entries in its own memory.
it("adds at an opening what the file lacks, and nothing that another Pi on the file has added", async () => {
    const written = await open();
    await written.session.prompt("first");
    const file = written.sessionManager.getSessionFile() as string;
    await close();
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    // A second Pi that has read the file by now, as its memory stands when the first one adds the row.
    const second = SessionManager.open(file, join(root, "sessions"), root);
    const opened = await open(SessionManager.open(file, join(root, "sessions"), root));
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

// Rejects a question to the daemon that no door could use, one where Eidnara folds nothing, and a failed answer that
// fails the turn or adds something.
it("asks the daemon nothing without Pi's door or without folds, and adds nothing behind a failed answer", async () => {
    daemon.rows = [row("faux/faux-model", 1, [1_000, 50, 200, 30])];
    const doorless: ExtensionFactory = (pi) =>
        eidnaraPiExtension(
            new Proxy(pi, {
                get: (api, key) => (key === "appendUsage" ? undefined : Reflect.get(api, key)),
            }),
        );
    for (const [factory, config, status, asks] of [
        [doorless, FOLDS, undefined, false],
        [eidnaraPiExtension, {}, undefined, false],
        [eidnaraPiExtension, FOLDS, new Error("no answer"), true],
    ] as const) {
        daemon = { ...daemon, status, asked: 0 };
        const { session, sessionManager } = await open(undefined, factory, config);
        await session.prompt("first");
        expect([daemon.asked > 0, added(sessionManager.getEntries())]).toEqual([asks, []]);
        await close();
    }
});

// Rejects a reading that Pi's totals never get, and one that is added to another session than the open one.
it("adds a reading of this Pi to the session that is open", async () => {
    const usage = { input: 31, output: 17, cacheRead: 5, cacheWrite: 2, totalTokens: 55 };
    const cost = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };
    const record = {
        kind: "eidnara_extraction",
        provider: "faux",
        model: "faux-model",
        usage: { ...usage, cost },
    };
    const executor = spyOn(memoryCapture, "piMemoryCaptureExecutor").mockImplementation(
        (_ctx, book) => async () => {
            book?.(record);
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
    daemon.work = [{ ...work, ...limits }];
    const { session, sessionManager } = await open();
    await session.prompt("first");
    await __test.settleMemoryCapture();
    expect(added(sessionManager.getEntries())).toEqual([
        ["eidnara_extraction", "faux/faux-model", [31, 17, 5, 2]],
    ]);
});
