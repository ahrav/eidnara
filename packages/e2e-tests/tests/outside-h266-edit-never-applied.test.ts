import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { MockProvider } from "../src/mock-provider/server";
import { pluginEntryPath, spawnOpencode } from "../src/opencode-runner/spawn";
import { PiRpcClient, type PiRpcEvent } from "../src/pi-runner/rpc-client";
import {
    awaitStore,
    BASE_MS,
    type Binaries,
    body,
    buildBinaries,
    COVERED,
    compactAsEarlierBuild,
    pluginModules,
    segmentRanges,
    startFixture as startSeededFixture,
    textOf,
    userConfig,
    writeTextSession,
} from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import {
    buried,
    endOf,
    type Held,
    headings,
    isApplied,
    numbersUnder,
    type Request,
    ranges,
    type Segment,
    strangers,
    tellsHistory,
    unnamed,
    untold,
} from "../src/whole-history";
import { Pairs, type SILENT, Walk } from "../src/whole-history-walks";

type Json = Record<string, unknown>;

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const active = rust.ok && pi.ok;
/** Enough one-block messages to pass the 400 blocks that a plugin sends where the daemon knows no anchor. */
const LONG = 500;
const EVICTING = { compaction: { enabled: true, keepRecentTokens: 1 } };
/** Pi refuses every compaction that keeps fewer tokens than this, so the row of an eviction is never written. */
const NEVER_EVICTING_PI = { compaction: { enabled: true, keepRecentTokens: 100_000_000 } };
interface PiContext {
    sessionManager: { buildSessionProjection(): { messages: unknown[] } };
}

/**
 * `plain` is one text for each message, by turns of the user and the assistant, which the seeded
 * store was folded from. `tools` is turns of five: a prompt, steps of the assistant with two tool
 * calls each, and an answer.
 */
type Shape = "plain" | "tools";

/**
 * A run begins by the pressure of the window from 85 percent on, and over so much text alone as stands ahead of the
 * newest 10,000 tokens. So a conversation that is `full` has long messages and says this of its window at each request.
 * That is 86 percent for OpenCode's plugin, and 90 for Pi's, which keeps room for the answer. Another conversation has
 * messages of some five tokens and no usage, and a run begins there at the cap of its blocks.
 */
const FULL_WINDOW = { limit: 200_000, input: 172_000 };
/** The same of a smaller model. A branch that filled the larger one counts for more than this one takes. */
const SMALLER_WINDOW = { limit: 150_000, input: 127_500 };
const SMALLER = "claude-haiku-4-5";
/**
 * Windows that the whole conversation is longer than by its own text, and a folded one is not. They are as full as the
 * others at the first request, and behind it as full as the request before was long, so not each request folds.
 */
const SHORT_WINDOW = {
    opencode: { limit: 70_000, input: 60_200, isCounted: true },
    pi: { limit: 100_000, input: 86_000, isCounted: true },
};
interface Window {
    limit: number;
    input: number;
    isCounted?: boolean;
}
const SENTENCE = "The build reads its settings from a file and writes down what it found there. ";
/** The text of message `n`, some `tokens` long. The seeded store knows the first forty by their short one. */
const textFor = (n: number, tokens: number): string =>
    n > COVERED ? SENTENCE.repeat(Math.round(tokens / 16)) + body(n) : body(n);

/** How many tokens these texts have, by what the sentence that they repeat has. */
const tokensOf = (texts: readonly string[]): number =>
    Math.round((texts.reduce((sum, { length }) => sum + length, 0) * 16) / SENTENCE.length);

/** Which moves the walks of this file made, and from which states. */
const PAIRS = new Pairs();

/** What each request of one conversation left untold. */
class Findings {
    /** Where the list changes: the messages held then, and the numbers that the request leaves untold. */
    readonly losses: string[] = [];
    /** The same of each request right behind a move to another branch. It can show the summaries as they stood (D78). */
    readonly lossesAtMoves: string[] = [];
    /** The summaries of another branch that a later request shows. */
    readonly strangers: string[] = [];
    /** The summaries that a request leaves out without a word of it, or with a wrong number of them. */
    readonly unnamed: string[] = [];
    /** The same in the store behind each request, once one of this branch stands above it. Right behind a move as well. */
    readonly buried: string[] = [];
    /** The lengths at which the harness's own array went out, where Eidnara's history was expected. */
    readonly plain: number[] = [];
    /**
     * Of the newest request: its raw messages, size and losses, whether this pass applied, and the history it carried.
     */
    newest = {
        themselves: 0,
        tokens: 0,
        lost: "",
        isApplied: false,
        isFolded: false,
        isBare: false,
    };
    requests = 0;
    /** One row a request: what the model was sent, beside the harness's store and the daemon's summaries. */
    readonly rows: Json[] = [];
    /** Messages that a request held twice, and messages that it held themselves and under a summary it shows. */
    readonly twice: string[] = [];
    readonly beside: string[] = [];
    /** The outage drill observes each request, even when one move makes more than one. */
    observeRequest?: ((tokens: number, applied: boolean) => void) | undefined;
    /** What the user was told of each wait, by its key in the plugin. */
    readonly waits: string[] = [];
    /** Every notice that the harness showed the user, where the case gave it an interface. */
    readonly notices: string[] = [];
    /** The headings of the summaries in the newest request. */
    #shown: readonly string[] = [];
    #last = "";
    #hasMoved = false;
    readonly #walk = new Walk(PAIRS);

    /** A move ahead of the next request that the conversation does not show. */
    told(move: (typeof SILENT)[number]): void {
        this.#walk.told(move);
    }

    /** The next request is of another branch than the one before it. */
    moved(): void {
        this.#hasMoved = true;
    }

    /**
     * Whether the newest request shows a summary of `stored` that ends on a message of `talk` behind number `from`. While
     * no request has shown one, the daemon drops it by itself once it meets another branch.
     */
    shows(talk: readonly Held[], stored: readonly Segment[], from: number): boolean {
        return stored.some(
            (segment) =>
                this.#shown.includes(segment.range) && (endOf(talk, segment)?.n ?? from) > from,
        );
    }

