/**
 * What a user states once and wants to hold from then on, followed through a real harness: typed in one session,
 * read for memory, approved, and shown in the requests of a later session, also behind a fold.
 *
 * Only a request that the provider got counts, and in it the `<project-memory>` block alone. The later session
 * never says a rule again, so none can stand there from its own messages.
 */

import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import type { ScriptedCapture } from "./bedrock-peer/answers";
import type { BedrockPeer, CapturedBedrockRequest } from "./bedrock-peer/server";
import { waitFor } from "./harness-primitives";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";

export interface Rule {
    /** What the user types. */
    readonly typed: string;
    /** The sentence that the extractor quotes from it. */
    readonly quote: string;
    /** What memory holds of it as the user's own statement, or `undefined` where that only the search may find it. */
    readonly stated: string | undefined;
}

export const RULE: Rule = {
    typed: "Name every temporary file with the prefix zq17.",
    quote: "Name every temporary file with the prefix zq17.",
    stated: "Name every temporary file with the prefix zq17.",
};
/** "May I push to main? Wait for the review." Its paragraph asks something, so the second sentence is no rule. */
export const ASKED: Rule = {
    typed: "mainに直接pushしてもいい？レビューを待ってください。",
    quote: "レビューを待ってください。",
    stated: undefined,
};
export const RULES: readonly Rule[] = [RULE, ASKED];

export const scriptedCaptures = (rules: readonly Rule[]): ScriptedCapture[] =>
    rules.map(({ quote }) => ({ category: "PROJECT_RULES", quote }));

/** The line that a block shows for a rule that the user stated. */
export const shownAs = (rule: Rule): string => `User stated: ${rule.stated ?? rule.quote}`;

/** One harness with the product in it, and the peer that answers its session. */
export interface Talk {
    readonly host: HermeticHostStack;
    readonly peer: BedrockPeer;
    /** Begins a session of the same project and returns its id. */
    open(): Promise<string>;
    prompt(text: string): Promise<void>;
    identity(sessionId: string): BindIdentity;
    diagnostics(): string;
}

/** The last `<project-memory>` block of a request. The guidance in the system prompt names the tag as well. */
export function memoryBlock(request: Pick<CapturedBedrockRequest, "request">): string {
    const text = `${request.request?.system ?? ""}\n${request.request?.messages ?? ""}`;
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>\n", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end);
}

/**
 * The rows of the section on rules in that block, each without the handle ahead of it and the minute that stands behind
 * the handle where the block lists a file. A rule counts there alone and whole: under work in progress, or named beside
 * another row, it would no longer hold.
 */
export function standingRules(request: CapturedBedrockRequest): string[] {
    const section = /<PROJECT_RULES(?: [^>]*)?>\n([\s\S]*?)\n<\/PROJECT_RULES>/.exec(
        memoryBlock(request),
    )?.[1];
    // A row goes on in the lines below it that are indented.
    return (section ?? "")
        .split(/\n(?! )/)
        .map((row) => row.replace(/^[^\s:]+(?: \[\S+\])?: /, ""));
}

const FIRST_FILLER = "filler turn 1:";

/**
 * The range of the first segment in the history that a request shows, where that is a fold of this session: its
 * title is of the form that the scripted summarizer gives, and the first filler stands behind it no more.
 */
export function foldHeading(request: CapturedBedrockRequest): string | undefined {
    const messages = request.request?.messages ?? "";
    const start = messages.indexOf("<session-history>");
    const end = messages.indexOf("</session-history>", start);
    if (start < 0 || end < 0) return undefined;
    const heading = /^## (\d+)-(\d+) .*messages \d+ to \d+$/m.exec(messages.slice(start, end));
    const isServedAsTyped = `${messages.slice(0, start)}${messages.slice(end)}`.includes(
        FIRST_FILLER,
    );
    return heading && !isServedAsTyped ? `${heading[1]}-${heading[2]}` : undefined;
}

/** The session's requests for an answer, to `prompt` where one is given. OpenCode's call for a title is none. */
export function requestsFor(peer: BedrockPeer, prompt = ""): CapturedBedrockRequest[] {
    return peer.requests.filter(
        ({ caller, request }) =>
            caller === "conversation" &&
            request !== undefined &&
            !request.system.includes("You are a title generator") &&
            request.lastUser.includes(prompt),
    );
}

