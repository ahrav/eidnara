import type { MockProvider, MockUsage } from "./mock-provider/server";
import type { HarnessHost, RustTestHarness } from "./rust-harness";

/** Cache-read-heavy usage keeps a scripted tool turn below every execute threshold the scenarios configure. */
export const DEFAULT_SCRIPTED_TOOL_USAGE: MockUsage = {
    input_tokens: 2_000,
    output_tokens: 20,
    cache_creation_input_tokens: 0,
    cache_read_input_tokens: 2_000,
};

export interface ScriptedToolCallOptions {
    /** `tool` must exactly match the published tool name, such as "eidnara_memory". */
    tool: string;
    input: Record<string, unknown>;
    prompt: string;
    /** `usage` applies to the `tool_use` response and the follow-up default response. */
    usage?: MockUsage;
    followUpText?: string;
}

export interface ScriptedToolCall {
    /** `publishedToolName` is the tool name published on the provider wire. */
    publishedToolName: string;
    /** `resultText` contains the provider-visible `tool_result` text. */
    resultText: string;
    /** The final assistant message of the scripted prompt, or null when the response carried no readable id. Its `parentID` in the session ledger names the user message every fixture-served row of this turn descends from. */
    assistantMessageId: string | null;
}

interface WireContentBlock {
    type?: string;
    text?: string;
    tool_use_id?: string;
    content?: unknown;
}

export function publishedToolName(body: Record<string, unknown>, tool: string): string | null {
    const tools = body.tools;
    if (!Array.isArray(tools)) return null;
    for (const entry of tools) {
        if (!entry || typeof entry !== "object") continue;
        const name = (entry as { name?: unknown }).name;
        if (name === tool) return name;
    }
    return null;
}

function toolResultTextOf(block: WireContentBlock): string {
    const content = block.content;
    if (typeof content === "string") return content;
    if (Array.isArray(content)) {
        return content
            .map((inner) =>
                inner && typeof inner === "object" ? ((inner as WireContentBlock).text ?? "") : "",
            )
            .join("\n");
    }
    return "";
}

/** Scans every captured request for the `tool_result` block answering `callId`. */
export function findToolResultText(harness: { mock: MockProvider }, callId: string): string | null {
    for (const request of harness.mock.requests()) {
        const messages = request.body.messages;
        if (!Array.isArray(messages)) continue;
        for (const message of messages) {
            const content = (message as { content?: unknown }).content;
            if (!Array.isArray(content)) continue;
            for (const block of content as WireContentBlock[]) {
                if (block?.type === "tool_result" && block.tool_use_id === callId) {
                    return toolResultTextOf(block);
                }
            }
        }
    }
    return null;
}

let scriptedCallCounter = 0;

/**
 * `runScriptedToolCall` drives one real tool loop and captures its provider-visible tool result.
 * Missing publication or result is an infrastructure failure, not a behavioral verdict.
 *
 * `harness.resetMock()` clears captured request history after retaining the tagged session's
 * captures.
 * The reset also clears the queue, default response, and matchers.
 * A turn driven before the reset leaves no captured request in the mock.
 * Callers must reinstall matchers and the default response after the reset.
 * The `published === null` diagnostic names only tools published in the current turn.
 * Callers must observe each turn before scripting the next turn.
 */
export async function runScriptedToolCall(
    harness: RustTestHarness<HarnessHost>,
    sessionId: string,
    options: ScriptedToolCallOptions,
): Promise<ScriptedToolCall> {
    const usage = options.usage ?? DEFAULT_SCRIPTED_TOOL_USAGE;
    const callId = `toolu_scripted_${++scriptedCallCounter}`;
    let published: string | null = null;
    harness.resetMock();
    harness.mock.addMatcher((body) => {
        if (published !== null) return null;
        const name = publishedToolName(body, options.tool);
        if (!name) return null;
        published = name;
        return {
            content: [{ type: "tool_use", id: callId, name, input: options.input }],
            stop_reason: "tool_use" as const,
            usage,
        };
    });
    harness.mock.setDefault({
        text: options.followUpText ?? "scripted tool follow-up",
        usage,
    });
    const response = await harness.sendPrompt(sessionId, options.prompt);
    const assistantMessageId = (response as { data?: { info?: { id?: unknown } } } | null)?.data
        ?.info?.id;
    if (published === null) {
        const visible = [
            ...new Set(
                harness.mock
                    .requests()
                    .flatMap((request) => request.body.tools ?? [])
                    .map((tool) =>
                        tool &&
                        typeof tool === "object" &&
                        typeof (tool as { name?: unknown }).name === "string"
                            ? (tool as { name: string }).name
                            : null,
                    )
                    .filter((name): name is string => name !== null),
            ),
        ];
        throw new Error(
            `scripted tool infrastructure error: tool ${options.tool} was never published on the provider wire (visible: ${visible.join(", ") || "none"})`,
        );
    }
    const resultText = findToolResultText(harness, callId);
    if (resultText === null) {
        throw new Error(
            `scripted tool infrastructure error: no provider-visible tool_result for scripted ${options.tool} call`,
        );
    }
    return {
        publishedToolName: published,
        resultText,
        assistantMessageId:
            typeof assistantMessageId === "string" && assistantMessageId !== ""
                ? assistantMessageId
                : null,
    };
}

let piScriptedCallCounter = 0;

/** Drives one Pi turn in which the mock provider calls `tool` once with `input`, and returns the provider-visible `tool_result` text. */
export async function runScriptedPiToolCall(
    pi: { mock: MockProvider; sendPrompt(text: string): Promise<unknown> },
    tool: string,
    input: Record<string, unknown>,
): Promise<string> {
    const callId = `toolu_scripted_pi_${++piScriptedCallCounter}`;
    let published = false;
    pi.mock.reset();
    pi.mock.addMatcher((body) => {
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
    pi.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    await pi.sendPrompt(`Run ${tool}.`);
    if (!published) throw new Error(`Pi never published ${tool}`);
    const result = findToolResultText(pi, callId);
    if (result === null) throw new Error(`Pi returned no tool_result for ${tool}`);
    return result;
}
