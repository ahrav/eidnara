// Outside seat h394: the file `packages/opencode-plugin/src/shared/system-directive.ts` as it stands on the default
// branch at 9d78a21f2e, kept beside the seat's generator so that a prototype's answers can be laid beside the tip's.

import { OMO_INTERNAL_INITIATOR_MARKER } from "../../opencode-plugin/src/shared/internal-initiator-marker";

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
 * as the user's words. A block counts only where its marker opens a line, and a reminder only where
 * it is closed as well, so a sentence that quotes a marker keeps its words. A text that holds no
 * block comes back as it stands, and of a prompt that a plugin sent under the initiator comment
 * nothing does. The daemon's `holds_injected_block` reads the same blocks.
 */
export function removeInjectedBlocks(text: string): string {
    if (text.includes(OMO_INTERNAL_INITIATOR_MARKER)) return "";
    const withoutReminders = (of: string) =>
        removeBlocksStartingWith(text, nextReminder, reminderEnd, opensLine, of);
    // The tags are paired on the text as it stands, as in the daemon: one that goes here can close another reminder.
    const blanked = withoutReminders(blankReminders(text));
    const kept = removeNotices(withoutReminders(text), opensLine, blanked);
    return kept === text ? text : closeGaps(kept);
}

/** `blanked` is `text` with blanks for its reminders, where their tags were paired in a longer one. */
function removeNotices(
    text: string,
    counts?: (text: string, start: number) => boolean,
    blanked = blankReminders(text.replaceAll(OMO_INTERNAL_INITIATOR_MARKER, "")),
): string {
    let cleaned = text.replaceAll(OMO_INTERNAL_INITIATOR_MARKER, "");
    cleaned = removeBlocksStartingWith(
        cleaned,
        SYSTEM_DIRECTIVE_PREFIX,
        // A directive that stands inside of a reminder is not in `blanked`.
        (source, start) => directiveBlockEnd(blanked[start] === "[" ? blanked : source, start),
        (source, start) => counts?.(blanked[start] === "[" ? blanked : source, start) ?? true,
    );
    for (const marker of SYSTEM_NOTICE_MARKERS) {
        cleaned = removeBlocksStartingWith(
            cleaned,
            marker,
            (source, start) => blankLineEnd(source, start + marker.length),
            counts,
        );
    }
    return cleaned;
}

/** Cutting a whole paragraph leaves the blank lines on both sides of it adjacent. */
function closeGaps(text: string): string {
    return text.replace(/((?:\r?\n){2})(?:\r?\n)+/g, "$1").trim();
}

/**
 * Collecting kept segments avoids copying the remaining tail for each marker. A marker that `counts`
 * refuses stays. `endOf` must return an index past `start`, or `null` for a block that never ends,
 * which ends the search. The segments are those of `of`, a text of the same length.
 */
function removeBlocksStartingWith(
    text: string,
    marker: string | ((text: string, from: number) => number),
    endOf: (text: string, start: number) => number | null,
    counts: (text: string, start: number) => boolean = () => true,
    of = text,
): string {
    const next = typeof marker === "string" ? markerAt(marker) : marker;
    const kept: string[] = [];
    let cursor = 0;
    let start = next(text, 0);
    while (start !== -1) {
        let from = start + 1;
        if (counts(text, start)) {
            const end = endOf(text, start);
            if (end === null) break;
            kept.push(of.slice(cursor, start));
            cursor = end;
            from = end;
        }
        start = next(text, from);
    }
    kept.push(of.slice(cursor));
    return kept.join("");
}

const markerAt = (marker: string) => (text: string, from: number) => text.indexOf(marker, from);

/** Where the next tag that opens a reminder stands from `from` on, in any ASCII case, or -1. */
function nextReminder(text: string, from: number): number {
    const tag = /<system-reminder>/gi;
    tag.lastIndex = from;
    return tag.exec(text)?.index ?? -1;
}

/** Whether nothing but spaces and tabs stands before `start` on its line. */
function opensLine(text: string, start: number): boolean {
    let before = start - 1;
    while (text[before] === " " || text[before] === "\t") before -= 1;
    return before < 0 || text[before] === "\n";
}

/** Where the reminder that opens at `start` is closed, the reminders inside it included. */
function reminderEnd(text: string, start: number): number | null {
    const tags = createSystemReminderTagPattern();
    tags.lastIndex = start;
    let depth = 0;
    for (let tag = tags.exec(text); tag !== null; tag = tags.exec(text)) {
        depth += tag[1] === "/" ? -1 : 1;
        if (depth === 0) return tag.index + tag[0].length;
    }
    return null;
}

/**
 * `text` with a blank in the place of each sign of its reminders, for those that open no line and so stand in it still.
 * One with an opening tag too many inside ends at the first closing one, as in the daemon's `reminder_ranges`. Each tag
 * is paired once ahead of that, so a text of many such reminders is not read anew for each.
 */
function blankReminders(text: string): string {
    const tags = [...text.matchAll(createSystemReminderTagPattern())];
    const isClosing = (at: number) => tags[at]?.[1] === "/";
    const closedBy = new Map<number, number>();
    const open: number[] = [];
    for (const at of tags.keys()) {
        const opened = isClosing(at) ? open.pop() : undefined;
        if (opened !== undefined) closedBy.set(opened, at);
        else if (!isClosing(at)) open.push(at);
    }
    let blanked = "";
    let from = 0;
    for (let at = 0; at < tags.length; at += 1) {
        if (isClosing(at)) continue;
        const start = tags[at]?.index ?? 0;
        let close = closedBy.get(at) ?? at;
        while (close < tags.length && !isClosing(close)) close += 1;
        const last = tags[close];
        if (last === undefined) break;
        const end = last.index + last[0].length;
        blanked += text.slice(from, start) + " ".repeat(end - start);
        from = end;
        at = close;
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