/** The tool with which the agent drops spent output that a tag names. */
export const EIDNARA_REDUCE = "eidnara_reduce";

/**
 * Whether one of the requests offers that tool, and whether one holds a tag in the text of a message. Neither the
 * system text, whose guidance shows tags as examples, nor a tool's result is read for one.
 */
export const dropsIn = (
    requests: readonly CapturedBedrockRequest[],
): { tool: boolean; tag: boolean } => ({
    tool: requests.some(({ toolNames }) => toolNames.includes(EIDNARA_REDUCE)),
    tag: requests.some(({ request }) => /§\d+§/.test(request?.messages ?? "")),
});

/** What one answer of the daemon's says of the project's memory. */
interface StoredMemory {
    /** Each text once, with the row's `visibility`. */
    readonly statements: Map<string, unknown>;
    /** The text of each row by the row's id. Two rows can hold one text. */
    readonly texts: Map<string, string>;
    /** The ids of the rows that a new session's block has no room for, where the answer names them. */
    readonly leftOut: readonly string[] | undefined;
}

/** A `StoredMemory` that was read with the question for `leftOut`, and how often it was asked. */
export interface AskedMemory extends StoredMemory {
    readonly asks: number;
}

/** A read left rows out. `held` counts the texts of memory on the page that came. */
export class CutPageError extends Error {
    constructor(readonly held: number) {
        super("memory was not read whole: the page was cut");
    }
}

export interface StoredRow {
    readonly id: string;
    readonly summary: string;
    /** `visible`, or `labeled` where only the search may find it. */
    readonly visibility: unknown;
}

/** The rows that memory holds of the project. A read that was refused or cut throws. */
export async function storedRows(
    host: HermeticHostStack,
    identity: BindIdentity,
): Promise<StoredRow[]> {
    return (await readRows(host, identity)).rows;
}

/** What memory holds of the project, by its text, with whether it is `visible` or only `labeled` for the search. A read that was refused or cut throws. */
export async function storedStatements(
    host: HermeticHostStack,
    identity: BindIdentity,
): Promise<Map<string, unknown>> {
    return (await readMemory(host, identity)).statements;
}

/** As often as the daemon's own test of this answer asks. */
const MAX_ASKS = 20;

/**
 * What memory holds of the project, as `storedStatements` reads it, with the ids of the rows that a new session's block
 * has no room for. An answer can lack these ids with nothing wrong, as where the daemon commits between its two reads,
 * so it is asked again, up to `MAX_ASKS` times in all, and the last answer can lack them too. All that is returned is of
 * that answer. A read that was refused or cut throws, and so does a `block_left_out` that is no list of ids.
 */
export async function storedAndLeftOut(
    host: HermeticHostStack,
    identity: BindIdentity,
): Promise<AskedMemory> {
    for (let asks = 1; ; asks += 1) {
        const memory = await readMemory(host, identity, { block_room: true });
        if (memory.leftOut || asks === MAX_ASKS) return { ...memory, asks };
    }
}

async function readMemory(
    host: HermeticHostStack,
    identity: BindIdentity,
    question: { block_room?: true } = {},
): Promise<StoredMemory> {
    const { rows, leftOut } = await readRows(host, identity, question);
    const statements = new Map<string, unknown>();
    const texts = new Map<string, string>();
    for (const { id, summary, visibility } of rows) {
        statements.set(summary, visibility);
        texts.set(id, summary);
    }
    return { statements, texts, leftOut };
}

