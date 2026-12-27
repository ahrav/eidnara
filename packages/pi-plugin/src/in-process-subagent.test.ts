import { afterEach, describe, expect, it } from "bun:test";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { createCountingPi } from "./__tests__/test-utils";
import {
    EIDNARA_PI_PARENT_MEMORY_ENV,
    forgetServedMemoryBlock,
    handedMemoryBlockMessage,
    rememberServedMemoryBlock,
    serveParentsMemoryBlock,
} from "./in-process-subagent";

const BLOCK =
    "<project-memory>\n<PROJECT_RULES>\nmem_1: User stated: Never edit an applied migration.\n</PROJECT_RULES>\n</project-memory>";
const NEWER =
    "<project-memory>\n<PROJECT_RULES>\nmem_2: User stated: Name scratch tables florbit.\n</PROJECT_RULES>\n</project-memory>";
const m0 = (block: string) => [
    {
        role: "user",
        content: [{ type: "text", text: `<session-history></session-history>\n\n${block}` }],
    },
];
const HERE = resolveProjectRootDirectory(process.cwd());
const BRIEF = { role: "user", content: [{ type: "text", text: "Change the schema." }] };

/** What the handler of a session inside the process makes of a request with the brief alone. */
function served(handler: unknown, sessionId: string, cwd = process.cwd()): string[] {
    const context = { cwd, sessionManager: { getSessionId: () => sessionId } };
    const result = (
        handler as (event: unknown, ctx: unknown) => { messages: unknown[] } | undefined
    )({ messages: [BRIEF] }, context);
    return (result?.messages ?? [BRIEF]).map(
        (message) => (message as typeof BRIEF).content[0]?.text ?? "",
    );
}

afterEach(() => forgetServedMemoryBlock());

describe("a subagent that runs as a session inside the process", () => {
    // Rejected: a handler that serves the newest block at each request, which changes the start
    // of a subagent's requests while it works, and one that serves another project's block.
    it("starts with the block the process was last served, and keeps the one of its first request", () => {
        const child = createCountingPi();
        serveParentsMemoryBlock(child.pi);
        expect(child.events).toEqual(["context"]);
        const handler = child.handlers.get("context");

        rememberServedMemoryBlock(HERE, m0(BLOCK));
        expect(served(handler, "first")).toEqual([BLOCK, "Change the schema."]);
        rememberServedMemoryBlock(HERE, m0(NEWER));
        expect(served(handler, "first")).toEqual([BLOCK, "Change the schema."]);
        expect(served(handler, "second")).toEqual([NEWER, "Change the schema."]);
    });

    it("gets none where the process served none, or served one for another project", () => {
        const child = createCountingPi();
        serveParentsMemoryBlock(child.pi);
        const handler = child.handlers.get("context");

        expect(served(handler, "before any pass")).toEqual(["Change the schema."]);
        rememberServedMemoryBlock(
            HERE,
            m0("").map((message) => ({ ...message })),
        );
        expect(served(handler, "no memory")).toEqual(["Change the schema."]);
        rememberServedMemoryBlock("/another/project", m0(BLOCK));
        expect(served(handler, "elsewhere")).toEqual(["Change the schema."]);
    });
});

describe("a subagent that runs as a Pi of its own and gets no pass of the daemon", () => {
    const text = (message: Record<string, unknown> | undefined) =>
        (message?.content as { text: string }[] | undefined)?.[0]?.text;

    // Rejected: a block of another project, and a variable so long that no process could start.
    it("starts with the block that the Pi which started it handed on, for the same project", () => {
        const parent: Record<string, string | undefined> = {};
        rememberServedMemoryBlock(HERE, m0(BLOCK), parent);
        const child = { ...parent };
        expect(text(handedMemoryBlockMessage("child", process.cwd(), child))).toBe(BLOCK);
        // Chosen once: what the variable holds later does not move the session's first message.
        child[EIDNARA_PI_PARENT_MEMORY_ENV] = undefined;
        expect(text(handedMemoryBlockMessage("child", process.cwd(), child))).toBe(BLOCK);
        expect(
            handedMemoryBlockMessage("elsewhere", "/another/project", { ...parent }),
        ).toBeUndefined();
        expect(handedMemoryBlockMessage("unmarked", process.cwd(), {})).toBeUndefined();
    });

    it("is handed nothing where the process serves no block, or one too long for a variable", () => {
        const parent: Record<string, string | undefined> = {};
        rememberServedMemoryBlock(HERE, m0(BLOCK), parent);
        rememberServedMemoryBlock(HERE, m0(""), parent);
        expect(EIDNARA_PI_PARENT_MEMORY_ENV in parent).toBe(false);
        const long = `<project-memory>\n${"x".repeat(70_000)}\n</project-memory>`;
        rememberServedMemoryBlock(HERE, m0(long), parent);
        expect(EIDNARA_PI_PARENT_MEMORY_ENV in parent).toBe(false);
    });
});
