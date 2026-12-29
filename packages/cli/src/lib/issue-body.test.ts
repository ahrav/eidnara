import { afterEach, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { capMarkdown, confirmPublicIssue, fileText, readReport, titleOf } from "./issue-body";
import type { PromptLog } from "./prompts";

describe("capMarkdown", () => {
    const bytes = (text: string) => Buffer.byteLength(text, "utf8");

    it("returns a text that fits unchanged", () => {
        for (const text of ["", "ü".repeat(50), `${"x".repeat(99)}\n`])
            expect(capMarkdown(text, 100)).toBe(text);
    });

    it("cuts at the end, between two characters, and says so", () => {
        // Non-ASCII padding verifies that UTF-8 boundary handling preserves valid text.
        for (const lead of ["", "a"]) {
            const capped = capMarkdown(`${lead}${"ü".repeat(50_000)}\n## End`, 10_000);
            expect(bytes(capped)).toBeLessThanOrEqual(10_000);
            expect(bytes(capped)).toBeGreaterThan(9_900);
            expect(capped).toMatch(/^a?ü+\n\n\[truncated for GitHub 64KB limit\]\n$/);
        }
    });

    it("holds the limit where not even the marker has room", () => {
        for (const limit of [0, 1, 20]) {
            const capped = capMarkdown("x".repeat(100), limit);
            expect(bytes(capped)).toBeLessThanOrEqual(limit);
            expect(capped).not.toContain("x");
        }
    });

    it("closes a fence that the cut leaves open with a run of the same length", () => {
        for (const fence of ["```", "````"]) {
            const text = `## Other\n${fence}json\nhas \`\`\` inside ${"p".repeat(9_000)}\n${fence}\n## End`;
            const capped = capMarkdown(text, 3_000);
            expect(bytes(capped)).toBeLessThanOrEqual(3_000);
            expect(capped).toContain(`p\n${fence}\n\n[truncated for GitHub 64KB limit]\n`);
            const runs = capped.split("\n").flatMap((line) => /^`{3,}/.exec(line)?.[0] ?? []);
            expect(runs).toEqual([fence, fence]);
        }
    });

    it("keeps every fence balanced wherever the cut lands", () => {
        // The sweep walks the cut across both fences one byte at a time.
        const tail = "\n```\ntransform failed: critical error\n```\nthe end of the text";
        const limit = 2_000;
        for (let over = 1; over <= 160; over += 1) {
            const text = `${"x".repeat(limit + over - tail.length)}${tail}`;
            const capped = capMarkdown(text, limit);
            const lines = capped.split("\n");
            expect(bytes(capped)).toBeLessThanOrEqual(limit);
            expect(lines.filter((line) => line.startsWith("```")).length % 2).toBe(0);
            expect(lines.some((line) => /^`{1,2}$/.test(line))).toBe(false);
        }
    });
});

describe("confirmPublicIssue", () => {
    const roots: string[] = [];
    afterEach(() => {
        for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
    });

    /** Asks about a report. `answers` holds the answer to each question, and what the user does ahead of it. */
    async function ask(answers: ((path: string) => boolean)[]) {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-body-"));
        roots.push(root);
        const report = { path: join(root, "report.md"), bodyMarkdown: "## Title\none\n\ntwo €" };
        writeFileSync(report.path, fileText(report));
        const asked: [string, boolean | undefined][] = [];
        const warned: string[] = [];
        const log = { warn: (message: string) => warned.push(message) } as unknown as PromptLog;
        const agreed = await confirmPublicIssue(
            {
                log,
                confirm: async (message, defaultYes) => {
                    asked.push([message, defaultYes]);
                    const answer = answers.shift();
                    if (answer === undefined) throw new Error("one question too many");
                    return answer(report.path);
                },
            },
            report,
        );
        expect(answers).toEqual([]);
        for (const [message, defaultYes] of asked) {
            expect(message).toContain(`the report at ${report.path} as a public issue`);
            expect(defaultYes).toBe(false);
        }
        const posted = agreed && { title: agreed.title, body: agreed.body.toString("utf8") };
        return { agreed: posted, asked: asked.length, warned };
    }
    const yes = () => true;
    const no = () => false;
    const writes = (text: string) => (path: string) => {
        writeFileSync(path, text);
        return true;
    };

    const CHANGED = "The report has changed since the question. Nothing was posted yet.";
    const UNTITLED =
        "The report has no title: it has to begin with the line `## Title` and the title in the next one. Nothing was posted yet.";
    const titled = (title: string, rest = "\n") => ({ title, body: `## Title\n${title}\n${rest}` });

    it("gives the title and the bytes of the report behind a yes, and nothing behind a no", async () => {
        const agreed = titled("one", "\ntwo €\n");
        expect(await ask([yes])).toEqual({ agreed, asked: 1, warned: [] });
        expect(await ask([no])).toEqual({ agreed: undefined, asked: 1, warned: [] });
    });

    it("asks once more where the file has changed, until it holds what was asked about", async () => {
        const [two, three] = [titled("one", "\ntwo\n"), titled("three")];
        const warned = [CHANGED];
        expect(await ask([writes(two.body), yes])).toEqual({ agreed: two, asked: 2, warned });
        expect(await ask([writes(two.body), no])).toEqual({ agreed: undefined, asked: 2, warned });
        expect(await ask([writes(two.body), writes(three.body), yes])).toEqual({
            agreed: three,
            asked: 3,
            warned: [CHANGED, CHANGED],
        });
    });

    it("posts no report without a title, and does not go back to the one that was taken out", async () => {
        for (const untitled of ["", "two €\n", "## Title\n\n## Description\ntwo\n"]) {
            expect(await ask([writes(untitled), yes, no])).toEqual({
                agreed: undefined,
                asked: 3,
                warned: [UNTITLED, UNTITLED],
            });
            const mended = titled("another");
            expect(await ask([writes(untitled), writes(mended.body), yes])).toEqual({
                agreed: mended,
                asked: 3,
                warned: [UNTITLED, CHANGED],
            });
        }
    });

    it("reads the title out of the line below the first heading alone", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-body-"));
        roots.push(root);
        const path = join(root, "report.md");
        const titleIn = (text: string) => {
            writeFileSync(path, text);
            const report = readReport(path);
            expect(report?.body.toString("utf8")).toBe(text);
            return report?.title;
        };
        for (const text of [
            "## Title\n one € \n\n## Description\ntwo\n",
            "\u{feff}## Title \r\none €\r\n\r\n## Description\r\n",
            "## Title\none €",
        ])
            expect(titleIn(text), JSON.stringify(text)).toBe("one €");
        for (const text of [
            "## Title",
            "## Title\n \t\n## Description\ntwo\n",
            "## Title\n## Description\ntwo\n",
            "## Title\n## Environment\n- Eidnara: 1\n",
            "## Title\n  # one\n",
            "## Title\n###\n",
            "### Title\none\n",
            "## Description\n## Title\none\n",
        ])
            expect(titleIn(text), JSON.stringify(text)).toBeUndefined();
        rmSync(path);
        expect(readReport(path)).toBeUndefined();
    });

    it("takes the signs of a heading off the title that was typed", () => {
        for (const [typed, title] of [
            ["# It crashes", "It crashes"],
            ["  ## # a b ", "a b"],
            ["#1 fails, see #2", "#1 fails, see #2"],
            ["#", ""],
            [" \t", ""],
        ] as const)
            expect(titleOf(typed)).toBe(title);
    });

    it("posts nothing where the file is gone or another one stands in its place", async () => {
        for (const change of [
            (path: string) => rmSync(path),
            (path: string) => {
                rmSync(path);
                writeFileSync(`${path}.other`, titled("one", "\ntwo €\n").body);
                symlinkSync(`${path}.other`, path);
            },
        ]) {
            const { agreed, asked, warned } = await ask([
                (path) => {
                    change(path);
                    return true;
                },
            ]);
            expect([agreed, asked]).toEqual([undefined, 1]);
            expect(warned).toEqual([expect.stringContaining("Nothing was posted: the report at ")]);
        }
    });
});
