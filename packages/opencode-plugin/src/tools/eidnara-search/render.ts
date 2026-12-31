/**
 * This module renders explicit `eidnara_search` output under a token budget.
 *
 * The renderer bounds each dynamic result field to `MAX_RENDER_FIELD_BYTES` of valid UTF-8 before tokenization, and
 * indents the further lines of a stored text behind that cut, outside the bound.
 * Packing retains a ranked prefix of complete result blocks under `MAX_RENDERED_RESULT_TOKENS`.
 */

import { shownFilePath } from "../../config/schema/eidnara";
import { estimateTokens } from "../../shared/token-estimator";
import { FINDING_CATEGORY } from "../eidnara-memory/constants";
import {
    binarySearchLargestFit,
    boundDynamicField,
    boundStoredText,
    continueLines,
    isWellFormed,
    MAX_RENDER_FIELD_BYTES,
    MAX_RENDERED_RESULT_TOKENS,
    renderAntiMemoryWarningLine,
} from "./bounds";
import { LABELED_ROW_NOTE, STALE_ROW_NOTE } from "./constants";
import {
    type AntiMemorySearchResult,
    contestMemoryId,
    type KernelMemorySearchResult,
} from "./kernel-memory-search";
import { type FoundSummaries, UNASKED, UNSEARCHED } from "./session-summaries";

