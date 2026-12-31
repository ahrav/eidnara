/**
 * What the model gets where a request of Pi begins with the text of an eviction and Eidnara adds nothing to it.
 *
 * Behind each fold Pi's plugin has Pi write a compaction, which takes the folded turns out of the request. Its text is
 * all that is left of them once the plugin serves no history of its own: where a pass is declined, and where the daemon
 * has lost its store. So each message has to stand in that text or behind it. A fold can come in two messages, the
 * history as it was last written anew and the summaries since, and here the last one before the eviction does.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import {
    awaitStore,
    type Binaries,
    body,
    buildBinaries,
    COVERED,
    compactAsEarlierBuild,
    compactionEnd,
    pluginModules,
    segmentRanges,
    startFixture,
    textOf,
    userConfig,
    writeTextSession,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { detectRustModePrereqs, type HermeticHostStack } from "../src/rust-runner/hermetic-host";

type Json = Record<string, unknown>;
interface Entry {
    id: string;
    type: string;
    summary?: string;
    firstKeptEntryId?: string;
    message?: unknown;
}
interface Harness {
    session: { prompt(text: string): Promise<void>; isCompacting: boolean };
    sessionManager: { getBranch(): Entry[] };
    requests: { messages: unknown[] }[];
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
}

const active = detectRustModePrereqs().ok && detectPiPrereqs().ok;
/** How many messages the session has when it is opened. Behind the folded ones there is enough for a run. */
const MET = 110;
/** Each request says that it fills 172,000 tokens of this window, so a run begins wherever there is enough to fold. */
const WINDOW = 200_000;
const USAGE = {
    input: 172_000,
    output: 0,
    cacheRead: 0,
    cacheWrite: 0,
    totalTokens: 172_000,
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
};
const EVICTING = { compaction: { enabled: true, keepRecentTokens: 1 } };
const PI_COMPACTED = "The conversation history before this point was compacted";
const SENTENCE = "The build reads its settings from a file and writes down what it found there. ";

/** The text of message `n`, some 300 tokens long. The seeded store was folded from the first forty by their short one. */
const textFor = (n: number): string => (n > COVERED ? SENTENCE.repeat(19) + body(n) : body(n));
const numberIn = (text: string): number | undefined => {
    const found = /message (\d+) body\s*$/.exec(text)?.[1];
    return found === undefined ? undefined : Number(found);
};

/** Which of the messages 1 to `newest` a request holds neither themselves nor under the heading of a summary. */
function untold(request: { messages: unknown[] } | undefined, newest: number): number[] {
    const told = new Set<number>();
    for (const text of (request?.messages ?? []).map(textOf)) {
        const own = numberIn(text);
        if (own !== undefined) told.add(own);
        for (const range of segmentRanges(text)) {
            const [from, to] = range.split("-").map(Number) as [number, number];
            for (let n = from; n <= to; n += 1) told.add(n);
        }
    }
    return Array.from({ length: newest }, (_, index) => index + 1).filter((n) => !told.has(n));
}

async function eventually(check: () => boolean | Promise<boolean>, what: string): Promise<void> {
    for (const end = Date.now() + 60_000; !(await check()); await Bun.sleep(10))
        if (Date.now() > end) throw new Error(`${what} within a minute`);
}

