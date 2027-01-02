/**
 * This module renders explicit `eidnara_search` output under a token budget.
 *
 * The renderer bounds each dynamic result field to `MAX_RENDER_FIELD_BYTES` of valid UTF-8 before tokenization, and
 * shows what the cut leaves of a stored text as it is stored, between two marks outside the bound.
 * Packing retains a ranked prefix of complete result blocks under `MAX_RENDERED_RESULT_TOKENS`.
 */

import { shownFilePath } from "../../config/schema/eidnara";
import { estimateTokens } from "../../shared/token-estimator";
import { FINDING_CATEGORY } from "../eidnara-memory/constants";
import {
    binarySearchLargestFit,
    boundDynamicField,
    COUNTED,
    type FieldForm,
    isWellFormed,
    MAX_RENDER_FIELD_BYTES,
    MAX_RENDERED_RESULT_TOKENS,
    onOneLine,
    renderAntiMemoryWarningLine,
    shownForm,
    TRUNCATION_MARKER,
} from "./bounds";
import { LABELED_ROW_NOTE, STALE_ROW_NOTE } from "./constants";
import {
    type AntiMemorySearchResult,
    contestMemoryId,
    type KernelMemorySearchResult,
} from "./kernel-memory-search";

function renderAntiMemoryWarning(result: AntiMemorySearchResult, form: FieldForm): string {
    return renderAntiMemoryWarningLine({
        trigger: result.trigger,
        rejectedStrategy: result.rejectedStrategy,
        rejectionReason: result.rejectionReason,
        saferAlternative: result.saferAlternative,
        boundField: (text) => form.within(boundDynamicField(text)),
        citation: contestMemoryId(result.objectId),
        isStale: result.policyLabel === "stale",
    });
}

/** The route's annotations of a `fused` result: the lanes that ranked it, then its claim's causal class. */
function routeFieldsOf(result: KernelMemorySearchResult): string {
    const lanes = result.lanes && result.lanes.length > 0 ? ` lanes=${result.lanes.join(",")}` : "";
    const provenance = result.provenance ? ` provenance=${result.provenance}` : "";
    return `${lanes}${provenance}`;
}

/** The id as the result's header shows it, where that names the memory to `get`: the header folds white space in an id that is not plain and cuts it, and `get` trims one, so either can name another memory. */
function readIdOf(objectId: string): string | undefined {
    const shown = contestMemoryId(objectId);
    const isWhole = shown === objectId || JSON.parse(shown) === objectId;
    return isWhole && objectId.trim() === objectId ? shown : undefined;
}

function formatResult(
    result: KernelMemorySearchResult,
    index: number,
    hasGet: boolean,
    form: FieldForm,
): string {
    const readId = hasGet ? readIdOf(result.objectId) : undefined;
    /** What stands behind the field of `text`: where that is cut, that it is and, where the caller has one, the read of the rest. */
    const named = `${TRUNCATION_MARKER} (eidnara_memory get ${readId} reads more of it)`;
    const isNamed =
        readId !== undefined && Buffer.byteLength(named, "utf8") <= MAX_RENDER_FIELD_BYTES;
    const cutOf = (text: string) =>
        boundDynamicField(text) === text
            ? ""
            : form.behind(` ${isNamed ? named : TRUNCATION_MARKER}`);
    const fieldOf = (text: string) => form.within(boundDynamicField(text)) + cutOf(text);
    const note = result.policyLabel === "stale" ? STALE_ROW_NOTE : LABELED_ROW_NOTE;
    // The ranked route's rows have the tag alone.
    const labeled = result.policyLabel && result.matchType !== "fused" ? ` ${note}` : "";
    if (result.source === "anti_memory") {
        const policy = result.policyLabel
            ? ` status=${boundDynamicField(result.policyLabel)}`
            : " status=active";
        // The rationale renders only in this full-result view; the compact auto-search hint keeps the warning-line field set.
        const rationale = result.rationale ? `\nRationale: ${fieldOf(result.rationale)}` : "";
        return `[${index}] [anti-memory warning] score=${result.score.toFixed(2)} id=${contestMemoryId(result.objectId)} match=${result.matchType}${routeFieldsOf(result)}${policy}${labeled}\n${renderAntiMemoryWarning(result, form)}${rationale}`;
    }
    // Nothing is said of a cut in the rationale behind a stored text that fits: a captured memory's is a record, which most results cut.
    const isFinding = result.category === FINDING_CATEGORY;
    const content =
        result.rationale && !isFinding
            ? `${result.content}\n${result.rationale.slice(0, MAX_RENDER_FIELD_BYTES)}`
            : result.content;
    const source = result.sourceName ? ` source=${boundDynamicField(result.sourceName)}` : "";
    const policy = result.policyLabel ? ` trust=[${boundDynamicField(result.policyLabel)}]` : "";
    // The contest renders on its own line, so a long statement keeps the contesting memory's id and excerpt. The excerpt is bounded and quoted where it is made, so it renders whole with its closing quotation mark.
    const contest = result.contestedBy
        ? `\nContested by ${contestMemoryId(result.contestedBy.memory)}${result.contestedBy.excerpt === undefined ? "" : `: ${result.contestedBy.excerpt}`}`
        : "";
    const evidence =
        isFinding && result.rationale ? `\nEvidence: ${fieldOf(result.rationale)}` : "";
    const state = result.work?.state ? ` state=${result.work.state}` : "";
    const work = result.work ? ` lifetime=current_work${state}` : "";
    const ended =
        result.work?.endedBy === undefined
            ? ""
            : `\nEnded by ${contestMemoryId(result.work.endedBy)}`;
    // The change renders on its own line after the bounded text, so a long statement keeps it.
    const changed =
        result.changedBy === undefined
            ? ""
            : `\nChanged (${result.changedBy.effect})${result.changedBy.memory === undefined ? "" : ` by ${contestMemoryId(result.changedBy.memory)}`}`;
    return `[${index}] [memory] score=${result.score.toFixed(2)} id=${contestMemoryId(result.objectId)} category=${contestMemoryId(result.category)}${source} match=${result.matchType}${routeFieldsOf(result)}${policy}${labeled}${work}\n${form.lines(boundDynamicField(content))}${cutOf(result.content)}${evidence}${contest}${ended}${changed}`;
}

