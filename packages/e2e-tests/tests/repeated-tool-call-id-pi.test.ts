import { describe, expect, it } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } from "../src/scripted-tool-call";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();

interface ToolCallResult {
    /** The text that Pi's `tool_execution_end` event holds for the call. */
    text: string;
    isError: boolean;
    /** How many `tool_result` blocks under the call's id the turn's last provider request held. */
    resultsSentToProvider: number;
}

/** One Pi turn in which the provider calls `tool` once, under the tool-call id that the test names. */
async function toolCall(
    h: PiTestHarness,
    tool: string,
    callId: string,
    input: Record<string, unknown>,
): Promise<ToolCallResult> {
    let published = false;
    h.mock.reset();
    h.mock.addMatcher((body) => {
        if (published) return null;
        const name = publishedToolName(body, tool);
        if (!name) return null;
        published = true;
        return {
            content: [{ type: "tool_use", id: callId, name, input }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const turn = await h.sendPrompt(`Run ${tool}.`);
    if (turn.exitCode !== null || turn.signalCode !== null) {
        throw new Error(`Pi exited during the turn; standard error: ${turn.stderr}`);
    }
    if (!published) throw new Error(`Pi never published ${tool}`);
    const ended = turn.events.find(
        (event) => event.type === "tool_execution_end" && event.toolCallId === callId,
    ) as
        | { result?: { content?: { type?: string; text?: string }[] }; isError?: boolean }
        | undefined;
    if (ended === undefined) throw new Error("Pi ran no tool under the call's id");
    const last = h.mock.requests().at(-1);
    const resultsSentToProvider = ((last?.body.messages ?? []) as { content?: unknown }[])
        .flatMap((message) => (Array.isArray(message.content) ? message.content : []))
        .filter(
            (block: { type?: string; tool_use_id?: string }) =>
                block?.type === "tool_result" && block.tool_use_id === callId,
        ).length;
    return {
        text: (ended.result?.content ?? []).map((block) => block.text ?? "").join("\n"),
        isError: ended.isError === true,
        resultsSentToProvider,
    };
}

/** A Pi session with the plugin against a fixture daemon of its own, handed to `body` and taken down behind it. */
async function withPi(
    body: (h: PiTestHarness, daemonLog: () => string) => Promise<void>,
): Promise<void> {
    const env = createPiIsolatedEnv();
    const dataDir = join(env.baseDir, "host");
    mkdirSync(dataDir);
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
    });
    let h: PiTestHarness | undefined;
    try {
        await awaitStore(stack, env.workdir);
        h = await PiTestHarness.create({
            env,
            eidnaraConfig: { host: { connection_file: stack.connectionFile } },
        });
        await body(h, () => stack.logFile());
    } finally {
        await h?.dispose();
        await stack.stop();
        rmSync(env.baseDir, { recursive: true, force: true });
    }
}

// Outside seat h354 (use, ergonomics), statement O5.1. A provider names its tool calls. A server that numbers the
// calls of each answer from zero gives two different calls of one session one id. Both expectations are the
// person's and come from no code of the product: what the agent was asked to remember in the second turn is stored,
// as what it was asked in the first turn is, and the model is sent the result of each call it made, as Pi alone sends
// it. Wrong implementations that these reject: an identity of a memory write that holds nothing of the request, so
// that a second request under a repeated id is refused as a reused key; and a window that pairs a call with its
// result by the id alone, so that the second pair under one id is left out.
//
// The second test tells a fault only against a release build of the daemon, which is the build a person runs: name one
// in `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN`. A debug build asserts where the release build leaves the later tool turn out
// (`enforce_unique_tool_use_ids`), the pass fails, Pi sends its own messages, and the test passes for that reason.
describe.skipIf(!(rust.ok && pi.ok))("Pi under a provider whose tool-call ids repeat", () => {
    it("stores the second turn's memory though its call carries the first turn's id", async () => {
        await withPi(async (h) => {
            const first = await toolCall(h, "eidnara_memory", "0", {
                action: "create",
                category: "NAMING",
                content: "Feature branches are named feat/<ticket>-<slug>.",
            });
            const second = await toolCall(h, "eidnara_memory", "0", {
                action: "create",
                category: "CONSTRAINTS",
                content: "Never force-push to the release branch.",
            });
            console.log(`first: ${JSON.stringify(first)}`);
            console.log(`second: ${JSON.stringify(second)}`);
            expect(first.isError).toBe(false);
            expect(JSON.parse(first.text).outcome).toBe("applied");
            expect(second.text).not.toStartWith("Error:");
            expect(JSON.parse(second.text).outcome).toBe("applied");
            expect(JSON.parse(second.text).objectId).not.toBe(JSON.parse(first.text).objectId);
        });
    }, 600_000);

    it("sends the provider the result of the second turn's call of Pi's own bash", async () => {
        await withPi(async (h, daemonLog) => {
            const first = await toolCall(h, "bash", "0", { command: "echo one" });
            const second = await toolCall(h, "bash", "0", { command: "echo two" });
            console.log(`first: ${JSON.stringify(first)}`);
            console.log(`second: ${JSON.stringify(second)}`);
            for (const line of daemonLog().split("\n")) {
                if (line.includes("duplicate_tool_use_id")) console.log(`daemon log: ${line}`);
            }
            expect(first.text).toBe("one\n");
            expect(second.text).toBe("two\n");
            expect(first.resultsSentToProvider).toBe(1);
            expect(second.resultsSentToProvider).toBe(2);
        });
    }, 600_000);

    it("saves the second turn's session note though its call carries the first turn's id", async () => {
        await withPi(async (h) => {
            const first = await toolCall(h, "eidnara_note", "0", {
                action: "write",
                content: "Note one: the release is cut on Fridays.",
            });
            const second = await toolCall(h, "eidnara_note", "0", {
                action: "write",
                content: "Note two: the staging database is read-only.",
            });
            const read = await toolCall(h, "eidnara_note", "read-1", { action: "read" });
            console.log(`first: ${JSON.stringify(first)}`);
            console.log(`second: ${JSON.stringify(second)}`);
            console.log(`read: ${JSON.stringify(read)}`);
            expect(first.text).toBe("Saved session note #1.");
            expect(read.text).toContain("Note one: the release is cut on Fridays.");
            expect(read.text).toContain("Note two: the staging database is read-only.");
            expect(second.text).toBe("Saved session note #2.");
        });
    }, 600_000);

    // Pi names a tool call of the OpenAI Responses form `call|item`, and pi-ai's own reader notes that the calls of
    // one turn can share the part ahead of the bar and differ behind it. The expectation is the provider's own rule:
    // every result that it is sent has its call in the message before.
    it("sends the provider both calls of one answer whose ids share the part ahead of the bar", async () => {
        await withPi(async (h, daemonLog) => {
            const ids = ["c1|i1", "c1|i2"];
            let published = false;
            h.mock.reset();
            h.mock.addMatcher((body) => {
                if (published) return null;
                const name = publishedToolName(body, "bash");
                if (!name) return null;
                published = true;
                return {
                    content: ids.map((id, at) => ({
                        type: "tool_use",
                        id,
                        name,
                        input: { command: `echo call-${at + 1}` },
                    })),
                    stop_reason: "tool_use" as const,
                    usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                };
            });
            h.mock.setDefault({
                text: "scripted tool follow-up",
                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
            });
            await h.sendPrompt("Run bash twice.");
            const blocks = (
                (h.mock.requests().at(-1)?.body.messages ?? []) as { content?: unknown }[]
            ).flatMap((message) =>
                Array.isArray(message.content)
                    ? (message.content as { type?: string; id?: string; tool_use_id?: string }[])
                    : [],
            );
            const calls = blocks
                .filter((block) => block.type === "tool_use")
                .map((block) => block.id);
            const results = blocks
                .filter((block) => block.type === "tool_result")
                .map((block) => block.tool_use_id);
            console.log(
                `calls sent: ${JSON.stringify(calls)}; results sent: ${JSON.stringify(results)}`,
            );
            for (const line of daemonLog().split("\n")) {
                if (line.includes("duplicate_tool_use_id")) console.log(`daemon log: ${line}`);
            }
            expect(results).toEqual(ids);
            expect(calls).toEqual(ids);
        });
    }, 600_000);
});
