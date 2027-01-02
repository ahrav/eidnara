import {
    inspectReferenceableMessages,
    readOwnDataProperty,
} from "../hooks/context/transform-capture";
import { isRecord } from "./record-type-guard";

/**
 * Which results the step that writes answers, by the host's own array: those behind the last step of the model that ended.
 * A memory or note write carries it as `answers` (host wire protocol, Section 7.21), and the daemon refuses the write where
 * one of them is kept out, whether or not a pass has shown it the request.
 */
export interface Answers {
    /** The ids of the messages that hold them. */
    readonly results: readonly string[];
    /** Their tools, each that a script among them called, and those of the saved outputs that they read. */
    readonly tools: readonly string[];
    /** The sessions of the subagents whose reports are among them. */
    readonly sessions: readonly string[];
}

/** The call of one tool result, as the daemon stores the digest of one that a pass withheld (Section 7.21). */
export interface AnsweredCall {
    readonly id: string;
    readonly tool: string;
}

/** The daemon takes it for a listed tool's name on every route that lists one, as it does where a record names no tool. */
const UNNAMED = "tool";
/** The daemon's bounds on the member. */
const MAX_ANSWERED = 1024;
const MAX_STRING_BYTES = 256;
const MAX_SAVED = 256;

/** The files with saved results so far, by the tools of each. */
type Saved = Map<string, readonly string[]>;
/** By session, for those whose user lists a tool, until a deletion in OpenCode or the end of the session's runtime in Pi. */
const kept = new Map<string, { answers?: Answers; saved?: Saved }>();
/** By session, the calls whose results its newest request answers, whatever the user lists. */
const calls = new Map<string, readonly AnsweredCall[]>();

const isText = (value: unknown): value is string => typeof value === "string";
/** The wire takes no half of a surrogate pair. */
const isSendable = (value: unknown): value is string =>
    isText(value) && Buffer.byteLength(value) <= MAX_STRING_BYTES && !/\p{Surrogate}/u.test(value);

/**
 * One result: its tools, the arguments of its call, `undefined` where its message lacks them, the session that it reports
 * for, and the files that hold all of it.
 */
interface Result {
    readonly tools: readonly unknown[];
    readonly input: unknown;
    readonly session?: unknown;
    readonly files?: readonly unknown[];
    /** The id of its call. What the person ran or gave has none. */
    readonly call?: unknown;
}
/** What the model said in one step, or what came between two: `isStep` where the model said something and ended. */
type Stretch = { readonly isStep: boolean; readonly results: readonly Result[] };

/** The tools that the tool of Pi's result `message` called, as the daemon reads them from Pi's record of a script's calls. */
function calledTools({ nestedCalls }: Record<string, unknown>): unknown[] {
    if (nestedCalls === undefined) return [];
    const { calls, complete } = isRecord(nestedCalls) ? nestedCalls : {};
    return complete === true && Array.isArray(calls) ? calls.map((call) => call?.name) : [UNNAMED];
}

/**
 * The files to which Pi saved the whole output of `message`: the one of its record, or each that a notice in its text
 * names, as the daemon reads one: `[... Full output: <path>]` or `[Full output: <path> (read ...)]`.
 */
