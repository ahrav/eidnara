import { describe, expect, it } from "bun:test";
import { lacksHistory, memoryEntries, summariesSince, withoutMemoryBlock } from "./history-blocks";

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
});

// Rejects a reader of ids of one form alone, which misses a statement and a row under a caller's own id; one that
// leaves an id as the daemon escaped it, whose digest no list holds; and one that takes a line of the history for a
// row, by which a memory of another block would cut this one.
describe("the entries of a memory block", () => {
    // The first 16 bytes of the SHA-256 of each id, by `printf '%s' <id> | sha256sum`.
    const [MEM_0, MEM_1, STM_9, OWN] = [
        "425e47682203a530ab29cfd6de9854cf",
        "22132404d6ef307bd60429c0ba7289c5",
        "d61cc0c2b826d2ffb3e2173785cd20fc",
        "a6ac3c55a2c890a6a212f64a0417ee5f",
    ];
    it("are those of the ids that its rows open with, and of no line ahead of it", () => {
        const rows = [
            "mem_1: Deploy from main.",
            "stm_9: User stated: sign: each tag",
            "a&amp;b&lt;c&gt;: A row under an id of a caller's own.",
        ];
        const memory = `<project-memory>\n<PROJECT_RULES>\n${rows.join("\n")}\n</PROJECT_RULES>\n</project-memory>`;
        const entries = memoryEntries(`${m0("mem_0: a line of a summary")}\n\n${memory}`);
        expect([MEM_1, STM_9, OWN, MEM_0].map((entry) => entries.has(entry))).toEqual([
            true,
            true,
            true,
            false,
        ]);
        expect(memoryEntries(memory).has(MEM_1)).toBe(true);
    });
});
