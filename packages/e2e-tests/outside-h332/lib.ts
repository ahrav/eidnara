/**
 * Seat h332 (outside, explore, fields): what the harness children and the driver share.
 * A child is one harness process; the driver owns the daemon and answers the child's calls for it.
 */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, readFileSync } from "node:fs";

export type Json = Record<string, unknown>;

export const SENTENCE =
    "The build reads its settings from a file and writes down what it found there. ";
export const bodyOf = (n: number) => `message ${n} body`;
/** The text of message `n`, some `tokens` long, with its number at the end. */
export const textFor = (n: number, tokens: number): string =>
    SENTENCE.repeat(Math.round(tokens / 16)) + bodyOf(n);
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

/** The number in a message's text, or of the tool call that a result answers. */
export function numberOf(message: unknown): number | undefined {
    const record = message as { role?: string; toolCallId?: string } | undefined;
    const text = record?.role === "toolResult" ? (record.toolCallId ?? "") : textOf(message);
    const found = /(?:^call-|message )(\d+)(?: body)?\s*$/.exec(text)?.[1];
    return found === undefined ? undefined : Number(found);
}

/** The `a-b` ranges of the summary headings in `text`. */
export const rangesIn = (text: string): string[] =>
    [...text.matchAll(/^## (\d+-\d+) ·/gm)].map((match) => match[1] as string);

export interface RequestView {
    sha: string;
    count: number;
    /** Ranges of the summaries that the request shows, wherever they stand. */
    ranges: string[];
    /** The numbers of the messages that it holds themselves. */
    raw: number[];
    /** How its first text begins: Eidnara's history, Pi's own compaction row, or a plain message. */
    head: "history" | "pi-compacted" | "plain";
    /** How many of its texts hold a `<session-history>` block. */
    histories: number;
    bytes: number;
    /** How many of its messages hold the mark of the tool output that a case drops. */
    marks: number;
    /** A digest and the bytes of each message, in order: what a provider's cache of the request before can still serve is the common beginning. */
    parts: [string, number][];
    /** The calls whose result the request holds without the call in the assistant message before it. A provider refuses such a request. */
    unpaired: string[];
    /** Where asked for: the role and the first characters of each message. */
    heads?: string[];
    /** For each message the first letter of its role (`t` for a tool's result), its number where it has one, and `!` where the marked tool output stands in it outside a tool's result. */
    roles: string[];
}

export const PI_COMPACTED =
    "The conversation history before this point was compacted into the following summary:";

export const MARK = "H332MARK";

/** The ids of the tool calls whose result stands in `messages` without the call in the nearest assistant message before it, for Pi's messages. */
export function unpairedResults(messages: readonly unknown[]): string[] {
    const unpaired: string[] = [];
    let calls = new Set<string>();
    for (const message of messages as { role?: string; content?: unknown; toolCallId?: unknown }[]) {
        if (message.role === "assistant")
            calls = new Set(
                (Array.isArray(message.content) ? (message.content as { type?: string; id?: unknown }[]) : [])
                    .filter((part) => part.type === "toolCall")
                    .map((part) => String(part.id)),
            );
        else if (message.role === "toolResult") {
            if (!calls.has(String(message.toolCallId))) unpaired.push(String(message.toolCallId));
        } else calls = new Set();
    }
    return unpaired;
}

export function requestView(
    messages: readonly unknown[],
    withHeads = false,
    /** For a harness that keeps a tool's output inside the assistant's message: whether the mark stands in a text of each message. */
    strays?: readonly boolean[],
): RequestView {
    const texts = messages.map(textOf);
    const first = texts[0] ?? "";
    return {
        sha: sha(texts),
        count: messages.length,
        ranges: [...new Set(texts.flatMap(rangesIn))],
        raw: messages.flatMap((message) => numberOf(message) ?? []),
        head: first.startsWith(PI_COMPACTED)
            ? "pi-compacted"
            : first.includes("<session-history>")
              ? "history"
              : "plain",
        histories: texts.filter((text) => text.includes("<session-history>")).length,
        bytes: texts.reduce((sum, text) => sum + Buffer.byteLength(text), 0),
        marks: texts.filter((text) => text.includes(MARK)).length,
        unpaired: unpairedResults(messages),
        roles: messages.map((message, at) => {
            const role = String((message as { role?: string }).role ?? "?");
            const stray = strays ? strays[at] : role !== "toolResult" && (texts[at] ?? "").includes(MARK);
            return `${role === "toolResult" ? "t" : role[0]}${numberOf(message) ?? ""}${stray ? "!" : ""}`;
        }),
        parts: messages.map((message, at) => [
            sha([(message as { role?: string }).role, texts[at]]).slice(0, 8),
            Buffer.byteLength(texts[at] ?? ""),
        ]),
        ...(withHeads
            ? {
                  heads: messages.map(
                      (message, at) =>
                          `${(message as { role?: string }).role}:${(texts[at] ?? "").slice(0, 48).replaceAll("\n", " ")}`,
                  ),
              }
            : {}),
    };
}

/** Of the numbers that the session holds ahead of a request, those that the request tells neither themselves nor under a summary it shows, and those it tells twice. */
/**
 * A summary's range names places: the daemon counts the messages of the conversation as it stands, so behind a step
 * back the message at place 81 can be the one with the number 83. With `byPlace`, `held` is every message of the
 * branch in order and a range is read as places in it. Without it a range is read as the numbers themselves, which is
 * right only while no message without a number and no step back stands ahead of the range.
 */
export function accounts(
    view: RequestView,
    held: readonly number[],
    byPlace = false,
): { lost: number[]; twice: number[] } {
    const raw = new Set(view.raw);
    const under = new Set<number>();
    for (const range of view.ranges) {
        const [low = 0, high = -1] = range.split("-").map(Number);
        for (let n = low; n <= high; n += 1) {
            const told = byPlace ? held[n - 1] : n;
            if (told !== undefined) under.add(told);
        }
    }
    const lost: number[] = [];
    const twice: number[] = [];
    for (const n of held) {
        if (!raw.has(n) && !under.has(n)) lost.push(n);
        if (raw.has(n) && under.has(n)) twice.push(n);
    }
    return { lost, twice };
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

export interface FileView {
    sha: string;
    entries: number;
    /** The numbers of the message entries, in the file's order. */
    messages: number;
    /** Each compaction row: the number of the first entry it keeps, the sequence in its details, the ranges its summary tells. */
    compactions: { firstKept: number | string; sequence: unknown; ranges: string[]; summary: string }[];
    /** Entries of the file by type, but for messages. */
    others: Record<string, number>;
}

/** Pi's session file as it stands on disk, without ids and times. */
export function piFileView(path: string): FileView {
    const lines = existsSync(path) ? readFileSync(path, "utf8").split("\n").filter(Boolean) : [];
    const entries = lines.flatMap((line) => {
        try {
            return [JSON.parse(line) as Json];
        } catch {
            return [{ type: "torn" } as Json];
        }
    });
    const numberById = new Map<string, number>();
    for (const entry of entries)
        if (entry.type === "message") {
            const n = numberOf(entry.message);
            if (n !== undefined) numberById.set(String(entry.id), n);
        }
    const compactions = entries
        .filter((entry) => entry.type === "compaction")
        .map((entry) => ({
            firstKept: numberById.get(String(entry.firstKeptEntryId)) ?? String(entry.firstKeptEntryId),
            sequence: (entry.details as Json | undefined)?.sequence,
            ranges: rangesIn(String(entry.summary ?? "")),
            summary: sha(String(entry.summary ?? "")),
        }));
    const others: Record<string, number> = {};
    const shape: unknown[] = [];
    for (const entry of entries) {
        const type = String(entry.type);
        if (type === "message") {
            const message = entry.message as Json;
            shape.push(["message", message.role, numberOf(message) ?? sha(textOf(message))]);
        } else {
            others[type] = (others[type] ?? 0) + 1;
            if (type === "compaction") shape.push(["compaction", compactions[shape.filter((row) => (row as unknown[])[0] === "compaction").length]]);
        }
    }
    return {
        sha: sha(shape),
        entries: entries.length,
        messages: entries.filter((entry) => entry.type === "message").length,
        compactions,
        others,
    };
}

export interface DaemonView {
    sha: string;
    coverage: unknown;
    boundaryPresent: unknown;
    maxSequence: unknown;
    /** `sequence:start-end` of each stored summary, oldest first. */
    segments: string[];
    /** The newest anchor that `transform.boundary` lists: the rendered boundary. */
    rendered: string;
    pendingDrops: unknown;
    reconcilePending?: unknown;
    error?: string;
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
    const result = spawnSync("curl", ["-s", "-m", "120", "-X", "POST", url, "-d", JSON.stringify({ op, ...args })], {
        encoding: "utf8",
    });
    if (result.status !== 0) throw new Error(`rpc ${op}: curl exit ${result.status}`);
    return JSON.parse(result.stdout) as Json;
}
