import { inspectReferenceableMessages } from "../hooks/context/transform-capture";
import { isRecord } from "./record-type-guard";

/**
 * Which results the step that writes answers, by the host's own array: those behind the last step of the model that ended.
 * A memory or note write carries it as `answers` (host wire protocol, Section 7.21), and the daemon refuses the write where
 * one of them is kept out, whether or not a pass has shown it the request.
 */
export interface Answers {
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

/** By session, what its newest request held as it went out, where the user lists a tool. */
const noted = new Map<string, Answers>();
/** What a write says of which nobody can tell. */
const UNTOLD: Answers = { tools: [UNNAMED], sessions: [] };

const isText = (value: unknown): value is string => typeof value === "string";
/** The wire takes no half of a surrogate pair. */
const isSendable = (value: unknown): value is string =>
    isText(value) && Buffer.byteLength(value) <= MAX_STRING_BYTES && !/\p{Surrogate}/u.test(value);

/**
 * One result: the id of its call, none for what the person ran or gave, its tools, the arguments of its call, the session
 * that it reports for, and the files that hold all of it.
 */
export interface Result {
    readonly call?: unknown;
    readonly tools: readonly unknown[];
    readonly input?: unknown;
    readonly session?: unknown;
    readonly files?: readonly unknown[];
}
/**
 * What the model said in one step, or what came between two: `isStep` where the model said something and ended. `calls` are
 * the ids of its calls, and `results` what came behind it.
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
    return named.map((path) => path.replace(/(.*) \(read.*/, "$1"));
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
    const isOpened = opened > 1 && opened <= OPENS_A_FILE.length + 4096;
    return isOpened && inner.includes(inner.startsWith("\n") ? "\n</file>\n" : "</file>\n");
}

/** The stretch of one `message` of Pi. */
function ofPi(message: Record<string, unknown>, inputs: Inputs): Stretch {
    const { role, content, stopReason } = message;
    const files = savedCopies(message);
    const results: Result[] = [];
    let ids: unknown[] = [];
    if (role === "toolResult") {
        const tools = [message.toolName, ...calledTools(message)];
        const call = message.toolCallId;
        results.push({ call, tools, input: inputs.get(call), files });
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
    const tool = [part.tool, part.toolName, part.name].find(isText);
    const { outputPath, sessionId } = isRecord(state.metadata) ? state.metadata : {};
    const session = tool === "task" ? sessionId : undefined;
    return [{ call, tools: [tool], input, session, files: [outputPath] }];
}

const READ_OF_A_FILE = "Called the Read tool with the following input: ";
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
        // What the provider ran is answered by what the same step says behind it.
        const last = step.map(({ type }) => SAYS.has(type)).lastIndexOf(true);
        const isAnswered = ({ metadata }: Record<string, unknown>, at: number) =>
            isStep && at < last && isRecord(metadata) && metadata.providerExecuted === true;
        const results = step.flatMap((part, at) => {
            const result = ofPart(part, inputs);
            return isAnswered(part, at) ? [] : result;
        });
        if ((role ?? "user") === "user" && holdFile(step)) results.push({ tools: ["read"] });
        return { isStep, calls: step.map(partId), results };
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
    if (!inspectReferenceableMessages(rows, Number.POSITIVE_INFINITY, 0, false).ok)
        return undefined;
    const inputs: Inputs = new Map();
    const files: { readonly path: string; readonly of: Result }[] = [];
    let waiting = new Set<Result>();
    let ahead: Set<Result> | undefined;
    for (const row of rows) {
        if (!isRecord(row)) return undefined;
        for (const { isStep, calls, results } of stretchesOf(row, inputs)) {
            // A later turn can use an id again, and the last one is the call under way.
            if (callId !== undefined && calls.includes(callId)) ahead = new Set(waiting);
            if (isStep) waiting = new Set();
            for (const result of results) {
                waiting.add(result);
                for (const path of new Set(result.files))
                    if (isText(path) && /^\/./.test(path)) files.push({ path, of: result });
            }
        }
    }
    const answered = callId === undefined ? waiting : ahead;
    if (!answered) return undefined;
    // A tool can print any count of Pi's notices. Past the bound each call can name one that is not looked at.
    const saved = files.length > MAX_SAVED ? [] : files;
    // A set gives what is added to it in a walk over it as well.
    for (const result of answered)
        for (const { path, of } of saved) if (holds(result.input, path)) answered.add(of);
    const tools = [...answered].flatMap((result) => result.tools);
    if (tools.length > 0 && files.length > MAX_SAVED) tools.push(UNNAMED);
    const sessions = [...answered].map(({ session }) => session).filter(isSendable);
    return union({ tools: tools.map((tool) => (isSendable(tool) ? tool : UNNAMED)), sessions });
}

/**
 * A reader of the messages of one conversation, each in its turn, that says which calls' results each answers: those behind
 * the last step that ended. With `callId` it says what the step answers that makes this call, and of no other message. A
 * result whose id or tool the row does not give is left out.
 */
export function answerReader(callId?: string): (row: unknown) => readonly AnsweredCall[] {
    const waiting: AnsweredCall[] = [];
    return (row) => {
        const answered: AnsweredCall[] = [];
        for (const step of isRecord(row) ? stretchesOf(row, new Map()) : []) {
            if (callId === undefined ? step.isStep : step.calls.includes(callId))
                answered.push(...waiting);
            if (step.isStep) waiting.length = 0;
            for (const { call: id, tools } of step.results)
                if (isSendable(id) && isSendable(tools[0])) waiting.push({ id, tool: tools[0] });
        }
        return answered.slice(-MAX_ANSWERED);
    };
}

/** What all of these say together. */
function union(...all: Answers[]): Answers {
    const tools = [...new Set(all.flatMap((one) => one.tools))];
    const sessions = [...new Set(all.flatMap((one) => one.sessions))];
    return Math.max(tools.length, sessions.length) > MAX_ANSWERED ? UNTOLD : { tools, sessions };
}

/**
 * The array of a request of `sessionId` as it goes out. It can hold what the harness's own messages lack: what another plugin
 * put into this request alone. Without `sent` nothing is kept of the session, and without a session nothing of any.
 */
export function noteRequest(sessionId: string | undefined, sent?: readonly unknown[]): void {
    const answers = sent && waitingIn(sent);
    if (sessionId === undefined) noted.clear();
    else if (answers) noted.set(sessionId, answers);
    else noted.delete(sessionId);
}

/**
 * What a write says that the call `callId` of `sessionId` makes: the results ahead of the call's step in the harness's own
 * messages, which `read` reads, and in the request that stands as the call begins. Where neither can be read, nobody can
 * tell, and it says so.
 */
export async function answersAt(
    sessionId: string,
    callId: string | undefined,
    read: () => unknown,
): Promise<Answers> {
    // Ahead of the wait, in which the user can stop the turn and send the next request.
    const sent = noted.get(sessionId);
    const messages = await Promise.try(read).catch(() => undefined);
    const own = Array.isArray(messages) && callId ? waitingIn(messages, callId) : undefined;
    return own && sent ? union(own, sent) : (own ?? sent ?? UNTOLD);
}
