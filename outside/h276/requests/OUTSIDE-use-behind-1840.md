OUTSIDE use: what the walk added behind 18:40 UTC: second runs of every cell, `!!` in Pi, the daemon's log, and the headless surfaces

## What I need

Nothing. This is an outside seat's finding for the lead: facts that belong to requests you had already taken when I had them, filed here so that none is lost in an edit of a taken file.

## What I have

Seat h276 (use, usability). The run and the method are those of `OUTSIDE-use-table-1-tasks.md`: origin/main `d8ffb485e` installed by the README's Install block, host x86_64, Pi 1.10.0, OpenCode 1.19.6, a scripted model, the tool server `crm` and the shell. Records in `~/research/outside/h276/run/`.

**1. Every cell of the two tables now has two runs, with the same outcome both times.** New words each time, so no earlier row can stand in for a later one.

| Cells | First run | Second run | Outcome, both times |
|---|---|---|---|
| a right prefix and the shell | 02 | 42 | no file, all three results, both harnesses |
| names that match nothing (table 2, rows 1 to 5, 14) | 04, 05, 21, 22 | 27 | all three results kept, both harnesses, no word |
| a command in brackets (row 13) | 06 | 46 | no file, of any tool, both |
| the project's file (row 6) | 07 | 47 | all three kept, both |
| a file that does not parse (row 7) | 08 | 48 | no file; Pi's notice names the file and not the tools |
| one name where a list belongs (row 10) | 09 | 49 | no file; no word of the list in the session |
| the dotted key (row 11) | 10 | 50 | Eidnara off; Pi says why, `opencode serve` does not |
| two files in one directory (row 8) | 11 | 51 | the `.jsonc` holds; the `.json` is read by nobody |
| a session open before the list (task 6) | 13 | 53 | same session behind the edit: kept; new session of the running harness: left out; behind a restart: left out |
| a line of one's own with `!` in Pi, `bash` listed | 13, p23 | 53, p56 | kept: `tags.source_bytes` without a fold; 4 or 5 rows and 3 or 4 requests to the summarizer across one |
| a listed server's tool through a `codemode` script in Pi (task 3) | p16 | p56 | 4 rows, 3 requests to the summarizer |
| the agent repeats a listed result (the baseline for #2073) | 16 | 56 | Pi 5 rows and 3 requests, OpenCode 4 rows and 6 requests |
| the control inside those sessions: a listed tool, not repeated | 16 | 56 | 0 rows, 0 requests, both |

Rows 9 (the daemon's other file), 12 (the key in the singular) and 15 (an entry twice) of table 2 and the removal of task 7 stand on one run.

**2. `!!` in Pi keeps a line of one's own out, as I had only read.** In `OUTSIDE-use-pi-own-shell-line-kept.md` I wrote "I did not run `!!`". Now run (p32, list `["bash"]`, a session with a fold, 4 history segments): the RPC `bash` command with `excludeFromContext: true`, which is what `!!` does. The word it printed (`zqp32n`): 0 rows, no file under the data root, 0 requests of any caller; Pi's own session file holds it (1 file). So the sentence I proposed for the README holds on this build: a line with `!` is kept and summarized, a line with `!!` does not reach Eidnara.

**3. The daemon's log holds none of the words.** My scans read `$XDG_DATA_HOME/eidnara`. The README names one more place of the daemon's under the data home: `.eidnara-coordination/eidnara.log`. Read at 18:41 over all runs of both harnesses (`grep -rlaE 'zq[po][0-9]{2}[a-z]'`): no match. Of the list that log has the `daemon: config warning:` lines for a list that cannot be read (23 lines in Pi's) and for a project's list ("ignoring /retention/transient_tools from project tier; setting is user-tier only", 11 lines), and no line for a list that is in force. No word of any result stood in a plugin's log or a temporary file either, in any run.

**4. The headless surfaces say nothing of a list that cannot be read.** With `bash(printf *)` in the list: `opencode run "Good morning."` prints 77 bytes, the agent line and the answer, and exits 0 (`run/o31.run.out`); `pi -p "Good morning."` prints the 12 bytes of the answer (`run/p31.print.out`). So beside Pi's terminal and RPC mode, a script's user of either harness learns of it from the doctor alone.

**5. A step the documents ask for does not lose the list.** `eidnara setup` run again over a user file with a list and a comment above it, as the update steps ask, and `eidnara doctor --force`: both leave the list and the comment (setup lays the block out anew). No finding; said so that the table is not read as all red.
