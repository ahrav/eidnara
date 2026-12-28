OUTSIDE use: table, part 2 of 2: "My teammate cloned the repository. How do they get what my agent learned?" (tasks 5 to 8)

## What I need

Nothing. This is an outside seat's result table for the lead; part 1 (`OUTSIDE-use-table-1`) holds the run, the ways W1 to W4 and tasks 1 to 4.

## What I have

### Task 5. Ben wants to know which of the rules he was given are Ada's, and when each was stated

| Way | Who | When | Steps |
|---|---|---|---|
| any surface of Eidnara | no way: the block, the list, the list by id, the status, the agent's `get` and search, the gateway's Read say "User stated:" or `"speaker":"user"` and no name | no way: no surface shows a day; the agent's `get` shows the session's id (`01a2bddd-2b7a-7151-...`), whose leading digits are a clock reading that nothing decodes | 7 surfaces read (`OUTSIDE-use-rule-shows-no-author-and-no-date`) |
| W1 whole copy, served at Ada's path | Every one of the 30 reads "User stated:" in Ben's terminal, where the user is Ben. | no way | |
| W2 file | `git log -p AGENTS.md` or `git blame`: who committed the line and when it was committed, which is git's answer and not when the rule was stated. | the commit's day | 1 git line |
| W3 paste | All 30 are Ben's statements. The agent's `get` gives all 30 the id of one message and one session (the paste), which only a person who asks the agent for the raw record of each rule would see. | the paste's time, not shown | no way |
| W4 seeding | The `lineage` that Ben typed himself ("ada") comes back in a gateway Read's `provenance`; the list does not show it. | no way | |
| the store's file opened by hand | no | `sqlite3 -readonly .../eidnara/context/store.db "select datetime(created_at_ms/1000,'unixepoch'), ... from tags where cast(source_bytes as text) like '%staging port at%'"` gave `2026-12-28 18:14:16 ... Keep the staging port at 4610.` and `2026-12-28 18:16:12 ... Keep the staging port at 4777, not 4610.` on Ada's machine (`runs/16-*`). Behind a paste it gives the paste's time. | 1 line, and knowing the table |

### Task 6. Ada retires a rule and wants Ben's agent to stop following it

Ada's own act: `/eidnara-memory-mark list slow suite`, `/eidnara-memory-mark mark_stale mem_99c7...`, Enter on "Yes". 2 lines and a key, 18 s (18:32:45 to 18:33:03). Answer: "Eidnara Memory: Applied / Disposition active -> stale ... Receipt #121." Her next request held 29 rules.

| Way | What reaches Ben's machine | Steps and typed lines | Dead ends |
|---|---|---|---|
| any | Nothing by itself. Ben's next session still held "User stated: Run the slow suite only on the nightly build." | | The rule has another id on his machine (`mem_b106...` against `mem_99c7...`), so Ada's command names nothing there. A rule has no expiry: without a word from Ada it stays for good. |
| W1 whole copy | The whole copy again. | the 11 lines of task 2 | Ben's own memory of every project is replaced again; served at Ada's path alone. |
| W2 file | Ada also edits the file and pushes; Ben pulls. | an edit and 4 git lines | The mark in memory does not touch the file: until she edits it, Ben's agent and her own are given the rule from the file. No notice asks for the edit. |
| W3 paste | Ada tells Ben in words. Ben: `/eidnara-memory-mark list slow suite`, `mark_stale <his id>`, Enter. | 2 lines and a key, 10 s (18:33:33 to 18:33:43) | Both lists then show the rule as "not in block: User stated: ...", the same words as a rule that was pasted as a list and never served; no word says "stale" (`OUTSIDE-use-retired-rule-stays-on-the-second-machine`). |
| W4 seeding | Ben sends `--seed '{...,"write":{"retire":{"memory":{"object_id":"mem_228d...","revision":1}}}}'` with the pair that his put printed. Ran on Cyd's machine: exit 0, and the list then said "No memory of ... has "timestamp"." | 1 line a rule | Needs the printed pair of each put, kept by hand. |

### Task 7. A third person joins later and wants the present state, not the history

Ada's present state: 29 live rules and 3 rejected approaches. Her history: 5 earlier wordings, 1 stale rule, 5 sessions with 87 messages, a second project.

| Way | What the third person gets | Steps | Dead ends |
|---|---|---|---|
| W1 whole copy | All of the history: the list's 33 rows with the stale one among them as "not in block"; the 5 earlier wordings in the store's file (6 hits each for two I looked for) and behind their old ids; 5 sessions, 87 messages with their bytes; the other project's rule and a typed sentence of it. Served at Ada's path alone. | the 11 lines of task 2 | No way to copy the present state alone, or one project alone. |
| W2 file | The present state, if Ada kept the file by hand: Cyd's first request held 29 of 29 (18:36). | `git clone`, install, `pi`: 60 s | The file is as present as its last edit. |
| W3 paste | What Ada copies out of her list that day: 33 rows, of which 29 read "block", 1 stale and 3 rejected read "not in block ...". | 7 list commands, a hand copy, one paste | She must leave the stale one out by its label, which it shares with search-only rows; the rejected approaches come without their reasons. |
| W4 gateway | no way: the tool mode has no listing (Find needs words and gives at most 32 pointers), and reads the machine it runs on. | | |

