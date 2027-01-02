import { appendFileSync } from "node:fs";
import {
    createServer as createHttp1Server,
    type IncomingHttpHeaders,
    type Server,
} from "node:http";
import {
    createServer as createHttp2Server,
    type IncomingHttpHeaders as Http2Headers,
    type Http2Server,
    type ServerHttp2Stream,
} from "node:http2";
import type { AddressInfo } from "node:net";
import { join } from "node:path";
import {
    BedrockRuntimeClient,
    ConverseCommand,
    ConverseStreamCommand,
} from "@aws-sdk/client-bedrock-runtime";
import { type ConverseRequest, callerOf, type Caller as PeerCaller } from "../bedrock-peer/answers";
import {
    type AnswerEvents,
    encodeEvent,
    textEvents,
    toolUseEvents,
} from "../bedrock-peer/eventstream";
import { canonicalJson } from "../canonical-json";
import { PI_COMPACTED } from "../whole-history";
import { atDoor } from "./anthropic";
import type { TaskBudget } from "./budget";
import { carries, type Turn, textOf } from "./world";

export type Caller =
    | "main"
    | "main_scripted"
    | "native_compaction"
    | "title"
    | "history_summarizer"
    | "memory_capture"
    | "memory_classifier"
    | "context_researcher"
    | "other"
    /** The gateway refused the request before any provider call: unknown route or malformed body. */
    | "rejected";

/** The callers of the product's own model calls, whichever gateway they come to. */
const OF_PRODUCT: Record<Exclude<PeerCaller, "conversation">, true> = {
    history_summarizer: true,
    memory_capture: true,
    memory_classifier: true,
    context_researcher: true,
};
export const PRODUCT_CALLERS = Object.keys(OF_PRODUCT) as readonly Caller[];

/** Whose model call one is: the daemon's own all come to the closure gateway, and the plugin's to the main one. */
export const ownerOf = ({ role, caller }: Pick<CallRecord, "role" | "caller">) =>
    role === "closure" || PRODUCT_CALLERS.includes(caller) ? "product" : "harness";

/** Each typed message as a summary's request can show it: whole, or by its longest line. */
interface Typed {
    key: string;
    shown: string[];
}

/** How Claude Code 2.1.358 begins the message with the summary of what it compacted. */
const CLAUDE_COMPACTED = "This session is being continued from a previous conversation";

/** Whether the text is a harness's summary, which stands under the user's name, can quote a prompt and is none of the user's. */
const isSummary = (text: string) =>
    [PI_COMPACTED, CLAUDE_COMPACTED].some((begins) => text.startsWith(begins));

/** The words of a text, which a request that quotes, escapes or wraps it holds all the same. */
const worded = (text: string) => text.replace(/[^\p{L}\p{N}]+/gu, " ").trim();

/** How much of `typed` stands in `part`, or 0. Any text can hold the words of a short one, such as "go on", so that has to be all of it. */
const shownIn = (part: string, typed: string) =>
    part === typed || (typed.length >= 20 && ` ${part} `.includes(` ${typed} `)) ? typed.length : 0;

/**
 * The messages under the user's name in the request for a summary, each by itself: nothing that the agent said, a tool
 * gave or a summary of before quotes. The daemon, Pi and OpenCode send a transcript in one text, and Claude Code its session.
 */
function typedIn({ messages = [] }: ConverseBody): string[] {
    const blocks = messages.flatMap(({ role, content }) => (role === "user" ? content : []));
    const texts = blocks.map(({ text }) => (typeof text === "string" ? text : ""));
    return texts.flatMap((text) => {
        const transcript = /<(new_messages|conversation)>\n([\s\S]*)<\/\1>/.exec(text)?.[2];
        if (transcript === undefined)
            return text.includes(CLAUDE_COMPACTS) || isSummary(text) ? [] : [text];
        // `[3-4] U: «s5»a message / «s6»another`, and `[User]: a message`.
        const said = transcript.split(/^(?=\[[\w -]+\](?: [A-Z]+)?: )/m);
        const own = said.filter((line) => /^\[(?:[\d-]+\] U|User\]): /.test(line));
        return own.flatMap((line) => line.replace(/^.*?: /, "").split(/«[^»]*»/));
    });
}

/** Whether the call stands beside the agent's own requests: one of the product's, or a compaction, a title or the like of the harness's. */
export const isBeside = (call: Pick<CallRecord, "role" | "caller">) =>
    ownerOf(call) === "product" || !["main", "main_scripted"].includes(call.caller);

/**
 * Whether the call, refused, would be made again in a later task and be a charge of that one: the product's own are, and so
 * is a compaction of the harness's, which its next prompt would begin with.
 */
const comesAgain = (call: Pick<CallRecord, "role" | "caller">) =>
    ownerOf(call) === "product" || call.caller === "native_compaction";

export interface CallRecord {
    ts: number;
    arm: string;
    role: "main" | "closure";
    caller: Caller;
    turn: string | null;
    /** For a summary, the product's or the harness's own, the turn that it is of, where that is another than the open one. */
    madeFor?: string;
    status: number;
    ms: number;
    firstByteMs: number | null;
    inputTokens: number;
    outputTokens: number;
    cacheReadTokens: number;
    cacheWriteTokens: number;
    estimatedInputTokens: number;
    requestBytes: number;
    retries?: number;
    delivered?: { answer: boolean; stale: boolean; inLastUser: boolean };
    invalidToolPairing?: boolean;
    toolsUsed?: string[];
    /** The names of the tools the request offers the model. */
    toolsOffered?: string[];
    error?: string;
}

/** The usage of a call as the provider gave it, by its own names. */
export type ReportedUsage = Record<string, number | undefined>;