describe.skipIf(!active)("the text that Pi keeps of folded turns", () => {
    let binaries: Binaries;
    const roots: string[] = [];

    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    /** A session whose last request had summaries behind the history, and which Pi has compacted through these. */
    async function evicted(session: string) {
        const { root, stack } = await startFixture(binaries, [session]);
        roots.push(noteFixtureRoot(root));
        const project = join(root, "project");
        const file = join(root, `${session}.jsonl`);
        const configHome = join(root, "config");
        mkdirSync(project, { recursive: true });
        writeTextSession(file, session, project, MET);
        const lines = readFileSync(file, "utf8").trimEnd().split("\n");
        const entries = lines.map((line) => JSON.parse(line) as { id: string; message?: Json });
        for (const { id, message } of entries) {
            if (!message) continue;
            message.content = [{ type: "text", text: textFor(Number(id.slice(1))) }];
            if (message.role === "assistant") message.usage = USAGE;
        }
        writeFileSync(file, entries.map((entry) => `${JSON.stringify(entry)}\n`).join(""));

        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = configHome;
        let newest = MET;
        let harness: Harness | undefined;
        /** The scripted provider writes an estimate of its own over the usage of each answer. */
        const fillsWindow = (pi: {
            on(event: "message_end", handler: (event: { message: Json }) => unknown): void;
        }): void =>
            pi.on("message_end", ({ message }) =>
                message.role === "assistant"
                    ? { message: { ...message, usage: USAGE } }
                    : undefined,
            );
        const talk = {
            root,
            stack,
            newest: () => newest,
            /** Opens the session's file, as a new process of Pi does, over the daemon of `host`. */
            async open(host: HermeticHostStack): Promise<void> {
                await harness?.dispose();
                userConfig(configHome, host.connectionFile);
                extension.__test.clearPiEidnaraActive();
                harness = (await agent.createTestAgentSession({
                    cwd: project,
                    extensionFactories: [fillsWindow, extension.default],
                    sessionManager: agent.openSessionFile(file, project),
                    contextWindow: WINDOW,
                    settings: EVICTING,
                })) as Harness;
            },
            /**
             * One turn, whose prompt has `more` sentences than another. The texts of the request, and the messages up to its
             * prompt that it does not tell.
             */
            async turn(more = 0): Promise<{ texts: string[]; lost: number[] }> {
                const pi = harness as Harness;
                const prompt = newest + 1;
                newest += 2;
                const answer = {
                    role: "assistant",
                    content: [{ type: "text", text: textFor(newest) }],
                    api: "anthropic-messages",
                    provider: "anthropic",
                    model: "claude-sonnet-4-5",
                    usage: USAGE,
                    stopReason: "stop",
                    timestamp: Date.now(),
                };
                pi.respond([answer]);
                await compactionEnd(pi.session);
                await pi.session.prompt(SENTENCE.repeat(more) + textFor(prompt));
                const request = pi.requests.at(-1);
                return {
                    texts: (request?.messages ?? []).map(textOf),
                    lost: untold(request, prompt),
                };
            },
            compaction: () =>
                (harness as Harness).sessionManager
                    .getBranch()
                    .filter(({ type }) => type === "compaction")
                    .at(-1),
            /**
             * Closes Pi and leaves its file as an earlier build would have. Returns the messages that Pi's row tells no
             * more. It keeps from the last one under those summaries on, so that one is not among them.
             */
            async leftByEarlierBuild(): Promise<number[]> {
                await harness?.dispose();
                harness = undefined;
                const written = readFileSync(file, "utf8").trimEnd().split("\n");
                const entries = written.map((line) => JSON.parse(line) as Json);
                const since = segmentRanges(compactAsEarlierBuild(entries));
                writeFileSync(file, entries.map((entry) => `${JSON.stringify(entry)}\n`).join(""));
                const from = Number(since[0]?.split("-")[0]);
                const end = Number(since.at(-1)?.split("-")[1]);
                return Array.from({ length: end - from }, (_, index) => from + index);
            },
            async close(): Promise<void> {
                await harness?.dispose();
                harness = undefined;
                if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
                else process.env.XDG_CONFIG_HOME = saved;
            },
        };
        try {
            await talk.open(stack);
            for (let turns = 0; turns < 40; turns += 1) {
                const { texts, lost } = await talk.turn();
                expect(lost).toEqual([]);
                const since = segmentRanges(texts[1] ?? "").at(-1);
                await eventually(
                    async () => !(await stack.historySummarizerLive()),
                    "no run ended",
                );
                if (since === undefined) continue;
                expect(texts[1]).toStartWith("<session-history-since>");
                const end = Number(since.split("-")[1]);
                const keepsFrom = (): number | undefined => {
                    const branch = (harness as Harness).sessionManager.getBranch();
                    const kept = branch.filter(({ type }) => type === "compaction").at(-1);
                    const first = branch.find(({ id }) => id === kept?.firstKeptEntryId);
                    return numberIn(textOf(first?.message));
                };
                await eventually(() => keepsFrom() === end, `Pi took nothing out up to ${end}`);
                return talk;
            }
            throw new Error("no request had a summary behind the history");
        } catch (error) {
            await talk.close();
            await stack.stop();
            throw error;
        }
    }

    it("tells every message where a pass is declined", async () => {
        const talk = await evicted("pi-declined");
        try {
            // The plugin declines a pass that the daemon does not answer.
            await talk.stack.stop();
            const { texts, lost } = await talk.turn();
            expect(texts[0]).toStartWith(PI_COMPACTED);
            expect(lost).toEqual([]);
        } finally {
            await talk.close();
            await talk.stack.stop().catch(() => undefined);
        }
    }, 300_000);

    it("tells every message again once Pi has compacted anew what an earlier build left", async () => {
        const talk = await evicted("pi-earlier-build");
        const { root, stack } = talk;
        const comesBack = async (): Promise<void> => {
            await stack.restartHost();
            await awaitStore(stack, root);
            await talk.open(stack);
        };
        try {
            const cut = await talk.leftByEarlierBuild();
            expect(cut).not.toEqual([]);
            // Where the daemon does not answer, the row is all there is. An answered pass can already mend it, so none stands
            // ahead of this one.
            await talk.open(stack);
            await stack.crashHost();
            expect((await talk.turn()).lost).toEqual(cut);
            // It has every summary, so nothing is missing while it answers.
            await comesBack();
            const before = talk.compaction()?.id;
            // With 50,000 characters more behind its row, Pi compacts again.
            expect((await talk.turn(640)).lost).toEqual([]);
            await eventually(() => talk.compaction()?.id !== before, "Pi wrote no other row");
            await stack.crashHost();
            expect((await talk.turn()).lost).toEqual([]);
        } finally {
            await talk.close();
            await stack.stop();
        }
    }, 600_000);

    it("tells every message where the session's file is opened over a daemon that never saw it", async () => {
        const talk = await evicted("pi-elsewhere");
        try {
            await talk.stack.stop();
            const fresh = await startFixture(binaries, [], talk.root);
            try {
                await talk.open(fresh.stack);
                const { texts, lost } = await talk.turn();
                // The new daemon's own history is empty, and Pi's row stands behind it.
                expect(texts[0]).toStartWith("<session-history>");
                expect(segmentRanges(texts[0] ?? "")).toEqual([]);
                expect(texts.filter((text) => text.includes(PI_COMPACTED))).toHaveLength(1);
                expect(lost).toEqual([]);
            } finally {
                await talk.close();
                await fresh.stack.stop();
            }
        } finally {
            await talk.close();
            await talk.stack.stop().catch(() => undefined);
        }
    }, 300_000);
});
