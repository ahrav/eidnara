OUTSIDE explore: a prototype that withholds what repeats a listed tool's result: five of five roads closed at the gate that stands, with the rows served as before

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h371 (explore, system), host x86_64 (`uname -m`), for the source's statement O3.3. The count at the tip is in
`OUTSIDE-explore-repeat-kept-at-tip.md`; what the rule takes by chance and what it costs is in
`OUTSIDE-explore-repeat-reach.md`.

**The idea, from the built system.** The plugin hands the daemon every listed result whole at each pass while the
result stands in the window, and the daemon uses those bytes for their size alone. They can serve, in memory and for
that pass, as the list against which each later block is matched. A block that repeats a line of a listed result or
of the answer to it then goes through the gate that stands (`TransientAnswers`, the one line at the door in
`wire.rs`), and every reader that asks the gate today withholds it with no change of its own. Nothing of a line is
stored: no digest, no length.

**The rule.** Behind the first transient result of the window, a block is withheld as an answer is where one of its
texts holds a line of 24 bytes or more of a transient result, or of an answer, whole and word for word (a line longer
than 256 bytes by its first 256). The block is what the model said or gave a call, or a result of a tool that is not
listed. What the person typed or ran stays, and so does the part of a `question`. One round: the lines of a block
that only repeated are not searched for in turn.

**Where it stands.** Branch `eid-outside/eid-1/outside-h371-system`, no pull request:

| commit | what |
|---|---|
| `4b28335dc0` | the test file alone; `a_repeat_of_a_listed_result_is_kept_nowhere` fails on `e39478d2bd` |
| `a5795770c3` | the form by blocks with rounds, 162 code lines in `crates/daemon/src/transient.rs` |
| `e80a542d06`, `68767de66e` | the form by lines (`cut_repeats`): the line is cut out of the daemon's copy of the window |
| `2f76b95e9c` | the head: `REPEATS` names the form, and the build withholds by blocks in one round |