type CallBase = Omit<
    CallRecord,
    | "status"
    | "ms"
    | "firstByteMs"
    | "inputTokens"
    | "outputTokens"
    | "cacheReadTokens"
    | "cacheWriteTokens"
>;

export interface Received {
    path: string;
    body: Buffer;
}

/** Whether the request text carries `token`, the probe's answer or stale value, as the grader would read it. */
export function deliveredToken(haystack: string, token: string | undefined): boolean {
    return token !== undefined && token.length > 0 && carries(haystack, token);
}

/** HTTP status a ConverseStream exception member would have carried as a rejected request. */
export const STREAM_EXCEPTION_STATUS: Record<string, number> = {
    throttlingException: 429,
    validationException: 400,
    serviceUnavailableException: 503,
    internalServerException: 500,
    modelStreamErrorException: 500,
};

export interface Sink {
    status(code: number, headers: Record<string, string>): void;
    write(chunk: Buffer): void;
    end(): void;
    signal: AbortSignal;
}

/** Answers a request that goes to no provider, in the form of the provider's own refusal. */
function refuse(sink: Sink, status: number, errorType: string, message: string): void {
    sink.status(status, { "content-type": "application/json", "x-amzn-errortype": errorType });
    sink.write(Buffer.from(JSON.stringify({ message })));
    sink.end();
}

/** What the harness is told of a task that has passed its budget. No harness reads it as a full window or a busy model. */
const spentBy = ({ spent }: TaskBudget) => `the comparison ended this task at its ${spent?.limit}`;

export interface ConverseBody {
    system?: Array<Record<string, unknown>>;
    messages?: Array<{ role: string; content: Array<Record<string, unknown>> }>;
    toolConfig?: {
        toolChoice?: unknown;
        tools?: Array<{
            toolSpec?: {
                name: string;
                inputSchema?: { json?: { properties?: Record<string, unknown> } };
            };
        }>;
    };
    [field: string]: unknown;
}

type Messages = NonNullable<ConverseBody["messages"]>;

const ROUTE = /^\/model\/([^/]+)\/(converse-stream|converse)$/;

function flatHeaders(headers: IncomingHttpHeaders | Http2Headers): Record<string, string> {
    const flat: Record<string, string> = {};
    for (const [name, value] of Object.entries(headers)) {
        if (value === undefined) continue;
        flat[name.toLowerCase()] = Array.isArray(value) ? value.join(",") : String(value);
    }
    return flat;
}

function blockText(blocks: Array<Record<string, unknown>> | undefined): string {
    return (blocks ?? [])
        .map((block) => (typeof block.text === "string" ? block.text : ""))
        .filter((text) => text.length > 0)
        .join("\n");
}

/** What a request shows the model beside its tool list, a text, a tool's name, input or result at a time. */
export function requestText({ system, messages }: ConverseBody): string {
    const blocks = [...(system ?? []), ...(messages ?? []).flatMap(({ content }) => content)];
    return blocks.flatMap(shownBy).join("\n");
}

function shownBy({ text, toolUse, toolResult, reasoningContent }: Record<string, any>): string[] {
    if (reasoningContent) return [reasoningContent.reasoningText?.text ?? ""];
    if (toolUse) return [toolUse.name, textOf(toolUse.input)];
    if (toolResult) return (toolResult.content ?? []).map(resultText);
    return typeof text === "string" ? [text] : [];
}

/**
 * A tool's result as text. In one that is JSON an escaped line break joins the word behind it, so its escapes are read;
 * its figures stay as they are written.
 */
export function resultText({ text = "", json }: { text?: string; json?: unknown }): string {
    if (json !== undefined) return textOf(json);
    try {
        JSON.parse(unwrapped(text));
    } catch {
        return text;
    }
    return text.replace(/\\(u.{4}|.)/g, (_, of) => {
        if ("bfnrt".includes(of)) return "\n";
        return of.length > 1 ? String.fromCharCode(Number.parseInt(of.slice(1), 16)) : of;
    });
}

/** A tool's answer without what the daemon puts around it: its tag ahead of it and a reminder behind it. */
export function unwrapped(answer: string): string {
    return answer.replace(/^§\d+§ |\n\n<system-reminder>\n[^<]*<\/system-reminder>$/g, "");
}

export function converseRequest(body: ConverseBody): ConverseRequest {
    const messages = body.messages ?? [];
    const lastUser = [...messages].reverse().find((m) => m.role === "user");
    return {
        system: blockText(body.system),
        messages: messages.map((m) => blockText(m.content)).join("\n"),
        lastUser: blockText(lastUser?.content),
    };
}

/** How Claude Code 2.1.358 begins its order for a summary. It stands behind the whole session, whose tools and system text stay. */
const CLAUDE_COMPACTS = "CRITICAL: Respond with TEXT ONLY. Do NOT call any tools.";

export function classify(body: ConverseBody): Caller {
    const request = converseRequest(body);
    const { system, lastUser } = request;
    const tools = body.toolConfig?.tools ?? [];
    const eidnara = callerOf(request);
    // The daemon's summarizer offers no tool, so a request that offers one quotes its marker.
    const isQuoted = eidnara === "history_summarizer" && tools.length > 0;
    if (eidnara !== "conversation" && !isQuoted) return eidnara;
    if (system.includes("title generator")) return "title";
    if (
        system.includes("context summarization assistant") ||
        lastUser.includes(CLAUDE_COMPACTS) ||
        (/summar/i.test(system) && tools.length === 0)
    ) {
        return "native_compaction";
    }
    if (tools.some((tool) => tool.toolSpec?.name.toLowerCase() === "bash")) return "main";
    return "other";
}

/** One tool call of a turn: `output` is the text of its result, empty where none has come back. */
export interface ToolExchange {
    name: string;
    input: unknown;
    output: string;
}

