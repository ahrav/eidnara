import { inspectReferenceableMessages } from "../hooks/context/transform-capture";
import { isRecord } from "./record-type-guard";

/**
 * Which results the step that writes answers, by the host's own array: those behind the last step of the model that ended.
 * A memory or note write carries it as `answers` (host wire protocol, Section 7.21), and the daemon refuses the write where
 * one of them is kept out, whether or not a pass has shown it the request.
 */
export interface Answers {
    /** Where each stands, as `<message id>#<its place among the results of that>`, but for one that repeats its call. */
    readonly results: readonly string[];
    /** Their tools, each that a script among them called, and those of the saved outputs that they read. */
    readonly tools: readonly string[];
    /** The sessions of the subagents whose reports are among them. */
    readonly sessions: readonly string[];
}

/** The call of one tool result, as the daemon stores the digest of one that a pass withheld (Section 7.9). */
export interface AnsweredCall {
    readonly id: string;
    readonly tool: string;
}

/** The daemon takes it for a listed tool's name on every route that lists one, as it does where a record names no tool. */
const UNNAMED = "tool";
/** The daemon's bounds on the member. */
const MAX_ANSWERED = 1024;
const MAX_STRING_BYTES = 256;
const MAX_SAVED = 4096;

/** By session, its newest request with what that held as it went out, where the user lists a tool. */
const noted = new Map<string, { answers?: Answers | undefined }>();
/** What a write says of which nobody can tell. */
const UNTOLD: Answers = { results: [], tools: [UNNAMED], sessions: [] };

const isText = (value: unknown): value is string => typeof value === "string";
/** The wire takes no half of a surrogate pair. */
const isSendable = (value: unknown): value is string =>
    isText(value) && Buffer.byteLength(value) <= MAX_STRING_BYTES && !/\p{Surrogate}/u.test(value);
const named = (tool: unknown): string => (isSendable(tool) ? tool : UNNAMED);
/**
 * Where a result stands in `message`. A pass withholds the answer to a question, and a to-do list, with the call that it
 * repeats (`repeats_its_call` in the daemon), so that says nothing of the step behind it, and its place is not told.
 */
const placeIn = (message: unknown, place: number, tool = ""): string | undefined => {
    const isTold = isText(message) && tool !== "question" && !/^todowrite$/i.test(tool);
    return isTold ? `${message}#${place}` : undefined;
};

/**
 * One result: the id of its call, none for what the person ran or gave, its tools, the arguments of its call, the session
 * that it reports for, the files that hold all of it, where it stands, and whether its own step has answered it.
 */
export interface Result {
    readonly at?: string;
    readonly isAnswered?: boolean;
    /** Whether the provider ran it, and its step said something behind it. */
    readonly isFollowed?: boolean;
    readonly call?: unknown;
    readonly tools: readonly string[];
    readonly input?: unknown;
    readonly session?: unknown;
    readonly files?: readonly unknown[];
}
/**
 * What the model said in one step, or what came between two: `isStep` where the model said something and ended. `calls` are
 * the ids of its calls, and `results` what the next step answers of it, beside each that it has answered itself.
 */
export type Stretch = { isStep: boolean; calls: unknown[]; results: Result[] };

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
    const named = notices.map((line) => line.slice(0, -1).replace(/^.*?Full output: |^.*$/, ""));
    return named.map((path) => path.replace(/^(.*) \(read.*$/, "$1"));
}

const callId = (call: { id?: unknown; callId?: unknown }) => [call.id, call.callId].find(isText);

/** The arguments of the calls so far, by the id of each. */
export type Inputs = Map<unknown, unknown>;

const OPENS_A_FILE = '<file name="/';

/** Whether `text` begins with a file that the user gave with a Pi message, by the daemon's rule (`given_files_place`). */
function beginsWithFile(text: unknown): boolean {
    if (!isText(text) || !text.startsWith(OPENS_A_FILE)) return false;
    const line = text.split("\n", 1)[0] ?? "";
    const opened = line.endsWith('">') ? line.length : text.indexOf('">') + 2;
    const inner = `${text.slice(opened)}\n`;
    const bytes = Buffer.byteLength(text.slice(0, opened));
    const isOpened = opened > 1 && bytes <= OPENS_A_FILE.length + 4096;
    return isOpened && inner.includes(inner.startsWith("\n") ? "\n</file>\n" : "</file>\n");
}

