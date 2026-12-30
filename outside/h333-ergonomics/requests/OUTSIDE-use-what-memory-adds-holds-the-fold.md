OUTSIDE use: "`eidnara` less `eidnara_off` is what memory adds" credits memory with 28,606 input tokens (15 percent) of the aged tasks in OpenCode that three runs with memory on give back: the difference is the state of the fold at two tasks

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; bet "the defaults on trial"). Build of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8` on x86_64 (`uname -m`), release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model. Kit on `eid-outside/eid-1/outside-h333-ergonomics`.

**What I saw.** On a day whose aged project is folded (`harbor-day`, window 96,000 tokens, the long session passes the default threshold of 65 percent), the report's page for OpenCode reads:

    grep -E '^\| (means|correctness|tokens|index_upkeep) ' <scratch>/r/four-means_______-o/report/report.md | tail -4
    | means | none | keyed | eidnara | eidnara_off |
    | correctness | 3/5 | 5/5 | 5/5 | 3/5 |
    | index_upkeep | none | log (bytes 131726) | index (processor_ms 5020, product_calls 6, ...) | index (processor_ms 4570, product_calls 1, ...) |
    | tokens | ... tokens_in 181709 ... | ... tokens_in 368764 ... | ... tokens_in 157406 ... | ... tokens_in 186012 ... |

By the reading aid ("`eidnara` less `eidnara_off` is what memory adds") memory adds two right answers and takes 28,606 input tokens off the five tasks, 15.4 percent. The second half is not memory's. The tasks' rows of the records show where the tokens are (`tail -n +2 <record> | jq -c '{task, calls: [.model_calls[] | [.owner[0:1], .tokens_in]]}'`):

| arm (OpenCode, aged) | task-001 | task-002 | task-003 to 005 | product calls in task-001, task-002 |
|---|---|---|---|---|
| `eidnara` (control, 2 runs equal) | 44,625 | 44,724 | 1,066 + 22,227; 22,330; 22,434 | capture 5,573 and a summary 40,869; capture 5,562 |
| `eidnara_off` | 59,690 | 59,788 | 1,066 + 21,718; 21,823; 21,927 | a summary 39,532; none |
| `eidnara`, `memory.auto_search.enabled` off | 58,478 | 58,577 | as the control | capture and a summary 40,088; capture and a summary 39,485 |
| `eidnara`, `retention.transient_tools` ["read"] | 57,650 | 57,748 | as the control | capture; capture |
| `eidnara`, `compaction.enabled` off | 76,746 | 76,838 | 1,066 + 20,463; 20,562; 20,660 | capture; capture |
| `none` (OpenCode's own compaction) | 69,832 | 69,924 | 1,066 + 13,530; 13,629; 13,728 | - |

Tasks 1 and 2 are asked at the end of the long session. Their requests hold 44,600 tokens in the control, and 57,600 to 59,700 with memory off, with the search hint off and with a transient tool listed: more or less of the session stood under a summary when they were asked. `work.json` of each run shows where the summarizer ran in that session (a product call of more than 30,000 tokens in): behind turns 23, 24, 26, 27 and 34 in the control (both runs), behind 24, 25, 26, 27 and 34 in `eidnara_off`, behind 23, 24, 26 and 27 with the hint off or the transient tool listed. The three later tasks, in a new session, differ by about 510 tokens each between `eidnara` and `eidnara_off` (the memory block). So of the 28,606 tokens that the page gives to memory, 30,129 lie in the two tasks whose requests stood at another moment of the fold, and the block itself costs 1,523.

In Pi (window 80,000) the same pair reads the other way: 112,574 for `eidnara` and 106,958 for `eidnara_off`.

**Why it matters.** The two differences of the reading aid are the only figures a person has for "leave memory on" and "leave the installation on". On a workload long enough for a fold, which is the one where history editing has something to show, the first of them moves by a sixth for a cause that the page does not print: the report states of the product's calls behind the turns of history that they "stand in no figure of this report", and it prints no count of summaries and no size of the request at a task.

**Where it stands.** `crates/eval-core/src/compare_report.rs` (`HOW_TO_READ_OFF`; `what_an_arm_lived`), `packages/e2e-tests/src/ab-eval/compare.ts` (the record's `run.work_turns`, which holds the requests and bytes of each turn of history and no product call), `work.json` of a run, which holds the product's calls a turn and which no report reads.

**What I would change.** (1) Print for each arm with Eidnara, under "What each arm lived", the product's calls behind the turns of history by kind (capture, summary), which `work.json` holds, and the number of summaries that stood in each task's request; a reader then sees that two arms were asked at other moments of the fold. (2) In the reading aid, name the fold: "where a task is asked in a session that is folded, `eidnara` less `eidnara_off` also holds the moment of the fold". (3) Or have a workflow ask its in-session tasks in a turn of their own behind a settled fold in every arm, so that the arms' requests differ by memory alone.

**What this leaves unestablished.** One day, one window a harness; the control twice, `eidnara_off` and `none` once, the three arms with a turned default once in this pass and once in a first pass with the same figures to within 600 tokens (the run directory's name was shorter there). The scripted summarizer's summaries are short; a live one moves the sizes.