/** The index of the user's last text, or -1; tool results are user messages too. A harness can send such a text inside a turn. */
export function turnStart(messages: Messages): number {
    let at = messages.length - 1;
    for (; at >= 0; at--) {
        const { role, content } = messages[at];
        const hasText = content.some((b) => typeof b.text === "string" && b.text.length > 0);
        if (role === "user" && hasText && !content.some((b) => b.toolResult !== undefined)) break;
    }
    return at;
}

/**
 * The index of the newest user message that holds `prompt`, or -1; the results of an earlier turn can stand beside it. One
 * that holds it on lines of its own goes first: a harness's own text behind it can hold a short one, as "token" holds "ok".
 */
export function promptAt(messages: Messages, prompt = ""): number {
    const typed = (content: Messages[number]["content"]) =>
        blockText(content.filter(({ text }) => !isSummary(String(text ?? ""))));
    const last = (holds: (text: string) => boolean) =>
        messages
            .map((m) => prompt !== "" && m.role === "user" && holds(typed(m.content)))
            .lastIndexOf(true);
    const alone = last((text) => `\n${text}\n`.includes(`\n${prompt}\n`));
    return alone < 0 ? last((text) => text.includes(prompt)) : alone;
}

/** The tool calls a request holds behind the message at `start`. */
export function turnExchanges(messages: Messages, start: number): ToolExchange[] {
    const blocks = messages.slice(start + 1).flatMap((m) => m.content) as Array<{
        toolUse?: { toolUseId: string; name: string; input: unknown };
        toolResult?: { toolUseId: string; content?: Array<Record<string, unknown>> };
    }>;
    const text = (b: Record<string, unknown>) =>
        b.json === undefined ? b : { text: JSON.stringify(b.json) };
    const outputs = new Map(
        blocks.flatMap(({ toolResult: r }) =>
            r ? [[r.toolUseId, blockText(r.content?.map(text))]] : [],
        ),
    );
    return blocks.flatMap(({ toolUse: use }) =>
        use ? [{ name: use.name, input: use.input, output: outputs.get(use.toolUseId) ?? "" }] : [],
    );
}

function orphanToolResult(body: ConverseBody): boolean {
    const messages = body.messages ?? [];
    for (let i = 0; i < messages.length; i++) {
        const m = messages[i] as { role: string; content: Array<Record<string, unknown>> };
        const results = m.content.filter((b) => b.toolResult !== undefined).length;
        if (results === 0) continue;
        const prev = messages[i - 1];
        const uses =
            prev?.role === "assistant"
                ? prev.content.filter((b) => b.toolUse !== undefined).length
                : 0;
        if (results > uses) return true;
    }
    return false;
}

export interface RetryOptions {
    /** Epoch-millisecond deadline; retries require their backoff to end strictly before `deadlineAt`. */
    deadlineAt: number;
    signal: AbortSignal;
    onRetry: () => void;
    backoffMs?: (attempt: number) => number;
}

const RETRYABLE_STATUS = new Set([429, 500, 502, 503, 504]);

const TRANSIENT_NETWORK_CODES = new Set(["ECONNRESET", "ECONNREFUSED", "EPIPE", "ETIMEDOUT"]);

const defaultBackoffMs = (attempt: number): number =>
    Math.min(60_000, 2_000 * 2 ** Math.min(attempt, 5)) * (0.5 + Math.random());

function retryable(caught: unknown): boolean {
    const failure = caught as {
        $metadata?: { httpStatusCode?: number };
        $retryable?: unknown;
        code?: string;
    };
    return (
        RETRYABLE_STATUS.has(failure.$metadata?.httpStatusCode ?? 0) ||
        Boolean(failure.$retryable) ||
        TRANSIENT_NETWORK_CODES.has(failure.code ?? "")
    );
}

function abortableSleep(ms: number, signal: AbortSignal): Promise<void> {
    return new Promise((resolve, reject) => {
        const onAbort = () => {
            clearTimeout(timer);
            reject(signal.reason);
        };
        const timer = setTimeout(() => {
            signal.removeEventListener("abort", onAbort);
            resolve();
        }, ms);
        signal.addEventListener("abort", onAbort, { once: true });
    });
}

export async function sendWithRetry<T>(send: () => Promise<T>, opts: RetryOptions): Promise<T> {
    const backoffMs = opts.backoffMs ?? defaultBackoffMs;
    for (let attempt = 0; ; attempt++) {
        opts.signal.throwIfAborted();
        try {
            return await send();
        } catch (caught) {
            // The turn's deadline bounds the retries; the backoff is capped, so attempts continue
            // for as long as the turn has time.
            if (opts.signal.aborted || !retryable(caught)) throw caught;
            const delay = backoffMs(attempt);
            if (Date.now() + delay >= opts.deadlineAt) throw caught;
            opts.onRetry();
            await abortableSleep(delay, opts.signal);
        }
    }
}

/**
 * Across 978 forwarded requests of the M-tier run, Converse bodies held 2.38 to 2.82 bytes per
 * Bedrock input token (5th to 95th percentile), so 2.4 bytes per token keeps the estimate at or
 * above the provider's count for nearly every request.
 */
export function estimateTokens(bytes: number): number {
    return Math.round(bytes / 2.4);
}

/**
 * How often a scripted agent sends a write again whose outcome is unknown, and how long it waits ahead of each. Eidnara's
 * tool asks for it in its answer, a bounded number of times and with the same `write_id`. A daemon that still loads its
 * store gives that answer at once, so sends one right behind the other would all come to it.
 */
const RESENDS = 5;
const RESEND_MS = 1_000;

