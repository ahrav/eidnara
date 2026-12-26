import { readRegularFileBytesSync } from "@eidnara/opencode/shared/regular-file";
import type { PromptIO } from "./prompts";

/** With its host, since `gh` takes a repository without one for the host of `GH_HOST` or of its only login. */
const PUBLIC_ISSUE_REPOSITORY = "github.com/ahrav/eidnara";

/** What `gh` is called with to post an issue. It reads the body from its standard input. */
export function publicIssueArguments(title: string): string[] {
    return ["issue", "create", "-R", PUBLIC_ISSUE_REPOSITORY, "--title", title, "--body-file", "-"];
}

/** Far above what GitHub takes. */
const MAX_REPORT_FILE_BYTES = 1 << 20;

/** What the file of a report holds. Both are out of one reading of it. */
export interface ReportFile {
    /**
     * The line below the heading that opens the report, which is the title of the issue. The user may have taken it out,
     * and then another heading can stand there.
     */
    readonly title: string | undefined;
    readonly body: Buffer;
}

/** The report at `path` as it stands now; `undefined` where it cannot be read. */
export function readReport(path: string): ReportFile | undefined {
    let body: Buffer;
    try {
        body = readRegularFileBytesSync(path, MAX_REPORT_FILE_BYTES, { noFollow: true });
    } catch {
        return undefined;
    }
    // An editor can put a byte order mark ahead of the text.
    const line = /^\uFEFF?## Title[ \t]*\r?\n([^\r\n]*)/.exec(body.toString("utf8"))?.[1]?.trim();
    return { title: line === "" || HEADING.test(line ?? "") ? undefined : line, body };
}

const HEADING = /^#{1,6}(?=\s|$)/;

/** The title that the user typed, without the signs that would make a heading of it in the report. */
export function titleOf(typed: string): string {
    let title = typed.trim();
    while (HEADING.test(title)) title = title.replace(HEADING, "").trimStart();
    return title;
}

/**
 * The question ahead of `gh issue create`, and the title and the bytes that the user agreed to post; `undefined` where
 * nothing is to be posted. What is public may outlast the wish to take it back, so Enter alone posts nothing.
 *
 * The user is asked to read the file and can take something out of it while the question stands, out of its title too. So
 * the file is read once more behind the yes, and where it holds something else than what was asked about, the question is
 * asked again. It is asked again as well where the file has no title: the one that the report was written with can be what
 * the user took out.
 */
export async function confirmPublicIssue(
    prompts: Pick<PromptIO, "confirm" | "log">,
    report: { readonly path: string; readonly bodyMarkdown: string },
): Promise<(ReportFile & { readonly title: string }) | undefined> {
    const question = `This posts the report at ${report.path} as a public issue on GitHub under your name. You may not be able to delete it yourself. Read the report. Eidnara hides what looks like a secret and cannot know all of them. Post it?`;
    let shown: Buffer = Buffer.from(fileText(report));
    while (await prompts.confirm(question, false)) {
        const now = readReport(report.path);
        if (now === undefined) {
            prompts.log.warn(`Nothing was posted: the report at ${report.path} cannot be read.`);
            return undefined;
        }
        const { title, body } = now;
        if (title === undefined)
            prompts.log.warn(
                "The report has no title: it has to begin with the line `## Title` and the title in the next one. Nothing was posted yet.",
            );
        else if (body.equals(shown)) return { title, body };
        else prompts.log.warn("The report has changed since the question. Nothing was posted yet.");
        shown = body;
    }
    return undefined;
}

/** The report as its file holds it. */
export function fileText({ bodyMarkdown }: { readonly bodyMarkdown: string }): string {
    return `${bodyMarkdown}\n`;
}

/**
 * `MAX_GITHUB_BODY_BYTES` reserves 5,536 bytes below GitHub's 65,536-byte body limit.
 */
export const MAX_GITHUB_BODY_BYTES = 60_000;

const TRUNCATION_MARKER = "\n\n[truncated for GitHub 64KB limit]\n";

/**
 * A fence one backtick longer than any run inside the fenced content cannot be closed early
 * by that content (CommonMark closes a fence only with a run at least as long as the opener).
 */
export function codeFenceFor(...blocks: string[]): string {
    let longest = 0;
    for (const block of blocks) {
        for (const run of block.match(/`+/g) ?? []) {
            if (run.length > longest) longest = run.length;
        }
    }
    return "`".repeat(Math.max(3, longest + 1));
}

/**
 * `markdown`, cut at its end where it is longer than `maxBytes` of UTF-8, with a marker behind the cut.
 *
 * A byte cut inside a fence line can leave an unclosed Markdown fence.
 * Drop a trailing partial backtick line and close any open fence.
 */
export function capMarkdown(markdown: string, maxBytes: number): string {
    if (Buffer.byteLength(markdown, "utf8") <= maxBytes) return markdown;
    const markerBytes = Buffer.byteLength(TRUNCATION_MARKER, "utf8");
    // The closer is reserved at the longest opener in the text: a fence can open
    // with more than three backticks, and CommonMark closes it only with a run at least as long.
    const longestFence = openFenceAt(markdown) ?? longestFenceIn(markdown);
    const fenceBytes = Buffer.byteLength(`\n${longestFence}`, "utf8");
    if (markerBytes + fenceBytes >= maxBytes) {
        return truncateToByteBudget(TRUNCATION_MARKER, maxBytes);
    }
    let kept = truncateToByteBudget(markdown, maxBytes - markerBytes - fenceBytes);
    const lastLineStart = kept.lastIndexOf("\n") + 1;
    if (kept.startsWith("`", lastLineStart)) {
        kept = kept.slice(0, Math.max(0, lastLineStart - 1));
    }
    const open = openFenceAt(kept);
    if (open) kept += `\n${open}`;
    return kept + TRUNCATION_MARKER;
}

/** The opener of the fence left open at the end of `markdown`, or `null` when every fence is closed. */
function openFenceAt(markdown: string): string | null {
    let open: string | null = null;
    for (const line of markdown.split("\n")) {
        const run = /^`{3,}/.exec(line)?.[0];
        if (!run) continue;
        if (open === null) {
            open = run;
        } else if (run.length >= open.length) {
            open = null;
        }
    }
    return open;
}

function longestFenceIn(markdown: string): string {
    let longest = "```";
    for (const run of markdown.match(/^`{3,}/gm) ?? []) {
        if (run.length > longest.length) longest = run;
    }
    return longest;
}

/**
 * Naive `Buffer.subarray(...).toString("utf8")` can split a multibyte code point.
 * A partial UTF-8 code point decodes as U+FFFD (3 bytes).
 * Replacement with U+FFFD can make the decoded output exceed `maxBytes`.
 * happens mid-character.
 *
 */
function truncateToByteBudget(input: string, maxBytes: number): string {
    if (maxBytes <= 0) return "";
    const buf = Buffer.from(input, "utf8");
    if (buf.length <= maxBytes) return input;
    let end = maxBytes;
    while (end > 0 && (buf[end] & 0b1100_0000) === 0b1000_0000) {
        end -= 1;
    }
    return buf.subarray(0, end).toString("utf8");
}
