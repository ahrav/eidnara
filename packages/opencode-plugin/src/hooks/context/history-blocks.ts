/** What the store keeps of a text on which its scan for secrets gave up. The daemon serves that. */
export const isPlaceholder = (text: string): boolean => /^<REDACTED:\w+>$/.test(text);

/** The same below the heading of a summary, where the daemon escapes it. What later summaries correct can stand behind it. */
const UNREAD_SUMMARY = /^## [^\n]*\n&lt;REDACTED:\w+&gt;(?:\n\[corrections: [\s\S]*)?$/;

/** The first line of a history that leaves summaries out names their messages. It is none itself. */
const LEFT_OUT = /^Messages \d[^\n]* have no summary here\.\n+/;

/** Whether `summaries`, the inside of a block, holds nothing but summaries whose scan gave up. */
const areUnread = (summaries: string): boolean =>
    // The daemon indents a line like a heading inside a summary.
    summaries
        .replace(LEFT_OUT, "")
        .split(/\n+(?=## )/)
        .every((summary) => UNREAD_SUMMARY.test(summary));

/** Whether an m0 text has the project's memory. The wire document puts that block at its end. */
export const endsInMemory = (m0: string): boolean => m0.endsWith("\n</project-memory>");

/** Whether an m0 text without that block is whole up to its end, where its history stands, also an empty one. */
export const endsInHistory = (m0: string): boolean => m0.endsWith("</session-history>");

/**
 * An m0 text without the `<project-memory>` block that ends it, or `undefined` where the block does
 * not begin. The daemon escapes its rows, so the last opening tag is the block's own. A mask that begins
 * ahead of the block can take that tag along and leave rows behind it.
 */
export function withoutMemoryBlock(m0: string): string | undefined {
    if (!endsInMemory(m0)) return m0;
    const opening = m0.lastIndexOf("\n\n<project-memory>\n");
    if (opening >= 0) return m0.slice(0, opening);
    return m0.startsWith("<project-memory>\n") ? "" : undefined;
}

/**
 * The memory block `block` less each row that rests on an entry of `taken`, the entries of the Kernel's list of
 * taken-back objects. `rows` has, for each row of the block in its order, the entries that the daemon named for it
 * in the answer that brought the block. A row is a line inside an element, with the lines behind it that two spaces
 * open. An element that keeps no row goes with its tags. "" where no row is left, and `undefined` where the block has
 * other rows than the answer named, as behind a mask: nothing tells then which of its rows rests on what.
 */
export function withoutMemoryRows(
    block: string,
    rows: readonly (readonly string[])[],
    taken: ReadonlySet<string>,
): string | undefined {
    const isTaken = rows.map((entries) => entries.some((entry) => taken.has(entry)));
    if (!isTaken.includes(true)) return block;
    const kept: string[] = [];
    let [at, isInside, left] = [0, false, 0];
    for (const row of block.split(/\n(?! {2})/)) {
        const isOpening = /^<(?!\/|project-memory>)/.test(row);
        const isClosing = /^<\/(?!project-memory>)/.test(row);
        if (isClosing && /^<(?!\/)/.test(kept.at(-1) ?? "")) kept.pop();
        else if (isOpening || isClosing || !isInside || !isTaken[at]) kept.push(row);
        if (isInside && !isOpening && !isClosing) {
            left += isTaken[at] ? 0 : 1;
            at += 1;
        }
        isInside = isOpening || (isInside && !isClosing);
    }
    if (at !== rows.length) return undefined;
    return left > 0 ? kept.join("\n") : "";
}

/**
 * The place behind the block `tag` that begins at `from` in `text`, and behind the `gap` that follows
 * it: `from` where none begins there, -1 where it does not end. A closing tag counts only where
 * `isNext` takes what stands behind it for what the daemon puts there.
 */
export function behindBlock(
    text: string,
    tag: string,
    from: number,
    gap: "\n" | "\n\n",
    isNext: (at: number) => boolean = () => true,
): number {
    if (!text.startsWith(`<${tag}>\n`, from)) return from;
    const close = `\n</${tag}>${gap}`;
    const end = text.indexOf(close, from);
    const at = end + close.length;
    return end < 0 || !isNext(at) ? -1 : at;
}

/**
 * Whether an m0 text tells nothing of its history, or not up to its end: it is a placeholder, no summary in it could be
 * read, or a mask has taken the end of the block along. The daemon puts the block behind the documents and the system
 * messages, which can quote its tags, and escapes what follows. So the last opening tag is the block's own.
 */
export function lacksHistory(m0: string): boolean {
    if (isPlaceholder(m0)) return true;
    const [open, close] = ["<session-history>", "</session-history>"];
    const at = m0.lastIndexOf(open);
    if (at < 0) return false;
    const end = m0.indexOf(close, at);
    return end < 0 || areUnread(m0.slice(at + open.length, end).trim());
}

/**
 * The summaries of an m1 text, the message behind m0: those that came since m0 was rendered, which the boundary covers as
 * well, and ahead of them what they correct in m0. A changed user profile and the notes, which can follow, are no summary
 * of this session and stay out. Each block is read only in the place the wire document gives it, since an m1 from an
 * earlier build can hold a note that quotes its tags. `undefined` says that summaries can be there that this text does not
 * tell: m1 is a placeholder, no summary in it could be read, or a mask has taken the end of one of the two along. A closing
 * tag in such a note is told from the block's own by what follows it, so one that quotes that as well still passes for the
 * end of a block that has lost its own.
 */
export function summariesSince(m1: string): string | undefined {
    if (isPlaceholder(m1)) return undefined;
    const wrapper = "<session-history-since>\n";
    if (!m1.startsWith(wrapper)) return "";
    const last = "</session-history-since>";
    const tag = "new-history_segments";
    const opens = (name: string, at: number) => m1.startsWith(`<${name}>\n`, at);
    const from = behindBlock(m1, "memory-updates", wrapper.length, "\n", (at) => opens(tag, at));
    const isBehindSummaries = (at: number) =>
        opens("new-user-profile", at) || opens("new-notes", at) || m1.slice(at) === last;
    const end = from < 0 ? -1 : behindBlock(m1, tag, from, "\n", isBehindSummaries);
    if (end < 0) return undefined;
    if (end === from) return "";
    const inside = m1.slice(from + `<${tag}>\n`.length, end - `\n</${tag}>\n`.length);
    return areUnread(inside) ? undefined : `${m1.slice(0, end)}${last}`;
}
