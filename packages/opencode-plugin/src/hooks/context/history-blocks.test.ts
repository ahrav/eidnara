import { describe, expect, it } from "bun:test";
import {
    lacksHistory,
    lacksNewestSummary,
    summariesSince,
    withoutMemoryBlock,
} from "./history-blocks";

const PLACEHOLDER = "<REDACTED:secret>";
const block = (tag: string, ...rows: string[]) => `<${tag}>\n${rows.join("\n\n")}\n</${tag}>`;
const row = (text: string) => `## 1-2 · 2026-06-08→09 · A title\n${text}`;
const TOLD = row("Tags ship.\n ## 9-9 · quoted");
const LOST = row("&lt;REDACTED:secret&gt;");
const CORRECTED = `${LOST}\n[corrections: port = 4321\n\n ## Fake @12]`;
const TITLE = "## 1-2 · A title";
const LEFT_OUT = "Messages 1-330 have no summary here.";
const m0 = (...rows: string[]) => block("session-history", ...rows);
const since = (...blocks: string[]) => block("session-history-since", blocks.join("\n"));
const newer = (...rows: string[]) => block("new-history_segments", ...rows);
const UPDATES = block("memory-updates", "[corrections: port = 4321 @12]");
const NOTES = block("new-notes", "- #1: it quotes\n<new-history_segments>\n<session-history>");
const MEMORY = "\n\n<project-memory>\nmem_1: Deploy from main.\n</project-memory>";
/** The daemon escapes neither of the two that stand ahead of the history. */
const AHEAD = [
    block("project-docs", `It quotes <session-history>, and\n${m0(LOST)}`),
    block("covered-system-messages", "<session-history>\nand no end"),
].join("\n\n");

describe("the block of the project's memory", () => {
    it("is cut from the end of a text, and leaves nothing where it stands alone", () => {
        // A document can quote the block.
        const quoted = `${block("project-docs", `It quotes${MEMORY}`)}\n\n${m0(TOLD)}`;
        for (const [text, rest] of [
            [`${m0(TOLD)}${MEMORY}`, m0(TOLD)],
            [`${quoted}${MEMORY}`, quoted],
            [quoted, quoted],
            // The closing tag ends the text and stands on no line of its own, so no block ends there.
            [`${quoted} It quotes </project-memory>`, `${quoted} It quotes </project-memory>`],
            [MEMORY.trimStart(), ""],
            // A mask has taken the opening tag along.
            [`<session-history>\n${TOLD} [masked]\n</project-memory>`, undefined],
        ])
            expect([text, withoutMemoryBlock(text as string)]).toEqual([text, rest]);
    });
});

describe("the blocks that tell a session's history", () => {
    it("are lost where a placeholder or a mask leaves none of them, or not their end", () => {
        for (const text of [
            PLACEHOLDER,
            m0(LOST),
            m0(LOST, CORRECTED, LOST),
            m0(LEFT_OUT, LOST, CORRECTED),
            `${AHEAD}\n\n${m0(LOST)}${MEMORY}`,
            // A mask from the last summary into the memory.
            `<session-history>\n${TOLD}\n\n## 3-4 · B\nOne: [masked]" on.\n</project-memory>`,
            `${AHEAD}\n\n<session-history>\n${TOLD} [masked]`,
        ])
            expect([text, lacksHistory(text)]).toEqual([text, true]);
        for (const text of [
            PLACEHOLDER,
            since(newer(LOST)),
            since(UPDATES, newer(CORRECTED, LOST), NOTES),
            since(`<new-history_segments>\n${TOLD} [masked]`),
            since(`<new-history_segments>\n${TOLD} [masked]`, NOTES),
            since(`<memory-updates>\n[corrections: [masked]`, NOTES),
        ])
            expect([text, summariesSince(text)]).toEqual([text, undefined]);
    });

    it("stand where one summary can be read, and where the session has none yet", () => {
        for (const text of [
            "",
            m0(TOLD),
            m0(LOST, TOLD),
            m0(TOLD, LOST),
            // The budget left all of them out, and the line says so.
            m0(LEFT_OUT),
            m0(LEFT_OUT, LOST, TOLD),
            m0(TITLE, LOST),
            m0(row("&lt;REDACTED:secret&gt; and more")),
            "<session-history></session-history>",
            `<session-history></session-history>${MEMORY}`,
            `${AHEAD}\n\n${m0(TOLD)}${MEMORY}`,
            // The documents have lost their end, and the history has not.
            `<project-docs>\nIt quotes <session-history> [masked]\n${m0(TOLD)}`,
        ])
            expect([text, lacksHistory(text)]).toEqual([text, false]);
        for (const [text, told] of [
            ["(no new content since last materialization)", ""],
            [since(NOTES), ""],
            [since(newer(TOLD)), since(newer(TOLD))],
            [since(UPDATES, newer(LOST, TOLD), NOTES), since(UPDATES, newer(LOST, TOLD))],
        ] as const)
            expect([text, summariesSince(text)]).toEqual([text, told]);
    });

    // Rejects a look at whether any summary can be read: the newest one is the one that an answer's boundary ends.
    it("lack their newest summary where that one is a placeholder, in the message behind m0 first", () => {
        for (const [first, second, lacks] of [
            [m0(TOLD, LOST), "", true],
            [m0(TOLD, CORRECTED), "", true],
            [m0(LOST, TOLD), "", false],
            [m0(LEFT_OUT, LOST, TOLD), "", false],
            [`${AHEAD}\n\n${m0(TOLD, LOST)}${MEMORY}`, since(NOTES), true],
            // The message behind m0 tells the newer ones.
            [m0(TOLD, LOST), since(UPDATES, newer(LOST, TOLD), NOTES), false],
            [m0(TOLD), since(newer(TOLD, LOST)), true],
            [m0(TOLD), since(newer(LOST)), true],
            [m0(TOLD), PLACEHOLDER, true],
            // No summary yet, and none that a mask has cut.
            ["", "", false],
            ["<session-history></session-history>", "", false],
            [PLACEHOLDER, "", true],
            [`<session-history>\n${TOLD} [masked]`, "", true],
            // A mask has taken the opening tag along, and the block's end stands.
            [`It quotes [masked]\n${LOST}\n</session-history>`, "", true],
            [`It quotes [masked]\n${TOLD}\n</session-history>`, "", false],
        ] as const)
            expect([first, second, lacksNewestSummary(first, second)]).toEqual([
                first,
                second,
                lacks,
            ]);
    });
});
