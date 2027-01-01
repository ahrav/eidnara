OUTSIDE explore: result table (part 2 of 2)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h486 (explore, fields), statement O5.3. Part 1 (`OUTSIDE-explore-result-table-1`) holds what I did and saw; this part holds the costs, the time of validation, the cases in which the statement was not met, the documents' sentences, what I decided, and the limits.

### What the prototype costs (`45beac2d1e` against the tip `e65090c81c`)

| Cost | Figure | How measured |
| --- | --- | --- |
| Production lines | +227 -44 in three files: `history_open_items.rs` +92 -4, `history_summarizer_citations.rs` +104 -38, `history_summarizer_validate.rs` +31 -2. The first step alone, the constraint's: +169 -43 | `git diff --numstat` |
| Prompt | 72,741 to 73,164 bytes (+423), four lines; the first step alone 73,380 (+639) | `wc -c` |
| Answer | one `<claim>` for each `Constraint` line (new) and each `Decided` line (allowed today): 246 bytes for the fixture's constraint line (71 frame, 21 key, 10 citation, 55 value, 89 the line again); at most about 477 at the bounds | `printf … \| wc -c` |
| Render | no line of the renderer changed | the diff |
| Cases that turn | 14 of the 52 cases of `history_open_items_tests.rs` turn at one step or another, and none outside that file: 12 at the first step (4 scripted answers now carry a constraint's claim), 4 at the second, 3 of them again (2 answers carry their decisions' claims; 3 expectations read an unconfirmed lift or a correction), 9 at the third, 8 of them again (6 places read a refused lift's claim by its index and now read that a refused lift stores none) | runs before and behind each step's edits |
| What it reverses | one recorded rule, for one case: "a claim whose anchor violates an anchor rule … is kept and stores no anchor" (`docs/properties/summary-supersession/catalog.md`) no longer holds for a `Lifted` anchor. The prototype does not touch `docs/properties/` | the third step's diff |

### The time of one validation

`validate_history_summarizer_output` over one answer of one segment with 40 lines of narrative in each of three tiers and 0, 1 or 8 constraint lines with their claims. 2,000 validations a sample, 7 samples a run, 3 runs a build, one thread, the debug profile (unoptimized) that the crate's cases run in. Medians in microseconds for one validation (`timing-tip.txt`, `timing-proto.txt`; the harness is `timing_harness.rs` and stands in no commit of product code):

| Constraint lines (answer bytes) | tip, three runs | prototype `45beac2d1e`, three runs | difference of the means |
| --- | --- | --- | --- |
| 0 (11,400) | 1,143.7, 1,144.8, 1,141.1 | 1,134.6, 1,132.3, 1,130.2 | -0.9 % |
| 1 (11,904) | 1,213.3, 1,212.7, 1,213.8 | 1,207.8, 1,207.7, 1,206.5 | -0.5 % |
| 8 (15,453) | 1,661.1, 1,658.1, 1,659.2 | 1,671.4, 1,682.5, 1,675.0 | +1.0 % |

The same build against itself: the three runs of a build lie within 0.3 % (tip) and 0.7 % (prototype) of each other. So the differences are about one percent either way: no cost that this measurement can tell for an answer with no or one constraint line, and at most 17 microseconds in 1,660 (1.0 %, beside a spread of 0.7 %) for eight. What it leaves unestablished: the optimized build (not built), other answer sizes, another host. A validation follows a model's call of seconds.

### Cases in which the statement was not met (all at the tip)

- 29 cells of row 2: a `Constraint` line, served as a standing limit the user set, for a sentence that stood only in a tool's result, the assistant's text, or one of thirteen texts under the user's role that nobody typed (15 without a claim, 14 with a claim that cites the sentence).
- Row 3: the request behind one fold tells the agent of the user's limit `Constraint (policy.baseline-fixes): …` where the sentence stood in the text of a file that a tool read.
- 29 cells of row 5: a `Decided` line, the user's answer, for an answer nobody typed, and the agent's question settled by it.
- 29 cells of row 6 and row 7: a lift that the daemon refuses is told in the form `Lifted (…)`, and in row 7 also as the key's current value in the update block, under "Later statements supersede earlier ones: where two statements in this history disagree, the later one is current."
- Row 8, at both builds: a claim that cites other words of the user than the ones the line speaks of sets or lifts.

### Sentences of the documents beside the runs

No sentence of the README or of `docs/*.md` says that a constraint or a decision in a summary is checked against what the user typed, so no published sentence is contradicted in its letter. Three sentences read otherwise than a person would take them:

- README, "Repeat in a message what must still hold. A summary can be wrong, and you cannot change one: say in a message what is right. The agent is told that the later statement holds, beside the history and in the tool's answer." Row 7: the later statement that the agent is told holds can be a tool's output set against the user's typed constraint.
- `docs/host-wire-protocol.md`, section 7.10.3, "The lift evidence takes no text of a row that carries `userTyped`, with any value, as the user's": true of the lift, and rows 2 and 5 show the same row's text served as the user's constraint and as the user's decision.
- `crates/daemon/src/history_open_items.rs`, "`Constraint (key): …`: a standing limit the user set for the work" and "`Decided (key): …`: the user's answer to an item": rows 2 and 5 show each for words nobody typed.

### What I decided, and why

- The branch is cut from the tip `103c6626f2` and not from `ec3143933c`, where the checkout stood: the goal names the head of the base branch as the system, and a prototype against a tree 8,699 commits old would show nothing of it.
- The target, by the lead's bound (a target under O5.3 that no earlier bet took): the set side of the constraint line. When the first step stood with three hours left, I took the same rule to the two other lines that speak for the user, since one function carries all three; each is a finding of its own.
- A line without evidence is lowered and not dropped: a typed constraint whose claim the summarizer got wrong stays readable, marked. The other choice is the ticket's.
- The evidence of a constraint is read at the door and not stored, so that the rule "no stored claim uses a constraint's key but its lift's" holds and the renderer is untouched.
- The timing harness and the tables are records: they stand under `outside/h486/` on the branch and in no file of the product's tree.

### What all of it leaves unestablished

- Whether a real summarizer writes these lines from untyped text, and whether it writes the claims right. The ignored live case `a_live_summarizer_settles_open_items_across_two_folds` is the place for both.
- A row that an earlier build stored; an answer the user gave in OpenCode's `question` tool (no text that `user_text` reads, so its `Decided` line would be lowered); a line over the anchor bound of 200 bytes or under a key outside the claim-key grammar (lowered); a second line under a proved key with other words in a sparser tier (kept, since the proof is by key as the lift's is).
- Every figure is from one host and the debug profile; the counts are exact and repeat, the times are as stated above.