**The run.** The scripted turn and the search of `OUTSIDE-explore-repeat-kept-at-tip.md`, with three things added on
the way: a pass that renders anew (another `render_config`, the model's texts compressed), a count of how often the
last pass ahead of the fold serves each line, and a count of the marks `[line withheld]` that each pass serves.

    H371_LABEL=blocks H371_OUT=$HOME/research/outside/records/roads.blocks.txt \
      <the test binary of 2f76b95e9c> tests::transient_repeat_tests::the_roads_of_a_repeat_are_measured --exact

**What I saw, word for word** (`roads.blocks.txt`, the head, the tool listed; Pi's rows, and OpenCode's rows are the
same in every column of the roads; their control stands in 3 files and 5 places):

    blocks|pi|listed|only-in-result|raw_files=0|raw_hits=0|places=0|summarizer=false|served=1|
    blocks|pi|listed|c:first-answers-call-echoed|raw_files=0|raw_hits=0|places=0|summarizer=false|served=3|
    blocks|pi|listed|a:later-step-says|raw_files=0|raw_hits=0|places=0|summarizer=false|served=2|
    blocks|pi|listed|a:later-call-is-given|raw_files=0|raw_hits=0|places=0|summarizer=false|served=2|
    blocks|pi|listed|b,f:unlisted-tool-prints|raw_files=0|raw_hits=0|places=0|summarizer=false|served=2|
    blocks|pi|listed|a:next-turn-says|raw_files=0|raw_hits=0|places=0|summarizer=false|served=3|
    blocks|pi|listed|control:unlisted-line|raw_files=2|raw_hits=2|places=4|summarizer=true|served=1|...
    blocks|pi|listed|beside:said-in-a-block-that-repeats|raw_files=0|raw_hits=0|places=0|summarizer=false|served=1|
    blocks|pi|listed|beside:printed-in-a-result-that-repeats|raw_files=0|raw_hits=0|places=0|summarizer=false|served=1|
    blocks|pi|listed|marks-served|ahead of a request=0 ; rendered anew=0 ; next request=0 ; the pass that fires the fold=0 ; behind the fold=0

and with no tool listed, the same build serves each line as often: `served=` 1, 3, 2, 2, 2, 3, 1, 1, 1.

| road | tip `e39478d2bd`: files, places, summarizer | by blocks, one round (head) | by lines (`REPEATS = CutLines`) |
|---|---|---|---|
| c, the first answer's call echoed | 2 (Pi) and 3 (OpenCode), 4 and 5, yes | 0, 0, no | 0, 0, no |
| a, a later step says | 2 and 3, 5 and 6, yes | 0, 0, no | 0, 0, no |
| a, a later call is given | 0, 1, yes | 0, 0, no | 0, 0, no |
| b and f, a tool not listed prints | 2 and 3, 4 and 5, yes | 0, 0, no | 0, 0, no |
| a, the next turn says | 2 and 3, 5 and 6, yes | 0, 0, no | 0, 0, no |
| a line of its own beside the repeated one | kept | withheld with its block | kept |
| the line as often as the last pass serves it, of 3, 2, 2, 2, 3 with no tool listed | not counted there | 3, 2, 2, 2, 3 | 2, 2, 2, 1, 1 |
| marks served ahead of the fold | none | 0 | 20 (16, 2, 2) |

The five roads are closed in both harnesses: 0 files, 0 cells, 0 requests to the summarizer, and the capture queue
holds neither answer that repeated (`a3`, `a6`). The control line of a tool that is not listed stands where it
stood, and source capture has published its result, which the test now holds.

**The tree's own tests on the head.** The repository's way, a process a test:
`cargo nextest run --profile ci -p daemon --lib --locked`: "4818 tests run: 4818 passed (2 slow), 19 skipped".
`cargo fmt --all -- --check`, `scripts/forbid-comment-markers.sh` and
`cargo clippy -p daemon --lib --tests --locked -- -D warnings` pass. No test of the tree pins a repeat as kept, so
none turned for the rule itself. In one process (`cargo test`, 16 threads) one test fails in some whole runs,
`transient_answer_tests::a_fragment_is_on_its_way_until_its_write`; it fails on the default branch's own build in 4
of 5 whole runs and passes 12 of 12 alone (one line on it in the result note).

**The form by lines, and why it is not the head.** It cuts `[line withheld]` into the place of the line in the
daemon's own copy of the window (the messages and the harness's rows) ahead of every reader of the pass, and keeps
the block: on the corpus of the reach finding it takes 13 of 10,000 bytes where the form by blocks in one round
withholds 919 of 4,350 printed files whole. It closes the five roads too, and it keeps the line that a block says
beside the repeated one. But a pass makes the rows of tagged blocks from that same copy, so the model is served the
mark in the place of the line: 16 marks in the six passes ahead of the requests, 2 in the pass that renders anew, 2
in the next (`roads.lines.txt`, both harnesses), and the last pass serves three of the five lines less often than
with no tool listed. My first check that "the model gets each line" passed on it, because the listed result's own
row holds every line; the count by line showed it. A cut by lines therefore has to be made at each reader, beside
what the pass serves, not in the window: at the row of the stored history (`transform.rs`, where a tag row takes
`block.kept(source)`), at what the summarizer is shown (`history_summarizer_chunk.rs`: `shown_text`,
`shown_outcome`, `kept_input`), at the rows that source capture takes (`TransientAnswers::cut_from`), at the two
doors of capture (`memory_capture/held.rs`, and the window's own offer in `memory_capture.rs`), and at the identity
that a pass stores (`wire.rs`). That is a ticket's work, and I did not build it.

**What counts as a repeat** (`what_counts_as_a_repeat`, 15 texts that the model says behind a listed result of four
lines; `repeat.txt`). Taken: the line whole (65 bytes), inside a sentence, behind a line number, with blanks around
it, as a string of JSON in a text, a line of 822 bytes whole, and its first 300 bytes. Not taken: that long line
behind its first 300 bytes, the line without its first word, broken in two, in capitals, with one blank doubled, the
36 bytes of made-up words inside it alone, a line of 10 bytes, and a line with quotes as a string of JSON. So a
model that rewords, wraps or quotes a part is not met, and the rule closes what is said again word for word.

**The passes behind** (`a_later_pass_knows_what_the_model_said_and_not_what_a_tool_printed`). While the listed
result stands in the window, a block of the model's that repeated a line is withheld by the fixed word that the
first pass stored of it, and a result of a tool that is not listed is taken again at each pass for what it repeats.
Once a fold has taken the listed result, the model's block is withheld still, and the printed result is shown as it
is: the pass holds nothing by which it could know the line. A first form knew such a result again by the word too;
it turned `transient_answer_tests::an_answer_is_known_behind_a_fold_and_a_later_pass` ("the tool is no longer
listed, and the window shows its result": `m5#0 m6#0` against `m6#0`), since the default branch shows a result
again once its tool has left the list, and the word cannot tell the two causes apart. I took it out and name the
limit: a repeat that a tool printed is withheld while a pass sees what it repeats, and no longer.

**Limits.** The in-process harness with the tree's fake summarizer and the shapes of rows that the tree's own
transient tests use; no real Pi or OpenCode, and no kill. One run a cell of the roads; four runs of the first
form's table were equal byte for byte, and three of the head's. Open as before: a paraphrase, a line
that is wrapped or cut, a repeat met first when the listed result has left the window, the harness's own summary,
Pi's `!` line, and what the person types again. The rule adds one walk over the window to each pass on a route with
a listed tool (the reach finding's table of times). With code as the listed result it withholds whole files for an
import that they share (the reach finding); of the 5,688 paragraphs that the model said behind those files it
withheld none.

**What I would change.** A ticket on the README's sentences "What the agent repeats of a result ... is kept as any
text is" and "a call that is part of the first answer and whose result repeats what the call was given": take the
rule as the head has it for a first step, since it changes no reader and no served row (162 code lines in one file
at `a5795770c3`), and say in the README what it does not meet; or go to the cut by lines at each reader, whose
price in bytes the reach finding gives. Either way the least length of a line is a choice to record in
`docs/DECISIONS.md` with its table.

**Decisions I made.** What the person typed or ran is never taken, since the statement is about what the product
keeps of a source and the person's words are the person's own. The part of a `question` keeps what the person
typed into it: a first form cut it, and `the_result_of_a_question_in_an_answer_is_withheld_and_the_typed_reply_is_kept`
and `source_capture_publishes_no_unit_of_a_listed_tool` turned until I left it. The search is a contiguous NFA over
lines of at most 256 bytes: `AhoCorasick::new` builds a table of every state by every byte for few patterns and ran
for more than eight minutes on one line of 100,000 equal letters in the tree's
`a_handoff_is_charged_nothing_of_an_answer`. My tests run under a session of their own.
