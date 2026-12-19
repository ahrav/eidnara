/**
 * Renders `text` as one CommonMark inline code span, so Markdown punctuation in it renders as
 * written. CommonMark closes a span only with a backtick run of the opener's length, and it strips
 * one padding space from each side when the normalized content contains a non-space character.
 * The padding separates a leading or trailing backtick of `text` from the fence.
 */
export function markdownCodeSpan(text: string): string {
    let longest = 0;
    for (const run of text.match(/`+/g) ?? []) {
        if (run.length > longest) longest = run.length;
    }
    const fence = "`".repeat(longest + 1);
    return `${fence} ${text} ${fence}`;
}