/** A turn with the calls of a tool server that an arm's scripted agent makes ahead of the turn's last step. */
export interface ArmTurn extends Turn {
    own?: { kind: "own"; tool: string; input: object }[];
}

export interface TurnScope {
    key: string;
    /** The scripted turn the main gateway answers; the closure gateway's scope carries `null`. */
    turn: ArmTurn | null;
    probe: { answer: string; stale?: string } | null;
    /** Epoch milliseconds when the harness stops waiting for this turn; `Infinity` for closure work. */
    deadlineAt: number;
    /** What the turn may spend at both gateways. No turn of history has one. */
    budget?: TaskBudget;
}

export const REQUEST_DEADLINE_MS = 900_000;

/** Sends a request that the gateway forwards and resolves to the provider's response. */
export type Upstream = (
    command: ConverseStreamCommand | ConverseCommand,
    options: { abortSignal: AbortSignal },
) => Promise<unknown>;

export function providerRegion(): string {
    return process.env.AWS_REGION ?? "us-west-2";
}

/** The `send` of a new Bedrock client, which makes one attempt a call. */
export function providerUpstream(): Upstream {
    const client = new BedrockRuntimeClient({ region: providerRegion(), maxAttempts: 1 });
    return (command, sent) => client.send(command as ConverseStreamCommand, sent);
}

export interface GatewayOptions {
    arm: string;
    role: "main" | "closure";
    workdir: string;
    dumpDir: string;
    stripTemperature: boolean;
    /** What the model writes at most in one answer, where a request states no limit of its own. */
    outputTokens?: number;
    /** Refuses a request whose estimated input exceeds this many tokens, as a model with that window does. */
    windowTokens?: number;
    /** Each call gets with its record the usage that arrived, if any did. */
    onCall: (record: CallRecord, usage?: ReportedUsage) => void;
    /** `providerUpstream` by default. */
    upstream?: Upstream;
}

/** The agent's requests of one turn: what the first one offered, and the exchanges the last one holds. */
interface MainTurn {
    turn: string | null;
    offered: string[];
    exchanges: ToolExchange[];
}

interface AskedTool {
    turn: string | null;
    name: string;
    input: unknown;
}

interface BlockEvent {
    contentBlockIndex?: number;
    start?: { toolUse?: { name: string } };
    delta?: { text?: string; toolUse?: { input?: string }; reasoningContent?: { text?: string } };
}

export class BedrockGateway {
    scope: TurnScope | null = null;
    forwardedCalls = 0;
    /** The requests that have come in and stand in no record yet. */
    inFlight = 0;
    private readonly openCalls = new Set<AbortController>();
    /** Forwarded calls by the turn they began under, since a call can finish during a later turn. */
    private readonly forwardedByTurn = new Map<string, number>();
    /**
     * The tool calls that answers asked the harness for, also where no later request holds them. An answer that failed
     * leaves none, since the harness asks for it again; one that the harness gave up, or that the task's budget broke off,
     * leaves those that had gone out whole.
     */
    readonly toolCalls: AskedTool[] = [];
    /** In the order of the turns. */
    private readonly typed: Typed[] = [];
    /** The turn that the last summary was of. */
    private summarized?: string;
    /** The same of the harness's own compactions. */
    private compacted?: string;
    /** The turn whose prompt such a one took with it ahead of the agent's first request. */
    private folded?: string;
    /** The turn of history that was served last, and the place of its next step, or of its last text once that was served. */
    private served?: { key?: string; next: number };
    scriptMismatches = 0;
    private http1: Server | undefined;
    private h2: Http2Server | undefined;
    private readonly upstream: Upstream;
    private newest: MainTurn = { turn: null, offered: [], exchanges: [] };
    private newestRequest: { turn: string | null; body?: ConverseBody } = { turn: null };
    private abandonedTurn: string | null = null;
    private toolSeq = 0;
    private dumped = 0;
    retries = 0;
    temperatureStripped = 0;

    constructor(private readonly options: GatewayOptions) {
        this.upstream = options.upstream ?? providerUpstream();
    }

    get http1Url(): string {
        if (!this.http1) throw new Error("gateway not started");
        return `http://127.0.0.1:${(this.http1.address() as AddressInfo).port}`;
    }

    get h2Url(): string {
        if (!this.h2) throw new Error("gateway not started");
        return `http://127.0.0.1:${(this.h2.address() as AddressInfo).port}`;
    }

    async start(): Promise<void> {
        this.http1 = createHttp1Server((req, res) => {
            const chunks: Buffer[] = [];
            const disconnected = new AbortController();
            res.on("close", () => {
                if (!res.writableFinished) disconnected.abort();
            });
            req.on("data", (chunk: Buffer) => chunks.push(chunk));
            req.on("end", () => {
                void this.handle(
                    { path: req.url ?? "", body: Buffer.concat(chunks) },
                    {
                        status: (code, headers) => res.writeHead(code, headers),
                        write: (chunk) => res.write(chunk),
                        end: () => res.end(),
                        signal: disconnected.signal,
                    },
                );
            });
        });
        this.http1.keepAliveTimeout = 120_000;
        this.h2 = createHttp2Server();
        this.h2.on("stream", (stream: ServerHttp2Stream, headers: Http2Headers) => {
            const chunks: Buffer[] = [];
            const disconnected = new AbortController();
            stream.on("close", () => {
                if (!stream.writableFinished) disconnected.abort();
            });
            stream.on("data", (chunk: Buffer) => chunks.push(chunk));
            stream.on("error", () => undefined);
            stream.on("end", () => {
                const flat = flatHeaders(headers);
                void this.handle(
                    { path: flat[":path"] ?? "", body: Buffer.concat(chunks) },
                    {
                        status: (code, h) => {
                            if (!stream.destroyed && !stream.headersSent)
                                stream.respond({ ":status": code, ...h });
                        },
                        write: (chunk) => {
                            if (!stream.destroyed) stream.write(chunk);
                        },
                        end: () => {
                            if (!stream.destroyed) stream.end();
                        },
                        signal: disconnected.signal,
                    },
                );
            });
        });
        await Promise.all(
            [this.http1, this.h2].map(
                (server) =>
                    new Promise<void>((done) => server.listen(0, "127.0.0.1", () => done())),
            ),
        );
    }

