import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { checkoutTree, OWN_PROJECT_SENTENCE } from "../testing/checkout-tree";
import { doctorProjectLines, searchProjectLines, statusProjectLines } from "./memory-project";

const unmarkable = (root: string) =>
    `An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${root} to list and change its memories.`;

describe("the project that a surface names", () => {
    let tree: ReturnType<typeof checkoutTree>;
    beforeEach(() => {
        tree = checkoutTree();
    });
    afterEach(() => tree.remove());

    it("a root whose .git entry is a file is called a project of its own", () => {
        for (const lines of [statusProjectLines, doctorProjectLines]) {
            expect(lines(tree.linked).at(-1)).toBe(OWN_PROJECT_SENTENCE);
            for (const root of [tree.first, tree.plain, tree.below, tree.belowLinked]) {
                expect(lines(root).join("\n")).not.toContain("a project of its own");
            }
        }
        // One root, so the search says nothing ahead of its answer.
        expect(searchProjectLines(tree.linked)).toEqual([]);
    });

    it("one root is named once, and by its physical path", () => {
        const link = join(tree.base, "link");
        symlinkSync(tree.first, link);
        for (const [directory, root] of [
            [tree.first, tree.first],
            [link, tree.first],
            [tree.plain, tree.plain],
        ] as const) {
            expect(statusProjectLines(directory)).toEqual(["### Memory Project", `- ${root}`]);
            expect(searchProjectLines(directory)).toEqual([]);
            expect(doctorProjectLines(directory)).toEqual([
                `Project: ${root}. Memory is kept under this path; another worktree or clone has its own.`,
            ]);
        }
    });

    it("below the root of a checkout each of the two roots stands beside what goes by it", () => {
        const { below, first } = tree;
        expect(statusProjectLines(below)).toEqual([
            "### Memory Project",
            `- Block, capture and list: ${below}`,
            `- Memory search, memory tool and the count: ${first}`,
            unmarkable(first),
        ]);
        expect(searchProjectLines(below)).toEqual([
            `Memory search and the memory tool go by the memories of ${first}; this session's block, capture and list go by ${below}.`,
            unmarkable(first),
        ]);
        expect(doctorProjectLines(below)).toEqual([
            `Project: ${below}. Memory is kept under this path; another worktree or clone has its own.`,
            `A session's memory search, memory tool and count go by ${first}.`,
        ]);
    });

    it("a path cannot draw on the terminal", () => {
        const root = join(tree.base, "a\u001b[2Jb");
        const below = join(root, "sub");
        mkdirSync(join(root, ".git"), { recursive: true });
        mkdirSync(below);
        for (const lines of [statusProjectLines, searchProjectLines, doctorProjectLines]) {
            const text = lines(below).join("\n");
            expect(text).toContain("a\\u001b[2Jb");
            expect(text).not.toContain("\u001b");
        }
    });
});
