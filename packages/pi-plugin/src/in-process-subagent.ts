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

/**
 * Hands the block on to a subagent that runs as a `pi` of its own, which inherits the variable: where the daemon gives
 * that session no pass, as past its sixteen connections, it starts with this block and not without the project's memory.
 */
export const EIDNARA_PI_PARENT_MEMORY_ENV = "EIDNARA_PI_PARENT_MEMORY";
/** Linux refuses the start of every process whose environment holds a string of 128 KiB, so a longer block is not handed on. */
const MAX_HANDED_BYTES = 64 * 1024;

type Environment = Record<string, string | undefined>;

/** Keeps what the first of `messages`, the m0 of an applied pass for `projectDir`, holds as the project's memory. */
export function rememberServedMemoryBlock(
    projectDir: string,
    messages: readonly Record<string, unknown>[],
    env: Environment = process.env,
): void {
    const content = messages[0]?.content;
    const part: unknown = Array.isArray(content) ? content[0] : undefined;
    const text =
        typeof content === "string" ? content : (part as { text?: unknown } | undefined)?.text;
    const served = {
        projectDir,
        block: typeof text === "string" ? memoryBlockOf(text) : undefined,
    };
    holder[SERVED_MEMORY_BLOCK] = served;
    const handed = served.block === undefined ? undefined : JSON.stringify(served);
    if (handed !== undefined && Buffer.byteLength(handed) <= MAX_HANDED_BYTES)
        env[EIDNARA_PI_PARENT_MEMORY_ENV] = handed;
    else delete env[EIDNARA_PI_PARENT_MEMORY_ENV];
}

const handedOn = new Map<string, Record<string, unknown> | undefined>();

/**
 * The first message of a session that the daemon gave no pass: the block that the Pi which started this process handed
 * on, for the project of `cwd`, chosen once for `sessionId`. `undefined` where none was handed on for that project.
 */
export function handedMemoryBlockMessage(
    sessionId: string,
    cwd: string,
    env: Environment = process.env,
): Record<string, unknown> | undefined {
    if (!handedOn.has(sessionId)) {
        let served: Partial<ServedMemoryBlock> | null = null;
        try {
            served = JSON.parse(env[EIDNARA_PI_PARENT_MEMORY_ENV] ?? "null");
        } catch {
            served = null;
        }
        const block =
            typeof served?.block === "string" &&
            served.projectDir === resolveProjectRootDirectory(cwd)
                ? served.block
                : undefined;
        handedOn.set(sessionId, block === undefined ? undefined : blockMessage(block));
    }
    return handedOn.get(sessionId);
}

function blockMessage(block: string): Record<string, unknown> {
    return { role: "user", content: [{ type: "text", text: block }], timestamp: Date.now() };
}

export function forgetServedMemoryBlock(env: Environment = process.env): void {
    holder[SERVED_MEMORY_BLOCK] = undefined;
    delete env[EIDNARA_PI_PARENT_MEMORY_ENV];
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
            chosen.set(sessionId, block === undefined ? undefined : blockMessage(block));
        }
        const first = chosen.get(sessionId);
        if (!first) return undefined;
        return { messages: [first, ...event.messages] as typeof event.messages };
    });
}
