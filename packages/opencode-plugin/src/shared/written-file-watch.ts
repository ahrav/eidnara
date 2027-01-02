import { addBoundedSession } from "../hooks/context/live-session-state";
import { isRecord } from "./record-type-guard";

/** What a person is told once for a session, where its agent can have written what Eidnara leaves out into a file. */
export const WRITTEN_FILE_NOTICE =
    "This session holds the result of a tool that you list in retention.transient_tools, and its agent has now used a tool that can write files. Eidnara keeps the result out of what it stores itself. It cannot keep it out of a file: check what the agent writes before you keep or commit it.";

/** The harnesses' own tools that write a file, and those that run a command or a script, which can. */
const WRITES = new Set(["apply_patch", "bash", "codemode", "edit", "multiedit", "patch", "write"]);

/** A tool whose result the session holds. A command that the person ran is none of the agent's. */
type Ran = { tool: string; isAgents: boolean };

/** The results in `messages`, OpenCode's or Pi's, in their order. */
function* resultsOf(messages: readonly unknown[]): Generator<Ran> {
    for (const message of messages) {
        if (!isRecord(message)) continue;
        if (message.role === "toolResult" && typeof message.toolName === "string")
            yield { tool: message.toolName, isAgents: true };
        if (message.role === "bashExecution") yield { tool: "bash", isAgents: false };
        if (!Array.isArray(message.parts)) continue;
        for (const part of message.parts) {
            if (!isRecord(part) || part.type !== "tool" || typeof part.tool !== "string") continue;
            const status = isRecord(part.state) ? part.state.status : undefined;
            if (status === "completed" || status === "error")
                yield { tool: part.tool, isAgents: true };
        }
    }
}

/**
 * Says of a session's messages whether its agent has used a tool of {@link WRITES} behind the first result of a tool that
 * `retention` lists, under the scope of the session. A session that held such a result once goes on, also where a summary has
 * taken it, and a subagent's goes by its `parent`'s too. It is the daemon that leaves the results out, by its own look.
 */
export function createWrittenFileWatch(
    retention: { transient_tools?: string[]; transient_scope?: string } | undefined,
): (sessionId: string, messages: readonly unknown[], parent?: string) => boolean {
    const names = retention?.transient_tools ?? [];
    const isListed = (tool: string) =>
        names.some((name) =>
            name.endsWith("*") ? tool.startsWith(name.slice(0, -1)) : tool === name,
        );
    const waiting = new Set<string>();
    if (retention?.transient_scope !== "session" || names.length === 0) return () => false;
    return (sessionId, messages, parent) => {
        let waits = waiting.has(sessionId) || (parent !== undefined && waiting.has(parent));
        let hasWritten = false;
        for (const { tool, isAgents } of resultsOf(messages)) {
            hasWritten ||= waits && isAgents && WRITES.has(tool);
            waits ||= isListed(tool);
        }
        if (waits) addBoundedSession(waiting, sessionId);
        return hasWritten;
    };
}
