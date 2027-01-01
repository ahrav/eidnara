// Seat h495's model of the terms, for ASCII text alone (the corpus holds no other).
// `refTerms` is the reference function's rule, which the contract crate publishes as `query_terms`
// (crates/portable-contract/src/rank.rs): the lowered query split at every character that is neither a letter, a digit
// nor `_`, a piece of fewer than two characters dropped, and a repeat dropped.
// `docTerms` is what the contract's document states for this build ("What a build of release 1 serves"): those terms
// without 32 listed words, where another term stands and the others, joined by spaces, take at most 4,096 bytes.
// `count` is the build's count for a record: how many distinct terms its lowered text holds, inside a longer word too.
export const OMITTED = new Set("an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(" "));

export function refTerms(query: string): string[] {
    const all: string[] = [];
    for (const piece of query.toLowerCase().split(/[^a-z0-9_]+/)) if (piece.length >= 2 && !all.includes(piece)) all.push(piece);
    return all;
}

export function docTerms(query: string): string[] {
    const all = refTerms(query);
    const kept = all.filter((term) => !OMITTED.has(term));
    return kept.length === 0 || kept.join(" ").length > 4096 ? all : kept;
}

export function count(loweredText: string, terms: string[]): number {
    let held = 0;
    for (const term of terms) if (loweredText.includes(term)) held += 1;
    return held;
}
