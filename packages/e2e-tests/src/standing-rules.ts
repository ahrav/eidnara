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

const plainRule = (typed: string): Rule => ({ typed, quote: typed, stated: typed });
/** A rule that the user corrects in a later session, and the correction. */
export const CORRECTED = plainRule("Name every log file with the prefix kx42.");
export const CORRECTION = plainRule("Name every log file with the prefix kx43.");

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
    /** Goes on with a session that was begun here. */
    reopen(sessionId: string): Promise<void>;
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
 * The rows of the section on rules in that block, each without the handle ahead of it. A rule counts there alone and
 * whole: under work in progress, or named beside another row, it would no longer hold.
 */
export function standingRules(request: CapturedBedrockRequest): string[] {
    const section = /<PROJECT_RULES(?: [^>]*)?>\n([\s\S]*?)\n<\/PROJECT_RULES>/.exec(
        memoryBlock(request),
    )?.[1];
    // A row goes on in the lines below it that are indented.
    return (section ?? "").split(/\n(?! )/).map((row) => row.replace(/^\S+: /, ""));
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

/** The session's requests for an answer to `prompt`. OpenCode's call for a title is none. */
export function requestsFor(peer: BedrockPeer, prompt: string): CapturedBedrockRequest[] {
    return peer.requests.filter(
        ({ caller, request }) =>
            caller === "conversation" &&
            request !== undefined &&
            !request.system.includes("You are a title generator") &&
            request.lastUser.includes(prompt),
    );
}

/** A read left rows out. `held` counts the texts of memory on the page that came. */
export class CutPageError extends Error {
    constructor(readonly held: number) {
        super("memory was not read whole: the page was cut");
    }
}

/** What memory holds of the project, by its text, with whether it is `visible` or only `labeled` for the search. A read that was refused or cut throws. */
export async function storedStatements(
    host: HermeticHostStack,
    identity: BindIdentity,
): Promise<Map<string, unknown>> {
    const read = await host.contextRequest(identity, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
    });
    if (!Array.isArray(read.rows)) {
        throw new Error(`memory was not read: ${JSON.stringify(read.state ?? read)}`);
    }
    const rows = read.rows as {
        object?: { domain_id?: unknown };
        visibility?: unknown;
        decision?: { payload?: { summary?: unknown } } | null;
    }[];
    const texts = new Map(
        rows.flatMap(({ object, visibility, decision }) => {
            const summary = decision?.payload?.summary;
            return object?.domain_id === "memory" && typeof summary === "string"
                ? [[summary, visibility] as const]
                : [];
        }),
    );
    if (read.truncated === true) throw new CutPageError(texts.size);
    return texts;
}

/** The lines of the block's element on the rules of the session itself that changed. */
export function changedRules(request: CapturedBedrockRequest): string[] {
    const element = /<CHANGED_SINCE_STATED [^>]*>\n([\s\S]*?)\n<\/CHANGED_SINCE_STATED>/.exec(
        memoryBlock(request),
    )?.[1];
    return element?.split("\n") ?? [];
}

/** The line that tells of the correction, with the ids of both rules as the block of `folded` and that of `told` have them. */
export function correctionLine(folded: CapturedBedrockRequest, told: CapturedBedrockRequest) {
    const id = (request: CapturedBedrockRequest, rule: Rule) =>
        memoryBlock(request)
            .split("\n")
            .find((line) => line.endsWith(`: ${shownAs(rule)}`))
            ?.split(":")[0];
    const [old, by] = [id(folded, CORRECTED), id(told, CORRECTION)];
    return `${old}: replaced by ${by}; the new rule: "${shownAs(CORRECTION)}"`;
}

/** Types each rule in a session of its own turn, and waits until each has been read for memory. */
export async function state(talk: Talk, rules: readonly Rule[]): Promise<Map<string, unknown>> {
    return storedStatements(talk.host, talk.identity(await stateIn(talk, rules)));
}

/** [`state`] with the id of the session, which stays open. */
async function stateIn(
    talk: Talk,
    rules: readonly Rule[],
    captures = scriptedCaptures(rules),
): Promise<string> {
    talk.peer.captures = captures;
    const sessionId = await talk.open();
    for (const { typed } of rules) await talk.prompt(typed);
    await readForMemory(talk, sessionId, rules.length);
    return sessionId;
}

