OUTSIDE use: table 1, one file by every road, in Pi and in OpenCode, under three lists

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h464 (use, usability), for the source's statement O3.3: "this file must not be kept". Build origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e`, installed by the README's Install block; x86_64, 96 cores; Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14; the scripted Bedrock peer of seats h276, h415 and h441 (no request left the machine); one person a harness with a home, a configuration directory and a data root of its own.

**How a cell is made.** A case clears the person's data root, writes the person's file, runs one day in the real harness (Pi in RPC mode, `opencode serve` through its SDK, and for the rows marked "terminal" the real terminal under a pty of `script`), and scans. Each road reads a file of its own, three lines long, whose second line holds one made-up word (`zq<person><case><road>`); the word stands in no path and in nothing that the person types, but for the road "pasted". Behind the roads come 24 further messages, `/eidnara-wrapup` (a fold), one more message, the status, a second session. A cell is `files / rows / requests`: files under `$XDG_DATA_HOME/eidnara` and `.eidnara-coordination` that hold the word (`grep -rlaF`), rows of every SQLite table under the data root that hold it (every column read as bytes), and requests that Eidnara's own models (summarizer, capture) received with it. Where two runs were made the cell holds both, and they agree in every cell.

**The three lists.**

- full: every tool that can show a file's lines. Pi `["read", "bash", "grep", "find", "ls", "edit", "write"]`, OpenCode `["read", "bash", "grep", "glob", "list", "edit", "write", "task"]`.
- read: `["read"]`, the first list of a person who thinks of a file.
- none: no `retention` in the file, the control.

### Pi

| Road | full (runs f1, f2) | read (r1) | none (n1, n2) | What the documents say of it |
|---|---|---|---|---|
| the agent's `read` | 0/0/0, 0/0/0 | 0/0/0 | 1/5/1, 1/5/1 | the list, by the tool's name |
| the agent's `cat` in `bash` | 0/0/0, 0/0/0 | 1/5/1 | 1/5/1, 1/5/1 | the list; `bash` is named |
| the person's `!cat file` | 0/0/0, 0/0/0 | 1/5/1 | 1/5/1, 1/5/1 | "a command that you run yourself with `!` counts as `bash`" |
| the person's `!!cat file` | 0/0/0, 0/0/0 | 0/0/0 | 0/0/0, 0/0/0 | nothing; Pi keeps such a line from the model, and Eidnara keeps none of it under any list |
| `pi -p @file "question"` at the shell | **1/5/1, 1/5/1** | 1/5/1 | 1/5/1, 1/5/1 | nothing |
| `pi @file "question"` at the terminal (g1; control g0) | **1/5/2** | - | 1/5/2 | nothing |
| an `edit` whose call holds the line | 0/0/0, 0/0/0 | 0/0/0 | 0/0/0, 0/0/0 | "It keeps the call with its arguments as it keeps any call" |
| a `write` whose call holds the line | 0/0/0, 0/0/0 | 0/0/0 | 0/0/0, 0/0/0 | the same sentence |
| the lines pasted into a message | 1/5/2, 1/5/2 | 1/5/2 | 1/5/2, 1/5/2 | the person's own words: stored, summarized, read for memory |

### OpenCode

