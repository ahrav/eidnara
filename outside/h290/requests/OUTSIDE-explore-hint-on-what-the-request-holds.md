OUTSIDE explore: the search hint (`memory.auto_search`) has no measured figure; on my days it earned one task where a summary had left the request, and it hung on 11 of 12 typed messages behind the first fold for fragments that the same request still held whole

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`), the release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0. Branch `eid-outside/eid-1/outside-h290-system`.

**What I saw in the documents.** `memory.auto_search.enabled` is `true` by default, with `score_threshold` 0.6 and `min_prompt_chars` 20. The README names it among the nine keys a user is most likely to change and says once what it does ("Beside a message of yours that shares words with one of the newest 100, Eidnara can put up to three short pieces of them"). No sentence of README.md, docs/evaluator.md, docs/DECISIONS.md or docs/ROADMAP.md gives a figure for it, for the 0.6 or for the 20; the schema says "Graduated from experimental.auto_search; enabled by default".

**The run.** One invented day through the repository's comparison driver (`packages/e2e-tests/src/ab-eval/compare.ts`) under its scripted model. The day's long session states a note, reads 32 files one after another with the same sentence ("Open data/ledger-NN.txt and walk me through what it does."), asks for the second file again, asks for the note in its own words, and then asks one task. Variants `base`, `hint-off`, `hint-score-half` (0.3), `hint-chars-half` (10); rig `packages/e2e-tests/outside-h290/day.ts` on my branch:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --variant hint-off
    sed -n 2p <run dir>/records/invented-harness-aged-eidnara.jsonl | jq -r '.stages.model_input.text' | grep -c 'Your memory may contain'

**Where it cost and could not earn.** What the last request of the long session held (the request of the task; 3 runs of each variant in OpenCode and 2 in Pi, 8 and 6 of `base`, the counts equal in every run):

| | OpenCode | Pi |
|---|---|---|
| `<eidnara-search-hint>` blocks at the defaults | 11 (4,653 bytes) | 8 (3,384 bytes) |
| with `memory.auto_search.enabled` false | 0 | 0 |
| with `score_threshold` 0.3, or `min_prompt_chars` 10 | 11 | 8 |
| with `compaction.enabled` false (nothing is folded) | 0 | 0 |
| with the threshold halved (more folds; earlier hints are under a summary) | 3 | 6 |
| tasks right, in every one of these | 4/4 | 4/4 |

In OpenCode that request carried twelve typed messages whole, from the 24th reading on (the earlier ones stood under summaries): nine readings, the second file asked again, the note, and the task. Every one but the task had a hint. Ten of the eleven read, word for word:

    <eidnara-search-hint>
    Your memory may contain 1 related fragment:
    - …8.; Noted.; Open data/ledger-01.txt + walk me through what it does. Let's lock…
    One or more fragments are cut from longer text and may omit a qualifier such as a negation or a rejection.
    If these fragments seem relevant to the current request, you may run eidnara_search to search project memory for their topic. Otherwise ignore.
    </eidnara-search-hint>

So a request to open file 24 is told that memory may hold something related, namely that file 1 was opened with the same words. And in each of these requests the segment that the fragment is cut from stood whole in the `<session-history>` block of the same request (7,970 bytes in OpenCode, 5,133 in Pi; `grep -c 'Open data/ledger-01.txt and walk me through what it does'` on that block prints 1, and so does the note's sentence with its value). The hint's candidates are the session's newest 100 stored segments whether or not the request still carries them: `run_user_hint_lexical_search` in `crates/daemon/src/transform.rs` reads `load_history_segment_candidates(session_id, USER_HINT_CANDIDATE_LIMIT)` (`crates/memory-store/src/lib.rs`, "ORDER BY sequence DESC LIMIT ?2") and holds no segment back for standing in the request. With the hint off the day sent 7,324 bytes more in OpenCode (+0.1%, the summarizer's calls fall otherwise) and 29,183 bytes fewer in Pi (-0.4%); no task changed.

**Where it earned.** A longer day (`--reads 48`) with a fifth task that asks for the note in the note's own words at the long session's end (`--bucket`), and a reader that searches once where the request lacks the value and only where the message it answers carries a hint (`--hinted`). At the default threshold the note's sentence still stands in the history block of the task's request, and the day answers 5 of 5 with the hint on and off. At half the threshold (19 and 18 folds) the note's value has left the request:

| the longer day at half the threshold | OpenCode | Pi |
|---|---|---|
| hint on (the default) | 5 of 5: the task's message carries a hint, the reader searches, and `eidnara_search` returns the note (one more model call and one tool call) | 5 of 5 with no search: six of the eight hints that still stand in the request, hung on earlier readings, carry the value in their fragment ("…taging is zebra-finch-88.; Noted.; Open data/ledger-01.txt + walk me through w…") |
| hint off | 4 of 5: the task answers UNKNOWN | 4 of 5: UNKNOWN |

So the default earned one task of five there, and none where the summary still stood in the request.

**What the run does not show.** The scripted summarizer writes a summary out of the messages' own words, so a later message of the same shape matches it as well as can be; a live summary shares fewer words, and the count of 11 is an upper case. The reader that searches on a hint is a scripted one: a live model may search without a hint, or not search with one. Each cell of the longer day at half the threshold was run twice in both harnesses, with the same answers and the same calls; the cells at the default threshold once.

**What I would change.** (1) Leave out a candidate segment that the request still carries: the hint then speaks only where `eidnara_search` can return something that the model does not already have, which is the case where it earned, and a run of like requests gets none. A prototype stands on my branch, off unless the daemon's environment sets `EIDNARA_H290_HINT_FILTER` (22 lines in `maybe_decide_live_user_hint`, `crates/daemon/src/transform.rs`: a hit is dropped where the history rendered under the pass's budget holds the segment's first paraphrase whole). Tip against prototype (the prototype's cells are one run each on the build with the 22 lines and the variable set; the tip's cells are the runs above, and one more run of the day in OpenCode on the build with the 22 lines and the variable unset gave the tip's 11 hints and 120,775 tokens again):

| | OpenCode tip | OpenCode prototype | Pi tip | Pi prototype |
|---|---|---|---|---|
| the day: hints in the request of the long session's task | 11 | 0 | 8 | 0 |
| the day: tasks right; estimated tokens of the tasks' requests | 4/4; 120,775 | 4/4; 118,782 | 4/4; 78,430 | 4/4; 76,980 |
| the longer day at the default threshold: hints in the requests of the long session's two tasks (the second asks for the note); tasks right | 17 and 18; 5/5 | 0 and 0; 5/5 | 17 and 18; 5/5 | 0 and 0; 5/5 |
| the longer day at half the threshold: the same | 4 and 5; 5/5 | 4 and 5; 5/5 | 7 and 8; 5/5 | 4 and 5; 5/5 |

So the prototype takes away the hints that named what the request held and keeps the task that the hint earned. At half the threshold in OpenCode the five hints that stand in the request of the task that asks for the note are for segments that the request no longer carries whole, the task's own among them, and the reader's search returns the note as before (three model calls). In Pi three of the five that stand carry the value in their fragment (six of eight at the tip), and the task is answered with no search, as before. It is a sketch: it renders the history anew to learn what the request carries, where a landed form would take that from the pass; with the variable unset the daemon's own tests of the hint pass (`cargo test --locked -p daemon --lib hint`: 27 passed). (2) Give the default a figure: a day of record whose oldest summaries have left the request, with the hint on and off, under a live model. (3) The schema says of the hint "Does NOT inject full content"; in Pi fragments of 80 characters, hung on earlier messages, held the one value that the task asked for, which is worth a look by whoever owns what a fragment may show. (4) Until then my table carries `memory.auto_search.enabled` and its two sizes as on with no figure in any document.
