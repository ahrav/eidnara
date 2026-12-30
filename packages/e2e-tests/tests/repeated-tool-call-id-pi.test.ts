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

interface MemoryCallResult {
    /** The text that Pi's `tool_execution_end` event holds for the call. */
    text: string;
    isError: boolean;
    /** How many `tool_result` blocks under the call's id the turn's last provider request held. */
    resultsSentToProvider: number;
}

/** One Pi turn in which the provider calls `eidnara_memory` once, under the tool-call id that the test names. */
async function memoryCall(
    h: PiTestHarness,
    callId: string,
    input: Record<string, unknown>,
): Promise<MemoryCallResult> {
    let published = false;
    h.mock.reset();
    h.mock.addMatcher((body) => {
        if (published) return null;
        const name = publishedToolName(body, "eidnara_memory");
        if (!name) return null;
        published = true;
        return {
            content: [{ type: "tool_use", id: callId, name, input }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const turn = await h.sendPrompt("Run eidnara_memory.");
    if (turn.exitCode !== null || turn.signalCode !== null) {
        throw new Error(`Pi exited during the turn; standard error: ${turn.stderr}`);
    }
    if (!published) throw new Error("Pi never published eidnara_memory");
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

// Outside seat h354 (use, ergonomics), statement O5.1. A provider names its tool calls, and the memory tool takes the
// session's id and that name as the identity of a write: the operation key and the new memory's id derive from them.
// A server that numbers the calls of each answer from zero gives two different calls of one session one id. The
// expectation is the person's and comes from no code: what the agent was asked to remember in the second turn is
// stored, as what it was asked in the first turn is. A wrong implementation that this rejects: an identity of a write
// that holds nothing of the request, so that a second request under a repeated id is refused as a reused key.
describe.skipIf(!(rust.ok && pi.ok))(
    "Pi memory tool under a provider whose tool-call ids repeat",
    () => {
        it("stores the second turn's memory though its call carries the first turn's id", async () => {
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
                const first = await memoryCall(h, "0", {
                    action: "create",
                    category: "NAMING",
                    content: "Feature branches are named feat/<ticket>-<slug>.",
                });
                const second = await memoryCall(h, "0", {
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
            } finally {
                await h?.dispose();
                await stack.stop();
                rmSync(env.baseDir, { recursive: true, force: true });
            }
        }, 600_000);
    },
);
