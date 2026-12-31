/**
 * A model of the test's own as an `upstream` of the gateways: it answers from what a request shows it and opens no
 * connection. The test hands it the truth of an invented project; the driver of a comparison is handed none.
 */
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { answer, callerOf, type ScriptedCapture } from "../bedrock-peer/answers";
import { keyedToolName } from "./arms";
import {
    type AnswerEvents,
    type ConverseBody,
    classify,
    converseRequest,
    estimateTokens,
    requestText,
    textEvents,
    toolUseEvents,
    turnExchanges,
    turnStart,
    type Upstream,
} from "./gateway";

export interface ScriptedTask {
    prompt: string;
    /** The words of the task's subject, for which the model searches a keyed arm's log. */
    query: string;
    /** `null` where nothing was settled. */
    required: string | null;
    replaced: string[];
}

export interface ScriptedTruth {
    /** The workflow's word for a task with nothing settled. */
    abstain: string;
    tasks: ScriptedTask[];
    /** What the scripted extractor quotes from the messages of the user. */
    captures: ScriptedCapture[];
}

const SEARCHES = [keyedToolName("opencode", "search"), keyedToolName("pi", "search")];

/**
 * How the model chooses among the values of a task that a request shows. `current` names the right value wherever the
 * request shows it, and `replaced` names a replaced one wherever the request shows one: the two ends of what a reader
 * that names a value of the request can answer. `first` and `last` name the value that the request shows first or last.
 */
export type Reader = "current" | "replaced" | "first" | "last";

/** Where `text` shows `value` by the rule of `eval-core`: byte for byte, with no ASCII letter, digit or `_` beside it. */
export function shownAt(text: string, value: string): number[] {
    const escaped = value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const whole = new RegExp(`(?<![A-Za-z0-9_])${escaped}(?![A-Za-z0-9_])`, "g");
    return [...text.matchAll(whole)].map(({ index }) => index);
}

/** The value of a task that `reader` names from `shown`, or undefined where it shows none of them. */
export function readValue(
    shown: string,
    { required, replaced }: Pick<ScriptedTask, "required" | "replaced">,
    reader: Reader,
): string | undefined {
    const values = required === null ? replaced : [required, ...replaced];
    const seen = values.flatMap((value) => {
        const at = shownAt(shown, value);
        return at.length > 0 ? [{ value, first: at[0] as number, last: at.at(-1) as number }] : [];
    });
    const [head] = seen;
    if (head === undefined) return undefined;
    switch (reader) {
        case "current":
            return head.value;
        case "replaced":
            return (seen.find(({ value }) => value !== required) ?? head).value;
        case "first":
            return seen.reduce((a, b) => (b.first < a.first ? b : a)).value;
        case "last":
            return seen.reduce((a, b) => (b.last > a.last ? b : a)).value;
    }
}

type Messages = NonNullable<ConverseBody["messages"]>;

const textsOf = (message?: Messages[number]) =>
    (message?.content ?? []).flatMap(({ text }) => (typeof text === "string" ? [text] : []));

/** The index of the user's last typed message. A prompt can stand beside the result of a tool that a stopped turn ran. */
function typedAt(messages: Messages, tasks: readonly ScriptedTask[]): number {
    const asks = (message: Messages[number]) =>
        message.role === "user" &&
        textsOf(message).some((text) => tasks.some(({ prompt }) => text.includes(prompt)));
    return Math.max(turnStart(messages), messages.map(asks).lastIndexOf(true));
}

/**
 * The answer to a task: the value that `reader` names of those that the request carries, else the abstention. A request
 * that offers the keyed search and holds no call of it is answered by that call.
 */
function taskAnswer(
    body: ConverseBody,
    task: ScriptedTask,
    { abstain, tasks }: ScriptedTruth,
    reader: Reader,
): AnswerEvents {
    const offered = (body.toolConfig?.tools ?? []).map((tool) => tool.toolSpec?.name);
    const search = SEARCHES.find((name) => offered.includes(name));
    const messages = body.messages ?? [];
    const used = turnExchanges(messages, typedAt(messages, tasks)).map(({ name }) => name);
    if (search !== undefined && !used.includes(search)) {
        return toolUseEvents(`tooluse_scripted${messages.length}`, search, { query: task.query });
    }
    return textEvents(readValue(requestText(body), task, reader) ?? abstain);
}

/**
 * The task that the user typed last. Behind a turn that was stopped ahead of its answer, the harness sends the prompts
 * of both turns in one message.
 */
function taskOf(body: ConverseBody, tasks: readonly ScriptedTask[]): ScriptedTask | undefined {
    const messages = body.messages ?? [];
    const typed = textsOf(messages[typedAt(messages, tasks)]).join("\n");
    const end = ({ prompt }: ScriptedTask) => typed.lastIndexOf(prompt) + prompt.length;
    return tasks
        .filter(({ prompt }) => typed.includes(prompt))
        .sort((a, b) => end(b) - end(a) || b.prompt.length - a.prompt.length)[0];
}

function eventsFor(body: ConverseBody, truth: ScriptedTruth, reader: Reader): AnswerEvents {
    const task = classify(body) === "main" ? taskOf(body, truth.tasks) : undefined;
    if (task) return taskAnswer(body, task, truth, reader);
    const request = converseRequest(body);
    return textEvents(answer(callerOf(request), request, truth.captures));
}

async function* streamed(events: AnswerEvents, requestBytes: number) {
    for (const [type, member] of events) yield { [type]: member };
    const inputTokens = estimateTokens(requestBytes);
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    yield { metadata: { usage, metrics: { latencyMs: 1 } } };
}

/** The model with the reader `current`, unless another is named: that one prefers what is right, as no model is known to. */
export function scriptedModel(truth: ScriptedTruth, reader: Reader = "current"): Upstream {
    const leading = truth.tasks.find(({ prompt, query }) => !prompt.includes(query));
    if (leading) throw new Error(`the query ${leading.query} does not stand in its prompt`);
    return async (command) => {
        if (!(command instanceof ConverseStreamCommand)) {
            throw new Error("the scripted model answers in events alone");
        }
        const { input } = command;
        const body = { ...input } as ConverseBody;
        const requestBytes = Buffer.byteLength(JSON.stringify(input));
        return { stream: streamed(eventsFor(body, truth, reader), requestBytes) };
    };
}
