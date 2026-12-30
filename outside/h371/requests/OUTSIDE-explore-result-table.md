OUTSIDE explore: result table

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h371 (explore, system), 20:15 to about 23:20 UTC on 30 December, host x86_64 (`uname -m`), for the source's
statement O3.3, default branch read at `e39478d2bd`, branch `eid-outside/eid-1/outside-h371-system` (head named in
the result note). Every run is a debug build of the daemon's library tests on this host (96 cores), in the tree's
in-process harness with its fake summarizer. The records stand under `outside/h371/records/` on the branch and in
`~/research/outside/records/`.

**1. The roads, by build.** One scripted turn in Pi's rows and in OpenCode's; a listed tool's result of six lines;
five lines come back word for word, each by one road; every file, every cell and the summarizer's requests are
searched. Cells: files whose raw bytes hold the line, places of the tree's own search, whether a request to the
summarizer held it. Pi first, OpenCode second.

| road | tip `e39478d2bd` | by blocks with rounds `a5795770c3` | by lines (`REPEATS = CutLines`) | by blocks, one round (head) |
|---|---|---|---|---|
| the line in the listed result alone | 0, 0, no | 0, 0, no | 0, 0, no | 0, 0, no |
| c: the first answer's call echoed | 2 and 3 files, 4 and 5 places, yes | 0, 0, no | 0, 0, no | 0, 0, no |
| a: a later step says | 2 and 3, 5 and 6, yes | 0, 0, no | 0, 0, no | 0, 0, no |
| a: a later shell call is given | 0, 1, yes | 0, 0, no | 0, 0, no | 0, 0, no |
| b, f: a tool not listed prints | 2 and 3, 4 and 5, yes | 0, 0, no | 0, 0, no | 0, 0, no |
| a: the next turn says | 2 and 3, 5 and 6, yes | 0, 0, no | 0, 0, no | 0, 0, no |
| control: a line of a tool not listed | 2 and 3, 4 and 5, yes | the same | the same | the same |
| a line of its own beside the repeated one | not in that run | not in that run | kept, in 4 places or more | withheld with its block |
| capture queue, the two answers that repeat (`a3`, `a6`) | both queued | neither | Pi: queued with the line cut; OpenCode: neither | neither |
| the five lines as often as the last pass serves them (3, 2, 2, 2, 3 with no tool listed) | not counted | not counted | 2, 2, 2, 1, 1 | 3, 2, 2, 2, 3 |
| marks `[line withheld]` served ahead of the fold | none | none | 20 (16 ahead of requests, 2 rendered anew, 2 next) | 0 |

Repeats of the run: the tip's listed cells were played twice in one run (the measurement and the failing test) with
the same places; four runs of the first form's table and three of the head's were equal byte for byte.

**2. The tests.**

| what | build | what I saw |
|---|---|---|
| `a_repeat_of_a_listed_result_is_kept_nowhere` | tip plus the test file | fails, naming the five roads |
| the same | each of the three forms | passes |
| `cargo nextest run --profile ci -p daemon --lib --locked` | head | "4818 tests run: 4818 passed (2 slow), 19 skipped" |
| `cargo clippy -p daemon --lib --tests --locked -- -D warnings`, `cargo fmt --all -- --check`, `scripts/forbid-comment-markers.sh` | head | pass |
| the whole library suite in one process, 16 threads | first form | 4,816 passed, 0 failed, 19 ignored (one run) |
| the same | form by lines | three runs: one clean (4,817 passed), two with 1 failed (`a_fragment_is_on_its_way_until_its_write`) |
| the same | tip, nothing of mine | five runs: four with that one test failed (4,811 passed), one clean (4,812 passed) |
| that test alone | first form and form by lines | 12 of 12 pass on each |

**3. What turned on the way** (each cured or taken out; none stands on the head).

