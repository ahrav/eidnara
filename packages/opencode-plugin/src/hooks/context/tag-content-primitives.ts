/** A reasoning-bearing part as the harness delivers it: `thinking` or `text` carries the content. */
export interface ThinkingLikePart {
    type: string;
    thinking?: string;
    text?: string;
}

export type MessageInfo = {
    id?: string;
    role?: string;
    sessionID?: string;
    summary?: boolean;
    /** syntheticHead marks one of the two m[0]/m[1] messages prepended by history_segment injection. */
    syntheticHead?: boolean;
    finish?: string;
    error?: unknown;
};

export type MessageLike = { info: MessageInfo; parts: unknown[] };

const encoder = new TextEncoder();

// The lookahead preserves numeric references such as `§42.1` and adjacent tags such as `§1 §2§`.
// The closed closer set prevents a broad symbol class from consuming an authored emoji or a `#` heading marker.
const DANGLING_TAG_CORE = String.raw`\u00a7\d+(?!\d|\.\d|\u00a7)(?:">|[$"'\u04a9])?`;

// Sticky (`y`) makes each rule match only at the current offset. The malformed rule precedes the
// dangling rule because both can match `§N">`, and only the malformed rule consumes the whole hybrid.
const LEADING_TAG_RULES: readonly RegExp[] = [
    /\u00a7\d+">\u00a7(?:\d+\u00a7)?[\s\u0085]*/y,
    /\u00a7\d+\u00a7[\s\u0085]*/y,
    new RegExp(String.raw`${DANGLING_TAG_CORE}[\s\u0085]*`, "uy"),
];

/**
 * A whole tag, or one that a model broke off in a way that was seen. A digit right behind a whole one makes it two
 * citations, as in `§823§826`: a tag has a space there. `">` breaks no tag off where it closes the attribute of an
 * element. A quotation mark alone breaks none off either: it can close "§433".
 */
const TAG = String.raw`\u00a7\d+(?:\u00a7(?!\d)|">(?<!=\s*"[^"]*">)(?:\u00a7\d+\u00a7(?!\d)|\u00a7(?![\s\u00a7]*\d))?|[$\u04a9])`;
const LEADING_TAGS = new RegExp(String.raw`^\s*(?:${TAG}\s*)*${TAG} ?`, "u");
const SPACED_TAGS = new RegExp(String.raw`(?<!\S)${TAG}`, "gu");

/**
 * The agent's finished answer without the tags of Eidnara's that it repeats. A tag goes where it begins the answer or has
 * white space ahead of it. So the `§` of a pattern, a string or an address, `/§433$/` or `"#§433"`, stays, and so does each
 * citation of a law, a contract or a specification: the answer is stored and read as it leaves here. A tag that a model
 * leaves open, `§42`, stays too. White space stays but for one space behind the leading tags. Pi's plugin has a rule of its
 * own for a text that streams (`stream-tag-strip.ts`).
 */
export function stripPersistedAssistantText(value: string): string {
    const kept = value.replace(LEADING_TAGS, "").replace(SPACED_TAGS, "");
    return kept.trim() === "" ? "" : kept;
}

export function byteSize(value: string): number {
    return encoder.encode(value).length;
}

/**
 * The function strips §-shaped tag notation only from the start of text.
 * Does not remove bare leading digits: preserve `99 files`, `2024 roadmap`, and numbered lists.
 */
export function stripTagPrefix(value: string): string {
    // Each accepted match advances `offset`, preventing zero-length matches from looping indefinitely.
    let offset = 0;
    scan: while (offset < value.length) {
        for (const rule of LEADING_TAG_RULES) {
            rule.lastIndex = offset;
            const match = rule.exec(value);
            if (match !== null && match[0].length > 0) {
                offset += match[0].length;
                continue scan;
            }
        }
        break;
    }
    return offset === 0 ? value : value.slice(offset);
}

/**
 */
export function peelLeadingMcTagNotation(value: string): { tagPrefix: string; body: string } {
    const body = stripTagPrefix(value);
    if (body === value) return { tagPrefix: "", body };
    return { tagPrefix: value.slice(0, value.length - body.length), body };
}

export function prependTag(tagId: number, value: string): string {
    const stripped = stripTagPrefix(value);
    return `§${tagId}§ ${stripped}`;
}

export function isThinkingPart(part: unknown): part is ThinkingLikePart {
    if (part === null || typeof part !== "object") return false;
    const candidate = part as Record<string, unknown>;
    return candidate.type === "thinking" || candidate.type === "reasoning";
}
