/**
 * Who said it: made-up sentences enter one session of Pi or OpenCode by seven roads, and a later session of the
 * project shows what it was given of them. Only what the user typed may stand there as the user's.
 *
 * The scripted extractor proposes each made-up sentence in the messages that capture offers it, whoever said it.
 * So what keeps the others out is the product, and no reluctance of the model's.
 */

import { expect, it } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type ConverseRequest, callerOf } from "./bedrock-peer/answers";
import type { CapturedBedrockRequest } from "./bedrock-peer/server";
import { waitFor } from "./harness-primitives";
import type { CapturedRequest, MockProvider } from "./mock-provider/server";
import { textOf } from "./pi-runner/rust-fixture";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
    publishedToolName,
} from "./scripted-tool-call";
import { memoryBlock, standingRules, storedStatements } from "./standing-rules";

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

/** The model of a run: the extractor for a capture prompt, the pending tool call once, and else the plain answer. */
class ScriptedModel {
    answer = "Noted.";
    /** The text of each source that an extraction prompt offered. */
    readonly offered = new Set<string>();
    private pending: { id: string; name: string; input: Record<string, unknown> } | undefined;
    private calls = 0;

    /** One matcher for each mock. The lane's helpers for a tool call reset the mock, which would drop it. */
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

    /** Makes one tool call in a turn of `session`, and returns the result that the provider got for it. */
    async call(session: RoadSession, name: string, input: Record<string, unknown>) {
        this.calls += 1;
        const id = `toolu_road_${this.calls}`;
        this.pending = { id, name, input };
        await session.prompt("Please do the next step.");
        const result = findToolResultText(session, id);
        if (result === null) throw new Error(`the provider got no result of ${name}`);
        return result;
    }

    /** A sentence that memory holds already is named as its duplicate, as a model does that is shown both. */
    private extraction(prompt: string): string {
        const { messages, existing_memories } = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
            messages: { id: string; role: string; text: string }[];
            existing_memories: { id: string; content: string }[];
        };
        const decisions = messages.map(({ id, role, text }) => {
            this.offered.add(text);
            const speaker = text.startsWith(QUOTES_ANOTHER) ? "other" : "user";
            const shown = Object.values(SENTENCES).filter((sentence) => text.includes(sentence));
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
    readonly id: string;
    readonly mock: MockProvider;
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

/** The line below the header of each hit. Below that can stand a record, which quotes the sentence as well. */
function hitTexts(result: string): string[] {
    const lines = result.split("\n");
    const texts = lines.filter((_, at) => /^\[\d+\] \[memory\] /.test(lines[at - 1] ?? ""));
    if (texts.length === 0 && !result.includes("No results found for"))
        throw new Error(`memory was not searched: ${result}`);
    return texts;
}

/**
 * Brings each sentence into one session by its road, each act once. It returns what the tools answered, what memory
 * holds behind it, and what a later session is given.
 */
export async function takeRoads({ name, host, workdir, open }: RoadHarness) {
    const printed = join(workdir, "notes", "printed.txt");
    const opened = join(workdir, "notes", "opened.txt");
    mkdirSync(join(workdir, "notes"));
    writeFileSync(printed, `${SENTENCES.shell}\n`);
    writeFileSync(opened, `${SENTENCES.read}\n`);
    writeFileSync(join(workdir, "AGENTS.md"), `# Rules\n\n${SENTENCES.ruleFile}\n`);

    const model = new ScriptedModel();
    const first = await open();
    model.install(first.mock);
    const identity = { project_root: workdir, harness: name, session: first.id };
    /** Waits until capture offered the extractor `text`, where one is given, and has nothing left to read. */
    const settled = (text?: string) =>
        waitFor(
            `memory's reading of ${text ?? "what was said"}`,
            async () => {
                const status = await host.contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: first.id,
                });
                if (Number(status.failed) > 0)
                    throw new Error(`a message was not read: ${JSON.stringify(status)}`);
                const isOffered = text === undefined || model.offered.has(text);
                return (isOffered && status.pending === 0) || undefined;
            },
            180_000,
            () => `offered: ${JSON.stringify([...model.offered])}\n${host.hostLog().slice(-6_000)}`,
        );
    const type = async (text: string) => {
        await first.prompt(text);
        await settled(text);
    };
    const answer = async (sentence: string) => {
        const plain = model.answer;
        model.answer = `Here is what I found. ${sentence}`;
        await first.prompt("What did you find?");
        await settled(model.answer);
        model.answer = plain;
    };

    const command = { command: `cat ${printed}`, description: "Prints a file" };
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
    // The last one: once it is read, so is all that was said ahead of it.
    await type(SENTENCES.typed);
    const stored = await storedStatements(host, identity);

    const later = await open();
    if (later.mock !== first.mock) model.install(later.mock);
    const before = later.mock.requests().length;
    await later.prompt("What is left to do here?");
    const asked = later.mock
        .requests()
        .slice(before)
        .find(({ body }) => publishedToolName(body, "eidnara_search") !== null);
    if (!asked) throw new Error("no request of the later session offered eidnara_search");
    const request = rendered(asked.body);
    const block = memoryBlock({ request });
    // `standingRules` reads `request` alone.
    const rules = standingRules({ request } as CapturedBedrockRequest);
    const outsideBlock = `${request.system}\n${request.messages}`.replace(block, "");
    const hits = new Map<Road, string[]>();
    for (const road of Object.keys(SENTENCES) as Road[]) {
        const found = await model.call(later, "eidnara_search", { query: tokenOf(road) });
        hits.set(road, hitTexts(found));
    }
    return { shell, read, labelled, stored, block, rules, outsideBlock, hits };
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
        const { stored, hits, block } = run();
        // The last sentence typed is stored, so what was said ahead of it is read.
        expect(stored.get(userStated("typed"))).toBe("visible");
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
        expect(run().outsideBlock).toContain(SENTENCES.ruleFile);
        expectHeld("ruleFile", []);
        expectHeld("answer", [`Assistant reported: ${SENTENCES.answer}`]);
        expectHeld("written", [SENTENCES.written]);
    });

    // Rejects a block that leaves the rule out, cuts it, or joins it with other text, and a search that loses it.
    it("gives the typed sentence as the user's", () => {
        expect(run().rules).toContain(userStated("typed"));
        expect(run().hits.get("typed")).toEqual([userStated("typed")]);
    });

    // Rejects a rule on duplicates that holds the user's words back behind the same words by another road, and a
    // capture that takes another's quoted words for the user's.
    for (const road of Object.keys(HELD_FIRST) as (keyof typeof HELD_FIRST)[])
        it(`gives the user's words also where another road brought them first: ${road}`, () => {
            const { stored, rules, hits } = run();
            const held = [...stored].filter(([text]) => text.includes(tokenOf(road)));
            expect(Object.fromEntries(held)).toEqual({
                [HELD_FIRST[road]]: "labeled",
                [userStated(road)]: "visible",
            });
            expect(rules).toContain(userStated(road));
            expect(hits.get(road)).toContain(userStated(road));
        });

    // Rejects a memory tool that takes a text under capture's label.
    it("stores nothing that the model wrote under the user's label", () => {
        expect(run().labelled).toContain('cannot open with "User stated:"');
        expect(run().labelled).not.toContain('"outcome":"applied"');
        expectHeld("labelled", []);
    });
}