    async stop(): Promise<void> {
        this.http1?.closeAllConnections();
        await Promise.all(
            [this.http1, this.h2].map(
                (server) =>
                    new Promise<void>((done) => (server ? server.close(() => done()) : done())),
            ),
        );
    }

    /**
     * Ends the harness's open calls, and those that the turn still makes, for a caller that has stopped the turn. Bun's
     * HTTP/1 server does not tell of a client that went away ahead of the first byte, so such a call would else stay
     * open.
     */
    abandonCalls(): void {
        this.abandonedTurn = this.scope?.key ?? null;
        for (const call of this.openCalls) call.abort();
    }

    /** Forwarded calls recorded under `turn`, wherever in the run they completed. */
    forwardedCallsFor(turn: string): number {
        return this.forwardedByTurn.get(turn) ?? 0;
    }

    /** What the agent's requests under `turn` held, or undefined where none came or a later turn made one. */
    mainTurn(turn: string): MainTurn | undefined {
        return this.newest.turn === turn ? this.newest : undefined;
    }

    /**
     * The last request of the agent that the model was shown under `turn`. It is undefined where none was, and where
     * that one lacks the turn's prompt, as behind a compaction.
     */
    mainRequest(turn: string): ConverseBody | undefined {
        return this.newestRequest.turn === turn ? this.newestRequest.body : undefined;
    }

    private record(record: CallRecord, usage?: ReportedUsage): void {
        if (record.caller !== "main_scripted") {
            this.forwardedCalls++;
            if (record.turn !== null) {
                this.forwardedByTurn.set(record.turn, this.forwardedCallsFor(record.turn) + 1);
            }
        }
        this.options.onCall(record, usage);
    }

    private async handle(received: Received, sink: Sink): Promise<void> {
        this.inFlight++;
        try {
            const taken = atDoor(received, sink);
            if (taken) await this.answer(...taken);
        } finally {
            this.inFlight--;
        }
    }

