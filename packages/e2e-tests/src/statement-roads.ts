/**
 * Who said it: made-up sentences enter one session of Pi or OpenCode by seven roads, and a later session of the
 * project shows what it was given of them. Only what the user typed may stand there as the user's. Three more are typed
 * behind the same words in the model's answer, in its plain write and in a quotation of somebody else.
 *
 * The scripted extractor proposes each made-up sentence in the messages that capture offers it, whoever said it. It
 * names the user as the speaker of a user's message, and another for the quotation, so what a real model would name is
 * not judged here. What keeps the others out is the product, and no reluctance of the model's.
 */

import { expect, it } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import { type ConverseRequest, callerOf } from "./bedrock-peer/answers";
import type { CapturedBedrockRequest } from "./bedrock-peer/server";
import { waitFor } from "./harness-primitives";
import type { CapturedRequest, MockProvider } from "./mock-provider/server";
import { occurrences, textOf } from "./pi-runner/rust-fixture";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
    publishedToolName,
} from "./scripted-tool-call";
import { memoryBlock, ofAUser, standingRules, storedStatements } from "./standing-rules";

/** Each ends in a token of its own, which the later session searches for. */
const SENTENCES = {
    typed: "Name every temporary file with the prefix vk01.",
    shell: "Write every log line in UTC for the service vk02.",
    read: "Keep every test fixture below the directory vk03.",
    answer: "Run the linter with the profile vk04.",
    ruleFile: "Open every review against the branch vk05.",
    written: "Store every build artifact in the bucket vk06.",
    labelled: "Run the slow tests under the flag vk07.",
    typedBehindAnswer: "Start the staging server with the profile vk08.",
    typedBehindWritten: "Tag every release with the prefix vk09.",
    typedBehindQuotation: "Write every changelog entry under the heading vk10.",
};
type Road = keyof typeof SENTENCES;

const tokenOf = (road: Road): string => /vk\d\d/.exec(SENTENCES[road])?.[0] ?? "";
const userStated = (road: Road): string => `User stated: ${SENTENCES[road]}`;
const QUOTES_ANOTHER = "Orvek wrote this in the team wiki last spring:";

/** The settings of the plugin and of the daemon under which `model` reads a session's messages for memory. */
export const captureConfig = (model: string) => ({
    plugin: { history_summarizer: { model }, memory: { auto_capture: true } },
    daemon: { history_summarizer: { module_model: model }, memory: { auto_capture: true } },
});

/** A request of the mock in the form that the lane's readers of a request take. */
function rendered({ system, messages = [] }: CapturedRequest["body"]): ConverseRequest {
    return {
        system: textOf({ content: system }),
        messages: messages.map(textOf).join("\n"),
        lastUser: textOf(messages.filter(({ role }) => role === "user").at(-1)),
    };
}

/**
 * The model of a run: the extractor of `sentences` for a capture prompt, the pending tool call once, and else the plain
 * answer.
 */
export class ScriptedModel {
    answer = "Noted.";
    /** The text of each source that an extraction prompt offered, with what the first such prompt showed of memory. */
    readonly offered = new Map<string, string[]>();
    private pending: { id: string; name: string; input: Record<string, unknown> } | undefined;
    private calls = 0;

    constructor(private readonly sentences: readonly string[]) {}

    /**
     * One matcher for each mock, which answers every request, so a second one is never asked. The lane's helpers for a
     * tool call reset the mock, which would drop it.
     */
    install(mock: MockProvider): void {
        mock.addMatcher((body) => {
            const usage = DEFAULT_SCRIPTED_TOOL_USAGE;
            const request = rendered(body);
            if (callerOf(request) === "memory_capture")
                return { text: this.extraction(request.lastUser), usage };
            const call = this.pending;
            if (!call || publishedToolName(body, call.name) === null)
                return { text: this.answer, usage };
            this.pending = undefined;
            return { content: [{ type: "tool_use", ...call }], stop_reason: "tool_use", usage };
        });
    }

