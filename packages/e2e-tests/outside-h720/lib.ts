/**
 * Outside seat h720 (explore, fields): what the Pi child, the OpenCode child and the driver share.
 * The rig stands beside the repository's own end-to-end harness and uses its fixture daemon and its in-process Pi.
 */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";

export type Json = Record<string, unknown>;

export const SENTENCE =
    "The build reads its settings from a file and writes down what it found there. ";
export const bodyOf = (n: number) => `message ${n} body`;
/** The text of message `n`, some `tokens` long, with its number at the end. */
export const textFor = (n: number, tokens: number): string =>
    SENTENCE.repeat(Math.max(1, Math.round(tokens / 16))) + bodyOf(n);
export const sha = (value: unknown): string =>
    createHash("sha256")
        .update(typeof value === "string" ? value : JSON.stringify(value))
        .digest("hex")
        .slice(0, 12);

export function textOf(message: unknown): string {
    const record = message as { content?: unknown; parts?: unknown; summary?: unknown } | undefined;
    const content = record?.content ?? record?.parts;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return typeof record?.summary === "string" ? record.summary : "";
    return (content as { type?: string; text?: string }[])
        .filter((part) => part.type === "text")
        .map((part) => part.text ?? "")
        .join("");
}

/** The number at the end of a message's text, or of the tool call that a result answers. */
export function numberOf(message: unknown): number | undefined {
    const record = message as { role?: string; toolCallId?: string } | undefined;
    const text = record?.role === "toolResult" ? (record.toolCallId ?? "") : textOf(message);
    const found = /(?:^call-|message )(\d+)(?: body)?\s*$/.exec(text)?.[1];
    return found === undefined ? undefined : Number(found);
}

/** Every `message N body` that a text names, in the text's order: what a summary says it stands for. */
export const numbersIn = (text: string): number[] =>
    [...text.matchAll(/message (\d+) body/g)].map((match) => Number(match[1]));