/** The stretch of one `message` of Pi. */
function ofPi(message: Record<string, unknown>, inputs: Inputs): Stretch {
    const { role, content, stopReason } = message;
    const files = savedCopies(message);
    const results: Result[] = [];
    let ids: unknown[] = [];
    if (role === "toolResult") {
        const tools = [message.toolName, ...calledTools(message)].map(named);
        const call = message.toolCallId;
        const at = placeIn(message.id, 0, tools[0]);
        results.push({ call, tools, input: inputs.get(call), files, at });
    } else if (role === "bashExecution" && message.excludeFromContext !== true)
        results.push({ tools: ["bash"], files });
    else if (role === "user") {
        const parts = Array.isArray(content) ? content : [{ type: "text", text: content }];
        const first = parts.find((part) => part?.type === "text")?.text;
        if (beginsWithFile(first)) results.push({ tools: ["read"] });
    } else if (role === "assistant" && Array.isArray(content)) {
        const calls = content.filter((part) => part?.type === "toolCall");
        // Two calls of one message under one id cannot be told apart by their results.
        ids = calls.map(callId);
        for (const id of ids) inputs.set(id, []);
        for (const call of calls) (inputs.get(callId(call)) as unknown[]).push(call.arguments);
    }
    const isStep = role === "assistant" && !/^(error|aborted)$/.test(String(stopReason));
    return { isStep, calls: ids, results };
}

/** Whether one of `parts`, those of the user's message, holds a given file, by the daemon's rule (`parts_of_given_files`). */
function holdFile(parts: readonly Record<string, unknown>[]): boolean {
    let [isLine, isRead] = [false, false];
    return parts.some(({ type, text, synthetic, mime, url, metadata }) => {
        const isOwn = type === "text" && synthetic !== undefined && synthetic !== false;
        const isBehind = isLine || isRead || mime === "text/plain";
        isRead = isLine && isOwn;
        isLine = isOwn && isText(text) && text.startsWith(READ_OF_A_FILE);
        // An editor's attachment has the plugin's record (`ATTACHMENT_RECORD` in `memory-capture.ts`).
        if (type === "text" && isRecord(metadata) && metadata["eidnara-attachment"] === true)
            return true;
        return isRead || (isBehind && type !== "text" && isText(url) && url.startsWith("data:"));
    });
}

const partId = (part: Record<string, unknown>) => [part.callID, part.callId, part.id].find(isText);

/** The result in OpenCode's `part`, by the fields that the daemon's codec reads. */
function ofPart(part: Record<string, unknown>, inputs: Inputs): Result[] {
    const state = isRecord(part.state) ? part.state : {};
    const status = [state.status, part.status].find(isText);
    if (part.type !== "tool") return [];
    const call = partId(part);
    const [own] = [state.input, part.input, part.args].filter((it) => it !== undefined);
    // A call that still runs here can have its result in a later message, without its arguments.
    const input = own ?? inputs.get(call);
    inputs.set(call, input);
    if (status !== "completed" && status !== "error") return [];
    const tool = named([part.tool, part.toolName, part.name].find(isText));
    const { outputPath, sessionId } = isRecord(state.metadata) ? state.metadata : {};
    const session = tool === "task" ? sessionId : undefined;
    return [{ call, tools: [tool], input, session, files: [outputPath] }];
}

const READ_OF_A_FILE = "Called the Read tool with the following input: ";
const SAYS = new Set<unknown>(["text", "reasoning", "tool", "file"]);

