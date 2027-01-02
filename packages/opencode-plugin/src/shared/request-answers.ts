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

/** The daemon takes it for a listed tool's name on every route that lists one, as it does where a record names no tool. */
const UNNAMED = "tool";
/** The daemon's bounds on the member. */
const MAX_ANSWERED = 1024;
const MAX_STRING_BYTES = 256;
const MAX_SAVED = 256;

/** The files with saved results so far, as JSON has them, by the tools of each. */
type Saved = Map<string, readonly string[]>;
/** By session, for those whose user lists a tool, until a deletion in OpenCode or the end of the session's runtime in Pi. */
const kept = new Map<string, { answers?: Answers; saved?: Saved }>();

const isText = (value: unknown): value is string => typeof value === "string";
/** The wire takes no half of a surrogate pair. */
const isSendable = (value: unknown): value is string =>
    isText(value) && Buffer.byteLength(value) <= MAX_STRING_BYTES && !/\p{Surrogate}/u.test(value);

/** One result: its tools, the arguments of its call, the session that it reports for, and the files that hold all of it. */
interface Result {
    readonly tools: readonly unknown[];
    readonly input?: unknown;
    readonly session?: unknown;
    readonly files?: readonly unknown[];
}
/** What the model said in one step, or what came between two: `isStep` where the model said something and ended. */
interface Stretch {
    readonly isStep: boolean;
    readonly results: readonly Result[];
}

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

/** The stretch of one `message` of Pi. `inputs` are the arguments of the calls so far, by the id of each. */
function ofPi(message: Record<string, unknown>, inputs: Map<unknown, unknown[]>): Stretch {
    const { role, content, stopReason } = message;
    const files = savedCopies(message);
    let results: Result[] = [];
    if (role === "toolResult")
        results = [
            {
                tools: [message.toolName, ...calledTools(message)],
                input: inputs.get(message.toolCallId),
                files,
            },
        ];
    else if (role === "bashExecution" && message.excludeFromContext !== true)
        results = [{ tools: ["bash"], files }];
    else if (role === "user") {
        const parts = Array.isArray(content) ? content : [{ type: "text", text: content }];
        const first = parts.find((part) => part?.type === "text")?.text;
        if (isText(first) && first.startsWith('<file name="/')) results = [{ tools: ["read"] }];
    } else if (role === "assistant" && Array.isArray(content)) {
        const calls = content.filter((part) => part?.type === "toolCall");
        // Two calls of one message under one id cannot be told apart by their results.
        for (const id of new Set(calls.map(callId)))
            inputs.set(
                id,
                calls.filter((call) => callId(call) === id).map((call) => call.arguments),
            );
    }
    return {
        isStep: role === "assistant" && !/^(error|aborted)$/.test(String(stopReason)),
        results,
    };
}

/** The result in OpenCode's `part`, by the fields that the daemon's codec reads. */
function ofPart(part: Record<string, unknown>): Result[] {
    const { text, synthetic, mime, url } = part;
    const metadata = isRecord(part.metadata) ? part.metadata : {};
    // A file that the user gave with the message is a result of `read`: OpenCode's own line on the read, an editor's
    // attachment (`ATTACHMENT_RECORD` in `memory-capture.ts`), or an address that is the text itself.
    if (
        (isText(text) && synthetic && text.startsWith("Called the Read tool with the following")) ||
        metadata["eidnara-attachment"] === true ||
        (mime === "text/plain" && isText(url) && url.startsWith("data:"))
    )
        return [{ tools: ["read"] }];
    const state = isRecord(part.state) ? part.state : {};
    const status = [state.status, part.status].find(isText);
    if (part.type !== "tool" || (status !== "completed" && status !== "error")) return [];
    const tool = [part.tool, part.toolName, part.name].find(isText);
    const { outputPath, sessionId } = isRecord(state.metadata) ? state.metadata : {};
    const [input] = [state.input, part.input, part.args].filter((it) => it !== undefined);
    const session = tool === "task" ? sessionId : undefined;
    return [{ tools: [tool], input, session, files: [outputPath] }];
}

const SAYS = new Set<unknown>(["text", "reasoning", "tool", "file"]);

/** The stretches of `row`, a message of OpenCode. What the person ran stands in an assistant's message without a step. */
function ofOpenCode({ info, parts }: Record<string, unknown>): Stretch[] {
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
        return { isStep, results: step.flatMap(ofPart) };
    });
}

/** Whether `row` is a message of plain data, no larger than a capture can be. */
function isPlain(row: unknown): row is Record<string, unknown> {
    try {
        return isRecord(row) && inspectReferenceableMessages([row]).ok;
    } catch {
        return false;
    }
}

const stretchesOf = (row: Record<string, unknown>, inputs: Map<unknown, unknown[]>): Stretch[] =>
    Array.isArray(row.parts) ? ofOpenCode(row) : [ofPi(row, inputs)];

/** The tools of `result`, with those of each saved output that its arguments name. Its own files are theirs from now on. */
function toolsOf({ tools, input, files = [] }: Result, saved: Saved): string[] {
    const text = saved.size > 0 ? (JSON.stringify(input) ?? "") : "";
    const read = [...saved].flatMap(([path, from]) => (text.includes(path) ? from : []));
    // A tool can print any count of Pi's notices. Past the bound each call can name one that is not held.
    if (saved.size > MAX_SAVED) read.push(UNNAMED);
    const all = [
        ...new Set([...tools, ...read].map((tool) => (isSendable(tool) ? tool : UNNAMED))),
    ];
    for (const path of files)
        if (saved.size <= MAX_SAVED && isText(path) && /^\/./.test(path))
            saved.set(JSON.stringify(path).slice(1, -1), all);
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

/** The host's array of a request that goes out, whose message at `index` has the id `idAt(index)`. */
export function noteRequestRead(
    sessionId: string,
    rows: readonly unknown[],
    idAt: (index: number) => unknown,
): void {
    const last = kept.get(sessionId);
    if (!last) return;
    kept.set(sessionId, {});
    // The first request in this process reads the whole array for the files. Each later one has the new results at its end.
    const saved: Saved = last.saved ?? new Map();
    const read: [number, Record<string, unknown>][] = [];
    for (let index = rows.length - 1; index >= 0; index -= 1) {
        const row = readOwnDataProperty(rows, index);
        if (!isPlain(row)) return;
        read.push([index, row]);
        if (last.saved && stretchesOf(row, new Map()).some(({ isStep }) => isStep)) break;
    }
    const inputs = new Map<unknown, unknown[]>();
    let waiting: { id: unknown; tools: string[]; session: unknown }[] = [];
    for (const [index, row] of read.reverse())
        for (const { isStep, results } of stretchesOf(row, inputs)) {
            if (isStep) waiting = [];
            for (const result of results)
                waiting.push({
                    id: idAt(index),
                    tools: toolsOf(result, saved),
                    session: result.session,
                });
        }
    const answers: Answers = {
        results: [...new Set(waiting.map(({ id }) => id).filter(isSendable))],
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

export function forgetRequest(sessionId: string): void {
    kept.delete(sessionId);
}
