OUTSIDE explore: the crate's and the plugins' reading of a rejected approach's expiry agree on 400,000 generated texts (0 differences)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h583 (explore, fields), for the source's statement O3.1, its clause on expiry. This is the part of my bet that found nothing, written down because a pass is a result for the statement: I expected the two implementations of the expiry rule to disagree on some texts, and they do not.

**What was compared.** The rule that says whether a rejected approach has expired stands twice in the tree, by the tree's own word (`crates/portable-contract/src/expiry.rs`: "the gateway and the daemon's ranked search call it, and the TypeScript plugins apply the rule with their own code"): the Rust function `portable_contract::expired`, and the plugins' `parseAntiMemoryContent` with `antiMemoryExpired` (`packages/opencode-plugin/src/shared/kernel-client/anti-memory.ts`), read as `isServedMemoryDecisionRow` reads them ("an unparseable summary never counts as expired"). Two parsers of one grammar that disagree on one message are a fault class of their own in protocol work (request smuggling comes of it); here a disagreement would show an approach in the plugins' list and search that the gateway's Find and the daemon's ranked search leave out, or the reverse. The tree holds the pair together with 0 named differences on hand-written vectors (`crates/portable-contract/tests/fixtures/plugin-parity.json`); I added a generated set.

**The run.** Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, host x86_64, Bun 1.3.14, Rust 1.98.1. A generator of my own (`outside/h583/fuzz-gen.ts` on the branch `eid-outside/eid-1/outside-h583-fields`, seed 583) writes 400,000 summaries from the rule's grammar with faults laid in: each of the eleven labels and 22 near-labels (another case, a doubled or a no-break space, a zero-width space, a byte-order mark), 27 characters of padding around label and value (the 16 that ECMAScript's `trim` removes and 11 that it does not, U+0085, U+180E, U+200B and U+001C to U+001F among them), 11 line ends (`\n`, `\r\n`, `\r`, U+2028, U+2029, U+0085, vertical tab, form feed), 49 values for `Expires at` (0, 1, leading zeros, 2^53 - 1, 2^53, 2^53 + 1, 2^64 - 1, 2^64, 26 digits, signs, fractions, exponents, hexadecimal, full-width and Arabic-Indic digits, dates, words, a value with a trailing no-break space or line separator), missing and blank required labels, doubled and shuffled lines, a full-width colon, and one random insertion, deletion or doubling of a character in 4 of 100. The plugin's own code gives each summary's verdict at three instants: a millisecond before the expiry it parsed, at it, and at 2^53 - 1 (or at 1, at 1,800,000,000,000 and at 2^53 - 1 where it parsed none). The crate's verdicts on the same bytes and instants come from a test of mine, `crates/portable-contract/tests/h583_differential.rs`.

Commands:

- `bun gen.ts 400000 583 corpus.txt ts-verdicts.txt` printed `{"count":400000,"classes":{"expiry":113556,"none":38303,"throws":248141}}`: 113,556 texts with an expiry that the plugin parses, 38,303 that parse with none, 248,141 that its parse refuses.
- `H583_CORPUS=corpus.txt H583_OUT=rust-verdicts.txt cargo test --locked -p portable-contract --test h583_differential` printed `test h583_verdicts_on_the_generated_set ... ok`.
- `cmp ts-verdicts.txt rust-verdicts.txt` printed nothing: the two files are equal byte for byte, sha256 `d86107907f391d9a2e129e3412ed6a53ec8f74fbd4e4c858dab29eefca27cc4e` each (`outside/h583/fuzz-sha256.txt`). 1,200,000 verdicts, 0 differences; 286,444 lines read `000` and 113,556 read `011`.

**What the pass leaves unestablished.** The set is generated from the grammar that both sides were written to, so a fault that both share is not found by it. It holds the two functions together, not their callers: the instant that each caller passes is its own clock at its own moment (the daemon's at the request's arrival, the gateway's at the start of the budget, the plugin's `Date.now()` when it filters), and a text that is no well-formed UTF-16 was left out, since the store holds UTF-8. One run, one seed.

**What I would change.** Nothing in the code. The pass rests on two copies that are kept equal by hand-written vectors and, now once, by a generated set; the finding OUTSIDE-explore-born-expired proposes that the line be parsed once, when the write is accepted, which would leave one copy.
