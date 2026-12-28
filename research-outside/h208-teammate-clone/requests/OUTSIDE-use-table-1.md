OUTSIDE use: table, part 1 of 2: "My teammate cloned the repository. How do they get what my agent learned?" (tasks 1 to 4)

## What I need

Nothing. This is an outside seat's result table for the lead, in two parts (`OUTSIDE-use-table-1`, `OUTSIDE-use-table-2`).

## What I have

**The run.** Seat h208 (use, ergonomics), 28 December 2026, 18:02 to about 19:00 UTC, host x86_64. Build: the default branch at `61d414d03`, made and packed by the README's Install steps (Rust 1.98, Bun 1.3.14, Node.js 24.24.0), installed from the five tarballs; Pi 1.10.0. Three people, each a home, data root (`~/.local/share`), configuration, Pi directory, proxy and tmux server of their own under my scratch directory: Ada, Ben, Cyd. One bare repository `harborlight.git` on the same disk; each cloned it to `~/work/harborlight`, so each clone has another absolute path, as on machines with other home names. The model is a script of mine behind a proxy a person (the repository's Bedrock peer): it answers a turn with "Understood.", answers capture by quoting the sentences of my rule list that a user message holds, and calls `eidnara_memory` or `eidnara_search` where a typed line asks for it. So the table shows what the product stored, served and said, not what an agent did with it. Every time is a script's typing speed on this host, one run a cell; a person reads and thinks on top of it. OpenCode was not run. The clock was not moved, so "a month later" is "later".

**Ada's three weeks** (18:13:03 to 18:16:45, 40 typed turns in two Pi sessions): 30 plain rules, five corrections of earlier rules ("Keep the staging port at 4777, not 4610."), three rejected approaches that the agent wrote with `eidnara_memory`, two questions. Result: `/eidnara-memory-mark list` says "33 memories ..., page 1 of 7"; a new session's request holds 30 lines "User stated: ..." in `<project-memory>` (the five corrections in their new wording); the three rejected approaches are "not in block (written with the memory tool; a search finds it)".

**The ways.** W1 is what the documents name: a whole copy of the store (README, "To take the memory to another machine", lines 260 to 275). W2 and W3 are what a person tries first: a file in the repository, and a list pasted into a message. W4 is the gateway: the tool mode (README, Find and Read) and the seeding mode (README: "test support and is to be removed"). Getting the rules out as text, which W2 and W3 begin with, is 7 list commands (21 s) and a hand copy of each row out of the terminal; no command writes them (`OUTSIDE-use-no-way-to-get-a-projects-rules-out`).

### Task 1. Ben clones and starts a session: what does his agent know

| Steps and typed lines | Time | What he gets | Dead ends |
|---|---|---|---|
| `git clone`; `pi install "$PWD/node_modules/@eidnara/pi"`; `eidnara doctor --harness pi --force`; `eidnara setup --harness pi` with 6 answers; `pi` in the clone; one message. 6 lines, 6 answers, 1 message. | 69 s (18:18:27 to 18:19:36) | Nothing of Ada's. The request holds no `<project-memory>`. List: ".../home/ben/work/harborlight has no memory to list. ... The daemon may read memory as off for this project. ... To store a rule, state it as a plain sentence ...". Status: "Counts: 0 history_segments · memories 0". | No surface names a colleague, another machine or a way to take rules in. The doctor's "Memory is kept under this path; another worktree or clone has its own" is the one sentence that says why. |
| The same once Ada has put a rule file into the repository (W2), walked by Cyd with a fresh install. | 60 s (18:35:38 to 18:36:38) | 29 of Ada's 29 live rules in the first request, as Pi's `<project_instructions path=".../AGENTS.md">`. Eidnara's list: "has no memory to list". | It is Pi's reading of the file; Eidnara has no part in it and names it nowhere. |

### Task 2. Ada wants to give Ben every rule of the project

