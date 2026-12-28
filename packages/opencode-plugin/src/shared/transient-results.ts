/**
 * Results of the tools that the user's `transient_tools` names, held in this process for the one request that
 * carries them.
 *
 * A prototype of the outside seat h177, on its own branch and landed by no ticket. The harness stores a
 * placeholder in the result's place before it writes its session, so the daemon, every later request and the
 * harness's own store see the placeholder alone. The adapter puts the text back into the request whose model has
 * not answered the result yet, behind the daemon's pass, and the answer to that request is replaced in the same
 * way when it ends. Nothing of this state is written to disk: a process that ends between the tool's return and
 * the request loses the text, and the model is told to call the tool again.
 */

/** What the harness, the daemon and every later request hold in a transient result's place. */
export function transientResultPlaceholder(tool: string, callId: string): string {
    return `[A transient result stood here: tool ${tool}, call ${callId}. It was given to one request and is kept nowhere. Call the tool again where its value is needed.]`;
}

/** What stands in place of the text of the model's answer to a request that carried a transient result. */
export const TRANSIENT_ANSWER_PLACEHOLDER =
    "[A transient answer stood here: it answered a request that carried a transient result and is kept nowhere.]";

export class TransientResults<Held> {
    /** By session, then by tool call: what the tool returned. */
    private readonly held = new Map<string, Map<string, Held>>();
    /** The sessions whose request under way carries a held result. */
    private readonly carrying = new Set<string>();

    isTransient(names: readonly string[] | undefined, tool: string): boolean {
        return names?.includes(tool) === true;
    }

    /** Keeps `value` for the request that follows the call. */
    hold(sessionId: string, callId: string, value: Held): void {
        const calls = this.held.get(sessionId) ?? new Map<string, Held>();
        this.held.set(sessionId, calls);
        calls.set(callId, value);
    }

    /** Whether the session holds anything, so a request with nothing held costs one lookup. */
    holdsAny(sessionId: string): boolean {
        return (this.held.get(sessionId)?.size ?? 0) > 0;
    }

    /**
     * What `callId` returned, for a request that carries the result unanswered; the request's answer is then a
     * transient one. `undefined` where nothing is held for the call.
     */
    carry(sessionId: string, callId: string): Held | undefined {
        const value = this.held.get(sessionId)?.get(callId);
        if (value !== undefined) this.carrying.add(sessionId);
        return value;
    }

    /** Forgets what `callId` returned: the model has answered it. */
    drop(sessionId: string, callId: string): void {
        const calls = this.held.get(sessionId);
        calls?.delete(callId);
        if (calls?.size === 0) this.held.delete(sessionId);
    }

    /** A new request begins: its answer is transient only where this request carries a held result again. */
    requestBegins(sessionId: string): void {
        this.carrying.delete(sessionId);
    }

    /** Whether the request under way carried a held result, so that its answer is not kept. */
    answersTransient(sessionId: string): boolean {
        return this.carrying.has(sessionId);
    }

    clear(sessionId: string): void {
        this.held.delete(sessionId);
        this.carrying.delete(sessionId);
    }
}

/**
 * Takes what a tool returned out of `output`, the second argument of OpenCode's `tool.execute.after`, and leaves
 * `placeholder` in it, so that OpenCode stores the placeholder. A built-in tool returns `output` as a string, with
 * `metadata` that can repeat it (a shell's `output`, a file's `preview`); an MCP tool returns `content`, whose
 * text items OpenCode joins with an empty line. Returns the text taken, or `undefined` where `output` has neither
 * shape and stays as it is.
 */
export function takeToolOutput(output: unknown, placeholder: string): string | undefined {
    if (output === null || typeof output !== "object") return undefined;
    const result = output as {
        output?: unknown;
        metadata?: unknown;
        content?: unknown;
        attachments?: unknown;
    };
    let taken: string | undefined;
    if (typeof result.output === "string") {
        taken = result.output;
        result.output = placeholder;
    } else if (Array.isArray(result.content)) {
        taken = result.content
            .filter((item) => item?.type === "text" && typeof item.text === "string")
            .map((item) => item.text as string)
            .join("\n\n");
        result.content = [{ type: "text", text: placeholder }];
    } else {
        return undefined;
    }
    if (Array.isArray(result.attachments)) result.attachments = [];
    if (result.metadata !== null && typeof result.metadata === "object") {
        const metadata = result.metadata as Record<string, unknown>;
        for (const [key, value] of Object.entries(metadata)) {
            if (typeof value === "string") metadata[key] = placeholder;
            else if (value !== null && typeof value === "object") delete metadata[key];
        }
    }
    return taken;
}

/** A message of OpenCode's as the messages transform holds it, read as far as a tool's part goes. */
interface OpenCodeMessage {
    info: { sessionID?: unknown; role?: unknown; error?: unknown };
    parts: Array<{
        type: string;
        tool?: unknown;
        callID?: unknown;
        state?: { status?: unknown; output?: unknown };
    }>;
}

/**
 * Puts each held result of OpenCode's `messages` into the request that carries it unanswered. OpenCode opens a
 * message for every step of the model, so a result is answered once a later message of the model stands behind
 * its own; a step that the provider refused is no answer. An answered result is forgotten. A part is replaced and
 * never written into: OpenCode's own object keeps the placeholder.
 */
export function carryTransientResults(
    results: TransientResults<string>,
    messages: readonly OpenCodeMessage[],
): void {
    const sessionId = messages.find((message) => typeof message.info?.sessionID === "string")?.info
        .sessionID as string | undefined;
    if (sessionId === undefined) return;
    results.requestBegins(sessionId);
    if (!results.holdsAny(sessionId)) return;
    let lastAnswer = -1;
    for (const [index, message] of messages.entries()) {
        if (message.info?.role === "assistant" && !message.info.error) lastAnswer = index;
    }
    for (const [index, message] of messages.entries()) {
        for (const [at, part] of message.parts.entries()) {
            if (part.type !== "tool" || typeof part.callID !== "string") continue;
            if (index < lastAnswer) {
                results.drop(sessionId, part.callID);
                continue;
            }
            const output = part.state?.output;
            if (part.state?.status !== "completed" || typeof output !== "string") continue;
            const held = results.carry(sessionId, part.callID);
            if (held === undefined) continue;
            const placeholder = transientResultPlaceholder(String(part.tool), part.callID);
            // The daemon's pass may have put a tag ahead of the placeholder, which stays ahead of the text.
            const text = output.includes(placeholder)
                ? output.replace(placeholder, () => held)
                : held;
            message.parts[at] = { ...part, state: { ...part.state, output: text } };
        }
    }
}
