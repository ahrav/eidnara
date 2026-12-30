import { afterEach, beforeEach, describe, expect, it, setSystemTime } from "bun:test";
import { mkdirSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { readGitEntry } from "../features/context/project-identity";
import {
    checkoutTree,
    OWN_PROJECT_SENTENCE,
    sharedFolderSentence,
    youngCheckoutSentence,
} from "../testing/checkout-tree";
import {
    doctorProjectLines,
    ownProjectLines,
    sharedFolderNotice,
    shownRootEnd,
    statusProjectLines,
    youngCheckoutNotice,
} from "./memory-project";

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

    it("a root whose .git entry is a file is called a project of its own, also from a folder of it", () => {
        for (const lines of [statusProjectLines, doctorProjectLines]) {
            for (const directory of [tree.linked, tree.belowLinked])
                expect(lines(directory).at(-1)).toBe(OWN_PROJECT_SENTENCE);
            for (const directory of [tree.first, tree.plain, tree.below]) {
                expect(lines(directory).join("\n")).not.toContain("a project of its own");
            }
        }
    });

    it("one root is named, by its physical path, and in a folder of a checkout the status says that it shares the memory", () => {
        const [toRoot, toFolder] = ["to-root", "to-folder"].map((name) => join(tree.base, name));
        symlinkSync(tree.first, toRoot);
        symlinkSync(tree.below, toFolder);
        for (const [directory, root, isShared] of [
            [tree.first, tree.first, false],
            [toRoot, tree.first, false],
            [tree.plain, tree.plain, false],
            [tree.below, tree.first, true],
            [toFolder, tree.first, true],
        ] as const) {
            const shared = isShared ? [sharedFolderSentence(root)] : [];
            expect(statusProjectLines(directory)).toEqual([
                "### Memory Project",
                `- ${root}`,
                ...shared,
            ]);
            expect(doctorProjectLines(directory)).toEqual([
                `Project: ${root}. Memory is kept under this path; another worktree or clone has its own.`,
            ]);
        }
    });

    it("a path cannot draw on the terminal", () => {
        const root = join(tree.base, "a\u001b[2Jb");
        const below = join(root, "sub");
        mkdirSync(join(root, ".git"), { recursive: true });
        mkdirSync(below);
        const shown = `${tree.base}/a\\u001b[2Jb`;
        expect(statusProjectLines(below)).toEqual([
            "### Memory Project",
            `- ${shown}`,
            sharedFolderSentence(shown),
        ]);
        expect(doctorProjectLines(below).join("\n")).toContain(`Project: ${shown}. `);
    });

    it("names the root that was read, also when the session's directory has become a checkout since", () => {
        mkdirSync(join(tree.below, ".git"));
        expect(sharedFolderNotice(tree.below)).toBeUndefined();
        expect(sharedFolderNotice(tree.below, tree.first)).toBe(sharedFolderSentence(tree.first));
        const link = join(tree.base, "link");
        symlinkSync(tree.below, link);
        expect(sharedFolderNotice(link, link)).toBeUndefined();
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