| Road | full (f1, f2) | read (r1) | none (n1, n2) | What the documents say of it |
|---|---|---|---|---|
| the agent's `read` | 0/0/0, 0/0/0 | 0/0/0 | 1/5/1, 1/5/1 | the list |
| the agent's `cat` in `bash` | 0/0/0, 0/0/0 | 1/5/1 | 1/5/1, 1/5/1 | the list |
| the agent's `grep` | 0/0/0, 0/0/0 | 1/5/1 | 1/5/1, 1/5/1 | the list |
| a subagent that reads it (`task`) | 0/0/0, 0/0/0 | 1/6/2 | 1/7/2, 1/7/2 | nothing of `task` |
| the person's `!cat file` | 0/0/0, 0/0/0 | 1/5/1 | 1/5/1, 1/5/1 | said for Pi alone; in OpenCode `bash` closes it as well |
| `@file` in the prompt, through the SDK | **1/5/1, 1/5/1** | 1/5/1 | 1/5/1, 1/5/1 | nothing |
| `@file` in the prompt, at the terminal (g1; control g0) | **1/5/1** | - | 1/5/1 | nothing |
| `opencode run -f file "question"` | **1/5/1, 1/5/1** | 1/5/1 | 1/5/1, 1/5/1 | nothing |
| a command whose text names `@file` | **1/5/1, 1/5/1** | 1/5/1 | 1/5/1, 1/5/1 | nothing |
| a command whose text holds `` !`cat file` `` | **1/5/1, 1/5/1** | 1/5/1 | 1/5/1, 1/5/1 | nothing |
| an `edit` whose call holds the line (the file read first) | 0/0/0, 0/0/0 | 0/0/0 | 1/5/1, 1/5/1 (the read) | "It keeps the call with its arguments as it keeps any call" |
| a `write` whose call holds the line | 0/0/0, 0/0/0 | 0/0/0 | 0/0/0, 0/0/0 | the same sentence |
| the lines pasted into a message | 1/5/2, 1/5/2 | 1/5/2 | 1/5/2, 1/5/2 | the person's own words |

The five rows of a kept road are always `cache_state.core_state`, `history_segments.content`, `history_segments.p1`, `history_segments.p2` and `tags.source_bytes` of `eidnara/context/store.db`: the stored message, the summary and the block that the session's later requests are sent. The summary's own text is the scripted model's, which repeats what it is shown; `tags.source_bytes` and the requests are the product's.

### What the table shows

1. **For the statement.** Every road on which the file arrives as a tool's result is closed by the list that names the tool: 0 files, 0 rows and 0 requests beside a control of 1/5/1, twice each. That holds for the agent's `read`, `cat`, `grep` and a subagent, and for the person's own `!` line in both harnesses.
2. **Against it.** Six roads on which the person gives the file keep its lines whole under the full list, in the store, the summary and the summarizer's request: `pi @file` (print mode and terminal), OpenCode's `@file`, `opencode run -f`, and a command's `@file` and `` !`...` ``. No surface says a word at any of them, in any of the cases. Finding: `OUTSIDE-use-a-file-given-with-at-is-kept-whole.md`.
3. **The names.** To close what can be closed a person needs two names in Pi (`read`, `bash`) and four in OpenCode (`read`, `bash`, `grep`, `task`). The README's paragraph names `bash`, `codemode`, `question` and a tool server's prefix: one of the two in Pi and one of the four in OpenCode. Under `read` alone, of the five roads of the day that the control keeps in Pi one is closed and four stay kept; of the ten in OpenCode (the edit's row is the read again) one is closed and nine stay kept.
4. **A sentence that warns of more than a scan finds.** "It keeps the call with its arguments as it keeps any call" reads, for a file, as: an edit or a write of its lines keeps them. In these runs the old and the new text of an `edit` and the content of a `write` stand in 0 files and 0 rows with no list at all, in both harnesses (four runs); what is kept of the call is its path, as the summarizer's line shows: `TC: write(pf/n1-w.csv); completed; bytes=33; output="Successfully wrote to pf/n1-w.csv"`.
5. **A sentence that says less than the product does.** "In Pi, a command that you run yourself with `!` counts as `bash`": in OpenCode it does as well (0/0/0 under the full list, 1/5/1 under `read` alone and under none).

### Limits

Two runs of each day under full and none, one under `read`, one terminal case a harness and list. Files of three lines; no long result, no fold by the harness itself, no fork, no restart inside a day. A scripted model: what a real summarizer writes of a file it is shown, I did not see. The scan reads bytes as they lie: a text that the store would hold compressed or encoded is not found by it; the controls show that a kept result lies in the clear. Not run: OpenCode's `@` of a directory, of a line range, of an MCP resource and of an image; an editor's attachment over `opencode acp`; a comment on a line; Pi's skills and prompt templates; a listed project document (`project_docs.files`).

Records: `~/research/outside/h464/run/` and the branch `eid-outside/eid-1/outside-h464-usability` under `outside/h464/`: for each case `<person><case>.scan` (the notices and the scan of each road's word), `.shown` (what Eidnara's own models were shown around it), `.rows`, `.out` (the session), `.json` (the steps), `.userfile`, the doctor before and behind, the logs; `rig/` holds the scripts.