| form I tried | what turned | what I did |
|---|---|---|
| a result withheld for a repeat is known again by the fixed word | `an_answer_is_known_behind_a_fold_and_a_later_pass`: "the tool is no longer listed, and the window shows its result", `m5#0 m6#0` against `m6#0` | took it out; the limit is named |
| the row cut takes the result out of every part of a withheld call | `the_result_of_a_question_in_an_answer_is_withheld_and_the_typed_reply_is_kept` (no source of the typed reply) and `source_capture_publishes_no_unit_of_a_listed_tool` (`adapter_refused: 1`) | the part of a `question` is left |
| the search built by `AhoCorasick::new` | `a_handoff_is_charged_nothing_of_an_answer` ran for more than 8 minutes on a line of 100,000 equal letters | a contiguous NFA over lines of at most 256 bytes: 0.09 s |
| the cut by lines in the daemon's copy of the window | the model is served the mark: 20 marks, and three of five lines less often | the head withholds by blocks; the cut stays behind `REPEATS` |
| my tests under their own session with OpenCode's rows under the tree's | source capture took no row of OpenCode's, and no assertion said so | the rows carry the session, and the measurement holds that a source is published |

**4. The reach** (237 files of this repository, each in turn the listed result; 5,688 printed files and 5,688 said
paragraphs behind them; least length 24 bytes).

| later block | blocks | by blocks, one round | by blocks, with rounds | by lines |
|---|---|---|---|---|
| printed file of the listed file's kind | 4,350 | 919 withheld | 2,589 withheld, 63,449,611 of 84,985,199 bytes | 919 touched, 112,044 bytes cut |
| printed file of another kind | 1,338 | 10 | 246 | 10 touched, 525 bytes |
| paragraph that the model says | 5,688 | 0 | 0 | 0 |

At 12, 16, 32 and 48 bytes, one round: 1,914, 1,396, 652 and 199 of 4,350; said paragraphs withheld with rounds:
70, 12, 0, 0.

**5. The time** (medians of seven, three runs of the head's binary; microseconds).

| listed result, text behind it | by blocks, one round | cut by lines | with rounds | projection of the window |
|---|---|---|---|---|
| 4,000 B, 306,511 B | 1,294 / 1,284 / 1,280 | 1,290 / 1,301 / 1,297 | 1,273 / 1,271 / 1,288 | 2,817 / 2,835 / 2,820 |
| 4,000 B, 2,032,787 B | 7,026 / 7,001 / 7,033 | 7,058 / 7,055 / 7,073 | 7,005 / 7,076 / 7,101 | 5,395 / 5,457 / 5,404 |
| 64,000 B, 2,000,836 B | 15,840 / 15,927 / 15,850 | 16,005 / 15,933 / 15,852 | 15,889 / 15,927 / 15,897 | 5,115 / 5,174 / 5,144 |
| 1,000,000 B, 2,031,714 B | 82,736 / 81,627 / 81,996 | 105,279 / 111,796 / 111,587 | 735,239 / 684,044 / 695,996 | 10,630 / 10,606 / 10,593 |
| 1,000,000 B, 8,021,436 B | 86,430 / 86,026 / 86,340 | 169,219 / 167,893 / 179,230 | 2,176,559 / 2,171,209 / 2,188,179 | 22,788 / 22,903 / 22,785 |

The same build against itself: 1.4 of 100 or less for the head's form and the projection; 6 and 7 of 100 for the
cut by lines at a listed megabyte; 7 of 100 for the rounds in one cell.

**6. What counts as a repeat** (15 texts behind a listed result of four lines). Taken, 7: the line whole, inside a
sentence, behind a line number, with blanks around it, as a string of JSON, a line of 822 bytes whole, its first 300
bytes. Not taken, 8: that line behind its first 300 bytes, the line without its first word, broken in two, in
capitals, with one blank doubled, 36 bytes of its words alone, a line of 10 bytes, a line with quotes as a string
of JSON.

**7. The passes behind.** With the listed result in the window: the model's block withheld by the stored word, the
printed result taken again. With the listed result folded away: the model's block withheld still, the printed
result shown as it is.

**Sentences of the documents that a run contradicts.** None. The README's paragraph "Some things of a listed tool
are still kept in this version" says what row 1 counts. One sentence is wider than what I saw: "What the agent
repeats of a result ... in ... a later tool call ... is kept as any text is" held for a shell call's command, which
the summarizer is shown, and not for a `write` call's `content`, which stood in 0 files in my first run of the
turn.

**Cases in which the statement was not met** (the tip): the five roads of row 1, in both harnesses: a request to
the summarizer in 5 of 5, the stored history and a published source in 4 of 5, the capture queue in 2 of 5.
