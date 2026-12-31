OUTSIDE use: four sentences on `retention.transient_tools` that the walk from a file corrects, and two that are missing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h464 (use, usability), for the source's statement O3.3. A person who reads the README's paragraph on `retention.transient_tools` to keep one file out reads it from the file's side: which of my acts and the agent's bring the file's lines in, and which names close them. The paragraph is written from the tool's side. The runs are those of table 1 (`OUTSIDE-use-table-1-roads.md`; origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e`, Pi 1.10.0, OpenCode 1.19.6, a scripted model), with one road added on the prototype's build, which changes nothing of a call: a shell command of the agent whose text holds the file's line (`echo '17,Harbor Supply Ltd,code zq...h' > pf/...-h.csv`), under the full list (case q2), under the full list with source capture on (u1) and under no list (z1). A cell is files / rows / requests of Eidnara's own models that hold the line's made-up word.

**1. "It keeps the call with its arguments as it keeps any call".** For a file, a person reads: when the agent edits or writes the file, or writes it by the shell, the lines are kept, list or no list. What a scan finds differs by tool and by harness:

| The call that holds the file's line | Pi: full, none | OpenCode: full, none |
|---|---|---|
| `edit` (the old and the new text) | 0/0/0, 0/0/0 (two runs each) | 0/0/0 under the full list and under `read` alone |
| `write` (the content) | 0/0/0, 0/0/0 (two runs each) | 0/0/0, 0/0/0 (two runs each) |
| `bash` (`echo '...' > file`) | **1/4/1, 1/4/1** | 0/0/0, 0/0/0 |

In Pi the summarizer is shown the command, with and without the list: `TC: bash(echo '17,Harbor Supply Ltd,code zqpq2h' > pf/q2-h.csv); completed; bytes=11; output withheld` (q2) and `...; output="(no output)"` (z1), and the word stands in the summary and in the block of later requests (`cache_state.core_state`, `history_segments.content`, `.p1`, `.p2`). In OpenCode the same call is shown as `TC: write a row; completed; bytes=11; output="(no output)"`: the call's description stands for it, and the command is in no file. Of an `edit` and a `write` the path alone is shown, `TC: write(pf/n1-w.csv); completed; bytes=33; output="Successfully wrote to pf/n1-w.csv"`. So the sentence warns a person off an `edit` that keeps nothing of the lines, and does not tell them that in Pi a shell command's own text is what the list never reaches. A sentence that says what is kept of a call (a shell command's beginning where the call has no description, the path of an edit or a write) would let a person choose.

**2. "In Pi, a command that you run yourself with `!` counts as `bash`".** In OpenCode it does as well: 0/0/0 under the full list (two runs), 1/5/1 under `read` alone and under no list. The summarizer's line there: `TC: bash(cat pf/f1-x.csv); completed; bytes=78; output withheld`. The sentence's "In Pi" tells an OpenCode user that their own `!` line is not covered.

**3. "by the name that its result has in your harness, as a rule the one under which the model calls it".** The paragraph names `bash`, `codemode`, `question` and a tool server's prefix. For a file a person needs `read` and `bash` in Pi, and `read`, `bash`, `grep` and `task` in OpenCode; `read`, `grep` and `task` are named nowhere in the paragraph, and "nothing tells you that an entry matches no tool". Under `["read"]` alone, the first list of a person who thinks of a file, four of the five roads that the control keeps in Pi stay kept and nine of ten in OpenCode (table 1, column "read"). One sentence would save the walk: to keep a file's lines out, list `read`, `bash`, `grep`, and in OpenCode `task`.

**4. The two surfaces that speak of the list at all** speak of tools' results, and a person or an agent who gave the file with `@` reads them as speaking of the file. OpenCode's answer to `/eidnara-wrapup`: "compacted 62 messages into 11 history_segments; 8 tool results were withheld from the summary", while four given files went into that summary whole. The answer of `eidnara_search` in OpenCode where it finds nothing: "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.", while the file's line stands in the first session's summary (case oh2). Both are true to the letter.

**Missing 1.** No sentence says what the list does not reach of the person's own acts: a file given with `@`, with `opencode run -f`, in a command's text, or as `pi @file` (the finding `OUTSIDE-use-a-file-given-with-at-is-kept-whole.md`). The paragraph "Some things of a listed tool are still kept in this version" reads as the whole list of what stays.

**Missing 2.** No sentence says that a line of a file given as `pi @file` can become a memory (the finding `OUTSIDE-use-a-line-of-a-given-file-becomes-a-memory.md`); the README has the neighbouring sentence for a rule that the person types behind the file.

**What I would change.** The four sentences above, in the README's Configuration section; the prototype's commit on my branch holds one of them (the given file) as it would read with that change. Nothing in the code for 1 to 3.

**Limits.** The shell-command road ran once under each of the three settings, on the prototype's build; the others twice (table 1). Commands of under 140 characters; a longer one is cut for the summarizer by the decision D86, which I did not run. A scripted model. Records: `~/research/outside/h464/run/` (`pq2`, `oq2`, `pz1`, `oz1`, `pu1`, `ou1` beside the cases of table 1) and the branch `eid-outside/eid-1/outside-h464-usability` under `outside/h464/`.
