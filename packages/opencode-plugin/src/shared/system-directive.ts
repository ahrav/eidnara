import { OMO_INTERNAL_INITIATOR_MARKER } from "./internal-initiator-marker";

// Eidnara, Oh My OpenCode, and Oh My Claude directives share this prefix.
const SYSTEM_DIRECTIVE_PREFIX = "[SYSTEM DIRECTIVE:";

// Notices end at the next blank line.
const SYSTEM_NOTICE_MARKERS = [
    "[Category+Skill Reminder]",
    "[EDIT ERROR - IMMEDIATE ACTION REQUIRED]",
    "[task CALL FAILED",
    "[EMERGENCY CONTEXT WINDOW WARNING]",
    "Unstable background agent appears idle",
    "**THE SUBAGENT JUST CLAIMED THIS TASK IS DONE.",
] as const;

export function isSystemDirective(text: string): boolean {
    return text.trimStart().startsWith(SYSTEM_DIRECTIVE_PREFIX);
}

function createSystemReminderTagPattern(): RegExp {
    return /<(\/?)system-reminder>/gi;
}

/**
 * Tracks nesting depth so `<a><b>x</b> y</a>` drops `y` and the outer closer too; a non-greedy
 * regex stops at the first closer and leaves ` y</system-reminder>` in the output. An unmatched
 * closing tag at depth zero is dropped. The pattern matches the original string because case
 * folding can change character length, making lowercased-string indices invalid.
 */
export function removeSystemReminders(text: string): string {
    let output = "";
    let depth = 0;
    let consumed = 0;
    for (const match of text.matchAll(createSystemReminderTagPattern())) {
        if (depth === 0) {
            output += text.slice(consumed, match.index);
        }
        depth = match[1] === "/" ? Math.max(0, depth - 1) : depth + 1;
        consumed = match.index + match[0].length;
    }
    if (depth === 0) {
        output += text.slice(consumed);
    }
    return output.trim();
}

/** Whether a plugin marked the part as its own text, with a `metadata.marker` that has a `kind`. */
export function hasPluginMarker(part: Record<string, unknown>): boolean {
    const metadata = part.metadata;
    if (metadata === null || typeof metadata !== "object") return false;
    const marker = (metadata as Record<string, unknown>).marker;
    if (marker === null || typeof marker !== "object") return false;
    return (marker as Record<string, unknown>).kind != null;
}

export function removeSystemInjections(text: string): string {
    return closeGaps(removeNotices(removeSystemReminders(text)));
}

/**
 * `text` without the blocks that plugins put into a user's message, for a reader that takes the rest
 * as the user's words. A reminder is a block where it opens a line. A notice or a directive is one
 * where its marker opens a line of the text with blanks for its reminders, as the daemon's
 * `holds_injected_block` and `injected_notice_ranges` read it: so a marker behind a reminder on its
 * line opens that line, and a sentence that quotes a marker keeps its words. Of a reminder that opens
 * no line the rest goes from the first line in it that a marker or a reminder with a closing tag of
 * its own opens, and nothing behind the reminder goes with it. A text that holds no block comes back
 * as it stands, and of a prompt that a plugin sent under the initiator comment nothing does.
 */
export function removeInjectedBlocks(text: string): string {
    if (text.includes(OMO_INTERNAL_INITIATOR_MARKER)) return "";
    const { ranges, paired } = pairedReminders(text);
    let blanked = blank(text, ranges);
    let kept = text;
    // Each cut is made in both, so that a sign of one stands where its blank stands in the other.
    const cut = (blocks: readonly Range[]) => {
        kept = without(kept, blocks);
        blanked = without(blanked, blocks);
    };
    cut(reminderBlocks(text, ranges, paired));
    // The directives first, as in the daemon: one inside of a notice takes its list along.
    cut(blocksStartingWith(blanked, SYSTEM_DIRECTIVE_PREFIX, directiveBlockEnd));
    for (const marker of SYSTEM_NOTICE_MARKERS)
        cut(
            blocksStartingWith(blanked, marker, (source, start) =>
                blankLineEnd(source, start + marker.length),
            ),
        );
    return kept === text ? text : closeGaps(kept);
}