export function renderAntiMemoryWarning(result: AntiMemorySearchResult): string {
    return renderAntiMemoryWarningLine({
        trigger: result.trigger,
        rejectedStrategy: result.rejectedStrategy,
        rejectionReason: result.rejectionReason,
        saferAlternative: result.saferAlternative,
        boundField: (text) => continueLines(boundDynamicField(text)),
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

function formatResult(result: KernelMemorySearchResult, index: number, hasGet: boolean): string {
    const readId = hasGet ? readIdOf(result.objectId) : undefined;
    const note = result.policyLabel === "stale" ? STALE_ROW_NOTE : LABELED_ROW_NOTE;
    // The ranked route's rows have the tag alone.
    const labeled = result.policyLabel && result.matchType !== "fused" ? ` ${note}` : "";
    if (result.source === "anti_memory") {
        const policy = result.policyLabel
            ? ` status=${boundDynamicField(result.policyLabel)}`
            : " status=active";
        // The rationale renders only in this full-result view; the compact auto-search hint keeps the warning-line field set.
        const rationale = result.rationale
            ? `\nRationale: ${continueLines(boundStoredText(result.rationale, readId))}`
            : "";
        return `[${index}] [anti-memory warning] score=${result.score.toFixed(2)} id=${contestMemoryId(result.objectId)} match=${result.matchType}${routeFieldsOf(result)}${policy}${labeled}\n${renderAntiMemoryWarning(result)}${rationale}`;
    }
    // A cut of the rationale behind a stored text that fits stays unmarked, so a pasted block that fills the field keeps its closing fence.
    const isFinding = result.category === FINDING_CATEGORY;
    const stored = boundStoredText(result.content, readId);
    const content =
        stored === result.content && result.rationale && !isFinding
            ? boundDynamicField(`${stored}\n${result.rationale.slice(0, MAX_RENDER_FIELD_BYTES)}`)
            : stored;
    const source = result.sourceName ? ` source=${boundDynamicField(result.sourceName)}` : "";
    const policy = result.policyLabel ? ` trust=[${boundDynamicField(result.policyLabel)}]` : "";
    // The contest renders on its own line, so a long statement keeps the contesting memory's id and excerpt. The excerpt is bounded and quoted where it is made, so it renders whole with its closing quotation mark.
    const contest = result.contestedBy
        ? `\nContested by ${contestMemoryId(result.contestedBy.memory)}${result.contestedBy.excerpt === undefined ? "" : `: ${result.contestedBy.excerpt}`}`
        : "";
    const evidence =
        isFinding && result.rationale
            ? `\nEvidence: ${continueLines(boundStoredText(result.rationale, readId))}`
            : "";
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
    return `[${index}] [memory] score=${result.score.toFixed(2)} id=${contestMemoryId(result.objectId)} category=${contestMemoryId(result.category)}${source} match=${result.matchType}${routeFieldsOf(result)}${policy}${labeled}${work}\n  ${continueLines(content)}${evidence}${contest}${ended}${changed}`;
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

/** `kept` result blocks render, followed by the omission notice when `kept` is below the result count. */
interface Fit {
    kept: number;
    tokenCount: number;
}

/**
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
): Fit | null {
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
        const tokenCount = used + estimateTokens(last);
        if (tokenCount <= budget) return { kept: total, tokenCount };
    }
    for (let kept = prefix.length - 1; kept >= 1; kept -= 1) {
        const tokenCount = (prefix[kept] as number) + estimateTokens(noticeFor(total - kept));
        if (tokenCount <= budget) return { kept, tokenCount };
    }
    return { kept: 0, tokenCount: (prefix[0] as number) + estimateTokens(noticeFor(total)) };
}

/** Text up to this many UTF-16 code units is counted whole first: memory text averages more than 3 code units per token, so such text usually fits. */
const WHOLE_TEXT_UNITS = 3 * MAX_RENDERED_RESULT_TOKENS;

/** Counts the full text in one pass when it is short enough to fit. The result is `null` when the text is longer than `WHOLE_TEXT_UNITS` or its count exceeds the budget. */
function fitWhole(
    head: readonly string[],
    total: number,
    blockAt: (index: number) => string,
    budget: number,
): { text: string; tokenCount: number } | null {
    const sections = [...head];
    let units = 0;
    for (const section of head) units += section.length;
    for (let index = 0; index < total; index += 1) {
        const block = blockAt(index);
        units += block.length;
        if (units > WHOLE_TEXT_UNITS) return null;
        sections.push(block);
    }
    const text = assemble(sections);
    const tokenCount = estimateTokens(text);
    return tokenCount <= budget ? { text, tokenCount } : null;
}

/** Counts each assembled candidate whole: the full text, then a binary search over kept prefixes. */
function fitByText(total: number, count: (kept: number) => number, budget: number): Fit {
    const fullTokens = count(total);
    if (fullTokens <= budget) return { kept: total, tokenCount: fullTokens };
    let fit: Fit = { kept: 0, tokenCount: -1 };
    binarySearchLargestFit(total - 2, (index) => {
        const tokenCount = count(index + 1);
        if (tokenCount > budget) return false;
        fit = { kept: index + 1, tokenCount };
        return true;
    });
    return fit.tokenCount < 0 ? { kept: 0, tokenCount: count(0) } : fit;
}

export type ExplicitDeliveryReason = "delivered" | "empty-results" | "packer-empty";

/** The `delivered` array contains exactly the results whose complete blocks appear in `text`, in rendered order.
 * */
export interface PackedSearchResults {
    text: string;
    delivered: KernelMemorySearchResult[];
    tokenCount: number;
    omittedCount: number;
    reason: ExplicitDeliveryReason;
}

/** The line of an answer with no memory in it. `wordless` is what the summaries gave for a query with no word that the scan looks for: they look for one character too. */
function missLine(query: string, projectRoot: string, wordless?: FoundSummaries): string {
    if (query === "") {
        return "No query given: no memory of this project was found among the rows read.";
    }
    if (wordless === undefined) {
        return `No results found for "${query}" in the memories of ${shownFilePath(projectRoot)}.`;
    }
    const advice = "Send a longer word, or no query for the project's newest memories.";
    if (wordless === UNASKED) {
        return `No results: ${query} holds no word that the search can match. ${advice}`;
    }
    const memories = `The memories were not compared: ${query} holds no word that their search can match. ${advice}`;
    if ("hasFailed" in wordless) return `${UNSEARCHED} ${memories}`;
    if (wordless.length > 0) return memories;
    return `The summaries of this session do not hold ${query}. ${memories}`;
}

/**
 * The packer appends an omission notice when it excludes result blocks.
 * Empty results and failure to fit any block produce an empty delivery rather than an error.
 * A miss names `projectRoot`, whose memories were searched, unless the query is empty or `wordless` is given. The empty
 * `query` stands for a call with none, whose results are the newest memories.
 *
 * `preamble` renders ahead of the results and counts against `budget`, which is less than
 * `MAX_RENDERED_RESULT_TOKENS` where the caller puts something behind them. `tokenCount` includes
 * `preamble` and all rendered result content. A caller without `eidnara_memory` passes `hasGet` as
 * false, and a cut text then names no read.
 */
export function packSearchResults(
    query: string,
    results: KernelMemorySearchResult[],
    projectRoot: string,
    preamble?: string,
    budget = MAX_RENDERED_RESULT_TOKENS,
    hasGet = true,
    wordless?: FoundSummaries,
): PackedSearchResults {
    const boundedQuery = continueLines(boundDynamicField(query), " ");
    const lead = preamble ? [preamble] : [];
    if (results.length === 0) {
        const text = assemble([...lead, missLine(boundedQuery, projectRoot, wordless)]);
        return {
            text,
            delivered: [],
            tokenCount: estimateTokens(text),
            omittedCount: 0,
            reason: "empty-results",
        };
    }

    const header =
        query === ""
            ? "No query given: memories of this project, newest first, those known to be marked stale last."
            : `Found ${results.length} result${results.length === 1 ? "" : "s"} for "${boundedQuery}":`;
    const noticeFor = (omitted: number) =>
        `(${omitted} result${omitted === 1 ? "" : "s"} omitted to fit the output budget — refine the query or lower the limit)`;
    const blocks: string[] = [];
    const blockAt = (index: number): string => {
        const result = results[index] as KernelMemorySearchResult;
        blocks[index] ??= formatResult(result, index + 1, hasGet);
        return blocks[index];
    };
    const sectionsFor = (kept: number): string[] => {
        const sections = [...lead, header];
        for (let index = 0; index < kept; index += 1) sections.push(blockAt(index));
        if (kept < results.length) sections.push(noticeFor(results.length - kept));
        return sections;
    };
    const whole = fitWhole([...lead, header], results.length, blockAt, budget);
    if (whole) {
        return {
            text: whole.text,
            delivered: [...results],
            tokenCount: whole.tokenCount,
            omittedCount: 0,
            reason: "delivered",
        };
    }
    const fit =
        fitBySections([...lead, header], results.length, blockAt, noticeFor, budget) ??
        fitByText(results.length, (kept) => estimateTokens(assemble(sectionsFor(kept))), budget);
    return {
        text: assemble(sectionsFor(fit.kept)),
        delivered: results.slice(0, fit.kept),
        tokenCount: fit.tokenCount,
        omittedCount: results.length - fit.kept,
        reason: fit.kept === 0 ? "packer-empty" : "delivered",
    };
}