/** One answer's rows of memory, and the ids that it names as left out of a new session's block. */
async function readRows(
    host: HermeticHostStack,
    identity: BindIdentity,
    question: { block_room?: true } = {},
): Promise<{ rows: StoredRow[]; leftOut: readonly string[] | undefined }> {
    const read = await host.contextRequest(identity, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
        ...question,
    });
    if (!Array.isArray(read.rows)) {
        throw new Error(`memory was not read: ${JSON.stringify(read.state ?? read)}`);
    }
    const leftOut = read.block_left_out as string[] | undefined;
    if (
        leftOut !== undefined &&
        !(Array.isArray(leftOut) && leftOut.every((id) => typeof id === "string"))
    )
        throw new Error("memory was not read: block_left_out is no list of ids");
    const rows = read.rows as {
        object?: { domain_id?: unknown; object_id: string };
        visibility?: unknown;
        decision?: { payload?: { summary?: unknown } } | null;
    }[];
    const stored = rows.flatMap(({ object, visibility, decision }) => {
        const summary = decision?.payload?.summary;
        return object?.domain_id === "memory" && typeof summary === "string"
            ? [{ id: object.object_id, summary, visibility }]
            : [];
    });
    if (read.truncated === true) {
        throw new CutPageError(new Set(stored.map(({ summary }) => summary)).size);
    }
    return { rows: stored, leftOut };
}

/** Types each rule in a session of its own turn, and waits until each has been read for memory. */
export async function state(talk: Talk, rules: readonly Rule[]): Promise<Map<string, unknown>> {
    talk.peer.captures = scriptedCaptures(rules);
    const sessionId = await talk.open();
    const identity = talk.identity(sessionId);
    for (const { typed } of rules) await talk.prompt(typed);
    await waitFor(
        "each rule read for memory",
        async () => {
            const status = await talk.host.contextRequest(identity, {
                method: "memory.capture.status",
                session_id: sessionId,
            });
            if (Number(status.failed) > 0)
                throw new Error(`a message was not read: ${JSON.stringify(status)}`);
            return status.pending === 0 && Number(status.completed) >= rules.length
                ? status
                : undefined;
        },
        180_000,
        talk.diagnostics,
    );
    return storedStatements(talk.host, identity);
}

const BALLAST = "ballast words ".repeat(400);
/** A fold of these sessions is there within two or three requests behind the one that starts it. */
const MAX_REQUESTS_BEHIND = 8;

export interface LaterSession {
    readonly first: CapturedBedrockRequest;
    /** Each request of the session for an answer. */
    readonly requests: readonly CapturedBedrockRequest[];
    /** The requests that show a fold, two of them at least, each with a message of its own at the end. */
    readonly behindFold: readonly CapturedBedrockRequest[];
}

/**
 * Begins a later session that restates nothing, asks once, and goes on until its history is folded and two
 * requests have used the fold. It throws where no fold was reached: then nothing was read of the requests behind
 * one, and that is no pass.
 */
export async function laterSession(talk: Talk): Promise<LaterSession> {
    const sessionId = await talk.open();
    // An earlier session on the same peer was asked the same.
    const earlier = new Set(talk.peer.requests);
    const own = (text?: string): CapturedBedrockRequest[] =>
        requestsFor(talk.peer, text).filter((request) => !earlier.has(request));
    const ask = async (text: string): Promise<CapturedBedrockRequest> => {
        await talk.prompt(text);
        const request = own(text).at(-1);
        if (!request)
            throw new Error(`the provider got no request for ${text}\n${talk.diagnostics()}`);
        return request;
    };
    talk.peer.conversationInputTokens = 3_000;
    const first = await ask("What is left to do here?");
    for (let turn = 1; turn <= 10; turn += 1) await ask(`filler turn ${turn}: ${BALLAST}`);
    talk.peer.conversationInputTokens = 27_000;
    await ask(`the turn that fills the window: ${BALLAST}`);
    talk.peer.conversationInputTokens = 500;
    const behindFold: CapturedBedrockRequest[] = [];
    for (let turn = 1; turn <= MAX_REQUESTS_BEHIND && behindFold.length < 2; turn += 1) {
        const request = await ask(`behind the fold, turn ${turn}: go on.`);
        if (foldHeading(request) !== undefined) behindFold.push(request);
        if (turn === 1)
            await waitFor(
                "a published history segment",
                async () => {
                    const status = await talk.host.contextRequest(talk.identity(sessionId), {
                        method: "session.status",
                        session_id: sessionId,
                    });
                    return Number(status.history_segment_count ?? 0) > 0 ? status : undefined;
                },
                240_000,
                talk.diagnostics,
            );
    }
    if (behindFold.length < 2)
        throw new Error(
            `NOT READ: ${behindFold.length} of two requests used a fold\n${talk.diagnostics()}`,
        );
    return { first, requests: own(), behindFold };
}
