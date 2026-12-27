import { afterEach, describe, expect, it } from "bun:test";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { createCountingPi } from "./__tests__/test-utils";
import {
    forgetServedMemoryBlock,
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

afterEach(forgetServedMemoryBlock);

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
