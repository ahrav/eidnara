// Seat h302, joint P (OpenCode): the OpenCode plugin of this tree's release in a scripted session over the
// repository's mock provider, against a daemon that runs already and that `host.connection_file` names.
// Usage (from packages/e2e-tests of a release's tree): bun h302-p-oc.ts <connection file> <out file>
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { RustTestHarness } from "./src/rust-harness";
import { runScriptedToolCall } from "./src/scripted-tool-call";

const [connectionFile, outFile] = process.argv.slice(2);
const MEMORY_TEXT = "h302 rule: the tide gauge is read at seven";
const usage = { input_tokens: 1000, output_tokens: 20, cache_creation_input_tokens: 500 };
const out: Record<string, unknown> = { harness: "opencode" };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);

function textOf(message: unknown): string {
    const content = (message as { content?: unknown } | null)?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return content
        .map((part) => (typeof (part as { text?: unknown })?.text === "string" ? (part as { text: string }).text : ""))
        .join("\n");
}

function requestSummary(request: { body: Record<string, unknown> } | null | undefined): Record<string, unknown> {
    if (!request) return { request: null };
    const body = request.body;
    const whole = JSON.stringify(body);
    const messages = (body.messages ?? []) as unknown[];
    const tools = ((body.tools ?? []) as Array<{ name?: string }>).map((tool) => tool?.name);
    return {
        messages: messages.length,
        eidnara_tools: tools.filter((name) => typeof name === "string" && name.includes("eidnara")).sort(),
        m0_session_history: textOf(messages[0]).includes("<session-history>"),
        block_in_messages: JSON.stringify([body.messages, body.system]).includes("<project-memory>"),
        has_memory_text: whole.includes("the tide gauge is read at seven"),
        bytes: whole.length,
    };
}

let h: RustTestHarness | undefined;
try {
    h = (await RustTestHarness.createWithHost({ modelContextLimit: 100_000 }, async () => ({
        connectionFile: connectionFile as string,
        hostLog: () => "",
        stop: async () => undefined,
    }))) as unknown as RustTestHarness;
    const harness = h as unknown as {
        mock: { setDefault(r: unknown): void; lastRequest(): { body: Record<string, unknown> } | null; requests(): unknown[] };
        createSession(): Promise<string>;
        sendPrompt(sessionId: string, text: string): Promise<unknown>;
        mainRequests(): Array<{ body: Record<string, unknown> }>;
        readRustPasses(): Array<{ servedFrom?: string }>;
        logPath?: string;
    };
    const first = await harness.createSession();
    harness.mock.setDefault({ text: "h302 opencode turn one", usage });
    try {
        await harness.sendPrompt(first, "h302 first prompt of the first session");
        const main = harness.mainRequests();
        out.turn1 = { main_requests: main.length, request: requestSummary(main.at(-1) ?? harness.mock.lastRequest()) };
    } catch (error) {
        out.turn1_error = cut(error, 1500);
    }
    try {
        const call = await runScriptedToolCall(h as never, first, {
            tool: "eidnara_memory",
            input: { action: "create", content: MEMORY_TEXT, category: "PROJECT_RULES" },
            prompt: "Run eidnara_memory.",
        });
        out.memory_create = cut(call.resultText, 700);
    } catch (error) {
        out.memory_create_error = cut(error, 1500);
    }
    try {
        const call = await runScriptedToolCall(h as never, first, {
            tool: "eidnara_search",
            input: { query: "tide gauge", sources: ["memory"] },
            prompt: "Search project memory.",
        });
        out.search = cut(call.resultText, 900);
        out.search_has_memory_text = call.resultText.includes("the tide gauge is read at seven");
    } catch (error) {
        out.search_error = cut(error, 1500);
    }
    try {
        const second = await harness.createSession();
        const call = await runScriptedToolCall(h as never, second, {
            tool: "eidnara_search",
            input: { query: "tide gauge", sources: ["memory"] },
            prompt: "Search project memory in a second session.",
        });
        out.search2 = cut(call.resultText, 900);
        out.search2_has_memory_text = call.resultText.includes("the tide gauge is read at seven");
    } catch (error) {
        out.search2_error = cut(error, 1500);
    }
    try {
        const passes = harness.readRustPasses();
        out.passes = { count: passes.length, served_from_transform: passes.filter((p) => p.servedFrom === "transform").length };
    } catch (error) {
        out.passes_error = cut(error, 600);
    }
    const logPath = (h as unknown as { logPath?: string }).logPath;
    if (typeof logPath === "string" && existsSync(logPath)) {
        const lines = readFileSync(logPath, "utf8").split("\n");
        out.log_lines = lines.length;
        out.log_marked = lines
            .filter((line) => /another build|incompatible|wire word|refus|unavailable|mismatch|not this build/i.test(line))
            .slice(0, 12)
            .map((line) => line.slice(0, 500));
    }
} catch (error) {
    out.create_error = cut(error, 2500);
} finally {
    await h?.dispose().catch((error: unknown) => {
        out.dispose_error = cut(error, 400);
    });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