/** The stretches of `row`, a message of OpenCode. What the person ran stands in an assistant's message without a step. */
function ofOpenCode({ info, parts }: Record<string, unknown>, inputs: Inputs): Stretch[] {
    const { id, role, summary, error, time } = isRecord(info) ? info : {};
    const isEnded = !error && isRecord(time) && typeof time.completed === "number";
    let place = 0;
    const steps: Record<string, unknown>[][] = [[]];
    for (const part of (parts as unknown[]).filter(isRecord)) {
        if (part.type === "step-start") steps.push([]);
        steps.at(-1)?.push(part);
    }
    return steps.map((step) => {
        // What the person ran has no text of the model's.
        const isMarked = step.some(({ type }) => type === "step-start" || type === "text");
        const isOne = role === "assistant" && summary !== true && isMarked;
        const hasEnd = isEnded || step.some(({ type }) => type === "step-finish");
        const isStep = isOne && hasEnd && step.some(({ type }) => SAYS.has(type));
        // What the provider ran is answered by what the same step says behind it.
        const last = step.map(({ type }) => SAYS.has(type)).lastIndexOf(true);
        const results: Result[] = step.flatMap((part, index) => {
            const { providerExecuted } = isRecord(part.metadata) ? part.metadata : {};
            const isFollowed = index < last && providerExecuted === true;
            const isAnswered = isStep && isFollowed;
            const [result] = ofPart(part, inputs);
            const at = result && placeIn(id, place++, result.tools[0]);
            return result ? [{ ...result, at, isAnswered, isFollowed }] : [];
        });
        if ((role ?? "user") === "user" && holdFile(step)) results.push({ tools: ["read"] });
        const calls = step.filter(({ type }) => isOne && type === "tool").map(partId);
        return { isStep, calls, results };
    });
}

/** The stretches of `row`, a message of either harness, with the arguments of its calls put into `inputs`. */
export const stretchesOf = (row: Record<string, unknown>, inputs: Inputs): Stretch[] =>
    Array.isArray(row.parts) ? ofOpenCode(row, inputs) : [ofPi(row, inputs)];

/** Whether a text of a call's `input` holds `path`. The names of its fields are no texts of it. */
const holds = (input: unknown, path: string): boolean =>
    isText(input)
        ? input.includes(path)
        : typeof input === "object" && Object.values(input ?? {}).some((it) => holds(it, path));

/**
 * What a step answers of `rows`, messages of Pi or OpenCode: each result behind the last step ahead of it that ended, and
 * each to whose saved output one of those has gone back. It is the step that makes the call `callId`, or the next one where
 * none is given. `undefined` where no step makes it or the messages hold more than plain data.
 */
export function waitingIn(rows: readonly unknown[], callId?: string): Answers | undefined {
    // The array is there in any case, so its size is no matter here.
    if (!inspectReferenceableMessages(rows, Infinity, 0, false).ok) return undefined;
    const inputs: Inputs = new Map();
    const files: { readonly path: string; readonly of: Result }[] = [];
    const paths = new Set<unknown>();
    // The count of the files that each result's call could name.
    const known = new Map<Result, number>();
    let waiting = new Set<Result>();
    let ahead: Set<Result> | undefined;
    for (const row of rows) {
        if (!isRecord(row)) return undefined;
        for (const { isStep, calls, results } of stretchesOf(row, inputs)) {
            // A later turn can use an id again, and the call under way stands in the newest step.
            if (callId !== undefined && calls.includes(callId)) ahead = new Set(waiting);
            else if (isStep || calls.length > 0) ahead = undefined;
            if (isStep) waiting = new Set();
            for (const read of results) {
                // A tool can print any count of Pi's notices, and a call behind more can name one that is not looked at.
                const isCut = paths.size > MAX_SAVED;
                const result = isCut ? { ...read, tools: [...read.tools, UNNAMED] } : read;
                if (!result.isAnswered) waiting.add(result);
                known.set(result, files.length);
                for (const path of new Set(result.files))
                    if (paths.size <= MAX_SAVED && isText(path) && /^\/./.test(path)) {
                        files.push({ path, of: result });
                        paths.add(path);
                    }
            }
        }
    }
    const answered = callId === undefined ? waiting : ahead;
    if (!answered) return undefined;
    // A set gives what is added to it in a walk over it as well.
    for (const result of answered)
        for (const { path, of } of files.slice(0, known.get(result)))
            if (holds(result.input, path)) answered.add(of);
    const all = [...answered];
    return union({
        results: all.map(({ at }) => at).filter(isSendable),
        tools: all.flatMap((result) => result.tools),
        sessions: all.map(({ session }) => session).filter(isSendable),
    });
}

/**
 * The steps of `row`, each with the calls whose results it answers: those behind the last step that ended, which `waiting`
 * takes from one row to the next. The step that makes the call `callId` has not ended. A result whose id the row does not give is
 * left out.
 */