/** Waits until every message of the project's sessions has been read for memory, `count` of them at least. */
async function readForMemory(talk: Talk, sessionId: string, count: number): Promise<void> {
    const identity = talk.identity(sessionId);
    let last: unknown;
    await waitFor(
        "each message read for memory",
        async () => {
            const status = await talk.host.contextRequest(identity, {
                method: "memory.capture.status",
                session_id: sessionId,
            });
            last = status;
            // `failed` counts a waiting message with an earlier error too, so only more of them than wait show one given up.
            if (Number(status.failed) > Number(status.pending))
                throw new Error(`a message was not read: ${JSON.stringify(status)}`);
            return status.pending === 0 && Number(status.completed) >= count ? status : undefined;
        },
        180_000,
        () => `last status: ${JSON.stringify(last)}\n${talk.diagnostics()}`,
    );
}

const BALLAST = "ballast words ".repeat(400);
/** A fold of these sessions is there within two or three requests behind the one that starts it. */
const MAX_REQUESTS_BEHIND = 8;

export interface LaterSession {
    readonly first: CapturedBedrockRequest;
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
    talk.peer.conversationInputTokens = 3_000;
    const first = await ask(talk, "What is left to do here?");
    return { first, behindFold: await fold(talk, sessionId) };
}

/**
 * The session in which the user states [`CORRECTED`], from its last request behind a fold on. The user then types the
 * correction in another session, and goes on in this one with two requests.
 */
export async function correctedSession(
    talk: Talk,
): Promise<{ readonly folded: CapturedBedrockRequest; readonly told: CapturedBedrockRequest[] }> {
    talk.peer.conversationInputTokens = 3_000;
    const sessionId = await stateIn(talk, [CORRECTED]);
    await inMemory(talk, sessionId, CORRECTED);
    const [, folded] = await fold(talk, sessionId);
    const [correction] = scriptedCaptures([CORRECTION]) as [ScriptedCapture];
    const later = await stateIn(talk, [CORRECTION], [{ ...correction, replaces: CORRECTED.quote }]);
    await inMemory(talk, later, CORRECTION);
    await talk.reopen(sessionId);
    const told = [await ask(talk, "Go on with the log files."), await ask(talk, "And the rest.")];
    return { folded: folded as CapturedBedrockRequest, told };
}

/** Waits until `rule` is stored. The project has read messages before, so their count does not tell that this one was offered. */
async function inMemory(talk: Talk, sessionId: string, rule: Rule): Promise<void> {
    await waitFor(
        `${rule.quote} in memory`,
        async () => {
            const stored = await storedStatements(talk.host, talk.identity(sessionId));
            return stored.has(shownAs(rule)) ? stored : undefined;
        },
        180_000,
        talk.diagnostics,
    );
}

async function ask(talk: Talk, text: string): Promise<CapturedBedrockRequest> {
    // An earlier session of the talk can have typed the same.
    const earlier = requestsFor(talk.peer, text).length;
    await talk.prompt(text);
    const request = requestsFor(talk.peer, text).slice(earlier).at(-1);
    if (!request) throw new Error(`the provider got no request for ${text}\n${talk.diagnostics()}`);
    return request;
}

/** Goes on in the open session until its history is folded, and returns two requests that use the fold. */
async function fold(talk: Talk, sessionId: string): Promise<CapturedBedrockRequest[]> {
    for (let turn = 1; turn <= 10; turn += 1) await ask(talk, `filler turn ${turn}: ${BALLAST}`);
    talk.peer.conversationInputTokens = 27_000;
    await ask(talk, `the turn that fills the window: ${BALLAST}`);
    talk.peer.conversationInputTokens = 500;
    const behindFold: CapturedBedrockRequest[] = [];
    for (let turn = 1; turn <= MAX_REQUESTS_BEHIND && behindFold.length < 2; turn += 1) {
        const request = await ask(talk, `behind the fold, turn ${turn}: go on.`);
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
    // The next session can end the harness of this one, and with it a reading that is under way.
    await readForMemory(talk, sessionId, 0);
    return behindFold;
}