function savedCopies({ fullOutputPath, details, content }: Record<string, unknown>): unknown[] {
    const own = [fullOutputPath, isRecord(details) && details.fullOutputPath].find(isText);
    if (own !== undefined) return [own];
    const texts = Array.isArray(content) ? content.map((part) => part?.text).filter(isText) : [];
    const notices = texts.join("\n").match(/^\[.*\]$/gm) ?? [];
    // Another tool's output can hold anything, so no expression here looks for a line's parts in each place.
    const named = notices.map((line) => line.slice(0, -1).split("Full output: ")[1]);
    return named.map((path) => path?.replace(/ \(read.*$/, ""));
}

const callId = (call: { id?: unknown; callId?: unknown }) => [call.id, call.callId].find(isText);

/** The arguments of the calls so far, by the id of each. */
type Inputs = Map<unknown, unknown>;

/** The stretch of one `message` of Pi. */
function ofPi(message: Record<string, unknown>, inputs: Inputs): Stretch {
    const { role, content, stopReason } = message;
    const files = savedCopies(message);
    const results: Result[] = [];
    if (role === "toolResult") {
        const tools = [message.toolName, ...calledTools(message)];
        const call = message.toolCallId;
        results.push({ tools, input: inputs.get(call) ?? null, files, call });
    } else if (role === "bashExecution" && message.excludeFromContext !== true)
        results.push({ tools: ["bash"], input: null, files });
    else if (role === "user") {
        const parts = Array.isArray(content) ? content : [{ type: "text", text: content }];
        const first = parts.find((part) => part?.type === "text")?.text;
        if (isText(first) && first.startsWith('<file name="/'))
            results.push({ tools: ["read"], input: null });
    } else if (role === "assistant" && Array.isArray(content)) {
        const calls = content.filter((part) => part?.type === "toolCall");
        // Two calls of one message under one id cannot be told apart by their results.
        for (const call of calls) inputs.set(callId(call), []);
        for (const call of calls) (inputs.get(callId(call)) as unknown[]).push(call.arguments);
    }
    const isStep = role === "assistant" && !/^(error|aborted)$/.test(String(stopReason));
    return { isStep, results };
}

/** The result in OpenCode's `part`, by the fields that the daemon's codec reads. */
function ofPart(part: Record<string, unknown>, inputs: Inputs): Result[] {
    const { text, synthetic, mime, url } = part;
    const metadata = isRecord(part.metadata) ? part.metadata : {};
    const isOwn = synthetic !== undefined && synthetic !== false;
    // A file that the user gave with the message is a result of `read`: OpenCode's own line on the read, an editor's
    // attachment (`ATTACHMENT_RECORD` in `memory-capture.ts`), or an address that is the text itself.
    if (
        (isText(text) && isOwn && text.startsWith("Called the Read tool with the following")) ||
        metadata["eidnara-attachment"] === true ||
        (mime === "text/plain" && isText(url) && url.startsWith("data:"))
    )
        return [{ tools: ["read"], input: null }];
    const state = isRecord(part.state) ? part.state : {};
    const status = [state.status, part.status].find(isText);
    if (part.type !== "tool") return [];
    const id = [part.callID, part.callId, part.id].find(isText);
    const [own] = [state.input, part.input, part.args].filter((it) => it !== undefined);
    // A call that still runs here can have its result in a later message, without its arguments.
    const input = own ?? inputs.get(id);
    inputs.set(id, input);
    if (status !== "completed" && status !== "error") return [];
    const tool = [part.tool, part.toolName, part.name].find(isText);
    const { outputPath, sessionId } = isRecord(state.metadata) ? state.metadata : {};
    const session = tool === "task" ? sessionId : undefined;
    return [{ tools: [tool], input, session, files: [outputPath], call: id }];
}

const SAYS = new Set<unknown>(["text", "reasoning", "tool", "file"]);

/** The stretches of `row`, a message of OpenCode. What the person ran stands in an assistant's message without a step. */
function ofOpenCode({ info, parts }: Record<string, unknown>, inputs: Inputs): Stretch[] {
    const { role, summary, error, time } = isRecord(info) ? info : {};
    const isEnded = !error && isRecord(time) && typeof time.completed === "number";
    const steps: Record<string, unknown>[][] = [[]];
    for (const part of (parts as unknown[]).filter(isRecord)) {
        if (part.type === "step-start") steps.push([]);
        steps.at(-1)?.push(part);
    }
    return steps.map((step) => {
        const isOne = role === "assistant" && summary !== true && step[0]?.type === "step-start";
        const hasEnd = isEnded || step.some(({ type }) => type === "step-finish");
        const isStep = isOne && hasEnd && step.some(({ type }) => SAYS.has(type));
        return { isStep, results: step.flatMap((part) => ofPart(part, inputs)) };
    });
}

const stretchesOf = (row: Record<string, unknown>, inputs: Inputs): Stretch[] =>
    Array.isArray(row.parts) ? ofOpenCode(row, inputs) : [ofPi(row, inputs)];

/** Whether a text of a call's `input` holds `path`. The names of its fields are no texts of it. */
const holds = (input: unknown, path: string): boolean =>
    isText(input)
        ? input.includes(path)
        : typeof input === "object" && Object.values(input ?? {}).some((it) => holds(it, path));

/** The tools of `result`, with those of each saved output that its arguments name. Its own files are theirs from now on. */
function toolsOf({ tools, input, files = [] }: Result, saved: Saved): string[] {
    const read = [...saved].flatMap(([path, from]) => (holds(input, path) ? from : []));
    // A tool can print any count of Pi's notices. Past the bound each call can name one that is not held.
    if (saved.size > MAX_SAVED) read.push(UNNAMED);
    const all = [
        ...new Set([...tools, ...read].map((tool) => (isSendable(tool) ? tool : UNNAMED))),
    ];
    for (const path of files)
        if (saved.size <= MAX_SAVED && isText(path) && /^\/./.test(path)) saved.set(path, all);
    return all;
}

/**
 * A request of `sessionId` goes out. Until it is read its writes say nothing, and the daemon judges them by what a pass has
 * shown it. So they do where the user lists no tool.
 */
export function noteRequestBegun(sessionId: string, withholdsResults: boolean): void {
    const saved = kept.get(sessionId)?.saved;
    if (withholdsResults) kept.set(sessionId, saved ? { saved } : {});
    else kept.delete(sessionId);
}

/** One goes out that nobody reads: of `sessionId`, or of a session that cannot be told, so that each one kept here can be it. */
export function noteRequestUnread(sessionId?: string): void {
    for (const id of sessionId === undefined ? [...kept.keys()] : [sessionId])
        noteRequestBegun(id, kept.has(id));
}

/**
 * A reader of the messages of one conversation, each in its turn: `answeredIn` says which calls' results it answers, and
 * `waiting` which no step has answered yet. A step answers what stands behind the last one that ended. A result whose id or
 * tool the row does not give is left out.
 */
export function answerReader() {
    const waiting: AnsweredCall[] = [];
    const answeredIn = (row: unknown): readonly AnsweredCall[] => {
        const answered: AnsweredCall[] = [];
        for (const { isStep, results } of isRecord(row) ? stretchesOf(row, new Map()) : []) {
            if (isStep) answered.push(...waiting.splice(0));
            for (const { call: id, tools } of results)
                if (isSendable(id) && isSendable(tools[0])) waiting.push({ id, tool: tools[0] });
        }
        return answered.slice(-MAX_ANSWERED);
    };
    return { answeredIn, waiting: (): readonly AnsweredCall[] => waiting.slice(-MAX_ANSWERED) };
}

/** The calls whose results the next step of `rows` answers: those from the last message on in which a step ended. None where a row cannot be read. */
function callsWaiting(rows: readonly unknown[]): readonly AnsweredCall[] {
    const read: unknown[] = [];
    try {
        for (let index = rows.length - 1; index >= 0; index -= 1) {
            const row = readOwnDataProperty(rows, index);
            if (!inspectReferenceableMessages([row]).ok || !isRecord(row)) return [];
            read.unshift(row);
            if (stretchesOf(row, new Map()).some(({ isStep }) => isStep)) break;
        }
    } catch {
        // A row larger than a capture can be.
        return [];
    }
    const reader = answerReader();
    for (const row of read) reader.answeredIn(row);
    return reader.waiting();
}

/** The host's array of a request that goes out, whose message at `index` has the id `idAt(index)`. */
export function noteRequestRead(
    sessionId: string,
    rows: readonly unknown[],
    idAt: (index: number) => unknown,
): void {
    calls.set(sessionId, callsWaiting(rows));
    const last = kept.get(sessionId);
    if (!last) return;
    kept.set(sessionId, {});
    // The first request in this process reads the whole array for the files. Each later one has the new results at its end.
    const saved: Saved = last.saved ?? new Map();
    const read: [number, Record<string, unknown>][] = [];
    let lacksInput = false;
    for (let index = rows.length - 1; index >= 0; index -= 1) {
        const row = readOwnDataProperty(rows, index);
        // No message of plain data, or one larger than a capture can be.
        if (!inspectReferenceableMessages([row]).ok || !isRecord(row)) return;
        read.push([index, row]);
        const stretches = stretchesOf(row, new Map());
        // The arguments of one in OpenCode can stand in any message ahead of it.
        lacksInput ||= stretches.some((it) => it.results.some(({ input }) => input === undefined));
        if (last.saved && !lacksInput && stretches.some(({ isStep }) => isStep)) break;
    }
    const inputs: Inputs = new Map();
    let waiting: { index: number; tools: string[]; session: unknown }[] = [];
    for (const [index, row] of read.reverse())
        for (const { isStep, results } of stretchesOf(row, inputs)) {
            if (isStep) waiting = [];
            for (const result of results)
                waiting.push({ index, tools: toolsOf(result, saved), session: result.session });
        }
    const answers: Answers = {
        results: [...new Set(waiting.map(({ index }) => idAt(index)).filter(isSendable))],
        tools: [...new Set(waiting.flatMap(({ tools }) => tools))],
        sessions: [...new Set(waiting.map(({ session }) => session).filter(isSendable))],
    };
    const isTooMany = Object.values(answers).some((list) => list.length > MAX_ANSWERED);
    const unnamed = { results: [], tools: [UNNAMED], sessions: [] };
    kept.set(sessionId, { answers: isTooMany ? unnamed : answers, saved });
}

/** What a write of `sessionId` carries. */
export function answersOf(sessionId: string): Answers | undefined {
    return kept.get(sessionId)?.answers;
}

/** The calls whose results the step of `sessionId` that is under way answers, for a list that it makes. */
export function callsOf(sessionId: string): readonly AnsweredCall[] {
    return calls.get(sessionId) ?? [];
}

export function forgetRequest(sessionId: string): void {
    kept.delete(sessionId);
    calls.delete(sessionId);
}