/**
 * What goes of the reminders of `text`: one that opens a line, whole, and of one that opens no line the rest from the
 * first line in it that a marker or a reminder with a closing tag of its own (`paired`) opens.
 */
function reminderBlocks(
    text: string,
    ranges: readonly Range[],
    paired: readonly number[],
): Range[] {
    const blocks: Range[] = [];
    let next = 0;
    for (const range of ranges) {
        if (opensLine(text, range.start)) {
            blocks.push(range);
            continue;
        }
        let start = range.end;
        while (next < paired.length && (paired[next] ?? 0) < range.end) {
            const opening = paired[next] ?? 0;
            if (opening > range.start && opening < start && opensLine(text, opening))
                start = opening;
            next += 1;
        }
        // Read once, so that a text of many reminders is not read to its end for each.
        const inside = text.slice(range.start, range.end);
        for (const marker of [SYSTEM_DIRECTIVE_PREFIX, ...SYSTEM_NOTICE_MARKERS]) {
            let at = inside.indexOf(marker);
            while (at !== -1 && range.start + at < start) {
                if (opensLine(text, range.start + at)) start = range.start + at;
                else at = inside.indexOf(marker, at + 1);
            }
        }
        if (start < range.end) blocks.push({ start, end: range.end });
    }
    return blocks;
}

/** `text` without the notices and the directives of plugins, wherever a marker stands, and without the initiator comment. */
function removeNotices(text: string): string {
    let cleaned = text.replaceAll(OMO_INTERNAL_INITIATOR_MARKER, "");
    const blanked = blankReminders(cleaned);
    const anywhere = () => true;
    cleaned = without(
        cleaned,
        blocksStartingWith(
            cleaned,
            SYSTEM_DIRECTIVE_PREFIX,
            // A directive that stands inside of a reminder is not in `blanked`.
            (source, start) => directiveBlockEnd(blanked[start] === "[" ? blanked : source, start),
            anywhere,
        ),
    );
    for (const marker of SYSTEM_NOTICE_MARKERS) {
        cleaned = without(
            cleaned,
            blocksStartingWith(
                cleaned,
                marker,
                (source, start) => blankLineEnd(source, start + marker.length),
                anywhere,
            ),
        );
    }
    return cleaned;
}

/** Cutting a whole paragraph leaves the blank lines on both sides of it adjacent. */
function closeGaps(text: string): string {
    return text.replace(/((?:\r?\n){2})(?:\r?\n)+/g, "$1").trim();
}

/** A run of signs, from `start` to before `end`. */
interface Range {
    readonly start: number;
    readonly end: number;
}

/** `text` without `ranges`, which stand in order and apart. The kept runs are joined once, so that a text of many is not copied for each. */
function without(text: string, ranges: readonly Range[]): string {
    if (ranges.length === 0) return text;
    const kept: string[] = [];
    let from = 0;
    for (const { start, end } of ranges) {
        kept.push(text.slice(from, start));
        from = end;
    }
    kept.push(text.slice(from));
    return kept.join("");
}

/**
 * The blocks of `text` that `marker` opens, in order: from each marker that `counts`, one that opens a line where
 * nothing else is said, to `endOf` it, which is past the marker. A marker inside of a block found before is that block's.
 */
function blocksStartingWith(
    text: string,
    marker: string,
    endOf: (text: string, start: number) => number,
    counts: (text: string, start: number) => boolean = opensLine,
): Range[] {
    const blocks: Range[] = [];
    let start = text.indexOf(marker);
    while (start !== -1) {
        let from = start + 1;
        if (counts(text, start)) {
            const end = endOf(text, start);
            blocks.push({ start, end });
            from = end;
        }
        start = text.indexOf(marker, from);
    }
    return blocks;
}

