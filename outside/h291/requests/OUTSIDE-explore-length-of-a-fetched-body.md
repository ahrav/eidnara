OUTSIDE explore: the two rules for content that must not be kept differ in one datum: a `reference` source keeps no length of content, and a transient tool's result is shown to the summarizer as `bytes=N`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

A finding by reading, with one run of the repository's own test; the lead may rule that it is no gap. Seat h291 (explore, fields), statement O3.2, the lead's point "a capture that quotes a fetched document into memory". Read at the default branch's tip `64398ec5b`; the run on the branch's head `5b522ae32` (the files read and the test are the tip's, unchanged), debug build, x86_64:

    cargo test --locked -p daemon --lib transient_tests::the_boundary_is_shown -- --nocapture
    test tests::transient_tests::the_boundary_is_shown_the_status_and_the_size_of_a_transient_result ... ok
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4552 filtered out; finished in 0.02s

(22:19 UTC on 29 December, `~/research/outside/transient-lib-test.log`.) The test holds that for a tool on the user's list of transient tools the summarizer is shown `completed; bytes=36` in the place of a result of 36 bytes ("amber lantern folds seven quiet maps"), and the text for a tool that is not listed.

**What the two rules say.** The contract, of the class a reference source has: "Of a `reference` source a provider keeps identifiers and the metadata the host permits, and no content, no length of content and no digest of content" (`docs/portable-contract.md`, lines 1497 to 1498). The README, of the one switch a person has for a tool whose result must not be kept: "Eidnara writes no text and no digest of such a tool's result [...] It keeps the call with its arguments as it keeps any call, whether the call failed, and how long the result was, and a summary can say that much" (lines 1586 to 1589), and the module's own page: "Its tag row, where it mints one, keeps its kind, its place and its count of tokens [...] and the summarizer is shown its call, its status and its size" (`crates/daemon/src/transient.rs`).

**Why it bears on O3.2.** The statement speaks of the store, and its second half sends the reader to the host for the body. In a Pi or an OpenCode session the host's fetch is a tool, and the body comes back as that tool's result into a session whose history, summaries and captures the same data root keeps. Three states of one document that the host holds as a reference:

| The fetch tool in the user's file | What the data root holds of the fetched body | Source |
| --- | --- | --- |
| not listed | the text, by every road that keeps a tool's result (history, summary, capture) | the README's sentence above read backwards; h264, h235 and h284 walked these roads and I did not |
| listed under `retention.transient_tools` | no text and no digest; the call with its arguments (the document's identifier), its status, and the result's size: `bytes=N` to the summarizer, a count of tokens in the tag row | the README, `transient.rs`, the test above |
| the reference itself, in the provider | the identifier, the revision, the handed fields; no length | the prototype's scan, `OUTSIDE-explore-table-cases.md` |

So a host that does everything right (a reference in the provider, the fetch tool on the transient list) still leaves the body's length under the data root, by the road the product documents, and a host that forgets the list leaves the body. Neither rule names the other: the contract's Bind tells a host the class of a source and nothing of a harness's list, and the README's list is the user's own file, which a host cannot write ("user file only").

**Is it a breach.** Not of the contract: "A retention class says what a provider keeps, and nothing of what a host or a harness keeps itself" (line 1500). It is a gap between the contract's class and the owner's statement as the lead words it, which says "alone in the store": the size of a document is neither an identifier nor metadata that the host permitted.

**What I would change.** One of two, the lead's to choose. (a) A sentence in each document that names the pair: in the contract's host duties, "a host that fetches a reference's record through a tool of a harness that Eidnara is installed in has that tool on the user's list of transient tools, or Eidnara keeps the result as it keeps any"; in the README's paragraph on transient tools, that the size of a result is kept and shown to the summarizer, as it says today, with the word that a reference's class does not cover it. (b) Where the size itself is held to be content's length: the boundary shows the summarizer `completed` alone for a listed tool (the rendering in `crates/daemon/src/boundary.rs`; the test above turns), and the tag row's count of tokens needs a ruling of its own, since the fold's budget reads it. I built neither.

**Limits.** A reading of three texts and one existing test at one commit; no harness was run by me, so the first row rests on the README's own sentence and on other seats' walks, and I did not look for the size in a stored summary.