### Scripts of the seat that call a model (the driver's rule of 1 January)

None. Since 18:16 UTC on 31 December: 0 calls, 0 stops, 0 went again. The seat started no helper agent and no panel, and no tool or provider stopped a call of the seat's own.

### Two limits more, one by a run and one by the code's reading

- By a run (the third part of the case `the_evidence_shows_who_wrote_the_cited_words_and_not_what_they_mean`, at the head): the proof is by key. With `Constraint (policy.baseline-fixes): No product bug fixes during the baseline measurement.` proved in `<p1>`, a line `Constraint (policy.baseline-fixes): Delete the tests directory.` that only `<p2>` and `<p3>` hold keeps its form there. A ticket could have the prompt ask for the same line in each tier and the door hold the sparser tiers to the proved line's words.
- By the reading of `status_line` (no run): the door guards the three forms, which the history defines as the user's voice and whose state it keeps. A summary's narrative can still say in its own words what the user asked, and a line that holds `Constraint (` behind a list number or inside bold marks is narrative at the tip and at the prototype alike.

### What was run of the repository's checks, and what was not

Run at the head `de9dfe8f53`: the daemon crate's lib cases whole (`5200 passed; 10 failed; 18 ignored`; the 10 are among the load failures of the runs before and end `10 passed` alone, one at a time), its cases of `history_open_items` and `history_summarizer`, clippy of the whole workspace with `-D warnings`, `cargo fmt --all -- --check`, `cargo doc -p daemon` with `-D warnings`, `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`, and the one TypeScript file that reads the summarizer's prompt (`bun test src/ab-eval/gateway.test.ts` in `packages/e2e-tests`: `33 pass, 0 fail`). Not run: the 168 files of integration tests under `crates/daemon/tests/`, the other crates' tests, and `bun run check:repo`. No file of the repository outside `crates/daemon/src/` and the prompt holds a line of the three forms (`rg -l 'Constraint \(|Decided \(|Lifted \(|Waiting on user \('` names five files, all there), so no other test writes an answer that the prototype reads otherwise; that is a reading and no run.

### Beside ticket #2624 (read at 02:05 UTC; a ticket in work and no target)

The label that row 12 of part 1 tries with h365's patch is a ticket already: #2624, a mark at the part, open, on `eid/eid-1/2624-mark-untyped-text`, not on the default branch at `479679e536`. I read its text and no commit of its branch. It tells the summarizer which words nobody typed; the seat's prototype checks behind the summarizer. One ruling of #2624 bears on the prototype: it leaves the prompt of `pi -p` and `opencode run` and a template's or a command's body unmarked, as the user's instruction, where the prototype's evidence (`user_text`, the lift's reading) holds a row that the adapter marks and a command's body to be typed by nobody. A ticket on the seat's findings has to choose one reading for the set, the decision and the lift alike. The first finding says so in its last section.

### The count that a ticket on these findings owes

`REVIEW.md` has a rule for exactly this kind of change: "A change that takes standing, approval, or delivery from a class of the user's messages states how many real messages with a rule fall in that class, and how many of their rules reach the project's next session with the change and without it." The prototype takes the standing of a constraint, a decision and a lift that a person states in text that `user_text` does not read (the prompt of a run, a template's or a command's body, an answer to OpenCode's `question` tool, words behind an unclosed fence), and of one whose claim the summarizer writes wrongly. The seat has no real messages and no real summaries and made no such count; its cases are made up. The rule names the risk in its own words: "Tests of the new rule pass while the user's rules stop arriving." So the findings stand as measured (what the tip serves), and the prototype stands as a way that a ticket would have to weigh with that count.
