import type { PiTestHarness } from "./pi-harness";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
    publishedToolName,
} from "./scripted-tool-call";

let scriptedCallCounter = 0;

/**
 * Drives one Pi turn in which the mock provider calls `tool` once with `input`, and returns the provider-visible
 * `tool_result` text. The call resets the mock's script and its captured requests first, so a caller reads what an
 * earlier turn left before it starts the next, and runs the turns of one harness one after the other. It throws
 * where Pi exits during the turn, never publishes the tool, or returns no result for the call.
 */
export async function runScriptedPiToolCall(
    pi: PiTestHarness,
    tool: string,
    input: Record<string, unknown>,
): Promise<string> {
    const callId = `toolu_scripted_pi_${++scriptedCallCounter}`;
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
    const turn = await pi.sendPrompt(`Run ${tool}.`);
    if (turn.exitCode !== null || turn.signalCode !== null) {
        throw new Error(
            `Pi exited during ${tool} (${turn.exitCode ?? turn.signalCode}); standard error: ${turn.stderr}`,
        );
    }
    if (!published) throw new Error(`Pi never published ${tool}`);
    const result = findToolResultText(pi, callId);
    if (result === null) throw new Error(`Pi returned no tool_result for ${tool}`);
    return result;
}
