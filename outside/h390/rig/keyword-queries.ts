/**
 * Outside seat h390: four sets of keyword queries over the repository's 60 memories, made by rule and not by hand, for
 * the query the tool mode's own description asks a model for ("A few distinctive words that the record's text would
 * hold"). Each set has one query for each memory, whose target is that memory.
 *
 * A word is a piece of the memory's lowered text between characters that are neither alphanumeric nor `_`, four
 * characters or longer, that is none of the Find's 32 stop words. Its frequency is the number of the 60 memories whose
 * lowered text holds it as a substring, which is the Find's rule of matching.
 * - `rarest_3`: the memory's three words of the lowest frequency, the earlier word first among equals: the best case
 *   for a search by words.
 * - `rarest_1`: the first of those three alone.
 * - `middle_2`: the two words in the middle of the memory's words laid in the order of their frequency (the lower
 *   middle and the word behind it).
 * - `commonest_2`: the memory's two words of the highest frequency, the earlier first among equals: words that the
 *   record holds and many others hold too.
 */
import { MEMORIES } from "./paraphrase-set";

const STOP_WORDS = new Set(
    "an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(
        " ",
    ),
);

const LOWERED = MEMORIES.map((memory) => memory.toLowerCase());

function words(text: string): string[] {
    const found: string[] = [];
    for (const piece of text.split(/[^\p{Alphabetic}\p{N}_]+/u)) {
        if (piece.length >= 4 && !STOP_WORDS.has(piece) && !found.includes(piece)) found.push(piece);
    }
    return found;
}

const frequency = (word: string) => LOWERED.filter((text) => text.includes(word)).length;

function ordered(text: string, rarestFirst: boolean): string[] {
    return words(text)
        .map((word, position) => ({ word, position, held: frequency(word) }))
        .sort((one, other) =>
            one.held === other.held
                ? one.position - other.position
                : rarestFirst
                  ? one.held - other.held
                  : other.held - one.held,
        )
        .map(({ word }) => word);
}

type Query = readonly [string, number];

export const KEYWORD_SETS: Record<string, readonly Query[]> = {
    rarest_3: LOWERED.map((text, index) => [ordered(text, true).slice(0, 3).join(" "), index]),
    rarest_1: LOWERED.map((text, index) => [ordered(text, true)[0] ?? "", index]),
    commonest_2: LOWERED.map((text, index) => [ordered(text, false).slice(0, 2).join(" "), index]),
    middle_2: LOWERED.map((text, index) => {
        const byFrequency = ordered(text, true);
        const at = Math.max(0, Math.floor((byFrequency.length - 1) / 2));
        return [byFrequency.slice(at, at + 2).join(" "), index];
    }),
};

if (import.meta.main) {
    for (const [name, queries] of Object.entries(KEYWORD_SETS)) {
        for (const [query, target] of queries) console.log(`${name}\t${target}\t${query}`);
    }
}