### Task 8. Ada leaves the project and wants nothing of hers left on Ben's machine

| Way | Steps and typed lines | What is left | Dead ends |
|---|---|---|---|
| W1 whole copy | `eidnara-host workspace delete-memory --workspace harborlight --operator ben --directory <Ada's path>`: refused, "delete refused with directory_unresolved; nothing was written", because her path does not exist on his machine. `mkdir -p <Ada's path>` (root on a real machine), the same line again: `{"cause":"claim_artifacts","joined":[],"state":"pending"}`, exit 1; again after 5 s: `{"joined":[],"state":"done"}`. 3 runs and a `mkdir` the documents do not name. | Behind `done`: 6 of 7 texts of hers that I looked for still in `store.db` (her path 8 times, two typed sentences, three rules' words). Her other project untouched. | Only "Removing what Eidnara stored" clears it: stop the daemon, delete `~/.local/share/eidnara` and its neighbours, which is Ben's own memory of every project as well (`OUTSIDE-use-second-machine-delete-refused-and-done-leaves-text`). |
| W2 file | `git rm` or an edit, commit, push; each person pulls. | The lines stay in the repository's history and in every clone. | git's, not run. |
| W3 paste | Ben cannot tell her 30 from his own (task 5). For one rule: `/eidnara-memory-mark list timestamp UTC` (2 rows, the rule stood twice), then `eidnara-host workspace erase-record --workspace x --key <id> --operator ben --directory ~/work/harborlight` twice a row (first `pending`, then `done`): 5 lines for one rule, 18:41:14 on. | The sentence stood 31 times in his data home before and 23 times after, in `store.db-wal` (the stored history of the sessions that were given it), and twice in Pi's own session file. | For 30 rules about 60 erase runs and still the history: so, delete all, and the Pi session files by hand. |
| W4 seeding | `retire` a rule (README: "its text stays in the store"), then `erase-record` by key. | as W3 | not run |

### What the lead's list asked to look for

- A documented way to another machine that brings sessions, typed text or paths along: yes, `OUTSIDE-use-copy-brings-every-project-and-typed-message`.
- A copied store that the second daemon refuses, or serves under the first person's path alone: it takes it without a word and serves it at her path alone, also where the copy was unpacked over the second person's own store (his own memories gone, no word), `OUTSIDE-use-copy-serves-first-persons-path-alone`.
- A rule that arrives without who stated it or when: every rule, by every way, `OUTSIDE-use-rule-shows-no-author-and-no-date`.
- A pasted list stored as the receiver's own statements, or as quotations that never reach the block: both, by the form of the paste, `OUTSIDE-use-pasted-rules-become-the-receivers-own`.
- A rule file that both agents read and that memory then contradicts: `OUTSIDE-use-rule-file-is-the-hand-over-and-memory-doubles-it`.
- A retired rule that the second machine keeps for good: `OUTSIDE-use-retired-rule-stays-on-the-second-machine`.
- A step that needs the store's file opened by hand: the time a rule was stated (task 5).
- A sentence of the documents that promises a shared memory: I found none. The README's one sentence on several people (line 206) says the opposite, "Give each person an `XDG_DATA_HOME` of their own", and no document says how those people then share a project's rules.
- Two homes on one data root on a shared disk: Ben's home with `XDG_DATA_HOME` set to Ada's data home, opened in his clone while her daemon ran (18:48). His session joined her daemon without a word: no notice, no block, status "Counts: 0 history_segments · memories 0" and "Memory of .../home/ben/work/harborlight" (`runs/15-*`). My three people are one operating-system user, so this is the README's "one account" case and says nothing about two accounts, where the data root's mode 0700 stands between; the rest of that ground is seat h182's.

### Limits

One host, one run a cell, Pi for every cell; OpenCode 1.19.6 was opened on Cyd's machine for three checks alone (19:05 UTC: a session at the same directory is given the rules that Pi stored; the list's dialog shows three rows a page, "11 memories ..., page 1 of 4"; the empty list has the same words as in Pi). The model is a script: capture's answers follow the extractor's prompt by rule, so where a cell rests on the extractor's choice (a pasted line read as a correction) the table says so. Ada's home was taken off the disk for the part that needed her paths absent; all three people are one operating-system user. No time was simulated. The gateway's tool mode was read, not run; the seeding mode was run for two puts and one retire.