const SECTION_SEPARATOR = "\n\n";

function assemble(sections: readonly string[]): string {
    return sections.join(SECTION_SEPARATOR);
}

/** The tokenizer's whitespace class: ECMAScript WhiteSpace and LineTerminator. */
function isTokenizerWhitespace(code: number): boolean {
    return (
        (code >= 0x09 && code <= 0x0d) ||
        code === 0x20 ||
        code === 0xa0 ||
        code === 0x1680 ||
        (code >= 0x2000 && code <= 0x200a) ||
        code === 0x2028 ||
        code === 0x2029 ||
        code === 0x202f ||
        code === 0x205f ||
        code === 0x3000 ||
        code === 0xfeff
    );
}

/**
 * The tokenizer splits text into pieces and merges bytes only within a piece. A non-whitespace
 * character ends every non-whitespace piece, and a whitespace run followed by other text keeps its
 * last character as a separate piece. When the next section starts with non-whitespace, `section`
 * plus the separator therefore contributes the tokens of its non-whitespace head, of its trailing
 * whitespace run plus one newline as one piece, and of the final newline piece. The result is
 * `null` for a section that is not well-formed.
 */
function separatedTokens(section: string, newlineTokens: number): number | null {
    if (!isWellFormed(section)) return null;
    let head = section.length;
    while (head > 0 && isTokenizerWhitespace(section.charCodeAt(head - 1))) head -= 1;
    if (head === section.length) return estimateTokens(section) + 2 * newlineTokens;
    const headTokens = head === 0 ? 0 : estimateTokens(section.slice(0, head));
    return headTokens + estimateTokens(`${section.slice(head)}\n`) + newlineTokens;
}

/**
 * How many blocks fit, followed by the omission notice where some do not.
 *
 * Sums per-section counts, which equal the assembled count because every section after the lead
 * starts with non-whitespace. The scan stops at the first block that overflows the budget, since
 * no longer candidate and no full text can fit after it. Each kept block adds more tokens than the
 * omission notice can shed, so the first candidate that fits going down is the largest. The result
 * is `null` when a section is not well-formed.
 */
function fitBySections(
    head: readonly string[],
    total: number,
    blockAt: (index: number) => string,
    noticeFor: (omitted: number) => string,
    budget: number,
): number | null {
    const newlineTokens = estimateTokens("\n");
    let used = 0;
    for (const section of head) {
        const tokens = separatedTokens(section, newlineTokens);
        if (tokens === null) return null;
        used += tokens;
    }
    // `prefix[kept]` counts the head and `kept` blocks, each followed by a separator.
    const prefix = [used];
    while (prefix.length < total) {
        const tokens = separatedTokens(blockAt(prefix.length - 1), newlineTokens);
        if (tokens === null) return null;
        if (used + tokens > budget) break;
        used += tokens;
        prefix.push(used);
    }
    if (prefix.length === total) {
        const last = blockAt(total - 1);
        if (!isWellFormed(last)) return null;
        if (used + estimateTokens(last) <= budget) return total;
    }
    for (let kept = prefix.length - 1; kept >= 1; kept -= 1) {
        const notice = estimateTokens(noticeFor(total - kept));
        if ((prefix[kept] as number) + notice <= budget) return kept;
    }
    return 0;
}