/** The `a-b` ranges of the summary headings in `text`. */
export const rangesIn = (text: string): string[] =>
    [...text.matchAll(/^## (\d+-\d+) ·/gm)].map((match) => match[1] as string);

/** Stands in the file that the model reads in the cells of the cut, so in that tool's output. */
export const MARK = "H720MARK";

export const PI_COMPACTED =
    "The conversation history before this point was compacted into the following summary:";

export interface RequestView {
    sha: string;
    count: number;
    /** `u81`, `a82`, `t83`, `H` for Eidnara's history, `C` for a compaction row of Pi, `B` for a branch summary, `?` else. */
    shape: string[];
    /** The numbers of the messages that the request holds themselves, in its order. */
    raw: number[];
    /** Ranges of the summaries that the request shows, wherever they stand, in its order. */
    ranges: string[];
    /** The numbers that the summaries name (`message N body` inside a history or a compaction text). */
    told: number[];
    /** How many of its texts hold a `<session-history>` block. */
    histories: number;
    bytes: number;
    /** The first 140 characters of each message that is no plain numbered message. */
    heads: string[];
    /** The `a-b` of each summary of the harness's own that the request shows (the rig's scripted model writes `OWNSUMMARY a-b`). */
    own: string[];
    /** How many results of a tool hold the mark, how many other messages do, and how many calls of `eidnara_reduce` the request holds. */
    marks: number;
    strayMarks: number;
    reduces: number;
    /** The results of a tool that stand in the request without their call in the nearest answer ahead of them, and the calls without a result behind them. A provider refuses such a request. */
    unpaired: string[];
}

/** For Pi's messages: each result without its call in the nearest answer ahead of it, and each call that no result follows. */
export function unpairedOf(messages: readonly unknown[]): string[] {
    const unpaired: string[] = [];
    let open = new Set<string>();
    for (const message of messages as { role?: string; content?: unknown; toolCallId?: unknown }[]) {
        if (message.role === "toolResult") {
            if (open.has(String(message.toolCallId))) open.delete(String(message.toolCallId));
            else unpaired.push(`result ${String(message.toolCallId)}`);
            continue;
        }
        for (const id of open) unpaired.push(`call ${id}`);
        open = new Set(
            message.role === "assistant" && Array.isArray(message.content)
                ? (message.content as { type?: string; id?: unknown }[])
                      .filter((part) => part.type === "toolCall")
                      .map((part) => String(part.id))
                : [],
        );
    }
    for (const id of open) unpaired.push(`call ${id}`);
    return unpaired;
}

export function requestView(messages: readonly unknown[]): RequestView {
    const texts = messages.map(textOf);
    const shape: string[] = [];
    const raw: number[] = [];
    const told: number[] = [];
    const heads: string[] = [];
    const ownRanges: string[] = [];
    messages.forEach((message, at) => {
        const role = String((message as { role?: string }).role ?? "?");
        const text = texts[at] ?? "";
        const isHistory = text.includes("<session-history>");
        const isPi = text.startsWith(PI_COMPACTED) || role === "compactionSummary";
        const isBranch = role === "branchSummary";
        const ownMark = /OWNSUMMARY (\d+-\d+)/.exec(text)?.[1];
        if (ownMark !== undefined) {
            shape.push("O");
            ownRanges.push(ownMark);
            heads.push(`${role}:${text.slice(0, 140).replaceAll("\n", "\\n")}`);
            return;
        }
        const n = numberOf(message);
        // The numbers of every message that a text holds itself: OpenCode's wire joins messages of one role that follow
        // each other, so one text can be the history and a prompt, or two prompts.
        const behind = isHistory
            ? text.slice(Math.max(text.lastIndexOf("</session-history>"), text.lastIndexOf("</session-history-since>")))
            : text;
        const own = role === "toolResult" ? (n === undefined ? [] : [n]) : numbersIn(behind);
        if (isHistory || isPi || isBranch || own.length === 0) {
            shape.push(isHistory ? "H" : isPi ? "C" : isBranch ? "B" : `${role[0]}?`);
            told.push(...numbersIn(text));
            heads.push(`${role}:${text.slice(0, 140).replaceAll("\n", "\\n")}`);
            if (isHistory)
                for (const each of own) {
                    shape.push(`${role[0]}${each}`);
                    raw.push(each);
                }
        } else
            for (const each of own) {
                shape.push(`${role === "toolResult" ? "t" : role[0]}${each}`);
                raw.push(each);
            }
    });
    return {
        sha: sha(texts),
        count: messages.length,
        shape,
        raw,
        ranges: texts.flatMap(rangesIn),
        told,
        histories: texts.filter((text) => text.includes("<session-history>")).length,
        bytes: texts.reduce((sum, text) => sum + Buffer.byteLength(text), 0),
        heads,
        own: ownRanges,
        marks: messages.filter((message) => (message as { role?: string }).role === "toolResult" && JSON.stringify((message as Json).content ?? "").includes(MARK)).length,
        strayMarks: messages.filter((message) => (message as { role?: string }).role !== "toolResult" && JSON.stringify((message as Json).content ?? "").includes(MARK)).length,
        reduces: messages.filter((message) => Array.isArray((message as Json).content) && ((message as Json).content as Json[]).some((part) => part.type === "toolCall" && String(part.name).endsWith("eidnara_reduce"))).length,
        unpaired: unpairedOf(messages),
    };
}

/** `1-3,7` for `[1,2,3,7]`. */
export function spans(numbers: readonly number[]): string {
    const out: string[] = [];
    for (let at = 0; at < numbers.length; ) {
        let end = at;
        while (end + 1 < numbers.length && numbers[end + 1] === (numbers[end] as number) + 1) end += 1;
        out.push(end === at ? `${numbers[at]}` : `${numbers[at]}-${numbers[end]}`);
        at = end + 1;
    }
    return out.join(",");
}

/** Appends one event of a case to its record, at once, so that a killed process leaves what it saw. */
export function emit(path: string, event: Json): void {
    appendFileSync(path, `${JSON.stringify({ at: Date.now(), pid: process.pid, ...event })}\n`);
}

export function readEvents(path: string): Json[] {
    if (!existsSync(path)) return [];
    return readFileSync(path, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Json);
}

/** A call of the child on the driver, which owns the daemon. */
export async function rpc(url: string, op: string, args: Json = {}): Promise<Json> {
    const response = await fetch(url, { method: "POST", body: JSON.stringify({ op, ...args }) });
    const answer = (await response.json()) as Json;
    if (answer.error) throw new Error(`rpc ${op}: ${String(answer.error)}`);
    return answer;
}

/** The same from a place that cannot wait, as the scripted model's answer: the process stands still meanwhile. */
export function rpcSync(url: string, op: string, args: Json = {}): Json {
    const result = spawnSync(
        "curl",
        ["-s", "-m", "120", "-X", "POST", url, "-d", JSON.stringify({ op, ...args })],
        { encoding: "utf8" },
    );
    if (result.status !== 0) throw new Error(`rpc ${op}: curl exit ${result.status}`);
    return JSON.parse(result.stdout) as Json;
}

export const usageOf = (input: number) => ({
    input,
    output: 0,
    cacheRead: 0,
    cacheWrite: 0,
    totalTokens: input,
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
});

export const BASE_MS = Date.UTC(2026, 0, 1);

/** A Pi session file of `count` stored messages, odd ones the user's, each `tokens` long, whose answers say `input` of the window. */
export function writeSession(
    file: string,
    session: string,
    project: string,
    count: number,
    tokens: number,
    input: number,
    /** The number of a stored answer that calls a tool; the message behind it is the tool's result, in the place of her prompt. */
    toolAt?: number,
): void {
    const plain = (n: number, timestamp: number): Json =>
        n % 2 === 1
            ? { role: "user", content: [{ type: "text", text: textFor(n, tokens) }], timestamp }
            : {
                  role: "assistant",
                  content: [{ type: "text", text: textFor(n, tokens) }],
                  api: "anthropic-messages",
                  provider: "anthropic",
                  model: "claude-sonnet-4-5",
                  usage: usageOf(input),
                  stopReason: "stop",
                  timestamp,
              };
    const message = (n: number, timestamp: number): Json =>
        n === toolAt
            ? {
                  ...plain(2, timestamp),
                  content: [
                      { type: "text", text: textFor(n, tokens) },
                      { type: "toolCall", id: `call-${n + 1}`, name: "read", arguments: { path: "out-1.txt" } },
                  ],
                  stopReason: "toolUse",
              }
            : toolAt !== undefined && n === toolAt + 1
              ? {
                    role: "toolResult",
                    toolCallId: `call-${n}`,
                    toolName: "read",
                    content: [{ type: "text", text: textFor(n, tokens) }],
                    isError: false,
                    timestamp,
                }
              : plain(n, timestamp);
    const lines = [
        { type: "session", version: 3, id: session, timestamp: new Date(BASE_MS).toISOString(), cwd: project },
        ...Array.from({ length: count }, (_, index) => ({
            type: "message",
            id: `m${index + 1}`,
            parentId: index === 0 ? null : `m${index}`,
            timestamp: new Date(BASE_MS + (index + 1) * 1_000).toISOString(),
            message: message(index + 1, BASE_MS + (index + 1) * 1_000),
        })),
    ];
    writeFileSync(file, lines.map((line) => `${JSON.stringify(line)}\n`).join(""));
}
