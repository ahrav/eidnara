// Outside seat h390: for each question of the paraphrase set, the terms it shares with its memory, by the rule of
// `query_terms` in crates/portable-contract/src/rank.rs (lowered, split where a character is neither alphanumeric
// nor `_`, pieces of two UTF-16 units or more, no repeat) and a term found as a substring of the lowered text, with
// and without the 32 stop words of `scan_query` in crates/portable-gateway/src/find.rs. A count by hand of what the
// Find's rule of matching leaves each question, held beside the ranks the runs gave.
import { MEMORIES, QUESTIONS } from "./paraphrase-set";

const STOP_WORDS = new Set(
    "an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(
        " ",
    ),
);

function queryTerms(query: string): string[] {
    const terms: string[] = [];
    for (const piece of query.toLowerCase().split(/[^\p{Alphabetic}\p{N}_]+/u)) {
        if (piece.length >= 2 && !terms.includes(piece)) terms.push(piece);
    }
    return terms;
}

let withoutStops = 0;
let withStops = 0;
for (const [index, [question, target]] of QUESTIONS.entries()) {
    const text = (MEMORIES[target] as string).toLowerCase();
    const terms = queryTerms(question);
    const shared = terms.filter((term) => text.includes(term));
    const kept = shared.filter((term) => !STOP_WORDS.has(term));
    if (kept.length > 0) withoutStops += 1;
    if (shared.length > 0) withStops += 1;
    // How many of the 60 memories hold a kept term: the size of the question's matching set.
    const matching = MEMORIES.filter((memory) =>
        terms.some((term) => !STOP_WORDS.has(term) && memory.toLowerCase().includes(term)),
    ).length;
    console.log(
        `${index + 1}\tkept=[${kept.join(",")}]\tstops_only=[${shared.filter((term) => STOP_WORDS.has(term)).join(",")}]\tmatching_memories=${matching}`,
    );
}
console.log(`questions that share a kept term with their memory: ${withoutStops} of ${QUESTIONS.length}`);
console.log(`questions that share any term with their memory: ${withStops} of ${QUESTIONS.length}`);
