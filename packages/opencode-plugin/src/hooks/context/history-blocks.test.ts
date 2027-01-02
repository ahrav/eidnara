import { describe, expect, it } from "bun:test";
import {
    lacksHistory,
    summariesSince,
    withoutMemoryBlock,
    withoutMemoryRows,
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
});

// Rejects a cut that takes the whole block for one row, or a row too many, which loses a rule that stands; one that
// leaves a row which rests on a memory that was taken back, the second line of a row, or the tags of an element that
// keeps no row; one that reads a row's memories from its text, where an id or a word of the history could stand for
// them; and one that sends a block of no row, or cuts a block whose rows are not those that the answer named.
describe("a memory block less the rows that were taken back", () => {
    const FILES =
        '<NAMED_FILES note="Files of this project.">\nsrc/main.rs: read 3 times\n</NAMED_FILES>';
    const PLAIN = "mem_1: Deploy from main.";
    const DATED = "stm_9 [2026-03-01T09:30Z]: User stated: sign: each tag\n  on the release branch";
    const CONTESTED =
        'stm_7 (stated 2026-03-01; contested 2026-03-02 by "mem b": "Tags are signed by hand"): User stated: a robot signs';
    const WORK =
        '<CURRENT_WORK note="Work the user left open.">\nstm_4: Port the parser.\n</CURRENT_WORK>';
    const REPLACED = 'stm_2: replaced by mem_6; the new rule: "Deploy from release"';
    const NOTE = "The lines above are a partial record: tell the user of a disagreement.";
    const rules = (...rows: string[]) => `<PROJECT_RULES>\n${rows.join("\n")}\n</PROJECT_RULES>`;
    const changed = (...rows: string[]) =>
        `<CHANGED_SINCE_STATED note="Rules that changed.">\n${rows.join("\n")}\n</CHANGED_SINCE_STATED>`;
    const memory = (...elements: string[]) =>
        `\n\n<project-memory>\n${[...elements, NOTE].join("\n")}\n</project-memory>`;
    const whole = memory(FILES, rules(PLAIN, DATED, CONTESTED), WORK, changed(REPLACED));
    // What the daemon names for each row, in the block's order. The entries stand for ids that no text shows whole.
    const [FILE, ONE, NINE, SEVEN, QUOTED, FOUR, TWO, SIX] = "01234567"
        .split("")
        .map((digit) => digit.repeat(32));
    const ROWS = [[FILE], [ONE], [NINE], [SEVEN, QUOTED], [FOUR], [TWO, SIX]];
    const less = (...taken: string[]) => withoutMemoryRows(whole, ROWS, new Set(taken));

    it("keeps each row that stands byte for byte, and takes each row that rests on a taken-back memory", () => {
        expect(less()).toBe(whole);
        expect(less("f".repeat(32))).toBe(whole);
        const both = changed(REPLACED);
        expect(less(ONE)).toBe(memory(FILES, rules(DATED, CONTESTED), WORK, both));
        expect(less(NINE)).toBe(memory(FILES, rules(PLAIN, CONTESTED), WORK, both));
        expect(less(QUOTED)).toBe(memory(FILES, rules(PLAIN, DATED), WORK, both));
        expect(less(FOUR)).toBe(memory(FILES, rules(PLAIN, DATED, CONTESTED), both));
        expect(less(SIX)).toBe(memory(FILES, rules(PLAIN, DATED, CONTESTED), WORK));
        expect(less(FILE, ONE, NINE, SEVEN, FOUR)).toBe(memory(both));
    });

    it('gives "" for a block that keeps no row, and nothing for one whose rows are not those that the answer named', () => {
        const one = memory(rules(PLAIN)).trimStart();
        expect(withoutMemoryRows(one, [[ONE]], new Set([NINE]))).toBe(one);
        expect(withoutMemoryRows(one, [[ONE]], new Set([ONE]))).toBe("");
        expect(less(FILE, ONE, NINE, QUOTED, FOUR, SIX)).toBe("");
        // A row more or a row fewer than the answer named, as behind a mask, and a row under an id that two spaces open.
        expect(withoutMemoryRows(whole, ROWS.slice(1), new Set([ONE]))).toBeUndefined();
        expect(withoutMemoryRows(whole, [...ROWS, [ONE]], new Set([ONE]))).toBeUndefined();
        const spaced = memory(rules(PLAIN, "  build: A rule under an id of a caller's own."));
        expect(withoutMemoryRows(spaced, [[ONE], [NINE]], new Set([NINE]))).toBeUndefined();
    });
});