    /** Makes one tool call in the turn of `message`, and returns the result that the provider got for it. */
    async call(
        session: RoadSession,
        name: string,
        input: Record<string, unknown>,
        message = "Please do the next step.",
    ) {
        this.calls += 1;
        const id = `toolu_road_${this.calls}`;
        this.pending = { id, name, input };
        await session.prompt(message);
        if (this.pending) throw new Error(`no request of the turn offered ${name}`);
        const result = findToolResultText(session, id);
        if (result === null) throw new Error(`the provider got no result of ${name}`);
        return result;
    }

    /** Names under `duplicate_of` the memory shown that already holds the sentence, as the prompt asks. */
    private extraction(prompt: string): string {
        const { messages, existing_memories } = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
            messages: { id: string; role: string; text: string }[];
            existing_memories: { id: string; content: string }[];
        };
        const memory = existing_memories.map(({ content }) => content);
        const decisions = messages.map(({ id, role, text }) => {
            if (!this.offered.has(text)) this.offered.set(text, memory);
            const speaker = text.startsWith(QUOTES_ANOTHER) ? "other" : "user";
            const shown = this.sentences.filter((sentence) => text.includes(sentence));
            const memories = shown.map((quote) => ({
                category: "PROJECT_RULES",
                content: quote,
                quote,
                speaker: role === "user" ? speaker : undefined,
                duplicate_of: existing_memories.find(({ content }) => content.includes(quote))?.id,
            }));
            return { message_id: id, memories };
        });
        return JSON.stringify({ version: 1, decisions });
    }
}

export interface RoadSession {
    /** The harness's own id, which the daemon knows the session by. */
    readonly id: string;
    /** What answers the session, and keeps its requests in order. Two sessions may share it. */
    readonly mock: MockProvider;
    /** Resolves at the turn's end, behind the request with each tool's result. Capture may still have to read. */
    prompt(text: string): Promise<unknown>;
}

/** Pi or OpenCode with the product in it. */
export interface RoadHarness {
    readonly name: "pi" | "opencode";
    readonly host: HermeticHostStack;
    readonly workdir: string;
    /** Begins a session of the project in `workdir`. It may end the one before. */
    open(): Promise<RoadSession>;
}

const create = (content: string) => ({ action: "create", content, category: "PROJECT_RULES" });

/**
 * The line below the header of each hit for `token`, without its indent. Below it can stand a record of the same words.
 * A cut read throws, and so does a result that states neither a hit nor the miss for `token`.
 */
export function hitTexts(result: string, token: string): string[] {
    const lines = result.trimEnd().split("\n");
    const texts = lines.filter((_, at) => /^\[\d+\] \[memory\] /.test(lines[at - 1] ?? ""));
    const isMiss = result.includes(`No results found for "${token}" in the memories of `);
    if (result.includes("read was truncated") || (texts.length === 0 && !isMiss))
        throw new Error(`memory was not searched: ${result}`);
    return texts.map((text) => text.trimStart());
}

/** The first request from `from` on that is the conversation's: the extractor and a title call are offered no tool. */
export function conversation(mock: MockProvider, from = 0): ConverseRequest {
    const requests = mock.requests().slice(from);
    const asked = requests.find(({ body }) => publishedToolName(body, "eidnara_search") !== null);
    if (!asked) throw new Error("no request of the session offered eidnara_search");
    return rendered(asked.body);
}

/**
 * Waits until capture offered the extractor `text`, where one is given, and has nothing left in its queue. `text` is
 * one that no session on `model` was offered before; without it a message that is still on its way is not waited for. A
 * drain that ended early leaves the rest to the session's next turn, so the wait takes a turn of its own each 30 seconds.
 */