function stepsIn(row: unknown, waiting: AnsweredCall[], callId?: string) {
    return (isRecord(row) ? stretchesOf(row, new Map()) : []).map(({ isStep, calls, results }) => {
        const isOne = isStep || (callId !== undefined && calls.includes(callId));
        const answered = isOne ? [...waiting] : [];
        if (isStep) waiting.length = 0;
        for (const { call: id, tools, isAnswered, isFollowed } of results) {
            if (!isSendable(id) || !isSendable(tools[0])) continue;
            const call = { id, tool: tools[0] };
            if (isOne && isFollowed) answered.push(call);
            if (!isAnswered) waiting.push(call);
        }
        return { isStep, calls, answered: answered.slice(-MAX_ANSWERED) };
    });
}

/** A reader of the messages of one conversation, each in its turn, that says which calls' results each answers. */
export function answerReader(): (row: unknown) => readonly AnsweredCall[] {
    const waiting: AnsweredCall[] = [];
    return (row) => {
        const steps = stepsIn(row, waiting).filter(({ isStep }) => isStep);
        return steps.flatMap(({ answered }) => answered).slice(-MAX_ANSWERED);
    };
}

/** Whether a step of the model ended in one of `rows`, so that what comes behind them answers nothing ahead of them. */
export const holdsAStep = (rows: readonly unknown[]): boolean =>
    rows.some((row) => stepsIn(row, []).some(({ isStep }) => isStep));

/**
 * The calls whose results the step answers that makes the call `callId`, the last one where several do, and whether `rows`
 * hold the step ahead of it, behind which these stand.
 */
export function callsAhead(rows: readonly unknown[], callId: string) {
    const waiting: AnsweredCall[] = [];
    const steps = rows.flatMap((row) => stepsIn(row, waiting, callId));
    const at = steps.map(({ calls }) => calls.includes(callId)).lastIndexOf(true);
    const isWhole = steps.slice(0, Math.max(at, 0)).some(({ isStep }) => isStep);
    return { calls: steps[at]?.answered ?? [], isWhole };
}

/** What all of these say together. */
function union(...all: Answers[]): Answers {
    // A write of more results than the bound is judged by their tools.
    const results = all.flatMap((one) => one.results).slice(0, MAX_ANSWERED);
    const tools = [...new Set(all.flatMap((one) => one.tools))];
    const sessions = [...new Set(all.flatMap((one) => one.sessions))];
    return Math.max(tools.length, sessions.length) > MAX_ANSWERED
        ? UNTOLD
        : { results, tools, sessions };
}

/**
 * A request of `sessionId` begins. What this answers takes its array as it goes out, and until then it tells nothing. The
 * array can hold what the harness's own messages lack: what another plugin put into this request alone. It counts for the
 * writes of this request and of no other. Of a request without a session nobody knows whose it is, so nothing stays kept.
 */
export function noteRequest(sessionId: string | undefined): (sent: readonly unknown[]) => void {
    const request: { answers?: Answers | undefined } = {};
    if (sessionId === undefined) noted.clear();
    else noted.set(sessionId, request);
    return (sent) => {
        request.answers = waitingIn(sent);
    };
}

export function forgetRequest(sessionId: string): void {
    noted.delete(sessionId);
}

/**
 * What a write says that the call `callId` of `sessionId` makes: the results ahead of the call's step in the harness's own
 * messages, which `read` reads, a second time where they do not tell, and in the request that stands as the call begins. Where
 * neither can be read, nobody can tell, and it says so.
 */
export async function answersAt(
    sessionId: string,
    callId: string | undefined,
    read: () => unknown,
): Promise<Answers> {
    // Ahead of the wait, in which the user can stop the turn and send the next request.
    const sent = noted.get(sessionId)?.answers;
    const reading = async (): Promise<Answers> => {
        const rows = await read();
        const own = Array.isArray(rows) ? waitingIn(rows, callId) : undefined;
        // One that holds no such call, or more than messages, is no read of it.
        return own ?? Promise.reject(new Error("no such call"));
    };
    const told = callId ? reading().catch(reading) : undefined;
    const own = await told?.catch(() => undefined);
    // Another plugin can have taken a part out of the request, and then a place there is none in what the daemon has stored.
    return own && sent ? union(own, { ...sent, results: [] }) : (own ?? sent ?? UNTOLD);
}
