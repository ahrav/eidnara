import { describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

interface ToolCallResult {
    /** The output that OpenCode's own session holds for the turn's tool part. */
    text: string;
    status: string;
    /** How many `tool_result` blocks under the call's id the turn's last provider request held. */
    resultsSentToProvider: number;
}

interface ToolPart {
    type?: string;
    callID?: string;
    state?: { status?: string; output?: string; error?: string };
}

/** One OpenCode turn in which the provider calls `tool` once, under the tool-call id that the test names. */
async function toolCall(
    h: RustTestHarness,
    sessionId: string,
    tool: string,
    callId: string,
    input: Record<string, unknown>,
): Promise<ToolCallResult> {
    let published = false;
    h.resetMock();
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
    await h.sendPrompt(sessionId, `Run ${tool}.`);
    if (!published) throw new Error(`OpenCode never published ${tool}`);
    const messages = (await h.client.session.messages({ path: { id: sessionId } })) as {
        data?: { parts?: ToolPart[] }[];
    };
    const parts = (messages.data ?? [])
        .flatMap((message) => message.parts ?? [])
        .filter((part) => part.type === "tool" && part.callID === callId);
    const last = parts.at(-1);
    if (last === undefined) throw new Error("OpenCode holds no tool part under the call's id");
    const request = h.mainRequests().at(-1);
    const resultsSentToProvider = ((request?.body.messages ?? []) as { content?: unknown }[])
        .flatMap((message) => (Array.isArray(message.content) ? message.content : []))
        .filter(
            (block: { type?: string; tool_use_id?: string }) =>
                block?.type === "tool_result" && block.tool_use_id === callId,
        ).length;
    return {
        text: last.state?.output ?? last.state?.error ?? "",
        status: last.state?.status ?? "",
        resultsSentToProvider,
    };
}

async function withOpenCode(
    body: (h: RustTestHarness, sessionId: string) => Promise<void>,
): Promise<void> {
    const h = await RustTestHarness.createWithHost({ modelContextLimit: 200_000 }, async (env) =>
        HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
        }),
    );
    try {
        await body(h, await h.createSession());
    } finally {
        await h.dispose();
    }
}

// Outside seat h354 (use, ergonomics), statement O5.1: the OpenCode side of `repeated-tool-call-id-pi.test.ts`. A
// provider names its tool calls, and a server that numbers the calls of each answer from zero gives two different
// calls of one session one id. The expectations are the person's and come from no code of the product: what the agent
// was asked to remember or to note in the second turn is kept, and the model is sent the result of each call it made.
describe.skipIf(!prereqs.ok)("OpenCode under a provider whose tool-call ids repeat", () => {
    it("stores the second turn's memory though its call carries the first turn's id", async () => {
        await withOpenCode(async (h, sessionId) => {
            const first = await toolCall(h, sessionId, "eidnara_memory", "0", {
                action: "create",
                category: "NAMING",
                content: "Feature branches are named feat/<ticket>-<slug>.",
            });
            const second = await toolCall(h, sessionId, "eidnara_memory", "0", {
                action: "create",
                category: "CONSTRAINTS",
                content: "Never force-push to the release branch.",
            });
            console.log(`first: ${JSON.stringify(first)}`);
            console.log(`second: ${JSON.stringify(second)}`);
            expect(JSON.parse(first.text).outcome).toBe("applied");
            expect(second.text).not.toStartWith("Error:");
            expect(JSON.parse(second.text).outcome).toBe("applied");
            expect(JSON.parse(second.text).objectId).not.toBe(JSON.parse(first.text).objectId);
        });
    }, 600_000);

    it("sends the provider the result of the second turn's call of OpenCode's own bash", async () => {
        await withOpenCode(async (h, sessionId) => {
            const bash = (command: string) => ({ command, description: "print one word" });
            const first = await toolCall(h, sessionId, "bash", "0", bash("echo one"));
            const second = await toolCall(h, sessionId, "bash", "0", bash("echo two"));
            console.log(`first: ${JSON.stringify(first)}`);
            console.log(`second: ${JSON.stringify(second)}`);
            expect(first.text).toContain("one");
            expect(second.text).toContain("two");
            expect(first.resultsSentToProvider).toBe(1);
            expect(second.resultsSentToProvider).toBe(2);
        });
    }, 600_000);

    it("saves the second turn's session note though its call carries the first turn's id", async () => {
        await withOpenCode(async (h, sessionId) => {
            const first = await toolCall(h, sessionId, "eidnara_note", "0", {
                action: "write",
                content: "Note one: the release is cut on Fridays.",
            });
            const second = await toolCall(h, sessionId, "eidnara_note", "0", {
                action: "write",
                content: "Note two: the staging database is read-only.",
            });
            const read = await toolCall(h, sessionId, "eidnara_note", "read-1", { action: "read" });
            console.log(`first: ${JSON.stringify(first)}`);
            console.log(`second: ${JSON.stringify(second)}`);
            console.log(`read: ${JSON.stringify(read)}`);
            expect(read.text).toContain("Note one: the release is cut on Fridays.");
            expect(read.text).toContain("Note two: the staging database is read-only.");
        });
    }, 600_000);
});