    private async answer(received: Received, sink: Sink): Promise<void> {
        const started = performance.now();
        const route = ROUTE.exec(received.path.split("?", 1)[0] as string);
        // A request the gateway refuses is still a model call the harness made, and the record
        // keeps the run's call totals and stall diagnosis complete.
        const reject = (status: number, errorType: string, message: string) => {
            refuse(sink, status, errorType, message);
            this.record({
                ts: Date.now(),
                arm: this.options.arm,
                role: this.options.role,
                caller: "rejected",
                turn: this.scope?.key ?? null,
                status,
                ms: performance.now() - started,
                firstByteMs: null,
                inputTokens: 0,
                outputTokens: 0,
                cacheReadTokens: 0,
                cacheWriteTokens: 0,
                estimatedInputTokens: estimateTokens(received.body.length),
                requestBytes: received.body.length,
                error: `${errorType}: ${message}`,
            });
        };
        if (!route) {
            reject(404, "UnknownOperationException", `unknown operation ${received.path}`);
            return;
        }
        const modelId = decodeURIComponent(route[1] as string);
        const streaming = route[2] === "converse-stream";
        let body: ConverseBody;
        try {
            body = JSON.parse(received.body.toString("utf8")) as ConverseBody;
        } catch {
            reject(400, "ValidationException", "malformed body");
            return;
        }
        const caller = classify(body);
        const scope = this.scope;
        const toolsOffered = (body.toolConfig?.tools ?? []).flatMap((tool) =>
            tool.toolSpec ? [tool.toolSpec.name] : [],
        );
        const madeFor = this.summaryOf(body, caller);
        const base: CallBase = {
            ...(madeFor && { madeFor }),
            invalidToolPairing: orphanToolResult(body),
            ts: Date.now(),
            arm: this.options.arm,
            role: this.options.role,
            caller,
            turn: scope?.key ?? null,
            estimatedInputTokens: estimateTokens(received.body.length),
            requestBytes: received.body.length,
            toolsOffered,
        };
        // The agent's own requests hold the driver's prompt, and so do a title's, a compaction's and the
        // product's own. A subagent's does not, unless its task quotes the prompt whole, nor does a late one of an earlier
        // turn, unless that turn had the same prompt, or one whose compaction cut the prompt. A request
        // without the prompt leaves what the turn has, but where a compaction took the prompt with it: all that stands behind
        // that one's summary is the turn's.
        const messages = body.messages ?? [];
        const start = promptAt(messages, scope?.turn?.user);
        const isFolded = this.folded !== undefined && this.folded === base.turn;
        if ((start >= 0 || isFolded) && caller === "main") {
            this.newest = {
                turn: base.turn,
                offered: this.newest.turn === base.turn ? this.newest.offered : toolsOffered,
                exchanges: turnExchanges(messages, start),
            };
        }
        // Scripted turns report the same estimate as their usage, so a harness compacts on the
        // count this gate refuses at.
        const window = this.options.windowTokens;
        const projected = base.estimatedInputTokens;
        if (window !== undefined && projected > window) {
            const message = `prompt is too long: ${projected} tokens > ${window} maximum`;
            refuse(sink, 400, "ValidationException", message);
            this.record({
                ...base,
                status: 400,
                ms: performance.now() - started,
                firstByteMs: null,
                inputTokens: 0,
                outputTokens: 0,
                cacheReadTokens: 0,
                cacheWriteTokens: 0,
                error: `ValidationException: ${message}`,
            });
            return;
        }
        // What was made for an earlier turn is no charge of the task that is open.
        const budget = madeFor === undefined ? scope?.budget : undefined;
        // The model is not asked, so this is no call of the task: no record holds it. One that would come again in a later
        // task goes out all the same, and stands in the row that it ends.
        if (budget && !budget.takes(projected, ownerOf(base)) && !comesAgain(base))
            return refuse(sink, 400, "ValidationException", spentBy(budget));
        // A subagent offers other tools than the agent, and its request lacks the prompt too.
        const isAgent = start >= 0 || toolsOffered.join() === this.newest.offered.join();
        if (caller === "main" && isAgent && base.turn !== this.abandonedTurn) {
            this.newestRequest = { turn: base.turn, ...(start >= 0 && { body }) };
        }
        const turn = scope?.turn;
        if (this.options.role === "main" && caller === "main" && turn && turn.kind !== "probe") {
            const step = await this.scriptedStep(body, turn);
            if (step) {
                const usage = {
                    inputTokens: base.estimatedInputTokens,
                    outputTokens: 60,
                    totalTokens: base.estimatedInputTokens + 60,
                };
                sink.status(200, { "content-type": "application/vnd.amazon.eventstream" });
                sink.write(Buffer.concat(step.map(([type, member]) => encodeEvent(type, member))));
                sink.write(encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }));
                sink.end();
                this.record({
                    ...base,
                    caller: "main_scripted",
                    status: 200,
                    ms: performance.now() - started,
                    firstByteMs: 0,
                    inputTokens: 0,
                    outputTokens: 0,
                    cacheReadTokens: 0,
                    cacheWriteTokens: 0,
                });
                return;
            }
            this.scriptMismatches++;
        }
        const probe = scope?.probe;
        if (probe && caller === "main") {
            const text = received.body.toString("utf8");
            const lastUserIndex = messages.map((m) => m.role).lastIndexOf("user");
            const lastUser = JSON.stringify(messages[lastUserIndex] ?? {});
            base.delivered = {
                answer: deliveredToken(text, probe.answer),
                stale: deliveredToken(text, probe.stale),
                inLastUser: deliveredToken(lastUser, probe.answer),
            };
            base.toolsUsed = turnExchanges(messages, turnStart(messages)).map((use) => use.name);
        }
        const deadlineAt = Math.min(
            scope?.deadlineAt ?? Number.POSITIVE_INFINITY,
            Date.now() + REQUEST_DEADLINE_MS,
        );
        await this.forward(modelId, streaming, body, sink, base, started, deadlineAt, budget);
    }

    /** Takes what the user typed in the turn `key`, by which a later summary says what it is of. */
    typing(key: string, text: string): void {
        const lines = text.split("\n").map(worded);
        const line = lines.reduce((longest, line) =>
            line.length > longest.length ? line : longest,
        );
        this.typed.push({ key, shown: [worded(text), line] });
    }

    /**
     * The turn that a summary of the daemon's, or a compaction of the harness's own, is of, where that is not the open one:
     * that of the last message in the request which the user typed. A part of a long turn can hold none, and is of the turn of
     * the part ahead of it, as its own kind of summary has it. A compaction ahead of the agent's first request in the open
     * turn is of what stood before, also where the harness sends the new prompt with it.
     */
    private summaryOf(body: ConverseBody, caller: Caller): string | undefined {
        const isHarness = caller === "native_compaction";
        if (!isHarness && caller !== "history_summarizer") return undefined;
        const open = this.scope?.key;
        const isEarly = isHarness && this.newestRequest.turn !== open;
        // Behind a compaction that took the new prompt with it, what the agent did since is of the open turn.
        const own = !isEarly && this.folded === open ? open : this.compacted;
        let turn = isHarness ? own : this.summarized;
        const parts = typedIn(body).map(worded);
        for (const part of parts) {
            // Of the messages that the part can be it is the longest, and of two with one text the first behind the one ahead.
            const sizes = this.typed.map(({ key, shown }) =>
                isEarly && key === open ? 0 : Math.max(...shown.map((of) => shownIn(part, of))),
            );
            const longest = Math.max(1, ...sizes);
            const since = this.typed.findIndex(({ key }) => key === turn);
            const same = [...sizes.keys()].filter((i) => sizes[i] === longest);
            const at = same.find((i) => i > since) ?? same.at(-1);
            if (at !== undefined) turn = this.typed[at]?.key;
        }
        const whole = this.typed.find(({ key }) => key === open)?.shown[0] ?? "";
        if (isEarly && parts.some((part) => shownIn(part, whole) > 0)) {
            // The agent's first request can lack its prompt then, and is the turn's first step all the same.
            this.folded = open;
            this.served = { key: open, next: 0 };
        }
        if (isHarness && !isEarly) this.folded = undefined;
        if (isHarness) this.compacted = turn;
        else this.summarized = turn;
        return turn === open ? undefined : turn;
    }

    /** Reads one event of a forwarded answer: the tool call that it ends, whose input stands as its text where it is no JSON. */
    private readToolUse(
        uses: Map<unknown, { name: string; input: string }>,
        turn: string | null,
        type: string,
        { contentBlockIndex: at, start, delta }: BlockEvent,
    ): AskedTool | undefined {
        const use = uses.get(at);
        if (type === "contentBlockStart" && start?.toolUse) {
            uses.set(at, { name: start.toolUse.name, input: "" });
        } else if (type === "contentBlockDelta" && use) {
            use.input += delta?.toolUse?.input ?? "";
        } else if (type === "contentBlockStop" && use) {
            uses.delete(at);
            let input: unknown = use.input;
            try {
                const parsed = JSON.parse(use.input || "{}");
                // One that is nested too deep for a key stands as its text.
                canonicalJson(parsed);
                input = parsed;
            } catch {}
            return { turn, name: use.name, input };
        }
        return undefined;
    }

    private async scriptedStep(body: ConverseBody, turn: ArmTurn): Promise<AnswerEvents | null> {
        const messages = body.messages ?? [];
        // A turn starts at its prompt: behind a compaction of its own, the harness asks on with a message of its own.
        // The user's last text is read only where no user message holds the prompt whole.
        const prompted = promptAt(messages, turn.user);
        const anchor = prompted < 0 ? turnStart(messages) : prompted;
        if (anchor < 0) return null;
        // A block of memory can stand in the same message, ahead of the prompt's own text.
        const holding = (messages[anchor]?.content ?? [])
            .map(({ text }) => String(text ?? ""))
            .filter((text) => text.includes(turn.user.slice(0, 80)));
        const prompt = holding.includes(turn.user) ? turn.user : holding.at(-1);
        // OpenCode can sum up a turn with its prompt and asks on with a word of its own alone, which is the turn's next step.
        const key = this.scope?.key;
        const next =
            prompt === undefined && this.served?.key === key ? this.served?.next : undefined;
        if (prompt === undefined ? next === undefined : prompt.length > turn.user.length + 6000)
            return null;
        // A text ends a turn, so the tool calls alone are steps done. A turn that is done is served its last text again,
        // which the log of the arm `keyed` takes, and a summary of the harness's own behind the prompt counts for nothing.
        const made = turnExchanges(messages, anchor);
        const { steps, own = [] } = turn;
        const unknown = made.filter(
            ({ name, output }) =>
                own.some(({ tool }) => tool === name) && output.includes('"outcome":"unavailable"'),
        );
        const all = [...steps.slice(0, -1), ...own, ...steps.slice(-1)];
        const done = next ?? made.length - Math.min(unknown.length, RESENDS);
        const step = all[done] ?? { kind: "text" as const, text: "Done." };
        this.served = { key, next: step.kind === "text" ? done : done + 1 };
        if (step.kind === "own" && unknown.length > 0) await Bun.sleep(RESEND_MS);
        if (step.kind === "text") return textEvents(step.text);
        const spec = (body.toolConfig?.tools ?? []).find(
            (tool) => tool.toolSpec?.name.toLowerCase() === step.tool.toLowerCase(),
        )?.toolSpec;
        if (!spec) return null;
        const props = spec.inputSchema?.json?.properties ?? {};
        const input: Record<string, unknown> = {};
        if (step.kind === "own") Object.assign(input, step.input);
        else if (step.tool === "read") {
            const whole = ["filePath", "file_path"].find((name) => name in props);
            if (whole) input[whole] = join(this.options.workdir, step.path);
            else input.path = step.path;
        } else {
            input.command = step.command;
            if ("description" in props) input.description = step.description;
        }
        const toolUseId = `tooluse_ab${(++this.toolSeq).toString(36)}${Date.now().toString(36)}`;
        return toolUseEvents(toolUseId, spec.name, input);
    }

    private async forward(
        modelId: string,
        streaming: boolean,
        body: ConverseBody,
        sink: Sink,
        base: CallBase,
        started: number,
        deadlineAt: number,
        budget?: TaskBudget,
    ): Promise<void> {
        let firstByteMs: number | null = null;
        let stopped = false;
        let metadata = false;
        let status = 200;
        let error: string | undefined;
        let headersSent = false;
        let isEnded = false;
        const extra = body.additionalModelRequestFields as
            | { thinking?: { type?: string } }
            | undefined;
        // Every arm forwards without an `enabled` thinking field, which the model refuses, and with an
        // `adaptive` one as it came, so the `on` and `onraw` arms differ by the temperature alone.
        if (extra?.thinking?.type === "enabled") delete extra.thinking;
        const inference = body.inferenceConfig as Record<string, number> | undefined;
        if (this.options.stripTemperature && inference?.temperature !== undefined) {
            delete inference.temperature;
            this.temperatureStripped++;
        }
        const isHarness = ownerOf(base) === "harness";
        // An answer that ends at a limit which the budget lowered would have passed the budget.
        const maxTokens = (!comesAgain(base) && budget?.outputLeft) || Number.POSITIVE_INFINITY;
        const own = inference?.maxTokens ?? this.options.outputTokens ?? Number.POSITIVE_INFINITY;
        const isLowered = maxTokens < own;
        if (isLowered) body.inferenceConfig = { ...inference, maxTokens };
        let isCut = false;
        const open = new AbortController();
        if (isHarness) this.openCalls.add(open);
        if (isHarness && base.turn !== null && base.turn === this.abandonedTurn) open.abort();
        const { signal } = open;
        // An answer that the budget broke off is read to its end for its usage, and the harness's leaving ends it no more.
        const isLeft = () => void (isEnded || open.abort());
        if (sink.signal.aborted) isLeft();
        sink.signal.addEventListener("abort", isLeft);
        let arrivedBytes = 0;
        const uses = new Map<unknown, { name: string; input: string }>();
        const askedTools: AskedTool[] = [];
        let reported: ReportedUsage | undefined;
        let localRetries = 0;
        const send = (command: ConverseStreamCommand | ConverseCommand): Promise<any> =>
            sendWithRetry(() => this.upstream(command, { abortSignal: signal }), {
                deadlineAt,
                signal,
                onRetry: () => {
                    this.retries++;
                    localRetries++;
                },
            });
        try {
            if (streaming) {
                const response = await send(
                    new ConverseStreamCommand({ ...body, modelId } as never),
                );
                sink.status(200, { "content-type": "application/vnd.amazon.eventstream" });
                headersSent = true;
                for await (const event of response.stream as AsyncIterable<
                    Record<string, unknown>
                >) {
                    if (signal.aborted) {
                        // The harness gave up on this response, so the call ended short of
                        // the provider's final event.
                        status = 499;
                        error = "client disconnected before the stream ended";
                        break;
                    }
                    for (const [type, member] of Object.entries(event)) {
                        if (member === undefined) continue;
                        if (firstByteMs === null) firstByteMs = performance.now() - started;
                        if (type === "metadata")
                            reported = (member as { usage?: ReportedUsage }).usage;
                        // A complete stream carries both `messageStop` and the `metadata` after it.
                        if (type === "messageStop") {
                            stopped = true;
                            isCut = (member as { stopReason?: string }).stopReason === "max_tokens";
                        }
                        if (type === "contentBlockDelta") {
                            // What the model wrote, and not the frame around each piece of it.
                            const { text, toolUse, reasoningContent } =
                                (member as BlockEvent).delta ?? {};
                            const wrote = text ?? toolUse?.input ?? reasoningContent?.text ?? "";
                            arrivedBytes += Buffer.byteLength(wrote);
                        }
                        const isTool = (member as BlockEvent).start?.toolUse !== undefined;
                        const isOver = isTool && budget && !budget.takesTool(ownerOf(base));
                        if (isOver && isHarness && !isEnded) {
                            status = 400;
                            error = spentBy(budget);
                            sink.write(encodeEvent("validationException", { message: error }));
                            isEnded = true;
                            this.openCalls.delete(open);
                            sink.end();
                        }
                        const asked = this.readToolUse(uses, base.turn, type, member as BlockEvent);
                        if (asked && !isEnded) askedTools.push(asked);
                        if (type === "metadata") metadata = true;
                        // Bedrock reports a failure after the response began as a stream member,
                        // so the record carries it as the call's outcome while the harness
                        // still receives the event.
                        if (type.endsWith("Exception") && !isEnded) {
                            status = STREAM_EXCEPTION_STATUS[type] ?? 500;
                            error = `${type}: ${(member as { message?: string }).message ?? ""}`;
                        }
                        if (!isEnded) sink.write(encodeEvent(type, member));
                    }
                }
                // A Converse stream ends with messageStop and its usage metadata; one that stops
                // short is incomplete, whether the harness went away or the provider's stream
                // ended early.
                if (!(stopped && metadata) && status === 200) {
                    status = signal.aborted ? 499 : 502;
                    error = signal.aborted
                        ? "client disconnected before the stream ended"
                        : "the stream ended before messageStop and metadata";
                }
            } else {
                const response = await send(new ConverseCommand({ ...body, modelId } as never));
                reported = response.usage;
                isCut = response.stopReason === "max_tokens";
                for (const { toolUse: use } of response.output?.message?.content ?? []) {
                    if (!use) continue;
                    if (budget && !budget.takesTool(ownerOf(base)) && isHarness)
                        throw Object.assign(new Error(spentBy(budget)), {
                            name: "ValidationException",
                            $metadata: { httpStatusCode: 400 },
                        });
                    canonicalJson(use.input);
                    askedTools.push({ turn: base.turn, name: use.name, input: use.input });
                }
                const { $metadata: _metadata, ...rest } = response;
                sink.status(200, { "content-type": "application/json" });
                headersSent = true;
                sink.write(Buffer.from(JSON.stringify(rest)));
            }
        } catch (caught) {
            const failure = caught as {
                name?: string;
                message?: string;
                $metadata?: { httpStatusCode?: number };
            };
            if (!isEnded) {
                status = failure.$metadata?.httpStatusCode ?? 500;
                error = `${failure.name}: ${failure.message}`;
            }
            if (!headersSent) {
                sink.status(status, {
                    "content-type": "application/json",
                    "x-amzn-errortype": failure.name ?? "InternalServerException",
                });
                sink.write(
                    Buffer.from(JSON.stringify({ message: failure.message ?? "gateway error" })),
                );
            }
        }
        this.openCalls.delete(open);
        sink.signal.removeEventListener("abort", isLeft);
        if (isHarness && (status === 200 || signal.aborted || isEnded))
            this.toolCalls.push(...askedTools);
        const arrived = estimateTokens(arrivedBytes);
        const estimates = { estimated: base.estimatedInputTokens, arrived };
        budget?.took(estimates, { ...reported }, isLowered && isCut, ownerOf(base));
        // A title or a compaction beside the agent's own requests is no step of the task.
        if (isHarness && base.caller === "main" && status === 200) budget?.answered(askedTools);
        if (!isEnded) sink.end();
        // A provider refusal of the request's shape (400) is the evidence a harness or Eidnara
        // defect leaves, so the first few of each class are kept with their bodies.
        if (status >= 400 && status !== 429 && this.dumped < 8) {
            this.dumped++;
            appendFileSync(
                join(this.options.dumpDir, "failed-requests.jsonl"),
                `${JSON.stringify({ modelId, error, body })}\n`,
            );
        }
        const record: CallRecord = {
            ...base,
            status,
            ms: performance.now() - started,
            firstByteMs,
            inputTokens: reported?.inputTokens ?? 0,
            outputTokens: reported?.outputTokens ?? 0,
            cacheReadTokens: reported?.cacheReadInputTokens ?? 0,
            cacheWriteTokens: reported?.cacheWriteInputTokens ?? 0,
            retries: localRetries,
            ...(error ? { error } : {}),
        };
        this.record(record, reported);
    }
}