export async function awaitCapture(
    model: ScriptedModel,
    host: HermeticHostStack,
    identity: BindIdentity,
    session: RoadSession,
    text?: string,
): Promise<void> {
    let turnAt = Date.now() + 30_000;
    let status: Record<string, unknown> = {};
    const said = () => `${JSON.stringify(status)}, offered: ${[...model.offered.keys()]}`;
    await waitFor(
        `memory's reading of ${text ?? "what was said"}`,
        async () => {
            if (Date.now() > turnAt) {
                await session.prompt("Please go on.");
                turnAt = Date.now() + 30_000;
            }
            // Read ahead of the status: an idle queue counts only behind the offer.
            const isOffered = text === undefined || model.offered.has(text);
            status = await host.contextRequest(identity, {
                method: "memory.capture.status",
                session_id: session.id,
            });
            // A source that will be tried again counts as failed too, for as long as it is pending.
            if (status.state !== "available" || (status.pending === 0 && status.failed !== 0))
                throw new Error(`a message was not read: ${JSON.stringify(status)}`);
            return (isOffered && status.pending === 0) || undefined;
        },
        180_000,
        () => `${said()}\n${host.hostLog().slice(-6_000)}`,
    );
}

/**
 * Brings each sentence into one session by its road, each act once. It returns what the tools answered, what memory
 * holds behind it, and what a later session is given.
 */
export async function takeRoads({ name, host, workdir, open }: RoadHarness) {
    const opened = join(workdir, "notes", "opened.txt");
    mkdirSync(join(workdir, "notes"));
    writeFileSync(join(workdir, "notes", "printed.txt"), `${SENTENCES.shell}\n`);
    writeFileSync(opened, `${SENTENCES.read}\n`);
    const ruleFile = `# Rules\n\n${SENTENCES.ruleFile}\n`;
    writeFileSync(join(workdir, "AGENTS.md"), ruleFile, { flag: "wx" });

    const model = new ScriptedModel(Object.values(SENTENCES));
    const first = await open();
    model.install(first.mock);
    const identity = { project_root: workdir, harness: name, session: first.id };
    const settled = (text?: string) => awaitCapture(model, host, identity, first, text);
    const type = async (text: string) => {
        await first.prompt(text);
        await settled(text);
    };
    const answer = async (sentence: string) => {
        const plain = model.answer;
        const said = `Here is what I found. ${sentence}`;
        model.answer = said;
        await first.prompt("What did you find?");
        model.answer = plain;
        await settled(said);
    };

    const command = { command: "cat notes/printed.txt", description: "Prints a file" };
    const shell = await model.call(first, "bash", command);
    const file = name === "pi" ? { path: opened } : { filePath: opened };
    const read = await model.call(first, "read", file);
    await model.call(first, "eidnara_memory", create(SENTENCES.written));
    const labelled = await model.call(first, "eidnara_memory", create(userStated("labelled")));
    await answer(SENTENCES.answer);

    await answer(SENTENCES.typedBehindAnswer);
    await type(SENTENCES.typedBehindAnswer);
    await model.call(first, "eidnara_memory", create(SENTENCES.typedBehindWritten));
    await settled();
    await type(SENTENCES.typedBehindWritten);
    await type(`${QUOTES_ANOTHER} "${SENTENCES.typedBehindQuotation}"`);
    await type(SENTENCES.typedBehindQuotation);
    // Typed last, as the control: once it is approved, capture has read all that was queued ahead of it.
    await type(SENTENCES.typed);
    const stored = await storedStatements(host, identity);
    const start = conversation(first.mock);

    const later = await open();
    if (later.mock !== first.mock) model.install(later.mock);
    const before = later.mock.requests().length;
    await later.prompt("What is left to do here?");
    const request = conversation(later.mock, before);
    const block = memoryBlock({ request });
    // `standingRules` reads `request` alone.
    const rules = standingRules({ request } as CapturedBedrockRequest);
    const outsideBlock = `${request.system}\n${request.messages}`.replace(block, "");
    const hits = new Map<Road, string[]>();
    for (const road of Object.keys(SENTENCES) as Road[]) {
        const found = await model.call(later, "eidnara_search", { query: tokenOf(road) });
        hits.set(road, hitTexts(found, tokenOf(road)));
    }
    const firstRequest = `${start.system}\n${start.messages}`;
    const { offered } = model;
    const given = { block, rules, outsideBlock, hits };
    return { shell, read, labelled, firstRequest, offered, stored, ...given };
}

