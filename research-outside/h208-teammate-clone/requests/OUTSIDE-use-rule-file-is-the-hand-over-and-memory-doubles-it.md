OUTSIDE use: the rule file is the one hand-over that works, and behind it each person's memory doubles and contradicts it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64; three people with a home and a data root each, one bare repository all cloned; a scripted model. Seat h202 took the rule file beside memory for one person; this is the same joint for two people, where the file is the only way a rule crosses from one machine to the other by itself.

**What I saw.** Ada copied her 29 live rules out of the list by hand into `AGENTS.md` (31 lines), committed and pushed (3 typed git lines). No surface of Eidnara names this way; it is Pi's own reading of the file.

- Cyd, a third person with a fresh install and an empty store, cloned and opened Pi (18:36 UTC). His first request held 29 of Ada's 30 rules, under Pi's `<project_instructions path=".../home/cyd/work/harborlight/AGENTS.md">` (`runs/10-cyd-first-request-whole.txt`), and no `<project-memory>` block; `/eidnara-memory-mark list` said "... has no memory to list." This is the only one of the ways I walked in which a newcomer's agent had the present rules at its first turn, and Eidnara had no part in it.
- Ben, who had taken the rules in by paste before the file came, pulled and opened Pi (18:47 UTC). His request (`runs/14-ben-request-with-agents-md-and-memory.txt`) held 28 rules twice, once as a line of the file and once as "User stated:" in the block, and for commit messages three lines with two meanings: line 72 "- Write each commit message in the imperative mood." (the file), line 96 "User stated: Write each commit message in the past tense." (his own memory), line 114 "User stated: Write each commit message in the imperative mood." (pasted). The block's last line says "conventions kept in the repository's files stay in those files"; nothing compares the two (README line 87 says so: "Eidnara does not compare the two, and a session can be given both").
- From here the two places drift apart by every act that the product offers. Ada's correction of a rule in her session changes her memory and not the file; her `mark_stale` takes the rule out of her block and leaves the file's line, so her own agent is still given it; a rule Ben states lands in Ben's memory alone. Each of these needs a second, manual act (edit the file, commit, push; the other pulls) that no notice asks for.

**Counts.** Rules in a newcomer's first request by the file: 29 of 29 live ones. By Eidnara's memory: 0. Rules that stood twice in Ben's request behind the file: 28. Rules with two meanings in one request: 1, in three lines. Notices on either machine about a rule held in both places: 0.

**Where it stands.** The block's closing line: `crates/daemon/src/memory_render.rs` line 430. README lines 86 to 88 ("When you change a convention that a document of the project states, change the document too").

**What I would change.** If the file is the hand-over the product means two people to use, say so where a person looks for one (the README's "Scope and lifetime" and the empty list's text: "rules that hold for everyone who works on this repository belong in a file of the repository; memory is yours alone"), and give the two places one joint: a command that writes the project's present rules into a file's section (`OUTSIDE-use-no-way-to-get-a-projects-rules-out`), and a word in the list for a rule whose text a project document already holds.

Limits: one run each; what an agent does with two lines that disagree is a model's work and was not measured.

Evidence on this host: `~/research/outside/runs/10-*`, `14-*`.
