import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { waitFor } from "./harness-primitives";
import type { CapturedRequest, MockProvider } from "./mock-provider/server";
import { publishedToolName } from "./scripted-tool-call";

/** An open session of either harness, in front of the scripted provider. */
export interface EditedSession {
    mock: MockProvider;
    workdir: string;
    prompt(text: string): Promise<unknown>;
}

const USAGE = { output_tokens: 20, cache_creation_input_tokens: 0 };

interface Block {
    type?: string;
    text?: string;
    content?: unknown;
}

const blocksOf = (request: CapturedRequest | undefined): Block[] =>
    (request?.body.messages ?? []).flatMap(({ content }) =>
        Array.isArray(content) ? (content as Block[]) : [{ type: "text", text: String(content) }],
    );

/** What the model reads as the output that holds `text`, or `undefined` where no output does. */
export const outputOf = (request: CapturedRequest | undefined, text: string): string | undefined =>
    blocksOf(request)
        .filter(({ type }) => type === "tool_result")
        .map(({ content }) => JSON.stringify(content))
        .find((content) => content.includes(text));

/** Whether a request offers the model the tool, or shows it a tag in a message. */
export const holdsAnEdit = ({ body }: CapturedRequest) => ({
    tool: publishedToolName(body, "eidnara_reduce") !== null,
    tag: /§\d+§/.test(JSON.stringify(body.messages)),
});

/** Eidnara's two messages ahead of the conversation, as they read while they hold nothing. */
export const EMPTY_ONES = [
    "<session-history></session-history>",
    "(no new content since last materialization)",
];

/** Which of them a request shows the model as a text of its own. */
export const emptyOnesIn = (request: CapturedRequest | undefined): string[] =>
    blocksOf(request).flatMap(({ text }) =>
        text !== undefined && EMPTY_ONES.includes(text) ? [text] : [],
    );

/**
 * Waits until the daemon's `log` has a pass for each of `count` requests: without one nothing was served. Each request holds
 * more messages than the last one, so the passes are told apart by what they emitted, and a second one of a request or a
 * second copy of its line counts for none.
 */
export const servedByTheDaemon = (log: () => string, count: number) =>
    waitFor(
        `the pass of each of ${count} requests`,
        () => new Set(log().match(/ tail_messages_emitted=\d+/g)).size >= count || undefined,
        30_000,
        log,
    );

/** Runs one turn in which the model calls `tool` once, and returns the requests of that turn. */
export async function callOnce(
    { mock, prompt }: EditedSession,
    tool: string,
    input: Record<string, unknown>,
    inputTokens = 2_000,
): Promise<CapturedRequest[]> {
    const usage = { ...USAGE, input_tokens: inputTokens };
    const sent = mock.requests().length;
    let isCalled = false;
    mock.addMatcher((body) => {
        const name = isCalled ? null : publishedToolName(body, tool);
        if (name === null) return null;
        isCalled = true;
        const id = `toolu_${tool}_${sent}`;
        return {
            content: [{ type: "tool_use", id, name, input }],
            stop_reason: "tool_use",
            usage,
        };
    });
    mock.setDefault({ text: "ok", usage });
    await prompt(`Use ${tool}.`);
    if (!isCalled) throw new Error(`no request offered ${tool}`);
    return mock.requests().slice(sent);
}

/** Has the model read a file of the workspace that holds `text`. */
export function readFile(session: EditedSession, text: string, pathKey: string, tokens?: number) {
    const path = join(session.workdir, `${text}.txt`);
    writeFileSync(path, `${text}\n`.repeat(40));
    return callOnce(session, "read", { [pathKey]: path }, tokens);
}

export const SPENT = "spent-output";
export const KEPT = "kept-output";
export const LATE = "late-output";
const REMINDER = "<system-reminder>of-the-host</system-reminder>";

const EDITS = { compaction: { edits: true } };
const SUMMARIZER = { model: "fixture/deterministic" };
/** Each kind of session in which Eidnara edits no history. */
export const WITHOUT_AN_EDIT: [string, Record<string, unknown>][] = [
    ["no summarizer is named and the key is unset", {}],
    [
        "the summarizer is turned off and the key is unset",
        { history_summarizer: { ...SUMMARIZER, disable: true } },
    ],
    [
        "Eidnara's compaction is off and the key is unset",
        { compaction: { enabled: false }, history_summarizer: SUMMARIZER },
    ],
];
/** `compaction.edits` in each kind of session that Eidnara does not summarize, with every request behind a pause. */
export const WITHOUT_A_SUMMARY: [string, Record<string, unknown>][] = [
    ["no summarizer is named", { ...EDITS, cache_ttl: "0" }],
    [
        "the summarizer is turned off",
        { ...EDITS, cache_ttl: "0", history_summarizer: { ...SUMMARIZER, disable: true } },
    ],
    [
        "Eidnara's compaction is off",
        {
            compaction: { enabled: false, edits: true },
            cache_ttl: "0",
            history_summarizer: SUMMARIZER,
        },
    ],
];

/**
 * The model reads two files, marks the output of the first, goes on, and reads a third in a window that is nine tenths
 * full. Returns which outputs the requests held ahead of the mark, behind it and in the full window.
 */
export async function markSpentOutput(session: EditedSession, pathKey: string) {
    const held = (request: CapturedRequest | undefined) =>
        [SPENT, KEPT, LATE].filter((text) => outputOf(request, text) !== undefined);
    await session.prompt(`Look at the files. ${REMINDER}`);
    await readFile(session, SPENT, pathKey);
    const ahead = (await readFile(session, KEPT, pathKey)).at(-1);
    const tag = /§(\d+)§/.exec(outputOf(ahead, SPENT) ?? "")?.[1];
    if (tag === undefined) throw new Error("the output has no tag");
    await callOnce(session, "eidnara_reduce", { drop: tag });
    await session.prompt("Go on.");
    const behind = session.mock.requests().at(-1);
    const full = (await readFile(session, LATE, pathKey, 27_000)).at(-1);
    if (!JSON.stringify(full?.body.messages).includes(REMINDER))
        throw new Error("the reminder is gone");
    return { ahead: held(ahead), behind: held(behind), full: held(full) };
}
