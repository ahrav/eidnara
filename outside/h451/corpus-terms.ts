// The build's terms of a query, modelled for ASCII text: `query_terms` of crates/portable-contract/src/rank.rs (lowered,
// split at every character that is neither a letter, a digit nor `_`, pieces under two characters and repeats dropped)
// and the words the default branch's build omits where another term stands (docs/portable-contract.md, "What a build of
// release 1 serves"). The analysis holds this model against the build's own answers before it uses it.
export const OMITTED = new Set("an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(" "));
export function terms(query: string): string[] {
    const all: string[] = [];
    for (const piece of query.toLowerCase().split(/[^a-z0-9_]+/)) if (piece.length >= 2 && !all.includes(piece)) all.push(piece);
    const kept = all.filter((term) => !OMITTED.has(term));
    return kept.length > 0 ? kept : all;
}
/** How many of `wanted` the text holds, as the build counts: a term counts where the lowered text holds it anywhere. */
export function matched(wanted: string[], text: string): number {
    const lowered = text.toLowerCase();
    return wanted.filter((term) => lowered.includes(term)).length;
}