/** Text up to this many UTF-16 code units is counted whole first: memory text averages more than 3 code units per token, so such text usually fits. */
const WHOLE_TEXT_UNITS = 3 * MAX_RENDERED_RESULT_TOKENS;

/** Whether the full text fits, counted in one pass. `false` also where it is longer than `WHOLE_TEXT_UNITS`. */
function fitsWhole(
    head: readonly string[],
    total: number,
    blockAt: (index: number) => string,
    budget: number,
): boolean {
    const sections = [...head];
    let units = 0;
    for (const section of head) units += section.length;
    for (let index = 0; index < total; index += 1) {
        const block = blockAt(index);
        units += block.length;
        if (units > WHOLE_TEXT_UNITS) return false;
        sections.push(block);
    }
    return estimateTokens(assemble(sections)) <= budget;
}

/** Counts each assembled candidate whole: the full text, then a binary search over kept prefixes. */
function fitByText(total: number, count: (kept: number) => number, budget: number): number {
    if (count(total) <= budget) return total;
    return binarySearchLargestFit(total - 2, (index) => count(index + 1) <= budget) + 1;
}

export type ExplicitDeliveryReason = "delivered" | "empty-results" | "packer-empty";

/** The `delivered` array contains exactly the results whose complete blocks appear in `text`, in rendered order.
 * */
export interface PackedSearchResults {
    text: string;
    /** `text` in the form that the budget counts ({@link COUNTED}). */
    counted: string;
    delivered: KernelMemorySearchResult[];
    tokenCount: number;
    omittedCount: number;
    reason: ExplicitDeliveryReason;
}

/**
 * The packer appends an omission notice when it excludes result blocks.
 * Empty results and failure to fit any block produce an empty delivery rather than an error.
 * A miss names `projectRoot`, whose memories were searched.
 *
 * `preamble` renders ahead of the results and counts against `budget`, which is less than
 * `MAX_RENDERED_RESULT_TOKENS` where the caller puts something behind them. The marks around the stored
 * texts and the words behind a cut one do not. `tokenCount` is that of `text`, all of them included. A
 * caller without `eidnara_memory` passes `hasGet` as false, and a cut text then names no read. `lead` is what the
 * caller puts ahead of `text`; the choice of the marks looks at it, and nothing else does.
 */
export function packSearchResults(
    query: string,
    results: KernelMemorySearchResult[],
    projectRoot: string,
    preamble?: string,
    budget = MAX_RENDERED_RESULT_TOKENS,
    hasGet = true,
    lead = "",
): PackedSearchResults {
    const boundedQuery = onOneLine(boundDynamicField(query));
    const notes = preamble ? [preamble] : [];
    if (results.length === 0) {
        const text = assemble([
            ...notes,
            `No results found for "${boundedQuery}" in the memories of ${shownFilePath(projectRoot)}.`,
        ]);
        return {
            text,
            counted: text,
            delivered: [],
            tokenCount: estimateTokens(text),
            omittedCount: 0,
            reason: "empty-results",
        };
    }

    const header = `Found ${results.length} result${results.length === 1 ? "" : "s"} for "${boundedQuery}":`;
    const noticeFor = (omitted: number) =>
        `(${omitted} result${omitted === 1 ? "" : "s"} omitted to fit the output budget — refine the query or lower the limit)`;
    const blockAt = (index: number, form: FieldForm): string =>
        formatResult(results[index] as KernelMemorySearchResult, index + 1, hasGet, form);
    const blocks: string[] = [];
    const countedAt = (index: number): string => {
        blocks[index] ??= blockAt(index, COUNTED);
        return blocks[index];
    };
    const head = [...notes, header];
    const total = results.length;
    const textFor = (kept: number, at: (index: number) => string): string => {
        const shown = results.slice(0, kept).map((_, index) => at(index));
        return assemble([...head, ...shown, ...(kept < total ? [noticeFor(total - kept)] : [])]);
    };
    const countedFor = (kept: number) => textFor(kept, countedAt);
    const kept = fitsWhole(head, total, countedAt, budget)
        ? total
        : (fitBySections(head, total, countedAt, noticeFor, budget) ??
          fitByText(total, (most) => estimateTokens(countedFor(most)), budget));
    const counted = countedFor(kept);
    const form = shownForm(lead + counted);
    const text = textFor(kept, (index) => blockAt(index, form));
    return {
        text,
        counted,
        delivered: results.slice(0, kept),
        tokenCount: estimateTokens(text),
        omittedCount: total - kept,
        reason: kept === 0 ? "packer-empty" : "delivered",
    };
}
