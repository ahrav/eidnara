import { afterEach, beforeEach, describe, expect, it, setSystemTime } from "bun:test";
import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { readGitEntry } from "../features/context/project-identity";
import {
    checkoutTree,
    OWN_PROJECT_SENTENCE,
    ownFolderSentence,
    sharedFolderSentence,
    youngCheckoutSentence,
} from "../testing/checkout-tree";
import {
    doctorProjectLines,
    folderNotice,
    memoryRoots,
    ownProjectLines,
    searchProjectLead,
    sharedFolderNotice,
    shownRootEnd,
    statusProjectLines,
    youngCheckoutNotice,
} from "./memory-project";

const unmarkable = (root: string) =>
    `An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${root} to list and change its memories.`;

describe("a checkout made at a path that holds memory", () => {
    const NOW = Date.UTC(2026, 11, 27, 12);
    const HOUR = 3_600_000;
    const WINDOW = 7 * 24 * HOUR;

    it("a_young_checkout_with_memory_says_when_it_was_made", () => {
        expect(youngCheckoutNotice(NOW, NOW, 1)).toBe(youngCheckoutSentence("today"));
        expect(youngCheckoutNotice(NOW - HOUR, NOW, 2)).toBe(youngCheckoutSentence("today"));
        expect(youngCheckoutNotice(NOW - 48 * HOUR, NOW, 1)).toBe(youngCheckoutSentence("2d ago"));
        expect(youngCheckoutNotice(NOW - WINDOW + 1, NOW, 1)).toBe(youngCheckoutSentence("6d ago"));
    });

    it("an_empty_project_says_nothing_of_its_path", () => {
        expect(youngCheckoutNotice(NOW - HOUR, NOW, 0)).toBeUndefined();
    });

    it("a_checkout_older_than_the_window_says_nothing", () => {
        expect(youngCheckoutNotice(NOW - WINDOW, NOW, 2)).toBeUndefined();
        expect(youngCheckoutNotice(NOW - WINDOW - 1, NOW, 2)).toBeUndefined();
    });

    it("an_unknown_creation_time_says_nothing", () => {
        const tree = checkoutTree();
        try {
            const outside = readGitEntry(tree.plain)?.createdAtMs;
            expect(outside).toBeUndefined();
            expect(youngCheckoutNotice(outside, NOW, 2)).toBeUndefined();
        } finally {
            tree.remove();
        }
    });

    it("a creation time ahead of the present says nothing", () => {
        expect(youngCheckoutNotice(NOW + 1, NOW, 2)).toBeUndefined();
    });
    it("the lines of a root give the age at the present, and none of it without a count", () => {
        const tree = checkoutTree();
        try {
            setSystemTime(Date.now() + 48 * HOUR);
            expect(ownProjectLines(tree.first, 1)).toEqual([youngCheckoutSentence("2d ago")]);
            expect(ownProjectLines(tree.first)).toEqual([]);
        } finally {
            setSystemTime();
            tree.remove();
        }
    });
});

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
        expect(searchProjectLead(tree.linked, tree.linked)).toBe("");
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
            expect(searchProjectLead(directory, root)).toBe("");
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
            ownFolderSentence(first),
            unmarkable(first),
        ]);
        expect(searchProjectLead(below, first)).toBe(
            `Memory search and the memory tool go by the memories of ${first}; this session's block, capture and list go by ${below}.\n${unmarkable(first)}\n\n`,
        );
        expect(doctorProjectLines(below)).toEqual([
            `Project: ${first}. Memory is kept under this path; another worktree or clone has its own.`,
            `Where Eidnara already holds a memory or a message under ${below}, OpenCode's block, capture and list go by that there.`,
        ]);
    });

    it("a folder's sentence goes by the root that the session has, also when the folder has become a checkout since", () => {
        const { below, first } = tree;
        const shared = sharedFolderSentence(first);
        expect(statusProjectLines(first, first, below)).toEqual([
            "### Memory Project",
            `- ${first}`,
            shared,
        ]);
        expect(folderNotice(below, first)).toBe(shared);
        expect(folderNotice(below, below)).toBe(ownFolderSentence(first));
        for (const root of [first, tree.linked, tree.plain])
            expect(folderNotice(root, root)).toBeUndefined();
        // A folder goes by itself also where the file at the root gives no object, and then it need not keep anything.
        mkdirSync(join(first, ".eidnara"));
        writeFileSync(join(first, ".eidnara", "eidnara.jsonc"), "{");
        expect(folderNotice(below, below)).toBe(
            `This folder lies in the checkout ${first}. The settings file at that root gives no JSON object, so memory is off here. Put the file right, and start OpenCode anew.`,
        );
        expect(folderNotice(below, first)).toBe(shared);
        rmSync(join(first, ".eidnara"), { recursive: true });
        mkdirSync(join(below, ".git"));
        expect(folderNotice(below, below)).toBeUndefined();
        expect(folderNotice(below, first)).toBe(shared);
        // Pi has the checkout's memory in every folder, and never says otherwise.
        expect(sharedFolderNotice(tree.belowLinked, tree.belowLinked)).toBeUndefined();
    });

    it("a path cannot draw on the terminal", () => {
        const root = join(tree.base, "a\u001b[2Jb");
        const below = join(root, "sub");
        mkdirSync(join(root, ".git"), { recursive: true });
        mkdirSync(below);
        const shown = `${tree.base}/a\\u001b[2Jb`;
        const texts = [
            statusProjectLines(below).join("\n"),
            searchProjectLead(below, root),
            doctorProjectLines(below).join("\n"),
        ];
        for (const text of texts) {
            expect(text).toContain(shown);
            expect(text).not.toContain("\u001b");
        }
        expect(statusProjectLines(root)).toEqual(["### Memory Project", `- ${shown}`]);
    });

    it("names the root that was read, also when the session's directory has become a checkout since", () => {
        mkdirSync(join(tree.below, ".git"));
        expect(memoryRoots(tree.below)).toEqual({ session: tree.below });
        expect(memoryRoots(tree.below, tree.first)).toEqual({
            session: tree.below,
            checkout: tree.first,
        });
        expect(searchProjectLead(tree.below, tree.first)).toContain(
            `the memories of ${tree.first};`,
        );
    });

    it("the end of a root fits its columns, by the letters' width", () => {
        const plain = (text: string) => text.length;
        const wide = (text: string) => text.length + [...text].filter((c) => c > "\u2fff").length;
        expect(shownRootEnd("/srv/repo", 9, plain)).toBe("/srv/repo");
        expect(shownRootEnd("/srv/repo", 8, plain)).toBe("…rv/repo");
        expect(shownRootEnd("/srv/長い名前", 13, wide)).toBe("/srv/長い名前");
        expect(shownRootEnd("/srv/長い名前", 6, wide)).toBe("…名前");
    });
});