| Way | Steps and typed lines | Time | What Ben's agent is given | Dead ends |
|---|---|---|---|---|
| W1 whole copy (documented) | Ada: close Pi, `eidnara daemon stop`, `eidnara daemon status`, `tar -C ~/.local/share/eidnara -cpf ... context` (4.5 MB). Ben: close Pi, stop, status, `mv .../eidnara/context ...` (to keep his own), `tar -xpf ...`, `pi`, one message. 11 lines; the transfer between machines not counted. | 93 s (18:24:17 to 18:25:50) | In his clone: 0 of 30. At a clone he makes at Ada's absolute path (2 more lines; `/home/ada/...` needs root on a real machine): 30 of 30, each "User stated:", and her 3 rejected approaches by search. | Four surfaces say there is no memory and none says where it is (`OUTSIDE-use-copy-serves-first-persons-path-alone`). Ben's own 2 rules are gone while the copy stands; to have them back: stop, `rm -rf`, `mv` (3 lines), and Ada's are gone again. The copy is 2 of her 2 projects, 5 sessions, 87 messages (`OUTSIDE-use-copy-brings-every-project-and-typed-message`). |
| W2 a file in the repository (tried first) | Ada: 7 list commands, 29 rows copied by hand into `AGENTS.md`, `git add`, `git commit`, `git push`. Ben: `git pull`, `pi`. 11 lines and the hand copy. | list 21 s; the git lines and Ben's session under 1 min; the hand copy not timed | 29 of 29 live rules in the first request, through Pi. In Eidnara's memory: 0. The rejected approaches: not handed over (the list's rows hold no reason). | Nothing in Eidnara names this way. A person who also has the rules in memory is given them twice: Ben's request held 28 rules twice (`OUTSIDE-use-rule-file-is-the-hand-over-and-memory-doubles-it`). |
| W3 a pasted list (tried first) | Ada: 7 list commands, hand copy, send. Ben: one paste, Enter. | paste to answer 3 s (18:31:25 to 18:31:28); the capture request went out with the turn (18:31:26) and all 30 were listed by 18:31:54 | As 30 plain lines: 30 of 30 stored "block: User stated: ..." and served in his next session (32 rules with his own 2). As a list behind a line that ends in a colon: stored "not in block: User stated: ...", served to no session. | Stored as Ben's own statements. The list form is kept out of the block and no line says why. Five rules pasted both ways stand twice in his list (`OUTSIDE-use-pasted-rules-become-the-receivers-own`). |
| W4 gateway | Tool mode: reads the store of the machine it runs on; nothing crosses. Seeding mode on Ben's machine: `touch ~/.local/share/eidnara/portable-seeding.marker`, then one `eidnara-host gateway --seed '{"workspace":"ws-1","directory":"<root>","existing_project":true,"write":{"put":{"name":"ada-r02","memory":{...}}}}'` a rule: 31 lines of about 300 bytes. Ran 2 of 30. | under 1 s a rule | 0 of 30 in the block. Each is "not in block" and found by search; the one of kind `user` reads "Print every timestamp in UTC." with `trust=[labeled]`, the one of kind `assistant` "(written with the memory tool; a search finds it)". | The README calls the mode test support. Each put prints an `object_id` and a `revision` that Ben must keep to retire the rule later. |

### Task 3. The same for five chosen rules and not the others

| Way | Steps and typed lines | Time | Outcome | Dead ends |
|---|---|---|---|---|
| W1 whole copy | no way | | The copy is the whole store: every rule of every project, or none. README line 99: "No command copies the statements of another one." | |
| W2 file | Ada: find the five (`/eidnara-memory-mark list WORDS`, one command a rule, or the 7 pages), copy five rows by hand into the file, 3 git lines. Ben: `git pull`. | not run apart from task 2 | As task 2, W2: through Pi, not through memory. | As task 2. |
| W3 paste | Ben pastes five lines. Ran both forms: a list behind "Ada sent me five rules of this project:" (Ben, 18:30:39), and five plain lines (Cyd, 18:39:07). | 4 s each to the answer | List form: 5 of 5 "not in block: User stated:". Plain lines: 5 of 5 "block: User stated:". | In Cyd's run one pasted line disagreed with a rule of his own, and where the extractor read it as his correction his rule left every list without a notice (task 4). |
| W4 seeding | 1 `touch` and 5 `--seed` lines. Ran 2. | under 1 s each | Search only; 0 in the block. | As task 2. |

### Task 4. Both state a rule that contradicts the other's, and each wants to see that the other disagrees

Ada: "Write each commit message in the imperative mood." Ben, in his own store: "Write each commit message in the past tense."

| Way | What each can see | Run |
|---|---|---|
| any | No way. No surface on either machine shows the other person's rule as the other's, or that two rules disagree. Ada learns of Ben's rule in no way but by Ben telling her. | |
| W1 whole copy | Ben's rule is not in the copy (step 4: "two stores cannot be joined"), so behind the copy Ada's rule alone is served, as "User stated:", at her path. His own stands in the `context` he moved out and is served nowhere. | 18:25 to 18:27 |
| W2 file | Ben's request holds the file's line "- Write each commit message in the imperative mood." and his block's "User stated: Write each commit message in the past tense." Nothing compares them (README line 87: "Eidnara does not compare the two, and a session can be given both"). | 18:47, `runs/14-*` lines 72 and 96 |
| W3 paste | Both stand in Ben's block, 20 lines apart, both "User stated:", sorted by id, with nothing that says which is later or whose (`runs/09-*`, lines 8 and 28). Or, where the extractor reads the pasted line as Ben's correction of himself, his own rule is replaced: the session says nothing, `/eidnara-memory-mark list release` says "No memory of ... has "release". ... one that a correction replaced can be missing as well.", and only the old id leads to "mem_05c7... is an earlier version of mem_2da7...; this answer is for the newest." (Cyd's run, with his rule "Deploy the service only from the branch named release." against Ada's "... named main."). | 18:31 and 18:39 |
| W4 seeding | A seeded rule never enters the block, so it stands beside the receiver's rule in search results alone. | not run |

Part 2 holds tasks 5 to 8, what the lead's list asked to look for with the place of each answer, and the limits.