    /** `length` is how many messages the harness holds, of all those in `talk`. */
    add(
        length: number,
        talk: readonly Held[],
        request: Request,
        stored: Segment[],
        applied?: boolean,
        rawList: readonly number[] = [],
    ): void {
        this.requests += 1;
        this.#walk.request(talk, request, stored);
        this.#shown = headings(request);
        const lost = ranges(untold(talk, request, stored));
        const others = strangers(talk, request, stored);
        const below = buried(talk, stored);
        if (below.length > 0) this.buried.push(`at ${length}: ${below.join(", ")}`);
        const silent = unnamed(request, stored, talk, this.#hasMoved);
        if (silent.length > 0) this.unnamed.push(`at ${length}: ${silent.join(", ")}`);
        if (this.#hasMoved) {
            if (lost) this.lossesAtMoves.push(`at ${length}: ${lost}`);
            this.#last = "";
        } else {
            if (lost !== this.#last) this.losses.push(`at ${length}: ${lost || "none"}`);
            this.#last = lost;
            if (others.length > 0) this.strangers.push(`at ${length}: ${others.join(", ")}`);
        }
        this.#hasMoved = false;
        const isFolded = isApplied(request);
        if (!isFolded) this.plain.push(length);
        const isBare = !tellsHistory(request) && stored.some((row) => endOf(talk, row));
        this.newest = {
            themselves: request.raw.size,
            tokens: tokensOf(request.texts),
            lost,
            isApplied: applied ?? isFolded,
            isFolded,
            isBare,
        };
        this.observeRequest?.(this.newest.tokens, this.newest.isApplied);
        const doubled = [...new Set(rawList.filter((n, at) => rawList.indexOf(n) !== at))];
        if (doubled.length > 0) this.twice.push(`at ${length}: ${ranges(doubled)}`);
        const shownRows = stored.filter(
            ({ range, archive }) => !archive && this.#shown.includes(range),
        );
        // The message that the newest shown summary ends on stays in view by design.
        const kept = endOf(talk, shownRows.at(-1))?.n;
        const under = numbersUnder(talk, shownRows).filter((n) => request.raw.has(n) && n !== kept);
        if (under.length > 0) this.beside.push(`at ${length}: ${ranges(under)}`);
        this.rows.push({
            held: length,
            applied: applied ?? isFolded,
            folded: isFolded,
            bare: isBare,
            raw: ranges([...request.raw].filter((n) => n > 0).sort((a, b) => a - b)),
            rows: [...request.raw].filter((n) => n < 0).length,
            shown:
                this.#shown.length === 0
                    ? ""
                    : `${this.#shown[0]}..${this.#shown.at(-1)} (${this.#shown.length})`,
            stored:
                stored.length === 0
                    ? ""
                    : `${stored[0]?.range}..${stored.at(-1)?.range} (${stored.length})`,
            lost,
            twice: ranges(doubled),
            beside: ranges(under),
            strangers: others.join(","),
            tokens: this.newest.tokens,
            ...(process.env.H266_DUMP
                ? { texts: request.texts.slice(0, 3).map((text) => text.slice(0, 600)) }
                : {}),
        });
    }
}

/** Every summary of the session that the daemon stores, oldest first. */
async function storedSegments(
    stack: HermeticHostStack,
    identity: { project_root: string; harness: string; session: string },
): Promise<Segment[]> {
    const rows: Segment[] = [];
    for (let after = -1; ; ) {
        const page = (await stack.contextRequest(identity, {
            method: "session.status",
            session_id: identity.session,
            include_history_segments_after_seq: after,
        })) as {
            history_segments: {
                sequence: number;
                start_message: number;
                end_message: number;
                start_message_id: string;
                end_message_id: string;
                episode_type: string | null;
                importance: number;
            }[];
        };
        for (const row of page.history_segments) {
            after = row.sequence;
            rows.push({
                range: `${row.start_message}-${row.end_message}`,
                start: row.start_message_id,
                end: row.end_message_id,
                archive: row.episode_type === "archive",
                importance: row.importance,
            });
        }
        if (page.history_segments.length === 0) return rows;
    }
}

/**
 * Throws unless a request over `length` messages can begin a run behind the newest stored summary, by its number: the
 * window is full by its tokens or by its blocks, and the conversation goes on behind that number. A return asks no more
 * than an edit where it cannot.
 */
async function assertRunIsDue(
    stack: HermeticHostStack,
    identity: { project_root: string; harness: string; session: string },
    length: number,
): Promise<void> {
    const { usage } = (await stack.contextRequest(identity, {
        method: "session.status",
        session_id: identity.session,
    })) as { usage?: { current_total_input_tokens?: number; context_limit_tokens?: number } };
    const { current_total_input_tokens: input = 0, context_limit_tokens: limit = 0 } = usage ?? {};
    const last = (await storedSegments(stack, identity)).at(-1)?.range.split("-")[1];
    const isFull = input / limit >= 0.85 || length - Number(last) >= 800;
    if (!isFull || last === undefined || Number(last) >= length)
        throw new Error(
            `no run is due: ${input} of ${limit} tokens, ${length} messages, summaries to ${last}`,
        );
}

/** Waits until no summary is under way, so that what the next request holds does not hang on the machine. */
async function settled(stack: HermeticHostStack): Promise<void> {
    for (const end = Date.now() + 60_000; await stack.historySummarizerLive(); await Bun.sleep(5))
        if (Date.now() > end) throw new Error("a summary did not end");
}

type Send = (request: () => Promise<unknown>) => Promise<unknown>;

/** A conversation of OpenCode: the array of its messages through the plugin's transform, over the daemon. */
async function openCodeTalk(
    stack: HermeticHostStack,
    session: string,
    project: string,
    shape: Shape,
    {
        subagent = false,
        isFull = false,
        window = FULL_WINDOW,
        protectedTags,
        executeThresholdPercentage,
    }: {
        subagent?: boolean;
        isFull?: boolean;
        window?: Window;
        protectedTags?: number;
        executeThresholdPercentage?: number;
    } = {},
) {
    const text = (n: number) => textFor(n, isFull ? 100 : 0);
    const { adapter, transport, maps, limits } = await pluginModules();
    // The suite's process is one of Pi for the plugin, which then looks up no window of OpenCode's models.
    const limit = window.isCounted
        ? spyOn(limits, "resolveTrustedContextLimit").mockReturnValue(window.limit)
        : undefined;
    mkdirSync(project, { recursive: true });
    const identity = { project_root: project, harness: "opencode", session };
    const seen = new Findings();
    let branch: Held[] = [];
    let newest = 0;
    /** What OpenCode's own compaction took away, and the number of the summary that it put there. */
    let gone: Held[] = [];
    let summary: number | undefined;
    let native: boolean | undefined;
    let client:
        | {
              call(args: { method: string }): Promise<unknown>;
              endBackoff(): void;
              disconnect(): void;
          }
        | undefined;
    let transform: {
        run(session: string, output: { messages: unknown[] }): Promise<unknown>;
        turnOver(session: string): void;
    };
    /** Stands between the plugin and the daemon: `before` can lose a request, `after` an answer. */
    let wire: {
        before?: (args: { method: string }) => void | Promise<void>;
        after?: (args: { method: string }, answer: unknown) => unknown;
    } = {};
    /** A second process of OpenCode on the same session, with its own plugin state. */
    let hookLoses = false;
    /** What the hook left of the array at the last request, as it goes to the model. */
    let lastSent: unknown[] = [];
    let spare:
        | { client: typeof client; transform: typeof transform; usages: typeof usages }
        | undefined;
    /** Sends the next request, and each one that nothing else is said of. */
    const sends: Send = (request) => request();
    let send = sends;
    /** Whether the user has picked the smaller model, and the messages that were written while they had. */
    let isSmaller = false;
    const bySmaller = new Set<number>();
    let usages: { set(session: string, usage: unknown): void } | undefined;
    /** The tokens of the last request. */
    let sent = 0;
    /** The provider's counts, by the number of the answer that has one. A request over the window has no answer. */
    const counts = new Map<number, number>();
    let unanswered = 0;
    /** What OpenCode knows of the window of the model that was asked last. */
    const countUsage = (): void => {
        if (!isFull) return;
        const { limit, input, isCounted }: Window = isSmaller ? SMALLER_WINDOW : window;
        const inputTokens = isCounted && sent > 0 ? Math.min(sent, limit) : input;
        const usage = { percentage: (inputTokens / limit) * 100, inputTokens };
        usages?.set(session, { usage, updatedAt: Date.now() });
    };

    /** The place of message `n` in its turn: the prompt is 0 and, with tools, the answer 4. */
    const place = (n: number) => (shape === "plain" ? (n - 1) % 2 : (n - 1) % 5);
    const message = ({ id, n }: Held) => {
        const user = place(n) === 0;
        const calls = shape === "tools" && !user && place(n) < 4 ? [1, 2] : [];
        const created = BASE_MS + n * 1_000;
        return {
            info: {
                id,
                sessionID: session,
                role: user ? "user" : "assistant",
                time: { created, ...(counts.has(n) ? { completed: created } : {}) },
                ...(counts.has(n)
                    ? {
                          finish: "stop",
                          tokens: {
                              input: counts.get(n),
                              output: 0,
                              reasoning: 0,
                              cache: { read: 0, write: 0 },
                          },
                      }
                    : {}),
                ...(user
                    ? {}
                    : {
                          providerID: "anthropic",
                          modelID: bySmaller.has(n) ? SMALLER : "claude-sonnet-4-5",
                      }),
            },
            parts: [
                { id: `p${n}`, type: "text", text: text(n) },
                ...calls.map((call) => ({
                    id: `p${n}-${call}`,
                    sessionID: session,
                    messageID: id,
                    type: "tool",
                    callID: `call-${n}-${call}`,
                    tool: "read",
                    state: {
                        status: "completed",
                        input: { filePath: `src/${n}-${call}.ts` },
                        output: `what file ${n}-${call} holds`,
                        title: `src/${n}-${call}.ts`,
                        metadata: {},
                        time: { start: created, end: created + 1 },
                    },
                })),
            ],
        };
    };

    /** What OpenCode puts ahead of the messages that its own compaction keeps. */
    const compaction = (n: number) => {
        const info = { sessionID: session, time: { created: BASE_MS + n * 1_000 } };
        return [
            {
                info: { ...info, id: `c${n}`, role: "user" },
                parts: [{ id: `p${n}-0`, type: "compaction", auto: true }],
            },
            {
                info: {
                    ...info,
                    id: `m${n}`,
                    role: "assistant",
                    parentID: `c${n}`,
                    summary: true,
                    finish: "stop",
                    providerID: "anthropic",
                    modelID: "claude-sonnet-4-5",
                },
                parts: [{ id: `p${n}`, type: "text", text: body(n) }],
            },
        ];
    };

    const talk = {
        seen,
        /** Starts the plugin anew, as a new process of OpenCode does. */
        async restart(compactionOff = false): Promise<void> {
            seen.told("harness anew");
            client?.disconnect();
            const connected = transport.createHostModuleClient(stack.connectionFile);
            client = connected;
            const moduleClient = {
                call: async (args: { method: string }) => {
                    await wire.before?.(args);
                    const answer = (await connected.call(args)) as {
                        history_summarizer?: { no_fire?: string };
                    };
                    if (args.method === "transform")
                        native = answer.history_summarizer?.no_fire === "native_authority";
                    return wire.after ? wire.after(args, answer) : answer;
                },
                endBackoff: () => connected.endBackoff(),
            };
            const contextUsageMap = new maps.BoundedSessionMap(8);
            usages = contextUsageMap;
            countUsage();
            transform = adapter.createRustModeTransform(
                {
                    client: {
                        app: { agents: async () => ({ data: [] }) },
                        session: { get: async () => ({ data: { directory: project } }) },
                    },
                    contextUsageMap,
                    // The product's own share. Without one the history has no bound, and a short window none for it.
                    ...(window.isCounted ? { historyBudgetPercentage: 0.15 } : {}),
                    clearReasoningAge: 50,
                    ...(protectedTags === undefined ? {} : { protectedTags }),
                    ...(executeThresholdPercentage === undefined
                        ? {}
                        : { executeThresholdPercentage }),
                    cacheTtl: "5m",
                    compactionOff,
                    directory: project,
                    sessionDirectoryBySession: new Map(),
                    isSubagentSession: () => subagent,
                    systemPromptHashFor: () => "",
                    onSummaryWait: (_: string, wait: string) => void seen.waits.push(wait),
                },
                { moduleClient, projectRoot: project },
            );
        },
        /** Lets the conversation grow by `count` messages, unasked. */
        wire(next: typeof wire): void {
            wire = next;
        },
        loseHook(loses: boolean): void {
            hookLoses = loses;
        },
        /** Starts a second process of OpenCode beside the first, which stays as it is. */
        async another(): Promise<void> {
            const first = { client, transform, usages };
            client = undefined;
            await talk.restart();
            spare = first;
        },
        /** The other process sends the next requests. */
        swap(): void {
            if (!spare) throw new Error("no second process");
            const now = { client, transform, usages };
            ({ client, transform, usages } = spare);
            spare = now;
        },
        /** The messages of another session, as a fork of OpenCode copies them under ids of its own. */
        adopt(held: readonly Held[]): void {
            branch = held.map(({ n }) => ({ id: `f${n}`, n }));
            newest = Math.max(0, ...held.map(({ n }) => n));
        },
        /** A pass whose answer the daemon gives and the plugin never has: OpenCode's process ends meanwhile. */
        async askAndDie(): Promise<() => Promise<void>> {
            let answered: (() => void) | undefined;
            const isAnswered = new Promise<void>((resolve) => {
                answered = resolve;
            });
            let ends: (() => void) | undefined;
            const isDead = new Promise<void>((resolve) => {
                ends = resolve;
            });
            let isHeld = false;
            wire = {
                after: async (args, answer) => {
                    if (args.method !== "transform" || isHeld) return answer;
                    isHeld = true;
                    answered?.();
                    await isDead;
                    throw new HostCallError("terminal", "the process ended", "connection_closed");
                },
            };
            const pass = transform
                .run(session, { messages: branch.map(message) as unknown[] })
                .catch(() => undefined);
            await Promise.race([isAnswered, Bun.sleep(10_000)]);
            // A process that is gone holds nothing. Here its pass ends once the next process stands.
            return async () => {
                ends?.();
                await pass;
                wire = {};
            };
        },
        write(count: number): void {
            for (let left = count; left > 0; left -= 1) {
                newest += 1;
                branch.push({ id: `m${newest}`, n: newest });
                if (isSmaller) bySmaller.add(newest);
                if (unanswered > 0 && place(newest) > 0) counts.set(newest, unanswered);
                unanswered = 0;
            }
        },
        /** The user picks the other model for what they write from here on. */
        async takes(smaller: boolean): Promise<void> {
            seen.told("model");
            isSmaller = smaller;
            countUsage();
        },
        /** OpenCode asks the model behind a prompt and behind tool results, and not behind an answer. */
        asks: () => place(newest) === 0 || (shape === "tools" && place(newest) < 4),
        /** How many messages OpenCode holds, its own summary among them. */
        length: () => branch.length + (summary === undefined ? 0 : 1),
        /** Takes back what stands behind the first `count` messages, as `/undo` does with the next prompt. */
        undoTo(count: number): void {
            branch = branch.slice(0, count);
            unanswered = 0;
            seen.moved();
        },
        /** The conversation as it stands, for a way back to it. */
        tip: () => ({ branch: [...branch], gone, summary }),
        /**
         * Goes to another branch. OpenCode has the way back behind its own compaction alone, by an undo of that. For the
         * daemon the array is one as Pi sends it from its tree.
         */
        async goTo(tip: { branch: Held[]; gone: Held[]; summary: number | undefined }) {
            ({ gone, summary } = tip);
            branch = [...tip.branch];
            unanswered = 0;
            seen.moved();
        },
        async goOn(): Promise<void> {
            this.write(80);
            await this.ask();
        },
        /** Goes on until a request shows a summary that ends on a message written from here on. */
        async foldsHere(): Promise<void> {
            const from = newest;
            for (let tries = 0; tries < 15; tries += 1) {
                await this.goOn();
                if (seen.shows(branch, await storedSegments(stack, identity), from)) return;
            }
            throw new Error("no request showed a summary of this branch");
        },
        /** OpenCode compacts by itself: a summary of its own stands for all but the newest `keep` messages. */
        compact(keep: number): void {
            newest += 1;
            summary = newest;
            gone = branch.slice(0, -keep);
            branch = branch.slice(-keep);
        },
        /**
         * Goes on until a summary is under way, and holds that one until `release`. Each request from here to there is made
         * over a run that reads the branch as it stood.
         */
        async holdsRun(): Promise<() => Promise<void>> {
            const { blocked } = await stack.backendCounters();
            await stack.blockNextBackendCall();
            for (let tries = 0; tries < 15; tries += 1) {
                this.write(80);
                await this.ask(true);
                for (const end = Date.now() + 1_000; Date.now() < end; await Bun.sleep(10))
                    if ((await stack.backendCounters()).blocked > blocked)
                        return async () => {
                            // The daemon can have ended the run by itself.
                            await stack.releaseBlockedBackendCall();
                            await settled(stack);
                        };
            }
            throw new Error("no run began");
        },
        /** Has `by` send the next request. */
        sendsNext(by: Send): void {
            send = by;
        },
        /**
         * One request over the conversation as it stands. It waits for the run behind it, unless that one is held. Where it
         * `isStopped`, the user presses Escape after a second and types another prompt, and that one's request is looked at.
         * OpenCode lets the first pass run on.
         */
        async ask(isHeld = false, isStopped = false): Promise<void> {
            // A summary of the fixture repeats its messages, and those of a short window would fill it.
            if (window.isCounted)
                await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            const own = summary === undefined ? [] : compaction(summary);
            const array = () => ({ messages: [...own, ...branch.map(message)] as unknown[] });
            let output = array();
            let applied = false;
            const run = async (value: typeof output): Promise<boolean> => {
                const outcome = await transform.run(session, value);
                return (
                    typeof outcome === "object" &&
                    outcome !== null &&
                    "kind" in outcome &&
                    outcome.kind === "applied"
                );
            };
            await send(async () => {
                const first = run(output);
                if (isStopped) {
                    await Bun.sleep(1_000);
                    transform.turnOver(session);
                    this.write(2);
                    output = array();
                    applied = await run(output);
                    await first;
                } else {
                    applied = await first;
                }
            });
            send = sends;
            // A later hook of another plugin puts OpenCode's own array back in the place of what Eidnara made.
            if (hookLoses) output = array();
            // OpenCode's compaction is a row without a block, which has no id for the daemon, and the summary.
            const tells = gone.map(({ n }) => n);
            const rows = own.map(({ info }, index) => ({
                id: index === 0 ? "" : info.id,
                n: summary as number,
                tells,
            }));
            const talk: Held[] = [...gone, ...rows, ...branch];
            const served = new Set(
                output.messages.map((message) => (message as { info?: { id?: string } }).info?.id),
            );
            const raw = new Set(talk.filter(({ id }) => id && served.has(id)).map(({ n }) => n));
            const numbers = new Map(talk.filter(({ id }) => id).map(({ id, n }) => [id, n]));
            const rawList = output.messages.flatMap(
                (message) =>
                    numbers.get((message as { info?: { id?: string } }).info?.id ?? "") ?? [],
            );
            const request = { texts: output.messages.map(textOf), raw };
            lastSent = output.messages;
            sent = tokensOf(request.texts);
            unanswered = window.isCounted && sent <= window.limit ? sent : 0;
            countUsage();
            if (!isHeld) await settled(stack);
            seen.add(
                this.length(),
                talk,
                request,
                await storedSegments(stack, identity),
                applied,
                rawList,
            );
        },
        /** What went to the model at the last request. */
        sent: () => lastSent,
        identity,
        assertRunIsDue: () => assertRunIsDue(stack, identity, branch.length),
        /** Whether the daemon left the conversation to OpenCode's own compaction at the last request. */
        native: () => native,
        recomp: () => {
            seen.told("recomp");
            return stack.contextRequest(identity, {
                method: "session.recomp",
                session_id: session,
                command_id: "c1",
            });
        },
        close(): void {
            limit?.mockRestore();
            client?.disconnect();
        },
    };
    await talk.restart();
    return talk;
}

/** Whether Pi asks for a summary of its own, for its compaction. No turn of the user is in that request. */
const isOfPi = ({ systemPrompt }: PiSession["requests"][number]): boolean =>
    systemPrompt?.includes("context summarization assistant") === true;

interface PiSession {
    session: {
        model?: { provider: string; id: string };
        prompt(text: string): Promise<void>;
        abort(): Promise<void>;
        navigateTree(id: string, options?: { summarize: boolean }): Promise<unknown>;
        setModel(model: unknown): Promise<void>;
    };
    modelRuntime: { getModel(provider: string, id: string): unknown };
    requests: {
        messages: { role?: string; toolCallId?: string }[];
        systemPrompt?: string | undefined;
    }[];
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
}
interface PiEntries {
    getEntries(): { type: string }[];
    getBranch(): {
        type: string;
        id: string;
        message?: { role?: string; toolCallId?: string };
        /** Of a compaction and of what Pi writes of a branch that the user leaves: its text. */
        summary?: string;
        /** Of a compaction: where the messages begin that Pi kept. */
        firstKeptEntryId?: string;
    }[];
    getLeafId(): string | null;
}

/** The number of a message of Pi: a tool result has it in its call, whatever became of its text. */
function numberOf(message: { role?: string; toolCallId?: string } | undefined): number | undefined {
    const text = message?.role === "toolResult" ? message.toolCallId : textOf(message);
    const found = /(?:^call-|message )(\d+)(?: body)?\s*$/.exec(text ?? "")?.[1];
    return found === undefined ? undefined : Number(found);
}

/** A conversation of Pi: its own agent loop over a scripted model, with the plugin as its extension. */
async function piTalk(
    stack: HermeticHostStack,
    session: string,
    root: string,
    shape: Shape,
    {
        met = 0,
        from,
        existing = false,
        extensions = [],
        at,
        startEvent,
        toldBy = [],
        hears = true,
        moreTools = [],
        settings,
        isFull = false,
        hasSmaller = false,
        config,
        window = FULL_WINDOW,
    }: {
        met?: number;
        settings?: Json;
        isFull?: boolean;
        hasSmaller?: boolean;
        config?: Json;
        window?: Window;
        /** The number behind which this process counts its own messages, where two write into one file. */
        from?: number;
        /** The session's file stands already, as another process left it. */
        existing?: boolean;
        /** Extensions that Pi loads behind Eidnara's. */
        extensions?: unknown[];
        /** Where the session's file, its project and the user's configuration stand, where not under the session's name. */
        at?: { file: string; project: string; configHome: string };
        /** How the first start is told to the extensions, as behind a fork. */
        startEvent?: Json;
        /** Summaries of another session whose headings a row of Pi can hold, as behind a fork: what such a row tells. */
        toldBy?: readonly Segment[];
        /** Tools of the plugin that the session may call, beside `read`. */
        moreTools?: string[];
        /** Pi has an interface, and each notice to the user is written down. */
        hears?: boolean;
    } = {},
) {
    /** The prompts of some 10,000 tokens. */
    const long = new Set<number>();
    const text = (n: number) => textFor(n, isFull ? (long.has(n) ? 10_000 : 200) : 0);
    const { agent, extension, ahead } = await pluginModules();
    const waits = Object.entries(ahead.SUMMARY_WAIT_NOTICES as Record<string, string>);
    const project = at?.project ?? join(root, session);
    const configHome = at?.configHome ?? join(root, `${session}-config`);
    const file = at?.file ?? join(root, `${session}.jsonl`);
    const identity = { project_root: project, harness: "pi", session };
    const seen = new Findings();
    mkdirSync(project, { recursive: true });
    userConfig(configHome, stack.connectionFile, config);
    let newest = from ?? met;
    let harness: PiSession | undefined;
    let entries: PiEntries;
    /** What each answer says of the window of the model that is asked. */
    const inputNow = (): number => {
        if (!isFull) return 0;
        if (harness?.session.model?.id === SMALLER) return SMALLER_WINDOW.input;
        const request = window.isCounted
            ? harness?.requests.filter((request) => !isOfPi(request)).at(-1)
            : undefined;
        return request
            ? Math.min(tokensOf(request.messages.map(textOf)), window.limit)
            : window.input;
    };
    /**
     * Whether the next turn is the first behind a move. It calls no tool, as where the user reads the answer: the run that
     * its request began ends ahead of the next one. The request behind a tool call comes sooner, and the daemon then
     * drops what the run says. Of the five numbers of such a turn the three between are of no message.
     */
    let hasMoved = false;
    const sends: Send = (request) => request();
    let send = sends;
    /** Pi's own rows by the id of their entry, with their text: its compactions, and what it wrote of a branch. */
    const rows = new Map<string, { row: Held; summary: string }>();

    const place = (n: number) => (shape === "plain" ? (n - 1) % 2 : (n - 1) % 5);
    const isResult = (n: number) => shape === "tools" && (place(n) === 2 || place(n) === 3);
    const message = (n: number, timestamp: number): Json => {
        const calls = shape === "tools" && place(n) === 1 ? [n + 1, n + 2] : [];
        const input = inputNow();
        const content = [
            { type: "text", text: text(n) },
            ...calls.map((result) => ({
                type: "toolCall",
                id: `call-${result}`,
                name: "read",
                arguments: { path: `m${result}.txt` },
            })),
        ];
        if (place(n) === 0) return { role: "user", content, timestamp };
        if (isResult(n))
            return {
                role: "toolResult",
                toolCallId: `call-${n}`,
                toolName: "read",
                content,
                isError: false,
                timestamp,
            };
        return {
            role: "assistant",
            content,
            api: "anthropic-messages",
            provider: "anthropic",
            model: "claude-sonnet-4-5",
            usage: {
                input,
                output: 0,
                cacheRead: 0,
                cacheWrite: 0,
                totalTokens: input,
                cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
            },
            stopReason: calls.length > 0 ? "toolUse" : "stop",
            timestamp,
        };
    };
    if (!existing)
        writeFileSync(
            file,
            [
                {
                    type: "session",
                    version: 3,
                    id: session,
                    timestamp: new Date(BASE_MS).toISOString(),
                    cwd: project,
                },
                ...Array.from({ length: met }, (_, index) => ({
                    type: "message",
                    id: `m${index + 1}`,
                    parentId: index === 0 ? null : `m${index}`,
                    timestamp: new Date(BASE_MS + (index + 1) * 1_000).toISOString(),
                    message: message(index + 1, BASE_MS + (index + 1) * 1_000),
                })),
            ]
                .map((line) => `${JSON.stringify(line)}\n`)
                .join(""),
        );

    /**
     * The messages on Pi's branch, with each compaction ahead of what Pi kept behind it, as in a
     * request. The text of one keeps its headings whatever becomes of the store, so what they tell is
     * read from the store at the first look behind it.
     */
    const conversation = (stored: readonly Segment[]): Held[] => {
        const path = entries.getBranch();
        const held: Held[] = [];
        for (const { type, id, message, summary = "", firstKeptEntryId } of path) {
            const n = type === "message" ? numberOf(message) : undefined;
            if (n !== undefined) held.push({ id, n });
            let row = rows.get(id)?.row;
            // It has no number and tells of no message that stands on this branch, and has to be told as a message has.
            if (type === "branch_summary" && summary) {
                row ??= { id: `eidnara:branchSummary:${id}`, n: -1 - rows.size };
                rows.set(id, { row, summary });
                held.push(row);
            }
            if (type !== "compaction") continue;
            if (!row) {
                const headings = new Set(segmentRanges(summary));
                const under = [...stored, ...toldBy].filter(({ range }) => headings.has(range));
                row = {
                    id: `eidnara:compactionSummary:${id}`,
                    n: -1 - rows.size,
                    tells: numbersUnder(held, under),
                };
                rows.set(id, { row, summary });
            }
            const first = path.findIndex((entry) => entry.id === firstKeptEntryId);
            const kept = new Set(first < 0 ? [] : path.slice(first).map((entry) => entry.id));
            const place = held.findIndex((message) => kept.has(message.id));
            held.splice(place < 0 ? held.length : place, 0, row);
        }
        return held;
    };
    const stored = () => storedSegments(stack, identity);
    /** The scripted provider writes an estimate of its own over the usage of each answer. */
    const countsUsage = (pi: {
        on(event: "message_end", handler: (event: { message: Json }) => unknown): void;
    }): void => {
        if (!isFull) return;
        pi.on("message_end", ({ message: answer }) => {
            if (answer.role !== "assistant") return undefined;
            // The plugin takes the count of the session's own model. A request over the window has none.
            const model = window.isCounted ? harness?.session.model : undefined;
            const named =
                model && inputNow() < window.limit
                    ? { provider: model.provider, model: model.id }
                    : {};
            return { message: { ...answer, ...named, usage: message(2, 0).usage } };
        });
    };

    const talk = {
        seen,
        /** Starts Pi anew on the session's file. */
        async restart(): Promise<void> {
            seen.told("harness anew");
            await harness?.dispose();
            extension.__test.clearPiEidnaraActive();
            const sessionManager = agent.openSessionFile(file, project);
            entries = sessionManager as PiEntries;
            const saved = process.env.XDG_CONFIG_HOME;
            process.env.XDG_CONFIG_HOME = configHome;
            try {
                harness = (await agent.createTestAgentSession({
                    cwd: project,
                    extensionFactories: [countsUsage, extension.default, ...extensions],
                    ...(startEvent && !harness ? { startEvent } : {}),
                    sessionManager,
                    contextWindow: isFull ? window.limit : 1_000_000,
                    ...(hasSmaller
                        ? {
                              additionalModelId: SMALLER,
                              additionalContextWindow: SMALLER_WINDOW.limit,
                          }
                        : {}),
                    settings,
                    ...(shape === "tools" ? { tools: ["read", ...moreTools] } : {}),
                    ...(window.isCounted || hears
                        ? {
                              ui: {
                                  notify(text: string): void {
                                      seen.notices.push(text);
                                      const wait = waits.find(([, notice]) => notice === text);
                                      if (wait) seen.waits.push(wait[0]);
                                  },
                              },
                          }
                        : {}),
                })) as PiSession;
            } finally {
                if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
                else process.env.XDG_CONFIG_HOME = saved;
            }
        },
        length: () => newest,
        /** Has `by` send the next turn. */
        sendsNext(by: Send): void {
            send = by;
        },
        /**
         * One turn: a prompt and what the model does with it. Each of its requests is looked at. Where it `isStopped`, the
         * user presses Escape a second behind another prompt first. That turn has no answer.
         */
        async turn(
            isLong = false,
            isStopped = false,
            assertStoppedBeforeDispatch = false,
        ): Promise<void> {
            const running = harness as PiSession;
            // A summary of the fixture repeats its messages. Of long ones the history budget leaves the oldest out.
            if (isFull) await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            conversation(await stored());
            const stopped = newest + 1;
            if (isStopped) newest += 2;
            const first = newest + 1;
            if (isLong) long.add(first);
            newest += shape === "tools" ? 5 : 2;
            const calls = shape === "tools" && !hasMoved;
            const answers = calls ? [first + 1, first + 4] : [newest];
            hasMoved = false;
            for (let n = first; n <= newest; n += 1)
                if (isResult(n)) writeFileSync(join(project, `m${n}.txt`), text(n));
            let before = running.requests.length;
            await send(async () => {
                if (isStopped) {
                    const turn = running.session.prompt(text(stopped)).catch(() => undefined);
                    await Bun.sleep(1_000);
                    await running.session.abort();
                    await turn;
                    if (assertStoppedBeforeDispatch)
                        expect(
                            running.requests.slice(before).filter((request) => !isOfPi(request)),
                        ).toHaveLength(0);
                    before = running.requests.length;
                }
                running.respond(answers.map((n) => message(n, Date.now())));
                await running.session.prompt(text(first));
            });
            send = sends;
            await settled(stack);
            const segments = await stored();
            const all = conversation(segments);
            const asked = running.requests.slice(before).filter((request) => !isOfPi(request));
            if (assertStoppedBeforeDispatch)
                expect(
                    asked.map(({ messages }) =>
                        messages.some((message) => numberOf(message) === first),
                    ),
                ).toEqual([true]);
            // Pi keeps its own array on a declined pass. Its saved compaction has a distinct wrapper,
            // so a leading Eidnara history here is an application, not a replay of the last output.
            for (const [index, { messages }] of asked.entries()) {
                const texts = messages.map(textOf);
                const raw = new Set(messages.flatMap((message) => numberOf(message) ?? []));
                for (const { row, summary } of rows.values())
                    if (texts.some((text) => text.includes(summary))) raw.add(row.n);
                // The first request of a turn has to tell its prompt, and one behind the calls their results.
                const newestThen = calls && index > 0 ? first + 3 : first;
                const last = all.findIndex(({ n }) => n === newestThen);
                if (last < 0) throw new Error(`message ${newestThen} is not on Pi's branch`);
                const then = all.slice(0, last + 1);
                const length = then.filter(({ tells }) => !tells).length;
                const rawList = messages.flatMap((message) => numberOf(message) ?? []);
                seen.add(length, then, { texts, raw }, segments, undefined, rawList);
            }
        },
        goOn: () => talk.turn(),
        /**
         * Goes on until a request shows a summary that ends on a message written from here on. Behind an early edit a
         * full window begins a run once there is text ahead of its newest 10,000 tokens, some thirty turns, and an empty
         * one at 800 blocks, some 115 turns of seven.
         */
        async foldsHere(): Promise<void> {
            const from = newest;
            for (let turns = 0; turns < 150; turns += 1) {
                await talk.turn();
                const segments = await stored();
                if (seen.shows(conversation(segments), segments, from)) return;
            }
            throw new Error("no request showed a summary of this branch");
        },
        /** Waits for the row with which Pi takes the folded messages of this branch out of its context. */
        async evicted(): Promise<void> {
            const evicts = () => entries.getBranch().some(({ type }) => type === "compaction");
            for (const end = Date.now() + 10_000; !evicts(); await Bun.sleep(10))
                if (Date.now() > end) throw new Error("Pi evicted nothing");
        },
        /**
         * Goes to the entry `id`. Where that is a prompt, the next one is written in its place. Pi offers at each such
         * step to have the model write down what the user leaves, and puts that text behind the place where they go on.
         */
        async goTo(id: string, summarize = false): Promise<void> {
            const { respond, session: open } = harness as PiSession;
            const text = `Up to message ${newest} the user tried another way.`;
            const said = { ...message(2, Date.now()), content: [{ type: "text", text }] };
            if (summarize) respond([{ ...said, stopReason: "stop" }]);
            await open.navigateTree(id, { summarize });
            const [last] = entries.getBranch().slice(-1);
            if (summarize && !(last?.type === "branch_summary" && last.summary?.includes(text)))
                throw new Error("Pi wrote nothing of the branch that was left");
            hasMoved = true;
            seen.moved();
        },
        /** The user picks the other model. Pi keeps it when they go to another branch. */
        async takes(smaller: boolean): Promise<void> {
            const { modelRuntime, session: open } = harness as PiSession;
            seen.told("model");
            const id = smaller ? SMALLER : "faux-model";
            await open.setModel(modelRuntime.getModel("faux", id));
            if (open.model?.id !== id) throw new Error(`Pi did not take the model ${id}`);
        },
        /** Closes Pi and changes what its file holds: `change` gets every entry, oldest first. */
        async rewrite(change: (entries: Json[]) => void): Promise<void> {
            await harness?.dispose();
            harness = undefined;
            const lines = readFileSync(file, "utf8").trimEnd().split("\n");
            const written = lines.map((line) => JSON.parse(line) as Json);
            change(written);
            writeFileSync(file, written.map((entry) => `${JSON.stringify(entry)}\n`).join(""));
        },
        /**
         * Goes on until Pi has compacted through summaries that came since the history was last written anew, and opens the
         * session as an earlier build would have left it there. Returns the messages that Pi's row tells no more. The last
         * one under these summaries is not among them, since Pi keeps from there on.
         */
        async leftByEarlierBuild(): Promise<number[]> {
            const newestRow = () =>
                entries
                    .getBranch()
                    .filter(({ type }) => type === "compaction")
                    .at(-1);
            const hasSince = () => newestRow()?.summary?.includes("<session-history-since>");
            for (let turns = 0; !hasSince(); turns += 1) {
                if (turns === 60) throw new Error("Pi compacted through no newer summary");
                await talk.turn();
                // Pi compacts behind the turn, once it is idle.
                for (const end = Date.now() + 500; !hasSince() && Date.now() < end; )
                    await Bun.sleep(10);
            }
            const { id } = newestRow() as { id: string };
            const tells = async (): Promise<readonly number[]> => {
                conversation(await stored());
                return rows.get(id)?.row.tells ?? [];
            };
            const whole = await tells();
            await talk.rewrite(compactAsEarlierBuild);
            rows.delete(id);
            await talk.restart();
            const left = new Set(await tells());
            return whole.filter((n) => !left.has(n) && n !== Math.max(...whole));
        },
        /** One turn, behind which Pi writes another row than the newest. */
        async turnThatCompacts(): Promise<void> {
            const rowsNow = () => entries.getBranch().filter(({ type }) => type === "compaction");
            const before = rowsNow().length;
            await talk.turn(true);
            for (const end = Date.now() + 10_000; rowsNow().length === before; await Bun.sleep(10))
                if (Date.now() > end) throw new Error("Pi wrote no row behind the turn");
        },
        /** Closes Pi for ten hours, by the times in its file. */
        sleep: () =>
            talk.rewrite((written) => {
                for (const entry of written) {
                    const at = Date.parse(entry.timestamp as string) - 10 * 3_600_000;
                    entry.timestamp = new Date(at).toISOString();
                }
            }),
        tip: () => entries.getLeafId() as string,
        async assertRunIsDue(): Promise<void> {
            const own = conversation(await stored()).filter(({ tells }) => !tells);
            await assertRunIsDue(stack, identity, own.length);
        },
        async recomp(): Promise<void> {
            seen.told("recomp");
            conversation(await stored());
            await stack.contextRequest(identity, {
                method: "session.recomp",
                session_id: session,
                command_id: "c1",
            });
        },
        close: () => harness?.dispose(),
        identity,
        file,
        project,
        /** The open session of Pi and what its file holds. */
        open: () => ({ harness: harness as PiSession, entries }),
        /** Forgets the open process without a word to it, as a kill does, and leaves its file. */
        abandon(): void {
            harness = undefined;
        },
        /** Counts on from `n`, where another process wrote messages into the file. */
        countFrom(n: number): void {
            newest = n;
        },
    };
    await talk.restart();
    return talk;
}

// Seat outside-h266-system: the edit that was never applied. Each case makes the daemon and a harness disagree about
// an edit of history, sends three more turns, and writes down what the model was sent beside what the harness's own
// store holds and what the daemon holds. Nothing here asserts a product rule: the rows go to a file, and a case fails
// only where it could not be made.
const OUT = process.env.H266_OUT ?? "/home/tsw/research/outside/runs.jsonl";
const ONLY = process.env.H266_ONLY;

/** The newest summary that the daemon holds as shown to the harness, by its last message, or `null`. */
async function renderedEnd(
    stack: HermeticHostStack,
    identity: { project_root: string; harness: string; session: string },
): Promise<string | null> {
    try {
        const page = (await stack.contextRequest(identity, {
            method: "transform.boundary",
            session_id: identity.session,
        })) as { anchors?: { mid: string; sequence: number }[] };
        const [newest] = page.anchors ?? [];
        return newest ? `${newest.mid}#${newest.sequence}` : null;
    } catch (error) {
        return `error: ${String(error)}`;
    }
}

function record(harness: string, way: string, run: number, seen: Findings, extra: Json = {}): void {
    const {
        losses,
        lossesAtMoves,
        strangers,
        unnamed,
        buried,
        plain,
        twice,
        beside,
        waits,
        notices,
    } = seen;
    const line = {
        harness,
        way,
        run,
        requests: seen.requests,
        losses,
        lossesAtMoves,
        strangers,
        unnamed,
        buried,
        plain,
        twice,
        beside,
        waits,
        notices,
        rows: seen.rows,
        ...extra,
    };
    writeFileSync(OUT, `${JSON.stringify(line)}\n`, { flag: "a" });
    const brief = seen.rows
        .map(
            (row) =>
                `${row.applied ? "A" : "-"}${row.folded ? "F" : "-"}${row.bare ? "B" : "-"} raw[${row.raw}]+${row.rows} shown[${row.shown}] stored[${row.stored}] lost[${row.lost}] twice[${row.twice}] beside[${row.beside}] ${row.tokens}t`,
        )
        .join("\n    ");
    console.log(`[h266] ${harness} ${way} run ${run} ${JSON.stringify(extra)}\n    ${brief}`);
}

describe.skipIf(!active)("outside h266: the edit that was never applied", () => {
    let binaries: Binaries;
    const roots: string[] = [];
    const start = async (...seeded: string[]) => {
        const fixture = await startSeededFixture(binaries, seeded);
        roots.push(noteFixtureRoot(fixture.root));
        return fixture;
    };
    const cell = (name: string, body: () => Promise<void>): void => {
        if (ONLY && !name.includes(ONLY)) return;
        it(name, body, 600_000);
    };

    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    for (const run of [1, 2, 3]) {
        cell(`pi base ${run}`, async () => {
            const session = `pi-base-${run}`;
            const { root, stack } = await start(session);
            const talk = await piTalk(stack, session, root, "plain", {
                met: 48 + 2 * run,
                settings: EVICTING,
            });
            try {
                for (let turn = 0; turn < 4; turn += 1) await talk.turn();
                await Bun.sleep(300);
                const rows = talk
                    .open()
                    .entries.getBranch()
                    .filter(({ type }) => type === "compaction");
                record("pi", "base", run, talk.seen, {
                    rendered: await renderedEnd(stack, talk.identity),
                    compactions: rows.map(({ firstKeptEntryId }) => firstKeptEntryId),
                });
            } finally {
                await talk.close();
                await stack.stop();
            }
        });

        cell(`opencode base ${run}`, async () => {
            const session = `oc-base-${run}`;
            const { root, stack } = await start(session);
            const talk = await openCodeTalk(stack, session, join(root, session), "plain");
            try {
                talk.write(49 + 2 * run);
                await talk.ask();
                for (let turn = 0; turn < 3; turn += 1) {
                    talk.write(2);
                    await talk.ask();
                }
                record("opencode", "base", run, talk.seen, {
                    rendered: await renderedEnd(stack, talk.identity),
                });
            } finally {
                talk.close();
                await stack.stop();
            }
        });
    }

    // ---- Pi ----
    const E2E = join(import.meta.dir, "..");
    /** A process of Pi of its own on the session's file, which ends by a signal to itself. */
    const piProcess = async (work: Json): Promise<string> => {
        const child = Bun.spawn(["bun", "test", "tests/outside-h266-pi-child.test.ts"], {
            cwd: E2E,
            env: { ...process.env, H266_CHILD: JSON.stringify(work) },
            stdout: "ignore",
            stderr: "pipe",
        });
        const errors = new Response(child.stderr).text();
        const code = await child.exited;
        const ended = child.signalCode ?? `exit ${code}`;
        if (ended !== "SIGKILL")
            throw new Error(`the process of Pi ended by ${ended}: ${await errors}`);
        return ended;
    };
    /** What Pi's file holds on the branch of `talk`: its compaction rows, by the entry that each keeps from. */
    const piRows = (talk: { open(): { entries: PiEntries } }): string[] =>
        talk
            .open()
            .entries.getBranch()
            .filter(({ type }) => type === "compaction")
            .map(({ firstKeptEntryId }) => String(firstKeptEntryId));
    const piEnd = async (
        way: string,
        run: number,
        talk: Awaited<ReturnType<typeof piTalk>>,
        stack: HermeticHostStack,
        extra: Json = {},
    ): Promise<void> => {
        await Bun.sleep(300);
        record("pi", way, run, talk.seen, {
            rendered: await renderedEnd(stack, talk.identity),
            compactions: piRows(talk),
            ...extra,
        });
    };
    const entryOf = (talk: { open(): { entries: PiEntries } }, n: number): string => {
        const found = talk
            .open()
            .entries.getBranch()
            .find(({ type, message }) => type === "message" && numberOf(message) === n);
        if (!found) throw new Error(`message ${n} is not on Pi's branch`);
        return found.id;
    };

    // W1: Pi's process is killed between the daemon's offer and its own write.
    for (const [run, killAt] of (["request", "before_compact", "compact"] as const).entries()) {
        cell(`pi w1 killed at ${killAt}`, async () => {
            const session = `pi-kill-${killAt}`;
            const { root, stack } = await start(session);
            const at = {
                project: join(root, session),
                configHome: join(root, `${session}-config`),
                file: join(root, `${session}.jsonl`),
            };
            mkdirSync(at.project, { recursive: true });
            userConfig(at.configHome, stack.connectionFile);
            writeTextSession(at.file, session, at.project, 50);
            const ended = await piProcess({
                ...at,
                settings: EVICTING,
                prompt: body(51),
                answer: body(52),
                killAt,
            });
            const left = readFileSync(at.file, "utf8").trimEnd().split("\n");
            const kinds = left.slice(51).map((line) => {
                const entry = JSON.parse(line) as {
                    type: string;
                    customType?: string;
                    message?: { role?: string };
                };
                return (
                    entry.message?.role ??
                    (entry.customType ? `${entry.type}:${entry.customType}` : entry.type)
                );
            });
            const renderedThen = await renderedEnd(stack, {
                project_root: at.project,
                harness: "pi",
                session,
            });
            const talk = await piTalk(stack, session, root, "plain", {
                met: 50,
                existing: true,
                from: 52,
                settings: EVICTING,
            });
            try {
                for (let turn = 0; turn < 3; turn += 1) await talk.turn();
                await piEnd(`w1 killed at ${killAt}`, run + 1, talk, stack, {
                    ended,
                    leftInFile: kinds,
                    renderedAtDeath: renderedThen,
                });
            } finally {
                await talk.close();
                await stack.stop();
            }
        });
    }

    // W2: Pi refuses the edit, or another extension's hook wins over it.
    const losingContext = (pi: {
        on(event: "context", handler: (event: unknown, ctx: PiContext) => unknown): void;
    }): void => {
        pi.on("context", (_event, ctx) => ({
            messages: structuredClone(ctx.sessionManager.buildSessionProjection().messages),
        }));
    };
    const cancelsCompaction = (pi: {
        on(event: "session_before_compact", handler: () => unknown): void;
    }): void => {
        pi.on("session_before_compact", () => ({ cancel: true }));
    };
    const REFUSALS = [
        { name: "pi keeps too little to compact", settings: NEVER_EVICTING_PI, extensions: [] },
        {
            name: "a later context hook puts pi's own messages back",
            settings: EVICTING,
            extensions: [losingContext],
        },
        {
            name: "a later hook cancels the compaction",
            settings: EVICTING,
            extensions: [cancelsCompaction],
        },
    ];
    for (const [run, { name, settings, extensions }] of REFUSALS.entries()) {
        cell(`pi w2 ${name}`, async () => {
            const session = `pi-refuse-${run}`;
            const { root, stack } = await start(session);
            const talk = await piTalk(stack, session, root, "plain", {
                met: 50,
                settings,
                extensions,
            });
            try {
                for (let turn = 0; turn < 4; turn += 1) await talk.turn();
                await piEnd(`w2 ${name}`, run + 1, talk, stack);
            } finally {
                await talk.close();
                await stack.stop();
            }
        });
    }

    // W3: the tree is stepped back just behind the edit, or the session is forked there.
    for (const [run, to] of [51, 45, 39].entries()) {
        cell(`pi w3 back to prompt ${to}`, async () => {
            const session = `pi-back-${to}`;
            const { root, stack } = await start(session);
            const talk = await piTalk(stack, session, root, "plain", {
                met: 50,
                settings: EVICTING,
            });
            try {
                await talk.turn();
                await talk.evicted();
                await talk.goTo(entryOf(talk, to));
                for (let turn = 0; turn < 3; turn += 1) await talk.turn();
                await piEnd(`w3 back to prompt ${to}`, run + 1, talk, stack);
            } finally {
                await talk.close();
                await stack.stop();
            }
        });
    }
    for (const [run, evicts] of [true, false, true].entries()) {
        cell(`pi w3 fork ${run + 1}`, async () => {
            const session = `pi-fork-${run}`;
            const { root, stack } = await start(session);
            const settings = evicts ? EVICTING : NEVER_EVICTING_PI;
            const talk = await piTalk(stack, session, root, "plain", { met: 50, settings });
            try {
                await talk.turn();
                if (evicts) await talk.evicted();
                if (run === 2) await talk.turn();
                const { agent } = await pluginModules();
                // Pi's `/fork` and `/clone` write the branch into a file of its own, under an id of its own.
                const copy = agent.openSessionFile(talk.file, talk.project);
                const forked = copy.createBranchedSession(copy.getLeafId()) as string;
                const id = (
                    JSON.parse(readFileSync(forked, "utf8").split("\n")[0] as string) as {
                        id: string;
                    }
                ).id;
                const fork = await piTalk(stack, id, root, "plain", {
                    met: 50,
                    existing: true,
                    from: talk.length(),
                    settings,
                    toldBy: await storedSegments(stack, talk.identity),
                    at: {
                        file: forked,
                        project: talk.project,
                        configHome: join(root, `${session}-config`),
                    },
                    startEvent: { reason: "fork", previousSessionFile: talk.file },
                });
                try {
                    for (let turn = 0; turn < 3; turn += 1) await fork.turn();
                    await piEnd(
                        `w3 fork (${evicts ? "row written" : "no row"}${run === 2 ? ", a turn later" : ""})`,
                        run + 1,
                        fork,
                        stack,
                        {
                            parentRendered: await renderedEnd(stack, talk.identity),
                        },
                    );
                } finally {
                    await fork.close();
                }
            } finally {
                await talk.close();
                await stack.stop();
            }
        });
    }

    // W4: two processes of Pi hold the same session file.
    for (const run of [1, 2, 3]) {
        cell(`pi w4 two processes ${run}`, async () => {
            const session = `pi-two-${run}`;
            const { root, stack } = await start(session);
            const first = await piTalk(stack, session, root, "plain", {
                met: 50,
                settings: EVICTING,
            });
            let second: Awaited<ReturnType<typeof piTalk>> | undefined;
            const opens = async (): Promise<void> => {
                second = await piTalk(stack, session, root, "plain", {
                    met: 50,
                    existing: true,
                    from: 1050,
                    settings: EVICTING,
                });
            };
            try {
                if (run === 1) await opens();
                await first.turn();
                await first.evicted();
                if (run === 3) await first.turn();
                if (run !== 1) await opens();
                for (let turn = 0; turn < 3; turn += 1) {
                    await second?.turn();
                    await first.turn();
                }
                const opened = [
                    "before the first turn",
                    "behind the first fold and its row",
                    "a turn behind them",
                ][run - 1];
                await piEnd(
                    `w4 two processes, the first (second opened ${opened})`,
                    run,
                    first,
                    stack,
                );
                if (second)
                    await piEnd(
                        `w4 two processes, the second (opened ${opened})`,
                        run,
                        second,
                        stack,
                    );
            } finally {
                await second?.close();
                await first.close();
                await stack.stop();
            }
        });
    }

    /** Stands between Pi's plugin and the daemon until the returned call. */
    const onPiWire = async (hooks: {
        before?: (args: { method: string }) => void | Promise<void>;
        after?: (args: { method: string }, answer: unknown) => unknown;
    }): Promise<() => void> => {
        const { transport } = await pluginModules();
        const original = transport.HostModuleTransport.prototype.call;
        transport.HostModuleTransport.prototype.call = async function wired(
            this: unknown,
            args: { method: string },
        ) {
            await hooks.before?.(args);
            const answer = await original.call(this, args);
            return hooks.after ? hooks.after(args, answer) : answer;
        };
        return () => {
            transport.HostModuleTransport.prototype.call = original;
        };
    };
    const startsAgain = async (stack: HermeticHostStack, root: string): Promise<void> => {
        await (stack as unknown as { startHost(): Promise<void> }).startHost();
        await awaitStore(stack, root);
    };
    const lost = (): never => {
        throw new HostCallError("outcome_unknown", "the answer was lost", "request_deadline");
    };

    // W5: the daemon is started anew between its offer and the next request.
    const DAEMONS5 = [
        "killed and started",
        "ended and started",
        "killed behind its commit, the answer lost with it, and started behind the turn",
    ];
    /** How long the harness waits ahead of each later turn of the third case. */
    const WAITS5 = [0, 2_000, 5_000, 10_000, 20_000, 40_000];
    for (const [run, name] of DAEMONS5.entries()) {
        cell(`pi w5 daemon ${name}`, async () => {
            const session = `pi-daemon-${run}`;
            const { root, stack } = await start(session);
            const talk = await piTalk(stack, session, root, "plain", {
                met: 50,
                settings: EVICTING,
            });
            let restore: (() => void) | undefined;
            try {
                if (run === 2) {
                    let isLost = false;
                    restore = await onPiWire({
                        after: async (args, answer) => {
                            if (args.method !== "transform" || isLost) return answer;
                            isLost = true;
                            await stack.crashHost();
                            return lost();
                        },
                    });
                    talk.sendsNext(async (request) => {
                        await request();
                        await startsAgain(stack, root);
                    });
                }
                await talk.turn();
                if (run === 0) await stack.restartHost();
                if (run === 1) await stack.terminateHost();
                if (run === 0) await awaitStore(stack, root);
                if (run === 1) await startsAgain(stack, root);
                talk.seen.told("daemon anew");
                const back = Date.now();
                const at: number[] = [];
                let applied = 0;
                for (let turn = 0; turn < 9 && applied < 3; turn += 1) {
                    if (run === 2) await Bun.sleep(WAITS5[turn] ?? 0);
                    await talk.turn();
                    at.push(Date.now() - back);
                    if (talk.seen.rows.at(-1)?.applied) applied += 1;
                }
                await piEnd(`w5 daemon ${name}`, run + 1, talk, stack, { msBehindTheStart: at });
            } finally {
                restore?.();
                await talk.close();
                await stack.stop();
            }
        });
    }

    // W6: the harness applies the edit, and the word of it is lost on the way.
    const LOSSES = [
        "the answer of the pass that offers the fold",
        "the request of the next pass",
        "the answer of the next pass",
    ];
    for (const [run, name] of LOSSES.entries()) {
        cell(`pi w6 lost: ${name}`, async () => {
            const session = `pi-lost-${run}`;
            const { root, stack } = await start(session);
            const talk = await piTalk(stack, session, root, "plain", {
                met: 50,
                settings: EVICTING,
            });
            let restore: (() => void) | undefined;
            let passes = 0;
            let losses = 0;
            try {
                restore = await onPiWire({
                    before: (args) => {
                        if (args.method !== "transform") return;
                        passes += 1;
                        if (run === 1 && passes === 2) {
                            losses += 1;
                            throw new HostCallError(
                                "not_sent",
                                "the request was lost",
                                "connection_closed",
                            );
                        }
                    },
                    after: (args, answer) => {
                        if (args.method !== "transform") return answer;
                        if ((run === 0 && passes === 1) || (run === 2 && passes === 2)) {
                            losses += 1;
                            return lost();
                        }
                        return answer;
                    },
                });
                for (let turn = 0; turn < 5; turn += 1) await talk.turn();
                await piEnd(`w6 lost: ${name}`, run + 1, talk, stack, {
                    passes,
                    lostOnTheWire: losses,
                });
            } finally {
                restore?.();
                await talk.close();
                await stack.stop();
            }
        });
    }

    // ---- OpenCode ----
    type OpenCodeTalk = Awaited<ReturnType<typeof openCodeTalk>>;
    const ocEnd = async (
        way: string,
        run: number,
        talk: OpenCodeTalk,
        stack: HermeticHostStack,
        extra: Json = {},
    ): Promise<void> => {
        record("opencode", way, run, talk.seen, {
            rendered: await renderedEnd(stack, talk.identity),
            ...extra,
        });
    };
    const ocTurn = async (talk: OpenCodeTalk): Promise<void> => {
        talk.write(2);
        await talk.ask();
    };
    const ocCell = (
        name: string,
        run: number,
        body: (talk: OpenCodeTalk, stack: HermeticHostStack, root: string) => Promise<unknown>,
    ): void => {
        cell(`opencode ${name}`, async () => {
            const session = `oc-${name.replace(/[^a-z0-9]+/g, "-").slice(0, 40)}`;
            const { root, stack } = await start(session);
            const talk = await openCodeTalk(stack, session, join(root, session), "plain");
            try {
                const extra = await body(talk, stack, root);
                await ocEnd(name, run, talk, stack, (extra as Json | undefined) ?? {});
            } finally {
                talk.close();
                await stack.stop();
            }
        });
    };

    // W1: OpenCode's process ends between the daemon's offer and the request.
    ocCell("w1 killed behind the first request", 1, async (talk) => {
        talk.write(51);
        await talk.ask();
        await talk.restart();
        for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
    });
    ocCell("w1 killed while the pass that offers is under way", 2, async (talk) => {
        talk.write(51);
        const ends = await talk.askAndDie();
        await talk.restart();
        await ends();
        for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
    });
    ocCell("w1 killed a turn behind the offer", 3, async (talk) => {
        talk.write(51);
        await talk.ask();
        await ocTurn(talk);
        await talk.restart();
        for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
    });

    // W2: another plugin's hook wins over the edit, or the answer lacks the field.
    ocCell("w2 a later hook puts opencode's own messages back, each time", 1, async (talk) => {
        talk.loseHook(true);
        talk.write(51);
        await talk.ask();
        for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
    });
    ocCell("w2 a later hook puts them back once", 2, async (talk) => {
        talk.loseHook(true);
        talk.write(51);
        await talk.ask();
        talk.loseHook(false);
        for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
    });
    ocCell("w2 answers that carry no boundary", 3, async (talk) => {
        talk.wire({
            after: (args, answer) => {
                if (args.method !== "transform") return answer;
                const { boundary: _left, ...rest } = answer as Json;
                return rest;
            },
        });
        talk.write(51);
        await talk.ask();
        for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
    });

    // W3: an undo just behind the edit, and a fork there.
    for (const [run, keep] of [46, 40, 38].entries()) {
        ocCell(`w3 undo to ${keep} messages`, run + 1, async (talk) => {
            talk.write(51);
            await talk.ask();
            talk.undoTo(keep);
            for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
        });
    }
    for (const run of [1, 2, 3]) {
        cell(`opencode w3 fork ${run}`, async () => {
            const session = `oc-fork-${run}`;
            const { root, stack } = await start(session);
            const talk = await openCodeTalk(stack, session, join(root, session), "plain");
            const fork = await openCodeTalk(stack, `${session}-copy`, join(root, session), "plain");
            try {
                talk.write(51);
                await talk.ask();
                for (let turn = 1; turn < run; turn += 1) await ocTurn(talk);
                fork.adopt(talk.tip().branch);
                for (let turn = 0; turn < 3; turn += 1) await ocTurn(fork);
                await ocEnd(`w3 fork, ${run} request(s) behind the fold`, run, fork, stack, {
                    parentRendered: await renderedEnd(stack, talk.identity),
                    parentTokens: talk.seen.rows.at(-1)?.tokens,
                });
            } finally {
                talk.close();
                fork.close();
                await stack.stop();
            }
        });
    }

    // W4: two processes of OpenCode on one session, which share its store.
    ocCell("w4 two processes, the second opened behind the fold", 1, async (talk) => {
        talk.write(51);
        await talk.ask();
        await talk.another();
        for (let turn = 0; turn < 6; turn += 1) {
            await ocTurn(talk);
            talk.swap();
        }
    });
    ocCell("w4 two processes, both opened before the first request", 2, async (talk) => {
        await talk.another();
        talk.write(51);
        await talk.ask();
        for (let turn = 0; turn < 6; turn += 1) {
            talk.swap();
            await ocTurn(talk);
        }
    });
    ocCell("w4 two processes, one undoes what the other was shown", 3, async (talk) => {
        talk.write(51);
        await talk.ask();
        await talk.another();
        talk.undoTo(38);
        for (let turn = 0; turn < 6; turn += 1) {
            await ocTurn(talk);
            talk.swap();
        }
    });

    // W5: the daemon is started anew between its offer and the next request.
    for (const [run, name] of DAEMONS5.entries()) {
        ocCell(`w5 daemon ${name}`, run + 1, async (talk, stack, root) => {
            if (run === 2) {
                let isLost = false;
                talk.wire({
                    after: async (args, answer) => {
                        if (args.method !== "transform" || isLost) return answer;
                        isLost = true;
                        await stack.crashHost();
                        return lost();
                    },
                });
                talk.sendsNext(async (request) => {
                    await request();
                    await startsAgain(stack, root);
                });
            }
            talk.write(51);
            await talk.ask();
            if (run === 0) await stack.restartHost();
            if (run === 1) await stack.terminateHost();
            if (run === 0) await awaitStore(stack, root);
            if (run === 1) await startsAgain(stack, root);
            talk.seen.told("daemon anew");
            const back = Date.now();
            const at: number[] = [];
            let applied = 0;
            for (let turn = 0; turn < 9 && applied < 3; turn += 1) {
                if (run === 2) await Bun.sleep(WAITS5[turn] ?? 0);
                await ocTurn(talk);
                at.push(Date.now() - back);
                if (talk.seen.rows.at(-1)?.applied) applied += 1;
            }
            return { msBehindTheStart: at };
        });
    }

    // W6: the word of the edit is lost on the way.
    for (const [run, name] of LOSSES.entries()) {
        ocCell(`w6 lost: ${name}`, run + 1, async (talk) => {
            let passes = 0;
            let losses = 0;
            talk.wire({
                before: (args) => {
                    if (args.method !== "transform") return;
                    passes += 1;
                    if (run === 1 && passes === 2) {
                        losses += 1;
                        throw new HostCallError(
                            "not_sent",
                            "the request was lost",
                            "connection_closed",
                        );
                    }
                },
                after: (args, answer) => {
                    if (args.method !== "transform") return answer;
                    if ((run === 0 && passes === 1) || (run === 2 && passes === 2)) {
                        losses += 1;
                        return lost();
                    }
                    return answer;
                },
            });
            talk.write(51);
            await talk.ask();
            for (let turn = 0; turn < 4; turn += 1) await ocTurn(talk);
            return { passes, lostOnTheWire: losses };
        });
    }

    // W4 once more, with summaries that are made while both processes hold the session.
    const briefOf = (row: Json | undefined): string =>
        row
            ? `${row.applied ? "A" : "-"}${row.folded ? "F" : "-"}${row.bare ? "B" : "-"} raw[${row.raw}]+${row.rows} shown[${row.shown}] stored[${row.stored}] lost[${row.lost}] twice[${row.twice}] beside[${row.beside}] strangers[${row.strangers}] ${row.tokens}t`
            : "no request";
    for (const run of [1, 2, 3]) {
        cell(`pi w4 live ${run}`, async () => {
            const session = `pi-live-${run}`;
            const { root, stack } = await start(session);
            const options = { met: 50, settings: EVICTING, isFull: true };
            const first = await piTalk(stack, session, root, "plain", options);
            let second: Awaited<ReturnType<typeof piTalk>> | undefined;
            const opens = async (): Promise<void> => {
                second = await piTalk(stack, session, root, "plain", {
                    ...options,
                    existing: true,
                    from: 1050,
                });
            };
            const trace: string[] = [];
            const step = async (
                name: string,
                talk: Awaited<ReturnType<typeof piTalk>>,
            ): Promise<void> => {
                const before = (await stack.backendCounters()).started;
                const requests = talk.seen.rows.length;
                await talk.turn();
                const runs = (await stack.backendCounters()).started - before;
                for (const row of talk.seen.rows.slice(requests))
                    trace.push(
                        `${name}: ${briefOf(row)} runs+${runs} rendered=${await renderedEnd(stack, talk.identity)} rows=${piRows(talk).join(",")}`,
                    );
            };
            try {
                if (run !== 2) await opens();
                await first.foldsHere();
                await Bun.sleep(300);
                trace.push(
                    `first folded: ${briefOf(first.seen.rows.at(-1))} rows=${piRows(first).join(",")}`,
                );
                if (run === 2) await opens();
                const other = second as Awaited<ReturnType<typeof piTalk>>;
                if (run === 3) {
                    await other.foldsHere();
                    await Bun.sleep(300);
                    trace.push(
                        `second folded: ${briefOf(other.seen.rows.at(-1))} rows=${piRows(other).join(",")}`,
                    );
                }
                for (let round = 0; round < 4; round += 1) {
                    await step("second", other);
                    await step("first", first);
                }
                const opened = [
                    "before the first turn",
                    "behind the first's summary and row",
                    "before the first turn, and it folds too",
                ][run - 1];
                console.log(`[h266] pi w4 live ${run} (${opened})\n    ${trace.join("\n    ")}`);
                await piEnd(`w4 live, the first (second opened ${opened})`, run, first, stack, {
                    trace,
                });
                await piEnd(`w4 live, the second (opened ${opened})`, run, other, stack);
            } finally {
                await second?.close();
                await first.close();
                await stack.stop();
            }
        });
    }

    cell("opencode w4 live", async () => {
        const session = "oc-live";
        const { root, stack } = await start(session);
        const talk = await openCodeTalk(stack, session, join(root, session), "plain", {
            isFull: true,
        });
        try {
            talk.write(51);
            await talk.ask();
            await talk.another();
            // The second process folds, and the first has seen none of it.
            await talk.foldsHere();
            talk.swap();
            for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
            await talk.foldsHere();
            talk.swap();
            for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
            await ocEnd(
                "w4 live: each process folds while the other holds its older state",
                4,
                talk,
                stack,
            );
        } finally {
            talk.close();
            await stack.stop();
        }
    });

    const storedBrief = async (
        identity: { project_root: string; harness: string; session: string },
        stack: HermeticHostStack,
    ): Promise<string> => {
        const stored = await storedSegments(stack, identity);
        return stored.length === 0
            ? "none"
            : `${stored[0]?.range}..${stored.at(-1)?.range} (${stored.length})`;
    };

    // W4 with a second process of the operating system: Pi in a process of its own holds the file from before the first turn.
    cell("pi w4 real second process", async () => {
        const session = "pi-real-two";
        const { root, stack } = await start(session);
        const first = await piTalk(stack, session, root, "plain", {
            met: 50,
            settings: EVICTING,
            isFull: true,
            hears: true,
        });
        const gate = join(root, "gate");
        if (process.env.H266_DEBUG)
            writeFileSync(process.env.H266_DEBUG, Object.keys(process.env).sort().join("\n"));
        const rounds = 6;
        const child = Bun.spawn(["bun", "test", "tests/outside-h266-pi-child.test.ts"], {
            cwd: E2E,
            env: {
                ...process.env,
                H266_CHILD: JSON.stringify({
                    file: first.file,
                    project: first.project,
                    configHome: join(root, `${session}-config`),
                    settings: EVICTING,
                    killAt: "never",
                    gate,
                    turns: Array.from({ length: rounds }, (_, k) => [
                        body(1051 + 2 * k),
                        body(1052 + 2 * k),
                    ]),
                }),
            },
            stdout: "ignore",
            stderr: "pipe",
        });
        const until = async (path: string, withinMs: number): Promise<void> => {
            for (const end = Date.now() + withinMs; !existsSync(path); await Bun.sleep(20))
                if (Date.now() > end) throw new Error(`${path} was not written`);
        };
        const trace: string[] = [];
        try {
            await until(`${gate}.open`, 60_000);
            await first.foldsHere();
            await Bun.sleep(300);
            trace.push(
                `first folded: ${briefOf(first.seen.rows.at(-1))} stored=${await storedBrief(first.identity, stack)}`,
            );
            for (let k = 0; k < rounds; k += 1) {
                const before = (await stack.backendCounters()).started;
                writeFileSync(`${gate}.${k}`, "");
                await until(`${gate}.${k}.done`, 60_000);
                await settled(stack);
                trace.push(
                    `second, a process of its own: ${readFileSync(`${gate}.${k}.done`, "utf8")} runs+${(await stack.backendCounters()).started - before} stored=${await storedBrief(first.identity, stack)} rendered=${await renderedEnd(stack, first.identity)}`,
                );
                const then = (await stack.backendCounters()).started;
                await first.turn();
                trace.push(
                    `first: ${briefOf(first.seen.rows.at(-1))} runs+${(await stack.backendCounters()).started - then} rendered=${await renderedEnd(stack, first.identity)}`,
                );
            }
            await child.exited;
            if (process.env.H266_CHILD_LOG)
                writeFileSync(process.env.H266_CHILD_LOG, await new Response(child.stderr).text(), {
                    flag: "a",
                });
            console.log(
                `[h266] pi w4 real second process (ended by ${child.signalCode ?? child.exitCode})\n    ${trace.join("\n    ")}`,
            );
            await piEnd("w4 live, the first beside a second process of its own", 5, first, stack, {
                trace,
                secondEndedBy: child.signalCode ?? child.exitCode,
            });
        } finally {
            child.kill("SIGKILL");
            await first.close();
            await stack.stop();
        }
    });

    // What two processes on one session cost, beside one process that takes the same turns alone.
    for (const two of [false, true]) {
        cell(`pi w4 cost ${two ? "two processes" : "one process"}`, async () => {
            const session = `pi-cost-${two ? 2 : 1}`;
            const { root, stack } = await start(session);
            const options = { met: 50, settings: EVICTING, isFull: true, hears: true };
            const first = await piTalk(stack, session, root, "plain", options);
            const second = two
                ? await piTalk(stack, session, root, "plain", {
                      ...options,
                      existing: true,
                      from: 1050,
                  })
                : undefined;
            try {
                await first.foldsHere();
                await Bun.sleep(300);
                const before = await stack.backendCounters();
                const tokens: number[] = [];
                const kept: string[] = [];
                for (let round = 0; round < 20; round += 1) {
                    await second?.turn();
                    await first.turn();
                    tokens.push(Number(first.seen.rows.at(-1)?.tokens));
                    kept.push(String((await storedSegments(stack, first.identity)).length));
                }
                const after = await stack.backendCounters();
                // The prototype's rule, which the tip does not hold: a session that a second process holds says so once
                // in each process, and a session of one process says nothing.
                const said = (seen: Findings): number =>
                    seen.notices.filter((text) =>
                        text.startsWith("This session is open in a second process"),
                    ).length;
                expect([said(first.seen), second ? said(second.seen) : 0]).toEqual(
                    two ? [1, 1] : [0, 0],
                );
                await piEnd(
                    `w4 cost of twenty turns, ${two ? "with a second process that takes a turn before each" : "alone"}`,
                    two ? 2 : 1,
                    first,
                    stack,
                    {
                        summarizerRuns: after.started - before.started,
                        summarizerRunsCompleted: after.completed - before.completed,
                        tokensOfEachRequest: tokens,
                        summariesStoredBehindEachTurn: kept,
                        secondTokens: second?.seen.rows.map(({ tokens }) => tokens),
                        secondNotices: second?.seen.notices,
                    },
                );
            } finally {
                await second?.close();
                await first.close();
                await stack.stop();
            }
        });
    }

    // W3 at a size where the conversation itself is longer than the model's window: the fork has none of the summaries.
    cell("opencode w3 fork of a long session", async () => {
        const session = "oc-fork-long";
        const { root, stack } = await start(session);
        const options = { isFull: true, window: SHORT_WINDOW.opencode };
        const talk = await openCodeTalk(stack, session, join(root, session), "plain", options);
        const fork = await openCodeTalk(
            stack,
            `${session}-copy`,
            join(root, session),
            "plain",
            options,
        );
        try {
            talk.write(LONG + 1);
            for (let request = 0; request < 3; request += 1) await talk.goOn();
            const before = await stack.backendCounters();
            fork.adopt(talk.tip().branch);
            const started = Date.now();
            const ms: number[] = [];
            for (let turn = 0; turn < 4; turn += 1) {
                await ocTurn(fork);
                ms.push(Date.now() - started);
            }
            const after = await stack.backendCounters();
            record(
                "opencode",
                "w3 fork of a session of 741 messages that is longer than its window of 70,000 tokens",
                4,
                fork.seen,
                {
                    rendered: await renderedEnd(stack, fork.identity),
                    parent: briefOf(talk.seen.rows.at(-1)),
                    parentStored: await storedBrief(talk.identity, stack),
                    forkStored: await storedBrief(fork.identity, stack),
                    msOfEachRequest: ms,
                    summarizerRunsForTheFork: after.started - before.started,
                },
            );
        } finally {
            talk.close();
            fork.close();
            await stack.stop();
        }
    });

    // W2 once more for Pi: answers of a daemon that carry no boundary.
    cell("pi w2 answers that carry no boundary", async () => {
        const session = "pi-no-boundary";
        const { root, stack } = await start(session);
        const talk = await piTalk(stack, session, root, "plain", { met: 50, settings: EVICTING });
        const restore = await onPiWire({
            after: (args, answer) => {
                if (args.method !== "transform") return answer;
                const { boundary: _left, ...rest } = answer as Json;
                return rest;
            },
        });
        try {
            for (let turn = 0; turn < 4; turn += 1) await talk.turn();
            await piEnd("w2 answers that carry no boundary", 4, talk, stack);
        } finally {
            restore();
            await talk.close();
            await stack.stop();
        }
    });

    // What the daemon holds as shown right behind an answer that the plugin never had, before any other pass.
    ocCell("record behind a lost answer", 1, async (talk, stack) => {
        const before = await renderedEnd(stack, talk.identity);
        let isLost = false;
        talk.wire({
            after: (args, answer) => {
                if (args.method !== "transform" || isLost) return answer;
                isLost = true;
                return lost();
            },
        });
        talk.write(51);
        await talk.ask();
        return {
            renderedBeforeThePass: before,
            renderedBehindTheLostAnswer: await renderedEnd(stack, talk.identity),
        };
    });
    cell("pi record behind a lost answer", async () => {
        const session = "pi-record";
        const { root, stack } = await start(session);
        const talk = await piTalk(stack, session, root, "plain", { met: 50, settings: EVICTING });
        const before = await renderedEnd(stack, talk.identity);
        let isLost = false;
        const restore = await onPiWire({
            after: (args, answer) => {
                if (args.method !== "transform" || isLost) return answer;
                isLost = true;
                return lost();
            },
        });
        try {
            await talk.turn();
            await piEnd("record behind a lost answer", 1, talk, stack, {
                renderedBeforeThePass: before,
                renderedBehindTheLostAnswer: await renderedEnd(stack, talk.identity),
            });
        } finally {
            restore();
            await talk.close();
            await stack.stop();
        }
    });

    // The same with a summary that was made during the conversation and that no answer has shown yet.
    cell("opencode live record behind a lost answer", async () => {
        const session = "oc-live-record";
        const { root, stack } = await start(session);
        const talk = await openCodeTalk(stack, session, join(root, session), "plain", {
            isFull: true,
        });
        try {
            talk.write(51);
            await talk.ask();
            await talk.foldsHere();
            const before = await renderedEnd(stack, talk.identity);
            const storedBefore = await storedBrief(talk.identity, stack);
            let isLost = false;
            talk.wire({
                after: (args, answer) => {
                    if (args.method !== "transform" || isLost) return answer;
                    isLost = true;
                    return lost();
                },
            });
            await ocTurn(talk);
            const behind = await renderedEnd(stack, talk.identity);
            for (let turn = 0; turn < 3; turn += 1) await ocTurn(talk);
            await ocEnd("live record behind a lost answer", 1, talk, stack, {
                storedBeforeThePass: storedBefore,
                renderedBeforeThePass: before,
                renderedBehindTheLostAnswer: behind,
            });
        } finally {
            talk.close();
            await stack.stop();
        }
    });
    cell("pi live record behind a lost answer", async () => {
        const session = "pi-live-record";
        const { root, stack } = await start(session);
        const talk = await piTalk(stack, session, root, "plain", {
            met: 50,
            settings: EVICTING,
            isFull: true,
        });
        let restore: (() => void) | undefined;
        try {
            await talk.foldsHere();
            await Bun.sleep(300);
            const before = await renderedEnd(stack, talk.identity);
            const storedBefore = await storedBrief(talk.identity, stack);
            const rowsBefore = piRows(talk);
            let isLost = false;
            restore = await onPiWire({
                after: (args, answer) => {
                    if (args.method !== "transform" || isLost) return answer;
                    isLost = true;
                    return lost();
                },
            });
            await talk.turn();
            const behind = await renderedEnd(stack, talk.identity);
            const rowsBehind = piRows(talk);
            for (let turn = 0; turn < 3; turn += 1) await talk.turn();
            await piEnd("live record behind a lost answer", 1, talk, stack, {
                storedBeforeThePass: storedBefore,
                renderedBeforeThePass: before,
                renderedBehindTheLostAnswer: behind,
                rowsBeforeThePass: rowsBefore,
                rowsBehindTheLostAnswer: rowsBehind,
            });
        } finally {
            restore?.();
            await talk.close();
            await stack.stop();
        }
    });

    // Whether the first process is folded again once the second has left.
    cell("pi w4 the second leaves", async () => {
        const session = "pi-leaves";
        const { root, stack } = await start(session);
        const options = { met: 50, settings: EVICTING, isFull: true };
        const first = await piTalk(stack, session, root, "plain", options);
        const second = await piTalk(stack, session, root, "plain", {
            ...options,
            existing: true,
            from: 1050,
        });
        try {
            await first.foldsHere();
            await Bun.sleep(300);
            const tokens: number[] = [];
            const kept: number[] = [];
            const look = async (): Promise<void> => {
                tokens.push(Number(first.seen.rows.at(-1)?.tokens));
                kept.push((await storedSegments(stack, first.identity)).length);
            };
            for (let round = 0; round < 6; round += 1) {
                await second.turn();
                await first.turn();
                await look();
            }
            await second.close();
            const runsBefore = (await stack.backendCounters()).started;
            for (let turn = 0; turn < 14; turn += 1) {
                await first.turn();
                await look();
            }
            await piEnd(
                "w4 six turns each, then the second leaves and the first takes fourteen more",
                6,
                first,
                stack,
                {
                    tokensOfEachRequest: tokens,
                    summariesStoredBehindEachTurn: kept,
                    summarizerRunsBehindTheLeaving:
                        (await stack.backendCounters()).started - runsBefore,
                },
            );
        } finally {
            await first.close();
            await stack.stop();
        }
    });

    // A reduced tool result: what the request holds of it, beside OpenCode's store, which holds it whole.
    /** What the request of `talk` holds of the outputs of the tools of message `id`, and what the daemon has queued. */
    const ocHeld = async (
        talk: OpenCodeTalk,
        stack: HermeticHostStack,
        id: string,
    ): Promise<string> => {
        const sent = talk.sent() as { info?: { id?: string }; parts?: Json[] }[];
        const message = sent.find(({ info }) => info?.id === id);
        const outputs = (message?.parts ?? [])
            .filter((part) => part.type === "tool")
            .map((part) => String((part.state as Json | undefined)?.output).slice(0, 48));
        const status = (await stack.contextRequest(talk.identity, {
            method: "session.status",
            session_id: talk.identity.session,
        })) as { pending_drop_count?: number; tag_count?: number };
        return `${message ? outputs.join(" | ") : "not in the request"} (queued ${status.pending_drop_count})`;
    };
    const ocDrop = (talk: OpenCodeTalk, stack: HermeticHostStack, drop: string, command: string) =>
        stack.contextRequest(talk.identity, {
            method: "agent_drops.append",
            session_id: talk.identity.session,
            drop,
            command_id: command,
        });
    cell("opencode reduce explore", async () => {
        const session = "oc-reduce";
        const { root, stack } = await start();
        const talk = await openCodeTalk(stack, session, join(root, session), "tools", {
            isFull: true,
            protectedTags: 1,
            executeThresholdPercentage: 25,
        });
        try {
            const trace: string[] = [];
            const actions: string[] = [];
            talk.wire({
                after: (args, answer) => {
                    if (args.method === "transform") actions.push(String((answer as Json).action));
                    return answer;
                },
            });
            talk.write(11);
            await talk.ask();
            trace.push(`before the drop: ${await ocHeld(talk, stack, "m2")}`);
            trace.push(
                `the drop's answer: ${JSON.stringify(await ocDrop(talk, stack, "3,4", "h266-1")).slice(0, 300)}`,
            );
            for (let turn = 0; turn < 4; turn += 1) {
                talk.write(5);
                await talk.ask();
                trace.push(
                    `request ${turn + 1} behind the drop: ${await ocHeld(talk, stack, "m2")} ${briefOf(talk.seen.rows.at(-1))} actions=${actions.splice(0).join(",")}`,
                );
            }
            console.log(`[h266] opencode reduce explore\n    ${trace.join("\n    ")}`);
        } finally {
            talk.close();
            await stack.stop();
        }
    });

    /** The newest request of Pi's that is no summary call of its own. */
    const lastRequest = (talk: Awaited<ReturnType<typeof piTalk>>) =>
        talk
            .open()
            .harness.requests.filter((request) => !isOfPi(request))
            .at(-1);
    /** What the newest request holds of the result of tool call `call`, and what the daemon has queued. */
    const piHeld = async (
        talk: Awaited<ReturnType<typeof piTalk>>,
        stack: HermeticHostStack,
        call: string,
    ): Promise<string> => {
        const result = lastRequest(talk)?.messages.find(
            ({ role, toolCallId }) => role === "toolResult" && toolCallId === call,
        );
        const status = (await stack.contextRequest(talk.identity, {
            method: "session.status",
            session_id: talk.identity.session,
        })) as { pending_drop_count?: number };
        const text = result ? textOf(result) : "";
        return `${result ? `${text.slice(0, 40).replace(/\n/g, " ")}.. ${text.length} chars` : "not in the request"} (queued ${status.pending_drop_count})`;
    };
    // A reduced tool result in Pi: the model asks for the drop of the newest result but one tag, the next pass takes
    // the call and its result out of the request, and Pi's file holds both whole. Then the two sides are made to disagree.
    const REDUCED = [
        "and nothing else",
        "and the answer of the pass that applies it is lost",
        "and Pi is started anew behind that pass",
        "and the daemon is started anew behind that pass",
        "and a second process of Pi takes a turn behind that pass",
        "and a second process of Pi that held the file from the start takes a turn behind that pass",
    ];
    for (const [kind, name] of REDUCED.entries()) {
        for (const run of [1, 2, 3]) {
            cell(`pi reduce ${name} ${run}`, async () => {
                const session = `pi-reduce-${kind}-${run}`;
                const { root, stack } = await start();
                const options = {
                    met: 0,
                    settings: NEVER_EVICTING_PI,
                    isFull: true,
                    moreTools: ["eidnara_reduce"],
                    config: { protected_tags: 1, execute_threshold_percentage: 25 },
                };
                const talk = await piTalk(stack, session, root, "tools", options);
                let second: Awaited<ReturnType<typeof piTalk>> | undefined;
                let restore: (() => void) | undefined;
                try {
                    const trace: string[] = [];
                    if (kind === 5)
                        second = await piTalk(stack, session, root, "tools", {
                            ...options,
                            existing: true,
                            from: 1050,
                        });
                    await talk.foldsHere();
                    for (let more = 1; more < run; more += 1) await talk.turn();
                    const results = (lastRequest(talk)?.messages ?? []).filter(
                        ({ role }) => role === "toolResult",
                    );
                    const target = results.at(-1) as { toolCallId?: string };
                    const call = String(target.toolCallId);
                    const inFile = (): string => {
                        const entry = talk
                            .open()
                            .entries.getBranch()
                            .find(
                                ({ message }) =>
                                    message?.role === "toolResult" && message.toolCallId === call,
                            );
                        return entry ? `${textOf(entry.message).length} chars` : "no entry";
                    };
                    trace.push(
                        `before the drop: ${call}: request ${await piHeld(talk, stack, call)}; Pi's file ${inFile()}`,
                    );
                    const tag = /§(\d+)§/.exec(textOf(target))?.[1];
                    const answer = await stack.contextRequest(talk.identity, {
                        method: "agent_drops.append",
                        session_id: session,
                        drop: String(tag),
                        command_id: "h266-1",
                    });
                    trace.push(`the drop of tag ${tag}: ${JSON.stringify(answer).slice(0, 120)}`);
                    if (kind === 1) {
                        let isLost = false;
                        restore = await onPiWire({
                            after: (args, answer) => {
                                if (args.method !== "transform" || isLost) return answer;
                                isLost = true;
                                return lost();
                            },
                        });
                    }
                    const look = async (label: string): Promise<void> => {
                        const row = talk.seen.rows.at(-1);
                        trace.push(
                            `${label}: request ${await piHeld(talk, stack, call)}; Pi's file ${inFile()}; ${row?.applied ? "A" : "-"}${row?.folded ? "F" : "-"} raw[${row?.raw}] shown[${row?.shown}] untold[${row?.lost}]`,
                        );
                    };
                    await talk.turn();
                    await look("turn 1 behind the drop");
                    if (kind === 2) await talk.restart();
                    if (kind === 3) {
                        await stack.restartHost();
                        await awaitStore(stack, root);
                    }
                    if (kind === 4) {
                        second = await piTalk(stack, session, root, "tools", {
                            ...options,
                            existing: true,
                            from: 1050,
                        });
                        await second.turn();
                    }
                    if (kind === 5) await second?.turn();
                    await talk.turn();
                    await look("turn 2");
                    await talk.turn();
                    await look("turn 3");
                    console.log(`[h266] pi reduce ${name} ${run}\n    ${trace.join("\n    ")}`);
                    await piEnd(`reduced tool result ${name}`, run, talk, stack, { trace });
                } finally {
                    restore?.();
                    await second?.close();
                    await talk.close();
                    await stack.stop();
                }
            });
        }
    }

    // What a person meets where the request of one of two processes reaches the model's window: the first process
    // takes long prompts in a window of 100,000 tokens, alone and with a second process that takes a turn before each.
    for (const two of [false, true]) {
        cell(`pi w4 at the window ${two ? "two processes" : "one process"}`, async () => {
            const session = `pi-window-${two ? 2 : 1}`;
            const { root, stack } = await start(session);
            const options = { met: 50, settings: EVICTING, isFull: true, window: SHORT_WINDOW.pi };
            const first = await piTalk(stack, session, root, "plain", options);
            const second = two
                ? await piTalk(stack, session, root, "plain", {
                      ...options,
                      existing: true,
                      from: 1050,
                  })
                : undefined;
            const turns: string[] = [];
            try {
                const before = await stack.backendCounters();
                for (let round = 0; round < 14; round += 1) {
                    await second?.turn();
                    const started = Date.now();
                    let failed = "";
                    await first.turn(true).catch((error) => {
                        failed = ` failed: ${String(error).slice(0, 160)}`;
                    });
                    const row = first.seen.rows.at(-1);
                    turns.push(
                        `${round + 1}: ${row?.applied ? "A" : "-"}${row?.folded ? "F" : "-"}${row?.bare ? "B" : "-"} ${row?.tokens}t raw[${row?.raw}] shown[${row?.shown}] stored ${(await storedSegments(stack, first.identity)).length} in ${Date.now() - started} ms${failed}`,
                    );
                    if (failed) break;
                }
                const after = await stack.backendCounters();
                console.log(
                    `[h266] pi w4 at the window, ${two ? "two processes" : "one process"}\n    ${turns.join("\n    ")}`,
                );
                await piEnd(
                    `w4 at a window of 100,000 tokens, fourteen long prompts, ${two ? "with a second process that takes a turn before each" : "alone"}`,
                    two ? 2 : 1,
                    first,
                    stack,
                    {
                        turns,
                        summarizerRuns: after.started - before.started,
                        firstWaits: first.seen.waits,
                        secondNotices: second?.seen.notices,
                        secondWaits: second?.seen.waits,
                    },
                );
            } finally {
                await second?.close();
                await first.close();
                await stack.stop();
            }
        });
    }

    // Way 4 with the shipped program: two `pi` processes in RPC mode on one session file, as two terminals of one
    // directory give, over a mock provider that reports a nearly full window.
    cell("pi w4 the pi command twice", async () => {
        const session = "pi-cli-two";
        const { root, stack } = await start(session);
        const env = createPiIsolatedEnv();
        const file = join(root, `${session}.jsonl`);
        writeTextSession(file, session, env.workdir, 50);
        const identity = { project_root: env.workdir, harness: "pi", session };
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        const SENTENCES = SENTENCE.repeat(12);
        mock.setDefault({
            text: `${SENTENCES}answered.`,
            usage: { input_tokens: 172_000, output_tokens: 200, cache_creation_input_tokens: 0 },
        });
        const options = {
            env,
            mockProviderURL: baseURL,
            modelContextLimit: 200_000,
            piSettingsExtra: EVICTING,
            sessionFile: file,
            eidnaraConfig: {
                history_summarizer: { model: "fixture/deterministic" },
                host: { connection_file: stack.connectionFile },
                memory: { auto_search: { enabled: false } },
            },
        };
        const first = new PiRpcClient(options);
        const second = new PiRpcClient({ ...options, keepsConfigs: true });
        const notices: Record<string, string[]> = { first: [], second: [] };
        /** One prompt of `who`, and the request that the provider got for it: its first text and its size. */
        const turn = async (who: "first" | "second", n: number): Promise<string> => {
            const rpc = who === "first" ? first : second;
            const marker = `${who} turn ${n}.`;
            const before = (await stack.backendCounters()).started;
            const ended = new Promise<void>((resolve, reject) => {
                const timer = setTimeout(() => reject(new Error(`${marker} did not end`)), 120_000);
                const off = rpc.onEvent((event: PiRpcEvent) => {
                    if (event.type !== "agent_end") return;
                    clearTimeout(timer);
                    off();
                    resolve();
                });
            });
            await rpc.sendCommand("prompt", { message: `${SENTENCES}${marker}` });
            await ended;
            // The eviction runs behind the turn, once Pi is idle.
            await Bun.sleep(400);
            await settled(stack);
            const sent = mock
                .requests()
                .filter(({ body }) =>
                    JSON.stringify(body.messages?.at(-1)?.content ?? "").includes(marker),
                )
                .at(-1);
            const texts = (sent?.body.messages ?? []).map(({ content }) =>
                typeof content === "string"
                    ? content
                    : (content as { text?: string }[]).map(({ text }) => text ?? "").join(""),
            );
            const headings = segmentRanges(texts.slice(0, 2).join("\n")).length;
            const stored = await storedSegments(stack, identity);
            return `${marker} request: ${texts.length} messages, ${texts.join("").length} chars, ${headings} summaries shown, begins "${(texts[0] ?? "").slice(0, 44).replace(/\n/g, " ")}"; runs+${(await stack.backendCounters()).started - before}; stored ${stored.length === 0 ? "none" : `${stored[0]?.range}..${stored.at(-1)?.range} (${stored.length})`}; rendered ${await renderedEnd(stack, identity)}`;
        };
        const trace: string[] = [];
        try {
            for (const [name, rpc] of [
                ["first", first],
                ["second", second],
            ] as const) {
                rpc.onEvent((event: PiRpcEvent) => {
                    const text = JSON.stringify(event);
                    if (event.type === "extension_ui_request" && text.includes("notify"))
                        notices[name]?.push(text.slice(0, 260));
                });
                await rpc.start();
                // Pi answers its state once it has read the file, so both hold it before any turn.
                await rpc.sendCommand("get_state");
            }
            for (let n = 1; n <= 14; n += 1) trace.push(await turn("first", n));
            for (let n = 1; n <= 4; n += 1) {
                trace.push(await turn("second", n));
                trace.push(await turn("first", 14 + n));
            }
            const lines = readFileSync(file, "utf8").trimEnd().split("\n");
            const rows = lines.filter((line) => line.includes('"type":"compaction"')).length;
            console.log(
                `[h266] pi w4 the pi command twice\n    ${trace.join("\n    ")}\n    Pi's file: ${lines.length} lines, ${rows} compaction rows\n    notices: ${JSON.stringify(notices)}`,
            );
            writeFileSync(
                OUT,
                `${JSON.stringify({ harness: "pi", way: "w4 the pi command twice on one session file", run: 1, trace, notices, fileLines: lines.length, compactionRows: rows })}\n`,
                { flag: "a" },
            );
        } finally {
            await first.shutdown().catch(() => undefined);
            await second.shutdown().catch(() => undefined);
            await mock.stop();
            await stack.stop();
            rmSync(env.baseDir, { recursive: true, force: true });
        }
    });

    // OpenCode itself: `opencode serve` with the built plugin, a mock provider and the fixture daemon. A fold is made
    // by pressure, then OpenCode is killed and started anew, the daemon is started anew, and the session is forked.
    cell("opencode serve itself", async () => {
        const h = await RustTestHarness.create({
            modelContextLimit: 30_000,
            eidnaraConfig: {
                history_summarizer: { model: "fixture/deterministic" },
                execute_threshold_percentage: 25,
                protected_tags: 1,
            },
        });
        const trace: string[] = [];
        let turns = 0;
        /** One prompt in `sessionId`, and what the provider got for it. */
        const turn = async (sessionId: string, label: string, tokens = 12_000): Promise<void> => {
            turns += 1;
            const marker = `marker-${turns}-of-${label}`;
            h.mock.setDefault({
                text: `answer to ${marker}`,
                usage: {
                    input_tokens: tokens,
                    output_tokens: 20,
                    cache_creation_input_tokens: 2_000,
                },
            });
            await h.sendPrompt(sessionId, `${marker}: ${h.ballast(1_200)}`);
            await Bun.sleep(300);
            await settled(h.host);
            const wire = h.lastMainWireSerialized();
            const first = JSON.stringify(h.lastMainMessages()[0] ?? "");
            const shown = segmentRanges(first.replace(/\\n/g, "\n"));
            const raw = [
                ...new Set([...wire.matchAll(/marker-(\d+)-of-/g)].map(([, n]) => Number(n))),
            ].sort((a, b) => a - b);
            const identity = {
                project_root: h.env.workdir,
                harness: "opencode",
                session: sessionId,
            };
            const stored = await storedSegments(h.host, identity);
            const pass = h.readRustPasses().at(-1);
            trace.push(
                `${label} turn ${turns}: ${h.lastMainWireBytes()} bytes; history ${first.includes("<session-history></session-history>") ? "empty" : first.includes("<session-history>") ? `${shown.length} summaries (${shown[0] ?? ""}..${shown.at(-1) ?? ""})` : "none"}; markers themselves [${ranges(raw)}]; pass ${pass?.decision}/${pass?.servedFrom}; stored ${stored.length === 0 ? "none" : `${stored[0]?.range}..${stored.at(-1)?.range} (${stored.length})`}; rendered ${await renderedEnd(h.host, identity)}; OpenCode holds ${(await h.listMessages(sessionId)).length} messages`,
            );
        };
        try {
            const sessionId = await h.createSession();
            for (let n = 0; n < 10; n += 1) await turn(sessionId, "grow", 3_000 * (n + 1));
            for (let n = 0; n < 2; n += 1) await turn(sessionId, "folded");
            await h.restart();
            for (let n = 0; n < 3; n += 1) await turn(sessionId, "opencode-anew");
            await h.host.restartHost();
            await awaitStore(h.host, h.env.workdir);
            for (let n = 0; n < 3; n += 1) await turn(sessionId, "daemon-anew");
            const forked = (await (
                h.client as unknown as {
                    session: {
                        fork(args: unknown): Promise<{ data?: { id?: string }; error?: unknown }>;
                    };
                }
            ).session.fork({ path: { id: sessionId }, body: {} })) as {
                data?: { id?: string };
                error?: unknown;
            };
            const forkId = forked.data?.id;
            trace.push(
                `fork: ${forkId ? "a session of its own" : `refused: ${JSON.stringify(forked.error).slice(0, 200)}`}`,
            );
            if (forkId) for (let n = 0; n < 3; n += 1) await turn(forkId, "fork");
            console.log(`[h266] opencode serve itself\n    ${trace.join("\n    ")}`);
            writeFileSync(
                OUT,
                `${JSON.stringify({ harness: "opencode", way: "opencode serve itself: killed and started anew, the daemon anew, a fork", run: 1, trace })}\n`,
                { flag: "a" },
            );
        } finally {
            await h.dispose();
        }
    });

    // Way 2b with OpenCode itself: one plugin listed ahead of Eidnara keeps what OpenCode hands over, and one listed
    // behind it puts that back, so Eidnara's hook loses.
    cell("opencode serve with a hook that wins", async () => {
        const root = join(tmpdir(), `h266-hook-${Date.now()}`);
        mkdirSync(root, { recursive: true });
        const [ahead, behind] = [join(root, "ahead.js"), join(root, "behind.js")];
        writeFileSync(
            ahead,
            `export const Ahead = async () => ({
    "experimental.chat.messages.transform": async (_input, output) => {
        globalThis.__h266Store = structuredClone(output.messages);
    },
});
`,
        );
        writeFileSync(
            behind,
            `export const Behind = async () => ({
    "experimental.chat.messages.transform": async (_input, output) => {
        const kept = globalThis.__h266Store;
        if (Array.isArray(kept)) output.messages.splice(0, output.messages.length, ...kept);
    },
});
`,
        );
        const h = await RustTestHarness.createWithHost(
            {
                modelContextLimit: 30_000,
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    execute_threshold_percentage: 25,
                    protected_tags: 1,
                },
                openCodeConfigExtra: {
                    plugin: [`file://${ahead}`, `file://${pluginEntryPath()}`, `file://${behind}`],
                },
            },
            async ({ dataDir }) =>
                HermeticHostStack.start({
                    dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" } },
                }),
        );
        const trace: string[] = [];
        try {
            const sessionId = await h.createSession();
            const identity = {
                project_root: h.env.workdir,
                harness: "opencode",
                session: sessionId,
            };
            for (let n = 1; n <= 12; n += 1) {
                h.mock.setDefault({
                    text: `answer to marker-${n}-of-hook`,
                    usage: {
                        input_tokens: Math.min(3_000 * n, 26_000),
                        output_tokens: 20,
                        cache_creation_input_tokens: 2_000,
                    },
                });
                await h.sendPrompt(sessionId, `marker-${n}-of-hook: ${h.ballast(1_200)}`);
                await Bun.sleep(300);
                await settled(h.host);
                const first = JSON.stringify(h.lastMainMessages()[0] ?? "");
                const raw = [
                    ...new Set(
                        [...h.lastMainWireSerialized().matchAll(/marker-(\d+)-of-/g)].map(([, m]) =>
                            Number(m),
                        ),
                    ),
                ].sort((a, b) => a - b);
                const stored = await storedSegments(h.host, identity);
                const pass = h.readRustPasses().at(-1);
                trace.push(
                    `turn ${n}: ${h.lastMainWireBytes()} bytes; history ${first.includes("<session-history>") ? "in the request" : "none"}; markers themselves [${ranges(raw)}]; the plugin's pass ${pass?.decision}/${pass?.servedFrom}; stored ${stored.length}; rendered ${await renderedEnd(h.host, identity)}`,
                );
            }
            console.log(`[h266] opencode serve with a hook that wins\n    ${trace.join("\n    ")}`);
            writeFileSync(
                OUT,
                `${JSON.stringify({ harness: "opencode", way: "opencode serve itself, with a plugin behind Eidnara that puts OpenCode's own messages back", run: 1, trace })}\n`,
                { flag: "a" },
            );
        } finally {
            await h.dispose();
            rmSync(root, { recursive: true, force: true });
        }
    });

    // Way 4 with OpenCode itself: a second `opencode serve` on the same data directory takes turns in the same session.
    cell("opencode serve twice on one session", async () => {
        const eidnaraConfig = {
            history_summarizer: { model: "fixture/deterministic" },
            execute_threshold_percentage: 25,
            protected_tags: 1,
        };
        const h = await RustTestHarness.create({ modelContextLimit: 30_000, eidnaraConfig });
        const inner = h as unknown as { mockBaseURL: string; modelId: string; logPath: string };
        const trace: string[] = [];
        let second: Awaited<ReturnType<typeof spawnOpencode>> | undefined;
        let turns = 0;
        try {
            const sessionId = await h.createSession();
            const identity = {
                project_root: h.env.workdir,
                harness: "opencode",
                session: sessionId,
            };
            type Client = {
                session: { prompt(args: unknown): Promise<{ error?: unknown }> };
            };
            const turn = async (who: string, client: Client, tokens: number): Promise<void> => {
                turns += 1;
                const marker = `marker-${turns}-of-${who}`;
                h.mock.setDefault({
                    text: `answer to ${marker}`,
                    usage: {
                        input_tokens: tokens,
                        output_tokens: 20,
                        cache_creation_input_tokens: 2_000,
                    },
                });
                const answer = await client.session.prompt({
                    path: { id: sessionId },
                    body: {
                        model: { providerID: "mock-anthropic", modelID: inner.modelId },
                        parts: [{ type: "text", text: `${marker}: ${h.ballast(1_200)}` }],
                    },
                });
                await Bun.sleep(300);
                await settled(h.host);
                const first = JSON.stringify(h.lastMainMessages()[0] ?? "");
                const shown = segmentRanges(first.replace(/\\n/g, "\n"));
                const raw = [
                    ...new Set(
                        [...h.lastMainWireSerialized().matchAll(/marker-(\d+)-of-/g)].map(([, n]) =>
                            Number(n),
                        ),
                    ),
                ].sort((a, b) => a - b);
                const stored = await storedSegments(h.host, identity);
                trace.push(
                    `${who} turn ${turns}${answer.error ? ` refused: ${JSON.stringify(answer.error).slice(0, 120)}` : ""}: ${h.lastMainWireBytes()} bytes; history ${first.includes("<session-history></session-history>") ? "empty" : first.includes("<session-history>") ? `${shown.length} summaries (..${shown.at(-1) ?? ""})` : "none"}; markers themselves [${ranges(raw)}]; stored ${stored.length === 0 ? "none" : `${stored[0]?.range}..${stored.at(-1)?.range} (${stored.length})`}; rendered ${await renderedEnd(h.host, identity)}; OpenCode holds ${(await h.listMessages(sessionId)).length} messages`,
                );
            };
            const firstClient = h.client as unknown as Client;
            for (let n = 1; n <= 10; n += 1) await turn("first", firstClient, 3_000 * n);
            second = await spawnOpencode({
                mockProviderURL: inner.mockBaseURL,
                existingEnv: h.env,
                modelContextLimit: 30_000,
                modelId: inner.modelId,
                mockApiKey: h.mock.inboundKey,
                eidnaraConfig,
                userHostConnectionFile: h.host.connectionFile,
                extraEnv: { EIDNARA_LOG_PATH: inner.logPath },
            });
            const sdk = await import("@opencode-ai/sdk");
            const secondClient = sdk.createOpencodeClient({
                baseUrl: second.url,
            }) as unknown as Client;
            for (let round = 0; round < 4; round += 1) {
                await turn("second", secondClient, 26_000);
                await turn("first", firstClient, 26_000);
            }
            if (process.env.H266_DUMP)
                for (const message of h.lastMainMessages())
                    trace.push(
                        `      ${message.role}: ${JSON.stringify(message.content)
                            .slice(0, 4000)
                            .replace(/The build reads its settings[^"]*/g, "…")
                            .slice(0, 300)}`,
                    );
            console.log(`[h266] opencode serve twice on one session\n    ${trace.join("\n    ")}`);
            writeFileSync(
                OUT,
                `${JSON.stringify({ harness: "opencode", way: "opencode serve twice on one data directory and one session", run: 1, trace })}\n`,
                { flag: "a" },
            );
        } finally {
            await second?.kill().catch(() => undefined);
            await h.dispose();
        }
    });

    // A prototype of the read-back: Pi hands each extension the provider's payload behind every `context` handler, and
    // the plugin looks there for the first message that it published. With the `pi` command, since the scripted
    // provider of the in-process session fires no such event: Eidnara alone, and with a `context` handler behind it
    // that puts Pi's own messages back.
    for (const losing of [true, false]) {
        cell(`pi command read-back ${losing ? "with a hook that wins" : "alone"}`, async () => {
            const session = `pi-readback-${losing ? 1 : 0}`;
            const { root, stack } = await start(session);
            const env = createPiIsolatedEnv();
            // One extension that loads Eidnara's built one and, where asked, registers a `context` handler behind it.
            mkdirSync(env.pluginDir, { recursive: true });
            writeFileSync(
                join(env.pluginDir, "package.json"),
                JSON.stringify({
                    name: "h266-wrapper",
                    version: "0.0.0",
                    type: "module",
                    pi: { extensions: ["./index.js"] },
                }),
            );
            writeFileSync(
                join(env.pluginDir, "index.js"),
                `import eidnara from ${JSON.stringify(`file://${join(E2E, "../pi-plugin/dist/index.js")}`)};
export default async function (pi) {
    await eidnara(pi);
    if (process.env.H266_LOSING === "1")
        pi.on("context", (_event, ctx) => ({
            messages: structuredClone(ctx.sessionManager.buildSessionProjection().messages),
        }));
}
`,
            );
            const file = join(root, `${session}.jsonl`);
            writeTextSession(file, session, env.workdir, 50);
            const mock = new MockProvider();
            const { baseURL } = await mock.start();
            mock.setDefault({
                text: "answered.",
                usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            const rpc = new PiRpcClient({
                env,
                mockProviderURL: baseURL,
                modelContextLimit: 200_000,
                piSettingsExtra: EVICTING,
                sessionFile: file,
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    host: { connection_file: stack.connectionFile },
                    memory: { auto_search: { enabled: false } },
                },
                extraEnv: losing ? { H266_LOSING: "1" } : {},
            });
            const notices: string[] = [];
            const trace: string[] = [];
            try {
                rpc.onEvent((event: PiRpcEvent) => {
                    if (event.type === "extension_ui_request" && event.method === "notify")
                        notices.push(String(event.message));
                });
                await rpc.start();
                await rpc.sendCommand("get_state");
                for (let n = 1; n <= 4; n += 1) {
                    const marker = `read-back turn ${n}.`;
                    const ended = new Promise<void>((resolve, reject) => {
                        const timer = setTimeout(
                            () => reject(new Error(`${marker} did not end`)),
                            120_000,
                        );
                        const off = rpc.onEvent((event: PiRpcEvent) => {
                            if (event.type !== "agent_end") return;
                            clearTimeout(timer);
                            off();
                            resolve();
                        });
                    });
                    await rpc.sendCommand("prompt", { message: marker });
                    await ended;
                    await Bun.sleep(400);
                    const sent = mock
                        .requests()
                        .filter(({ body }) =>
                            JSON.stringify(body.messages?.at(-1)?.content ?? "").includes(marker),
                        )
                        .at(-1);
                    const texts = (sent?.body.messages ?? []).map(({ content }) =>
                        typeof content === "string"
                            ? content
                            : (content as { text?: string }[])
                                  .map(({ text }) => text ?? "")
                                  .join(""),
                    );
                    trace.push(
                        `turn ${n}: ${texts.length} messages, ${texts.join("").length} chars, begins "${(texts[0] ?? "").slice(0, 40).replace(/\n/g, " ")}"`,
                    );
                }
                console.log(
                    `[h266] pi command read-back, ${losing ? "with a hook that wins" : "alone"}\n    ${trace.join("\n    ")}\n    notices: ${JSON.stringify(notices.map((text) => text.slice(0, 110)))}`,
                );
                writeFileSync(
                    OUT,
                    `${JSON.stringify({ harness: "pi", way: `the pi command with the read-back, ${losing ? "and a context handler behind Eidnara's that puts Pi's own messages back" : "Eidnara alone"}`, run: 1, trace, notices })}\n`,
                    { flag: "a" },
                );
                // The prototype's rule: the user is told once where the request left Pi without what Eidnara published.
                const told = notices.filter((text) =>
                    text.startsWith("This request did not go out as Eidnara prepared it"),
                );
                expect(told).toHaveLength(losing ? 1 : 0);
            } finally {
                await rpc.shutdown().catch(() => undefined);
                await mock.stop();
                await stack.stop();
                rmSync(env.baseDir, { recursive: true, force: true });
            }
        });
    }
});
