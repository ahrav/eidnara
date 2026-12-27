/**
 * The project's memory for a subagent that an extension runs as a session inside this process.
 *
 * Such a session runs the factory again, which registers nothing of the runtime a second time, so the session would
 * start without the project's memory. It gets the `<project-memory>` block that the newest applied pass of this process
 * served, ahead of its messages: chosen once, at its first request, and only where it works in the project that block was
 * composed for. It makes no pass, holds no connection of the daemon, and nothing of it is offered to capture.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { log } from "@eidnara/opencode/shared/logger";
import { memoryBlockOf } from "./transform/pi-transform";

const SERVED_MEMORY_BLOCK = Symbol.for("eidnara.pi.served-memory-block");

interface ServedMemoryBlock {
    projectDir: string;
    block: string | undefined;
}

const holder = globalThis as Record<symbol, ServedMemoryBlock | undefined>;

/** Keeps what the first of `messages`, the m0 of an applied pass for `projectDir`, holds as the project's memory. */
export function rememberServedMemoryBlock(
    projectDir: string,
    messages: readonly Record<string, unknown>[],
): void {
    const content = messages[0]?.content;
    const part: unknown = Array.isArray(content) ? content[0] : undefined;
    const text =
        typeof content === "string" ? content : (part as { text?: unknown } | undefined)?.text;
    holder[SERVED_MEMORY_BLOCK] = {
        projectDir,
        block: typeof text === "string" ? memoryBlockOf(text) : undefined,
    };
}

export function forgetServedMemoryBlock(): void {
    holder[SERVED_MEMORY_BLOCK] = undefined;
}

let saidNone = false;

/** Registers, for a session inside a process whose runtime is active, the one handler that gives it the block. */
export function serveParentsMemoryBlock(pi: ExtensionAPI): void {
    const chosen = new Map<string, Record<string, unknown> | undefined>();
    pi.on("context", (event, ctx) => {
        const sessionId = ctx.sessionManager.getSessionId();
        if (!chosen.has(sessionId)) {
            const served = holder[SERVED_MEMORY_BLOCK];
            const block =
                served?.projectDir === resolveProjectRootDirectory(ctx.cwd)
                    ? served.block
                    : undefined;
            if (block === undefined && !saidNone) {
                saidNone = true;
                log(
                    "[eidnara][pi] a subagent inside this process starts without the project's memory: no block was served here for its project",
                );
            }
            chosen.set(
                sessionId,
                block === undefined
                    ? undefined
                    : {
                          role: "user",
                          content: [{ type: "text", text: block }],
                          timestamp: Date.now(),
                      },
            );
        }
        const first = chosen.get(sessionId);
        if (!first) return undefined;
        return { messages: [first, ...event.messages] as typeof event.messages };
    });
}