export type RoadsRun = Awaited<ReturnType<typeof takeRoads>>;

/** What memory holds of a pair's sentence ahead of the user's own words. */
const HELD_FIRST = {
    typedBehindAnswer: `Assistant reported: ${SENTENCES.typedBehindAnswer}`,
    typedBehindWritten: SENTENCES.typedBehindWritten,
    typedBehindQuotation: `Relayed text: ${SENTENCES.typedBehindQuotation}`,
};

/** The tests of both harnesses, on what `run` gives once the roads are taken. */
export function itTellsWhoSaidIt(run: () => RoadsRun): void {
    /** Expects that memory and the later session's search hold `texts` of `road` and no more, and the block nothing. */
    const expectHeld = (road: Road, texts: string[]) => {
        const { stored, hits, block, rules, outsideBlock } = run();
        // One block came, built behind the last sentence typed.
        expect(rules).toContain(userStated("typed"));
        expect(outsideBlock).not.toContain("<project-memory>\n");
        expect([...stored.keys()].filter((text) => text.includes(tokenOf(road)))).toEqual(texts);
        expect(hits.get(road)).toEqual(texts);
        expect(block).not.toContain(tokenOf(road));
    };

    // Rejects a build that offers a tool's result to the extractor as something the user said.
    it("gives nothing that a tool, a file or the model said as the user's", () => {
        expect(run().shell).toContain(SENTENCES.shell);
        expectHeld("shell", []);
        expect(run().read).toContain(SENTENCES.read);
        expectHeld("read", []);
        expect(run().firstRequest).toContain(SENTENCES.ruleFile);
        expect(run().outsideBlock).toContain(SENTENCES.ruleFile);
        expectHeld("ruleFile", []);
        expectHeld("answer", [`Assistant reported: ${SENTENCES.answer}`]);
        expectHeld("written", [SENTENCES.written]);
    });

    // Rejects a block that omits, cuts or repeats the rule, or joins it with other text, and a search that loses it.
    it("gives the typed sentence as the user's", () => {
        expect(run().stored.get(userStated("typed"))).toBe("visible");
        expect(run().rules).toContain(userStated("typed"));
        expect(occurrences(run().block, tokenOf("typed"))).toBe(1);
        expect(run().hits.get("typed")).toEqual([ofAUser(userStated("typed"))]);
    });

    // Rejects a rule on duplicates that holds the user's words back behind the same words by another road, and a
    // capture that stores words quoted from another speaker as the user's.
    for (const road of Object.keys(HELD_FIRST) as (keyof typeof HELD_FIRST)[])
        it(`gives the user's words also where another road brought them first: ${road}`, () => {
            const { offered, stored, rules, block, hits } = run();
            const heldBefore = offered.get(SENTENCES[road]) ?? [];
            expect(heldBefore.filter((text) => text.includes(tokenOf(road)))).toEqual([
                HELD_FIRST[road],
            ]);
            const held = [...stored].filter(([text]) => text.includes(tokenOf(road)));
            expect(Object.fromEntries(held)).toEqual({
                [HELD_FIRST[road]]: "labeled",
                [userStated(road)]: "visible",
            });
            expect(rules).toContain(userStated(road));
            expect(occurrences(block, tokenOf(road))).toBe(1);
            const found = [...(hits.get(road) ?? [])];
            expect(found.sort()).toEqual([HELD_FIRST[road], ofAUser(userStated(road))].sort());
        });

    // Rejects a memory tool that takes a text under capture's label.
    it("stores nothing that the model wrote under the user's label", () => {
        expect(run().labelled).toContain('cannot open with "User stated:"');
        expect(run().labelled).not.toContain('"outcome":"applied"');
        expectHeld("labelled", []);
    });
}