/** Whether nothing but spaces and tabs stands before `start` on its line. */
function opensLine(text: string, start: number): boolean {
    let before = start - 1;
    while (text[before] === " " || text[before] === "\t") before -= 1;
    return before < 0 || text[before] === "\n";
}

/**
 * The reminders of `text`, in order: from an opening tag to the tag that closes it, with the reminders inside. One with
 * an opening tag too many inside ends at the first closing one, and one that no tag closes is none, as in the daemon's
 * `reminder_ranges`. Each tag is paired once ahead of that, so a text of many such reminders is not read anew for each.
 * `paired` is where each opening tag stands that has a closing tag of its own, in order.
 */
function pairedReminders(text: string): { ranges: Range[]; paired: number[] } {
    const tags = [...text.matchAll(createSystemReminderTagPattern())];
    const isClosing = (at: number) => tags[at]?.[1] === "/";
    const closedBy = new Map<number, number>();
    const open: number[] = [];
    for (const at of tags.keys()) {
        const opened = isClosing(at) ? open.pop() : undefined;
        if (opened !== undefined) closedBy.set(opened, at);
        else if (!isClosing(at)) open.push(at);
    }
    const ranges: Range[] = [];
    for (let at = 0; at < tags.length; at += 1) {
        if (isClosing(at)) continue;
        let close = closedBy.get(at) ?? at;
        while (close < tags.length && !isClosing(close)) close += 1;
        const last = tags[close];
        if (last === undefined) break;
        ranges.push({ start: tags[at]?.index ?? 0, end: last.index + last[0].length });
        at = close;
    }
    const paired = [...closedBy.keys()]
        .sort((one, other) => one - other)
        .map((at) => tags[at]?.index ?? 0);
    return { ranges, paired };
}

/** `text` with a blank in the place of each sign of its reminders ({@link pairedReminders}). */
function blankReminders(text: string): string {
    return blank(text, pairedReminders(text).ranges);
}

/** `text` with a blank in the place of each sign of `ranges`, which stand in order and apart. */
function blank(text: string, ranges: readonly Range[]): string {
    let blanked = "";
    let from = 0;
    for (const { start, end } of ranges) {
        blanked += text.slice(from, start) + " ".repeat(end - start);
        from = end;
    }
    return blanked + text.slice(from);
}

/** The mark of a list item stands alone: bold text and a command's flag open with the same signs. */
const LIST_ITEM = /^[-*](?:[ \t\r\n]|$)/;

/**
 * A directive block includes its header and body; blank lines before list items remain part of the body, and so does a
 * closed reminder there. `text` has blanks in its place, as the daemon reads it (`notice_end` in `chunk_text.rs`).
 */
function directiveBlockEnd(text: string, start: number): number {
    const close = text.indexOf("]", start);
    if (close === -1) return text.length;
    let searchFrom = close + 1;
    for (;;) {
        const blank = findBlankLine(text, searchFrom);
        if (blank === null) return text.length;
        // U+0085, which `trimStart` keeps, and U+FEFF, which is no white space to Unicode. The daemon passes over both too.
        const behind = text.slice(blank.end).replace(/^[\p{White_Space}\uFEFF]+/u, "");
        if (!LIST_ITEM.test(behind)) return blank.start;
        // Behind the white space, so that a long run of blank lines is read once.
        searchFrom = text.length - behind.length;
    }
}

function blankLineEnd(text: string, from: number): number {
    return findBlankLine(text, from)?.start ?? text.length;
}

function findBlankLine(text: string, from: number): { start: number; end: number } | null {
    const pattern = /\r?\n[ \t]*\r?\n/g;
    pattern.lastIndex = from;
    const match = pattern.exec(text);
    return match === null ? null : { start: match.index, end: match.index + match[0].length };
}
