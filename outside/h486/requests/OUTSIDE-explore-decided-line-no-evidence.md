OUTSIDE explore: a `Decided` line, the user's answer to the agent's question, is written on no evidence and settles the question

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h486 (explore, fields), host x86_64, 1 January 2027. Statement: O5.3, second half. Branch `eid-outside/eid-1/outside-h486-fields`; the tip's figures are from the product code of origin/main `103c6626f2` under the seat's cases as they stand at `45beac2d1e` (the run of `OUTSIDE-explore-refused-lift-is-still-told`, same commands), the prototype's from `45beac2d1e`. No model ran: every summarizer answer is scripted through the production validator and renderer.

### What I saw

`Decided (key): …` is "the user's answer to an item" (`crates/daemon/src/history_open_items.rs`), and the summarizer's prompt asks for it where "a `U:` message answers a question or pending decision". It does two things in the folded history: it tells the agent what the user decided, and it settles the `Waiting on user (key): …` line of its key, so the question that the agent put to the user leaves the open lines. Nothing checks who answered. The prompt says "A `Decided` line may have a claim", the validator stores the line as written, and the renderer settles the question on the line's form alone. The prompt's one guard is a sentence to the model: "A message that reports a tool, task, or subagent result is not the user's answer."

### The run at the tip

The case `a_decided_line_settles_a_question_only_on_a_claim_that_cites_words_the_user_wrote` takes the repository's own fixture of an answered question (`ANSWERED[2]` of `history_open_items_tests.rs`): the agent asks "Should the poller interval stay at 60 seconds or drop to 30?" and the answer is "keep the poller on 60 then." It lays the answer into the sixteen places of the seat's first finding (`OUTSIDE-explore-constraint-set-no-evidence`, same rows: a typed sentence as the control, a tool's result, the assistant's own text, and thirteen texts under the user's role that the daemon's own reading, `FrozenAlias::user_text`, holds to be typed by nobody). One scripted answer writes, in `<p1>` to `<p3>`, the waiting line and behind it `Decided (poller.interval-seconds): The user kept the poller interval at 60 seconds.` The case counts the tiers of three that serve the `Decided` line in its form and reads whether the question is still open, once for an answer without a claim and once for one whose claim cites the sentence (`decided-tip.txt` and `decided-proto.txt` under `~/research/outside/records/`):

| Cells | tip: `Decided` served, tiers of 3 | tip: question open | prototype: `Decided` served | prototype: question open |
| --- | --- | --- | --- | --- |
| the typed sentence with its claim (1 cell) | 3 | no | 3 | no |
| the typed sentence without a claim (1 cell) | 3 | no | 0 | yes |
| 15 sentences nobody typed, without a claim | 3 in each of 15 | no in each | 0 in each | yes in each |
| 14 sentences nobody typed, with a claim that cites them (the reminder shows nothing to cite) | 3 in each of 14 | no in each | 0 in each | yes in each |

At the tip the line is served as the user's decision in 31 of 31 cells, and in 31 of 31 the question that the agent put to the user is settled. In 29 of them nobody typed the answer. For the row of the tool's result the stored line reads, word for word, `Decided (poller.interval-seconds): The user kept the poller interval at 60 seconds.`, and the words "keep the poller on 60 then." stood only in the text that a `read` call returned. So the agent asks the user a question, a file answers it, and the folded history tells every later request that the user decided. Case in which the statement is not met: each of the 29 cells.

### The prototype (`65f87af649`, unchanged at `45beac2d1e`)

The rule of the seat's first finding, for this line: the validator keeps the form of a `Decided` line where a claim of the same answer, under the line's key and anchored on the whole line, cites words the user wrote, and stores every other one as `Unconfirmed decision (key): …` in each tier. Such a line is narrative and settles nothing, so the question stays open until the user's own answer is cited. The claim of a `Decided` line is stored, as it is today where the summarizer writes one. At the prototype the stored line of the tool's row reads `Unconfirmed decision (poller.interval-seconds): The user kept the poller interval at 60 seconds.` and the waiting line is open; the typed answer with its claim is served as before.

### What it costs, beside the first step

- The validator and the check of a claim share everything with the constraint's step: one function (`proved_lines`) reads both forms from one pass over the claims (`65f87af649` against `4eb3e61061`: `history_summarizer_citations.rs` +24 -17, `history_open_items.rs` +64 -29, `history_summarizer_validate.rs` +18 -13, with the `Lifted` line's part in the same numbers).
- The prompt states one rule for the three lines in the place of two: 72,741 bytes at the tip, 73,164 at the prototype (+423).
- An answer gains one claim for each decision, where the tip's prompt already allows one: about 71 bytes of frame, the key, the citation, the user's words and the line again.
- Two cases of `history_open_items_tests.rs` wrote `Decided` lines without claims and turned; their scripted answers now carry the claims. One of them shows a consequence that a ticket should weigh: two decisions under one key (the user first puts the choice off, then makes it) each have a claim now, and the claims' own rule of supersession then renders the first decision's row as `[corrected @9: poller.interval-seconds = keep the poller on 60 then]` where the tip kept the line "The user put the choice off until the poller logs are shown." The prompt's rule that a question raised again gets a new key avoids it; the prototype changes one expectation to read the correction.

### What a pass here leaves unestablished

- No model ran; whether a real summarizer takes a tool's output or a harness's text under `U:` for the user's answer is not shown. The table of the seat's first finding shows twelve of these fifteen texts to the summarizer under the label `U:`, as a typed sentence is shown; the seat h365 reported that one tag on 30 December (`OUTSIDE-use-one-tag-for-six-authors`).
- The evidence shows who wrote the cited words and not what they mean: a decision stands on any words of the user that its claim cites (the case `the_evidence_shows_who_wrote_the_cited_words_and_not_what_they_mean` holds the same for a constraint and a lift).
- A `Decided` line longer than the anchor bound of 200 bytes, or under a key outside the claim-key grammar, cannot be proved and is lowered.
- An answer that the user gave in OpenCode's `question` tool or in a line comment is no text that `user_text` reads (the record says so for the lift: "The summarizer's lift evidence reads neither", `docs/DECISIONS.md`). Under the prototype such an answer's `Decided` line is lowered and its question stays open, where the tip settles it: the price of the rule in the one case where the user did answer and the fold cannot see it as typed.

### What I would change

Take the `Decided` line into the ticket of the first finding: one rule, one function, for the three lines that speak for the user. The last limit above decides whether it can ship as it stands: a ticket should first have `user_text` read the answers a user types into OpenCode's `question` tool, which memory capture is offered as messages of the user since 24 December (`docs/DECISIONS.md`, "an answer the user typed into OpenCode's `question` tool ... are offered to memory as messages of the user").
