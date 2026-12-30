OUTSIDE use: a prototype: the line that stands for a transient result says that its output is not kept (23 lines; 21 of 58 requests in Pi then hold the words)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h311 (use, usability), host x86_64. The prototype of change (1) of `OUTSIDE-use-agent-not-told-result-withheld.md`, which I had not built when I filed that finding. It stands as one commit, `41811d14e`, on my branch `eid-outside/eid-1/outside-h311-usability`, on top of origin/main `2879a1446`; no pull request.

**The change.** `shown_outcome` (`crates/daemon/src/tool_outcome.rs`) gives a transient result its status, its size and the fixed words `; output not kept`, where the tip ends at the size. Four files, 23 insertions and 16 deletions: the function and its test, six expected lines of `crates/daemon/src/transient_tests.rs`, and the one sentence each of `docs/host-wire-protocol.md` and `docs/compression-fidelity.md` that states the line. The words are fixed, so nothing of a result is written by them. The summarizer's system prompt is as it was.

**Measured, tip against prototype**, the walks `pi-L` and `oc-L` of table 1 (a listed tool, a window of 200,000 tokens, a scripted model, the fixture daemon in release profile), once each on the prototype's build with both plugins built again (`~/research/outside/h311/run/proto/`):

| | Pi, tip | Pi, prototype | OpenCode, tip | OpenCode, prototype |
|---|---|---|---|---|
| requests of the session's model that hold "output not kept" | 0 of 58 | 21 of 58 | 0 of 60 | 21 of 60 |
| the history behind `/eidnara-wrapup` (row 14) | "… TC: probe; completed; bytes=69 / …" | "… TC: probe; completed; bytes=69; output not kept / …" | "TC: probe; completed; bytes=69 / …" | "TC: probe; completed; bytes=69; output not kept / …" |
| what the summarizer was shown of the failing command and of the file read | "TC: bash(cat fail.txt; exit 3); error; bytes=65", "TC: read(ledger.txt); completed; bytes=27" | each with "; output not kept" behind it | "TC: read(…/ledger.txt); completed; bytes=187" | "…; bytes=193; output not kept" (the path is longer in this run) |
| `eidnara_search` for the result's own word (row 17) | "No results found for "zq311p05x" in the memories of <project>." | the same | the same | the same |
| `eidnara_search` with ordinary words (row 18) | the summaries read "TC: probe; completed; bytes=69" | "[messages 1-14] … TC: probe; completed; bytes=69; output not kept / …" | as Pi | as Pi |
| the search hint (row 19) | none | none | none | none |
| every other compared fact of the walk (16 acts a harness) | | 16 of 16 equal to the tip's | | 15 of 16; the one is the words in the request behind OpenCode's own compaction, which differs between two runs of the tip as well |

So rows 14, 15, 16, 18, 21 and Pi's 22 of the table change from a size with no cause to a size with the cause beside it, in the history, in a resumed session and in the search's answer. Rows 17 and 24 (a search for the result's own word finds nothing and says "in the memories"), row 19 (no hint) and rows 5 and 20 (the status names no list) stay as they are; the prototype does not touch them.

**Checks.** `cargo test -p daemon --lib --locked -- --test-threads=32`: 4,539 passed, 0 failed, 19 ignored. With the words taken out of the function again and the tests left as changed: `tool_outcome::digest_tests::a_transient_outcome_is_the_status_the_size_and_the_word_that_its_text_is_not_kept` and `tests::transient_tests::a_listed_tools_result_is_stored_in_no_row` fail, so the two reject the line that ends at the size. `cargo fmt --check` and `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` are clean; `bun scripts/check-doc-anchors.ts HEAD^1` prints "doc anchors: no citation fails"; `cargo test -p host-runtime --lib -- wire_digest` and the plugin's `compatibility.test.ts` pass.

**What it costs, and what I met.** The sentence in `docs/host-wire-protocol.md` changes, and the wire word is the digest of that document: on my first run of the prototype's daemon under the plugins that I had built before, every act failed with "Session status is unavailable: no route was asked for: daemon is of another build: its wire word is not this build's", until `bun run build` had built the plugins again. That is the price of any change of that document and not of this one, but a change that only rewords a line for the summarizer pays it too. Each shown transient result is 18 bytes longer. Summaries stored before the change keep the old line.

**What a pass leaves unestablished.** No real summarizer and no real agent read the words: the fixture's summarizer repeats its input, so that the words reach the history is shown, and what a model writes from them or does with them is not. The prompt's `TC:` rule still names no result without text; one sentence there would explain the words, and I left the prompt alone because the fidelity replay tests take a digest of what a summarizer is sent. One run a harness on the prototype. The e2e suite, the evaluators and the other crates' tests I did not run.

**What I would do with it.** Take the one string and its two test changes as they are, add the sentence to the summarizer's prompt in the same change with whatever the fidelity evaluation asks for a changed prompt, and leave rows 17, 19 and 5 to their own tickets (the search's sentence; seat h276's status line).
