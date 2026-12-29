import { describe, expect, it } from "bun:test";
import { fakeKernelResolver } from "../__tests__/test-utils";
import { createEidnaraSearchTool } from "./eidnara-search";

const text = (value: string) => [{ type: "text", text: value }];

/** Two messages that Pi no longer sends, the row that took them out, and one that it keeps. */
const BRANCH = [
    {
        type: "message",
        id: "m1",
        message: {
            role: "user",
            content: text("The gateway rate limit is 7340 requests per minute."),
        },
    },
    { type: "message", id: "m2", message: { role: "assistant", content: text("Noted.") } },
    { type: "compaction", id: "r1", firstKeptEntryId: "m3" },
    { type: "message", id: "m3", message: { role: "user", content: text("Now the dashboards.") } },
];

/** The daemon's answer where no stored summary holds the question. */
const NO_SUMMARY = { content: text("[]") };
const NOT_FOUND = 'No results found for "gateway rate limit" in the summaries of this session.';

function search(summaryEnds?: () => Promise<string[]>) {
    const tool = createEidnaraSearchTool(
        {
            kernelClient: fakeKernelResolver().kernelClient,
            resolveProjectPath: () => "git:test",
            summaries: async () => NO_SUMMARY,
        },
        summaryEnds,
    );
    const ctx = {
        cwd: process.cwd(),
        sessionManager: { getSessionId: () => "ses", getBranch: () => BRANCH },
    };
    return async (args: Record<string, unknown>): Promise<string> => {
        const result = await tool.execute(
            "call",
            args as never,
            undefined,
            undefined,
            ctx as never,
        );
        return result.content[0]?.type === "text" ? result.content[0].text : "";
    };
}

describe("eidnara_search over the session's own file", () => {
    const question = { query: "gateway rate limit", sources: ["session"] };

    it("gives the words of a message that Pi no longer sends where the daemon holds no summary", async () => {
        // As behind a reset and in a fork. The search of the tip answers the first line alone.
        const answer = await search(async () => [])(question);
        expect(answer).toStartWith(`${NOT_FOUND}\n\nFrom this session's own file`);
        expect(answer).toContain(
            "[the user, entry m1] The gateway rate limit is 7340 requests per minute.",
        );
    });

    it("leaves the file out where a stored summary stands for the message", async () => {
        // The summaries end on m2, so they stand for m1 and m2, and they are what answers. A tool that looked through
        // every unsent message would say the same words a second time in each answer of an ordinary session.
        expect(await search(async () => ["m2"])(question)).toBe(NOT_FOUND);
    });

    it("looks through the file where the daemon does not say what its summaries end on", async () => {
        // A hit that a summary gives as well costs less than a turn that nothing finds. A tool that left the file out
        // where the daemon gave no answer would pass the other cases and find nothing here.
        const refusing = async (): Promise<string[]> => {
            throw new Error("the daemon is gone");
        };
        expect(await search(refusing)(question)).toContain("7340 requests per minute");
        expect(await search()(question)).toContain("7340 requests per minute");
    });

    it("reads no file where the session is not asked", async () => {
        const answer = await search(async () => [])({
            query: "gateway rate limit",
            sources: ["memory"],
        });
        // The search ran and answered for the memory, so the file was left out by the source and by no failure.
        expect(answer).toContain('No results found for "gateway rate limit" in the memories');
        expect(answer).not.toContain("From this session's own file");
    });
});
