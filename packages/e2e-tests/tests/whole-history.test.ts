import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ownSummaryWalk } from "../src/own-summary-walk";
import {
    awaitStore,
    BASE_MS,
    type Binaries,
    body,
    buildBinaries,
    COVERED,
    compactAsEarlierBuild,
    compactionEnd,
    pluginModules,
    segmentRanges,
    startFixture as startSeededFixture,
    textOf,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { detectRustModePrereqs, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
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
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
/** Whether a growing OpenCode conversation is asked about behind each message, and not behind every 29th. */
const EACH = process.env.EIDNARA_E2E_WHOLE_HISTORY === "1";
/**
 * Whether each move is made once more with a slow, a lost and a new daemon. It takes about ten minutes. Without it three
 * moves are made while the daemon is gone.
 */
const LOST = process.env.EIDNARA_E2E_LOST_DAEMON === "1";
const FULL = 1_000;
/** Enough one-block messages to pass the 400 blocks that a plugin sends where the daemon knows no anchor. */
const LONG = 500;
/**
 * Enough for the way back to a branch whose window is full by its blocks alone. That is at 800, and what the summary of
 * the other branch counts for is taken off, some 400. The daemon folds a full one at any fill of the model's window.
 */
const PAST_CAP = 1_300;
/** How many messages a growing conversation has when the harness is started anew, the last time with the daemon. */
const RESTARTS = [97, 160, 420, 700];
const EVICTING = { compaction: { enabled: true, keepRecentTokens: 1 } };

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
    /** The outage drill observes each request, even when one move makes more than one. */
    observeRequest?: ((tokens: number, applied: boolean) => void) | undefined;
    /** What the user was told of each wait, by its key in the plugin. */
    readonly waits: string[] = [];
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

/** What the daemon does while one request is made. A pass of the plugins may take five seconds. */
const DAEMONS = {
    slow: "that stands still for four seconds",
    gone: "that is not there, and is back behind the request, or ten seconds into one that waits",
    anew: "that was started anew since the request before",
} as const;
type Daemon = keyof typeof DAEMONS;

/** Makes `request` with the daemon as `daemon` says, and leaves one that answers. */
async function under(
    stack: HermeticHostStack,
    root: string,
    daemon: Daemon,
    request: () => Promise<unknown>,
): Promise<void> {
    const starts = async (): Promise<void> => {
        await stack.restartHost();
        await awaitStore(stack, root);
    };
    if (daemon === "anew") await starts();
    if (daemon === "gone") await stack.crashHost();
    if (daemon === "slow") await stack.pauseHost();
    const asked = request();
    const isOver = asked.then(
        () => {},
        () => {},
    );
    if (daemon === "slow") {
        await Bun.sleep(4_000);
        await stack.resumeHost();
    }
    if (daemon === "gone") {
        await Promise.race([isOver, Bun.sleep(10_000)]);
        await starts();
    }
    await asked;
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
    }: { subagent?: boolean; isFull?: boolean; window?: Window } = {},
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
                    const answer = (await connected.call(args)) as {
                        history_summarizer?: { no_fire?: string };
                    };
                    if (args.method === "transform")
                        native = answer.history_summarizer?.no_fire === "native_authority";
                    return answer;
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
                    cacheTtl: "5m",
                    compactionOff,
                    reduceOff: compactionOff,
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
            const request = { texts: output.messages.map(textOf), raw };
            sent = tokensOf(request.texts);
            unanswered = window.isCounted && sent <= window.limit ? sent : 0;
            countUsage();
            if (!isHeld) await settled(stack);
            seen.add(this.length(), talk, request, await storedSegments(stack, identity), applied);
        },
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
        isCompacting: boolean;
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
    } = {},
) {
    /** The prompts of some 10,000 tokens. */
    const long = new Set<number>();
    const text = (n: number) => textFor(n, isFull ? (long.has(n) ? 10_000 : 200) : 0);
    const { agent, extension, ahead } = await pluginModules();
    const waits = Object.entries(ahead.SUMMARY_WAIT_NOTICES as Record<string, string>);
    const project = join(root, session);
    const configHome = join(root, `${session}-config`);
    const file = join(root, `${session}.jsonl`);
    const identity = { project_root: project, harness: "pi", session };
    const seen = new Findings();
    mkdirSync(project, { recursive: true });
    userConfig(configHome, stack.connectionFile, config);
    let newest = met;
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
                const under = stored.filter(({ range }) => headings.has(range));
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
                    extensionFactories: [countsUsage, extension.default],
                    sessionManager,
                    contextWindow: isFull ? window.limit : 1_000_000,
                    ...(hasSmaller
                        ? {
                              additionalModelId: SMALLER,
                              additionalContextWindow: SMALLER_WINDOW.limit,
                          }
                        : {}),
                    settings,
                    ...(shape === "tools" ? { tools: ["read"] } : {}),
                    ...(window.isCounted
                        ? {
                              ui: {
                                  notify(text: string): void {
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
                    await compactionEnd(running.session);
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
                await compactionEnd(running.session);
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
                seen.add(length, then, { texts, raw }, segments);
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
            await compactionEnd(open);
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
    };
    await talk.restart();
    return talk;
}

describe.skipIf(!active)("the whole history of a long conversation", () => {
    let binaries: Binaries;
    const roots: string[] = [];
    /** A daemon of its own for each test. `seeded` sessions have their first forty messages folded. */
    const start = async (...seeded: string[]) => {
        const fixture = await startSeededFixture(binaries, seeded);
        roots.push(noteFixtureRoot(fixture.root));
        return fixture;
    };
    /** Each message was told in each request, and each request had Eidnara's history. */
    const expectWhole = (seen: Findings, requests: number): void => {
        expect(seen.lossesAtMoves).toEqual([]);
        expectWholeBehindMoves(seen, requests);
    };
    /** The same, but for the request right behind a move. */
    const expectWholeBehindMoves = (seen: Findings, requests: number): void => {
        const { losses, strangers, unnamed, buried, plain } = seen;
        // In one look, since `buried` tells of a loss one request ahead.
        expect({ losses, strangers, unnamed, buried, plain }).toEqual({
            losses: [],
            strangers: [],
            unnamed: [],
            buried: [],
            plain: [],
        });
        expect(seen.requests).toBeGreaterThanOrEqual(requests);
    };

    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        console.log(`[whole history] pairs of a state and the next move:\n${PAIRS.table()}`);
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    it("keeps the live revisions and proven folds over seeded session changes", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-own-summary-walk-")));
        roots.push(noteFixtureRoot(root));
        await ownSummaryWalk(binaries, root);
    }, 600_000);

    it("is told while an OpenCode conversation grows to a thousand messages, over restarts", async () => {
        const { root, stack } = await start();
        const talk = await openCodeTalk(stack, "oc-grows", join(root, "oc-grows"), "tools");
        try {
            const restarts = [...RESTARTS];
            let asked = 0;
            while (talk.length() < FULL) {
                talk.write(1);
                const due = restarts[0] !== undefined && talk.length() >= restarts[0];
                if (due) {
                    restarts.shift();
                    if (restarts.length === 0) await stack.restartHost();
                    if (restarts.length === 0) talk.seen.told("daemon anew");
                    if (restarts.length === 0) await awaitStore(stack, root);
                    await talk.restart();
                }
                const step = EACH ? 1 : 29;
                if (!talk.asks() || !(due || talk.length() - asked >= step)) continue;
                asked = talk.length();
                await talk.ask();
            }
            expectWhole(talk.seen, EACH ? 600 : 30);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 1_800_000);

    it("is told while a Pi conversation grows to a thousand messages, over restarts", async () => {
        const { root, stack } = await start();
        const talk = await piTalk(stack, "pi-grows", root, "tools");
        try {
            const restarts = [...RESTARTS];
            while (talk.length() < FULL) {
                if (restarts[0] !== undefined && talk.length() >= restarts[0]) {
                    restarts.shift();
                    if (restarts.length === 0) await stack.restartHost();
                    if (restarts.length === 0) talk.seen.told("daemon anew");
                    if (restarts.length === 0) await awaitStore(stack, root);
                    await talk.restart();
                }
                await talk.turn();
            }
            expectWhole(talk.seen, 400);
        } finally {
            await talk.close();
            await stack.stop();
        }
    }, 1_800_000);

    it("is told while an OpenCode conversation grows and each try to summarize it fails", async () => {
        const { root, stack } = await start();
        const talk = await openCodeTalk(stack, "oc-fails", join(root, "oc-fails"), "tools");
        try {
            while (talk.length() < FULL) {
                talk.write(1);
                if (talk.length() % (EACH ? 5 : 30) !== 1) continue;
                await stack.failNextBackendCall();
                await talk.ask();
            }
            // An array that goes out as it is tells every message too, so nothing is asked of that here.
            expect(talk.seen.losses).toEqual([]);
            expect(talk.seen.unnamed).toEqual([]);
            expect(talk.seen.requests).toBeGreaterThanOrEqual(30);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 1_800_000);

    it("is told to a subagent of OpenCode, whose conversation is never folded", async () => {
        const { root, stack } = await start();
        const talk = await openCodeTalk(stack, "oc-child", join(root, "oc-child"), "tools", {
            subagent: true,
        });
        try {
            while (talk.length() < 300) {
                talk.write(1);
                if (talk.length() % 10 === 1) await talk.ask();
            }
            expect(talk.seen.losses).toEqual([]);
            expect(talk.seen.requests).toBeGreaterThanOrEqual(30);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 600_000);

    it("is told where one step of OpenCode carries fifty messages past the edge", async () => {
        const { root, stack } = await start();
        const talk = await openCodeTalk(stack, "oc-leaps", join(root, "oc-leaps"), "plain");
        try {
            for (const count of [399, 50, 2]) {
                talk.write(count);
                await talk.ask();
            }
            expectWhole(talk.seen, 3);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 300_000);

    for (const { where, before, keep } of [
        { where: "ahead of the edge", before: [301], keep: 100 },
        { where: "ahead of the edge and keeps every message", before: [301], keep: 301 },
        { where: "behind the edge", before: [399, 50], keep: 100 },
        // A plugin that has gone over to the newest 400 messages finds the first of them again here.
        { where: "behind the edge and keeps the newest 400", before: [399, 50], keep: 400 },
    ])
        it(`is told behind a compaction that OpenCode makes by itself ${where}, its own summary with it`, async () => {
            const session = `oc-compacts-${before.length}-${keep}`;
            const { root, stack } = await start();
            const talk = await openCodeTalk(stack, session, join(root, session), "plain");
            try {
                for (const count of before) {
                    talk.write(count);
                    await talk.ask();
                }
                talk.compact(keep);
                await talk.ask();
                for (const count of [1, 60, 60, 60, 60, 60, 60]) {
                    talk.write(count);
                    await talk.ask();
                }
                expectWhole(talk.seen, before.length + 8);
            } finally {
                talk.close();
                await stack.stop();
            }
        }, 300_000);

    it("is told where Eidnara meets a long OpenCode conversation in the middle", async () => {
        const { root, stack } = await start();
        const talk = await openCodeTalk(stack, "oc-met", join(root, "oc-met"), "tools");
        try {
            talk.write(FULL);
            for (let request = 0; request < 12; request += 1) {
                do talk.write(1);
                while (!talk.asks());
                await talk.ask();
            }
            expectWhole(talk.seen, 12);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 600_000);

    it("is told where Eidnara meets a long Pi conversation in the middle", async () => {
        const { root, stack } = await start();
        const talk = await piTalk(stack, "pi-met", root, "tools", { met: FULL });
        try {
            for (let turn = 0; turn < 6; turn += 1) await talk.turn();
            expectWhole(talk.seen, 12);
        } finally {
            await talk.close();
            await stack.stop();
        }
    }, 600_000);

    it("is told behind a recomp of a long OpenCode conversation", async () => {
        const { root, stack } = await start("oc-recomp");
        const talk = await openCodeTalk(stack, "oc-recomp", join(root, "oc-recomp"), "plain");
        try {
            talk.write(LONG + 1);
            await talk.ask();
            await talk.recomp();
            for (let request = 0; request < 4; request += 1) {
                talk.write(2);
                await talk.ask();
            }
            expectWhole(talk.seen, 5);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 300_000);

    for (const [name, settings] of [
        ["a long Pi conversation", undefined],
        ["a long Pi conversation whose folded messages were evicted", EVICTING],
    ] as const) {
        const session = settings === undefined ? "whole" : "evicted";

        it(`is told behind a recomp of ${name}`, async () => {
            const { root, stack } = await start(`pi-recomp-${session}`);
            const met = { met: LONG, settings };
            const talk = await piTalk(stack, `pi-recomp-${session}`, root, "plain", met);
            try {
                await talk.turn();
                if (settings) await talk.evicted();
                await talk.turn();
                await talk.recomp();
                for (let turn = 0; turn < 4; turn += 1) await talk.turn();
                expectWhole(talk.seen, 6);
            } finally {
                await talk.close();
                await stack.stop();
            }
        }, 300_000);

        it(`is told on the way back from another first prompt of ${name}`, async () => {
            const { root, stack } = await start(`pi-return-${session}`);
            const met = { met: LONG, settings };
            const talk = await piTalk(stack, `pi-return-${session}`, root, "plain", met);
            try {
                await talk.turn();
                if (settings) await talk.evicted();
                await talk.turn();
                const tip = talk.tip();
                await talk.goTo("m1");
                await talk.turn();
                await talk.turn();
                await talk.goTo(tip);
                for (let turn = 0; turn < 4; turn += 1) await talk.turn();
                expectWhole(talk.seen, 8);
            } finally {
                await talk.close();
                await stack.stop();
            }
        }, 300_000);
    }

    // The other walks go back from a branch too short for a summary of its own, with a window that is far from full. Here
    // each branch has one that a request has shown, so what the user left stands in the store as the newest when they come
    // back, and the request behind the return is one that begins a run. A new walk belongs here once it was red on a daemon
    // that has the fault that it looks for.
    const MOVES = {
        edit: "edits an early prompt",
        fold: "goes on until a summary stands there",
        anew: "starts the harness and the daemon anew",
        back: "goes back to the first branch",
        there: "goes to the branch of the last edit",
        once: "goes back to the first branch for one turn",
        on: "goes on there",
        night: "sleeps a night over it",
        idle: "waits until the provider's cache is cold",
        smaller: "takes a smaller model",
        larger: "takes the larger one again",
    };
    type Move = keyof typeof MOVES;
    interface Talk<Tip> {
        tip(): Tip;
        goTo(tip: Tip): Promise<void>;
        edit(): Promise<void>;
        goOn(): Promise<void>;
        foldsHere(): Promise<void>;
        restart(): Promise<void>;
        takes(smaller: boolean): Promise<void>;
        assertRunIsDue(): Promise<void>;
    }
    const walk = async <Tip>(
        talk: Talk<Tip>,
        moves: Move[],
        anew: (move: Move) => Promise<void>,
    ) => {
        const tips: { first?: Tip; last?: Tip } = {};
        let on: "first" | "last" = "first";
        const leave = (next: "first" | "last"): void => {
            tips[on] = talk.tip();
            on = next;
        };
        for (const move of moves) {
            if (move === "fold") await talk.foldsHere();
            if (move === "anew" || move === "night") {
                await anew(move);
                await talk.restart();
            }
            if (move === "idle") await Bun.sleep(1_500);
            if (move === "smaller" || move === "larger") await talk.takes(move === "smaller");
            if (move === "edit") {
                leave("last");
                await talk.edit();
            }
            if (move === "back" || move === "there" || move === "once") {
                leave(move === "there" ? "last" : "first");
                await talk.goTo(tips[on] as Tip);
                // The first branch is the long one.
                if (move !== "there") await talk.assertRunIsDue();
                if (move === "once") await talk.goOn();
            }
            if (move === "back" || move === "there" || move === "on")
                for (let request = 0; request < 4; request += 1) await talk.goOn();
        }
    };
    const WALKS: Move[][] = [
        ["edit", "fold", "back"],
        ["edit", "fold", "anew", "back"],
        ["edit", "fold", "back", "fold", "there", "fold", "back"],
        ["edit", "fold", "edit", "fold", "back"],
        // The model changes, so the request behind the return is one that the daemon would render anew by itself.
        ["edit", "smaller", "fold", "larger", "back"],
    ];
    const told = (moves: Move[]): string => moves.map((move) => MOVES[move]).join(", ");

    const ARRAYS = [
        ...WALKS.map((moves) => ({ moves, isFull: true })),
        { moves: WALKS[0] as Move[], isFull: false },
    ];
    for (const [index, { moves, isFull }] of ARRAYS.entries())
        it(`is told in the array of a user who ${told(moves)}${isFull ? "" : ", past 800 blocks in an empty window"}`, async () => {
            const session = `oc-walk-${index}`;
            const { root, stack } = await start(session);
            const array = await openCodeTalk(stack, session, join(root, session), "plain", {
                isFull,
            });
            const talk = Object.assign(array, { edit: async () => array.undoTo(20) });
            try {
                talk.write(isFull ? LONG + 1 : PAST_CAP + 1);
                for (let request = 0; request < 3; request += 1) await talk.goOn();
                await walk(talk, moves, async () => {
                    await stack.restartHost();
                    talk.seen.told("daemon anew");
                    await awaitStore(stack, root);
                });
                expectWholeBehindMoves(talk.seen, 8);
            } finally {
                talk.close();
                await stack.stop();
            }
        }, 600_000);

    // Behind each fold the plugin has Pi compact, whatever Pi's own switch says, and the folded messages leave its array.
    // Pi refuses that while the branch is shorter than what it keeps, 20,000 tokens where no setting says more. So the
    // whole branch is in the array of a full window only where one does, and of an empty window in any Pi.
    const KEEPING = { compaction: { enabled: false, keepRecentTokens: 1_000_000 } };
    interface Kind {
        settings?: Json;
        met: number;
        isFull: boolean;
        says: string;
        config?: Json;
    }
    const PI: Record<"full" | "evicted" | "capped" | "noted" | "cold", Kind> = {
        full: { settings: KEEPING, met: LONG, isFull: true, says: "" },
        evicted: {
            settings: EVICTING,
            met: LONG,
            isFull: true,
            says: ", with the folded messages evicted from each branch",
        },
        capped: {
            settings: undefined,
            met: PAST_CAP,
            isFull: false,
            says: ", past 800 blocks in an empty window",
        },
        noted: {
            settings: EVICTING,
            met: LONG,
            isFull: true,
            says: ", and has Pi write down each time what they leave",
        },
        cold: {
            settings: EVICTING,
            met: LONG,
            isFull: true,
            says: "",
            config: { cache_ttl: "1s" },
        },
    };
    const PI_WALKS: [Move[], keyof typeof PI][] = [
        [["edit", "fold", "back"], "full"],
        [["edit", "fold", "back"], "evicted"],
        [["edit", "fold", "anew", "back"], "evicted"],
        [["edit", "fold", "back"], "capped"],
        // Pi's own text stands behind the place where the two branches part, and behind the end of the first one.
        [["edit", "fold", "back", "fold", "there"], "noted"],
        // What the first request behind the return left to do is done by a daemon that knows it from its store alone.
        [["edit", "fold", "once", "night", "on"], "evicted"],
        // It is done in a request that the daemon would render anew anyhow. It counts the time from an answer that it has
        // seen itself, so one that was started anew takes no cache for cold.
        [["edit", "fold", "once", "idle", "on"], "cold"],
        // Pi keeps the model, and the first branch is more than that one takes. The daemon then makes its summary inside
        // of the request, over what stands there when the return is not settled yet.
        [["edit", "smaller", "fold", "back"], "evicted"],
        [["edit", "smaller", "fold", "larger", "back"], "evicted"],
    ];
    for (const [index, [moves, kind]] of PI_WALKS.entries()) {
        const { settings, met, isFull, says, config } = PI[kind];
        const session = `pi-walk-${index}-${kind}`;
        it(`is told to a user of Pi who ${told(moves)}${says}`, async () => {
            const { root, stack } = await start(session);
            // In a full window the daemon takes old tool output out of the request, so there is none in it.
            const shape = isFull ? "plain" : "tools";
            const hasSmaller = moves.includes("smaller");
            const pi = await piTalk(stack, session, root, shape, {
                met,
                settings,
                isFull,
                hasSmaller,
                config,
            });
            const evict = async (): Promise<void> => {
                if (settings !== EVICTING) return;
                await pi.turn();
                await pi.evicted();
                // Pi knows no usage behind its row until the next answer.
                await pi.turn();
            };
            const { foldsHere, goTo } = pi;
            const talk = Object.assign(pi, {
                edit: () => pi.goTo("m21"),
                goTo: (id: string) => goTo(id, kind === "noted"),
            });
            talk.foldsHere = async () => {
                await foldsHere();
                await evict();
            };
            try {
                for (let turn = 0; turn < 3; turn += 1) await talk.turn();
                await evict();
                await walk(talk, moves, async (move) => {
                    await stack.restartHost();
                    talk.seen.told("daemon anew");
                    await awaitStore(stack, root);
                    if (move === "night") await talk.sleep();
                });
                expectWholeBehindMoves(talk.seen, 12);
            } finally {
                await talk.close();
                await stack.stop();
            }
        }, 900_000);
    }

    it("is told behind a return in a session of Pi that an earlier build compacted", async () => {
        const session = "pi-earlier-build";
        const { root, stack } = await start(session);
        const met = { met: LONG, settings: EVICTING, isFull: true };
        const talk = await piTalk(stack, session, root, "plain", met);
        try {
            const cut = await talk.leftByEarlierBuild();
            expect(cut).not.toEqual([]);
            // Pi's row is all that is left of these once the user is on another branch, since the edit takes their summaries
            // out of the store. So it has to tell them by then. With the length of this turn Pi compacts again.
            await talk.turnThatCompacts();
            const tip = talk.tip();
            await talk.goTo("m21");
            for (let turn = 0; turn < 3; turn += 1) await talk.turn();
            await talk.goTo(tip);
            await talk.foldsHere();
            for (let turn = 0; turn < 2; turn += 1) await talk.turn();
            expectWholeBehindMoves(talk.seen, 8);
        } finally {
            await talk.close();
            await stack.stop();
        }
    }, 900_000);

    // A pass that gets no answer in its time goes out without Eidnara. In a session with summaries that is the whole
    // conversation, which can be more than the model takes, unless the plugin or Pi has a folded one to send. No other walk
    // asks what goes out then.
    describe("over a slow or a lost daemon", () => {
        /** A prompt waits for the daemon, and the way back that the edit makes long for summaries behind it. */
        const always = new Set(["a prompt", "an edit of an early prompt", "the way back"]);
        const daemons = LOST ? (Object.keys(DAEMONS) as Daemon[]) : (["gone"] as const);
        interface Lost {
            seen: Findings;
            sendsNext(by: Send): void;
            /** One request more. */
            goOn(): Promise<void>;
        }
        /** Makes each of `moves` with the daemon as `daemon` says, and goes on behind it until a request is folded again. */
        const lose = async (
            name: string,
            { stack, root }: { stack: HermeticHostStack; root: string },
            daemon: Daemon,
            talk: Lost,
            limit: number,
            moves: [string, () => Promise<void>][],
        ): Promise<void> => {
            /** The moves with a request that the model would refuse as too long, and how many there were. */
            const refused: string[] = [];
            const unrecovered: string[] = [];
            const observe = async (request: () => Promise<void>) => {
                const replies: boolean[] = [];
                let tooLong = 0;
                talk.seen.observeRequest = (tokens, applied) => {
                    replies.push(applied);
                    if (tokens > limit) tooLong += 1;
                };
                try {
                    await request();
                    expect(replies.length).toBeGreaterThan(0);
                    return { replies, refused: tooLong };
                } finally {
                    talk.seen.observeRequest = undefined;
                }
            };
            /** What the plugin has logged of its passes since the last move began. */
            const lines: string[] = [];
            const { sessionLog } = (await pluginModules()).logger;
            const logs = (["debug", "info", "warn"] as const).map((level) => {
                const write = sessionLog[level];
                return spyOn(sessionLog, level).mockImplementation((...said: unknown[]) => {
                    const line = said.slice(1).map(String).join(" ");
                    if (/pass|declined|failed|daemon|whole/.test(line))
                        lines.push(line.slice(0, 300));
                    return write(...said);
                });
            });
            try {
                for (const [move, make] of moves) {
                    if (!LOST && !always.has(move)) continue;
                    talk.sendsNext((request) => under(stack, root, daemon, request));
                    talk.seen.waits.length = 0;
                    lines.length = 0;
                    const initial = await observe(make);
                    let sent = initial.refused;
                    const waits = talk.seen.waits.join(" and ") || "none";
                    const { themselves, tokens, lost, isBare, isFolded } = talk.seen.newest;
                    let more = 0;
                    let recovered = initial.replies.includes(true);
                    while (!recovered && more < 8) {
                        // Leave time for the transport's interval between tries.
                        await Bun.sleep(2_000);
                        const probe = await observe(() => talk.goOn());
                        sent += probe.refused;
                        const withinBudget = probe.replies.slice(0, 8 - more);
                        const appliedAt = withinBudget.indexOf(true);
                        recovered = appliedAt >= 0;
                        more += recovered ? appliedAt + 1 : withinBudget.length;
                    }
                    const recovery = recovered
                        ? `an applied pass again ${more} requests later`
                        : `no applied pass within ${more} follow-up requests`;
                    if (!recovered) unrecovered.push(move);
                    const what = isBare
                        ? "no summary"
                        : isFolded
                          ? "a history"
                          : "the harness's row";
                    console.log(
                        `[lost daemon] ${name}, over one ${DAEMONS[daemon]}: ${move}: ${what}, ${Math.round((tokens / limit) * 100)} percent of the window, ${themselves} messages themselves, untold ${lost || "none"}, waits ${waits}, ${recovery}`,
                    );
                    if (tokens > limit) console.log(lines.slice(0, 40).join("\n"));
                    if (recovered) sent += (await observe(() => talk.goOn())).refused;
                    if (sent > 0) refused.push(`${move}: ${sent}`);
                    if (!recovered) break;
                }
            } finally {
                for (const log of logs) log.mockRestore();
            }
            const { losses, unnamed } = talk.seen;
            expect({ refused, unrecovered, losses, unnamed }).toEqual({
                unnamed: [],
                refused: [],
                unrecovered: [],
                losses: [],
            });
        };

        for (const daemon of daemons) {
            it(`tells an array of OpenCode over one ${DAEMONS[daemon]}`, async () => {
                const session = `oc-lost-${daemon}`;
                const { root, stack } = await start(session);
                const window = SHORT_WINDOW.opencode;
                const array = await openCodeTalk(stack, session, join(root, session), "plain", {
                    isFull: true,
                    window,
                });
                const next = async (isStopped = false): Promise<void> => {
                    array.write(2);
                    await array.ask(false, isStopped);
                };
                const talk = { ...array, goOn: () => next() };
                try {
                    array.write(LONG + 1);
                    for (let request = 0; request < 3; request += 1) await array.goOn();
                    await array.foldsHere();
                    let first = array.tip();
                    await lose("OpenCode", { stack, root }, daemon, talk, window.limit, [
                        ["a prompt", () => next()],
                        ["Escape and another prompt", () => next(true)],
                        [
                            "an undo of the last turns",
                            () => {
                                array.undoTo(array.length() - 7);
                                return next();
                            },
                        ],
                        [
                            "an edit of an early prompt",
                            () => {
                                first = array.tip();
                                array.undoTo(20);
                                return next();
                            },
                        ],
                        ["the way back", () => array.goTo(first).then(() => next())],
                        ["the plugin anew", () => array.restart().then(() => next())],
                    ]);
                } finally {
                    talk.close();
                    await stack.stop();
                }
            }, 900_000);

            // Pi's own row tells the history where it has evicted the messages.
            for (const [what, settings] of [
                ["with the folded messages evicted", EVICTING],
                ["whole", { compaction: { enabled: false, keepRecentTokens: 1_000_000 } }],
            ] as const)
                it.skipIf(!LOST && settings === EVICTING)(
                    `tells a session of Pi, ${what}, over one ${DAEMONS[daemon]}`,
                    async () => {
                        const session = `pi-lost-${daemon}-${what.split(" ")[0]}`;
                        const { root, stack } = await start(session);
                        const window = SHORT_WINDOW.pi;
                        const met = { met: LONG, settings, isFull: true, window };
                        // Over a daemon that is gone, only a request that is too long without a summary waits. The one
                        // with the folded messages evicted fits, and has gone out by the time of Escape.
                        const isWaiting =
                            daemon === "slow" || (daemon === "gone" && settings !== EVICTING);
                        const talk = await piTalk(stack, session, root, "plain", met);
                        try {
                            for (let turn = 0; turn < 3; turn += 1) await talk.turn();
                            await talk.foldsHere();
                            if (settings === EVICTING) await talk.evicted();
                            await talk.turn();
                            let first = talk.tip();
                            await lose(`Pi, ${what}`, { stack, root }, daemon, talk, window.limit, [
                                ["a prompt", () => talk.turn()],
                                [
                                    "Escape and another prompt",
                                    () => talk.turn(false, true, isWaiting),
                                ],
                                [
                                    "an edit of an early prompt",
                                    () => {
                                        first = talk.tip();
                                        return talk.goTo("m21").then(() => talk.turn());
                                    },
                                ],
                                ["the way back", () => talk.goTo(first).then(() => talk.turn())],
                                ["Pi anew", () => talk.restart().then(() => talk.turn())],
                            ]);
                        } finally {
                            await talk.close();
                            await stack.stop();
                        }
                    },
                    900_000,
                );
        }
    });

    // Every other walk waits for each run. A user does not: they edit or go back while a summary is under way.
    for (const { name, from } of [
        { name: "edits an early prompt while a summary is under way", from: "first" },
        {
            name: "goes back to the first branch while a summary of the second is under way",
            from: "last",
        },
    ])
        it(`is told in the array of a user who ${name}`, async () => {
            const session = `oc-held-${from}`;
            const { root, stack } = await start(session);
            const talk = await openCodeTalk(stack, session, join(root, session), "plain", {
                isFull: true,
            });
            try {
                talk.write(LONG + 1);
                for (let request = 0; request < 3; request += 1) await talk.goOn();
                const tip = talk.tip();
                const edit = async (isHeld: boolean): Promise<void> => {
                    talk.undoTo(20);
                    talk.write(2);
                    await talk.ask(isHeld);
                };
                if (from === "last") await edit(false);
                const release = await talk.holdsRun();
                if (from === "first") await edit(true);
                else await talk.goTo(tip);
                for (let request = 0; request < 2; request += 1) {
                    talk.write(2);
                    await talk.ask(true);
                }
                // What the run says now is of a branch that nobody is on.
                await release();
                for (let request = 0; request < 4; request += 1) await talk.goOn();
                if (from === "first") await talk.goTo(tip);
                await talk.foldsHere();
                for (let request = 0; request < 2; request += 1) await talk.goOn();
                expectWholeBehindMoves(talk.seen, 14);
            } finally {
                talk.close();
                await stack.stop();
            }
        }, 600_000);

    it("is told while OpenCode takes the compaction over and gives it back", async () => {
        const session = "oc-authority";
        const { root, stack } = await start(session);
        const talk = await openCodeTalk(stack, session, join(root, session), "plain");
        const data = readdirSync(root).find((name) => name.startsWith("data-")) as string;
        const file = join(root, data, "fixture-config", "eidnara", "eidnara.jsonc");
        const folding = readFileSync(file, "utf8");
        const native = JSON.stringify({
            ...(JSON.parse(folding) as Json),
            compaction: { enabled: false },
        });
        /** Starts OpenCode anew under `config` until the daemon has changed hands: an open bind can delay it. */
        const startWith = async (config: string): Promise<void> => {
            writeFileSync(file, config);
            talk.seen.told("settings");
            const off = config === native;
            for (const end = Date.now() + 20_000; talk.native() !== off; await Bun.sleep(100)) {
                if (Date.now() > end)
                    throw new Error(`the daemon did not change hands: off=${off}`);
                await talk.restart(off);
                talk.write(2);
                await talk.ask();
            }
        };
        try {
            talk.write(LONG - 1);
            await startWith(folding);
            await startWith(native);
            await startWith(folding);
            talk.write(2);
            await talk.ask();
            expect(talk.seen.losses).toEqual([]);
            expect(talk.seen.unnamed).toEqual([]);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 300_000);

    it("is told behind an undo of OpenCode, within the folds and behind them", async () => {
        const session = "oc-undo";
        const { root, stack } = await start(session);
        const talk = await openCodeTalk(stack, session, join(root, session), "plain");
        try {
            talk.write(LONG + 1);
            await talk.ask();
            // Behind the folds, in the middle of them, and ahead of the end of the first.
            for (const count of [LONG - 100, 20, 1]) {
                talk.undoTo(count);
                for (let request = 0; request < 6; request += 1) {
                    talk.write(80);
                    await talk.ask();
                }
            }
            expectWhole(talk.seen, 19);
        } finally {
            talk.close();
            await stack.stop();
        }
    }, 600_000);
});

// Without this a machine that lacks the fixture or Pi would report a run of nothing as a pass.
describe.skipIf(active || !PI_REQUIRED)("the whole history: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rust.skipReason ?? ""} ${pi.skipReason ?? ""}`).toBe(true);
    });
});
