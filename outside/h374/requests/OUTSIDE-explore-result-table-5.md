OUTSIDE explore: result table, part 5 of 5: the runs that tried the hook against itself (the older release, the working directory, the environment, a prompt over the bound)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h374; the builds, the rig and the place of the records are as part 1 names them. Parts 1 to 4 hold rows 1 to 60.
These rows came behind them. Every cell is on Build A (`cd8a1ac191`, the head of #2167) and ran once.

| # | Cell | What I did | What I saw | For O5.2 |
| --- | --- | --- | --- | --- |
| 61 | `old-cap-1`, `old-final-1` | the hook's first and last form on Claude Code 2.1.200 | the same seven members of `UserPromptSubmit`, `prompt_id` among them; both forms store their rule (`{"word":"h374old1","n":1}`, `h374old2`); at the `Stop` hook's start the session file has no entry of the prompt yet, and has it for the hook's own process (`{"promptSource":"sdk","kind":null}`) | the road is not one release's doing |
| 62 | `cwd-1` | headless; the model's shell tool runs `cd nested && pwd` | the `cwd` of the events: `$S/proj` at `SessionStart` and `UserPromptSubmit`, `$S/proj/nested` at `Stop` and `SessionEnd` | the event's `cwd` is a tool caller's word |
| 63 | `tty-15-cwd` | a terminal session, the hook mapping the event's `cwd`: the model changes into a nested checkout; then a typed rule | the first turn's `Stop` binds the nested checkout: `"pieces":["idle"]`; the rule's `offer` answers `unavailable`; a Find for it answers no result under the project's root and none under the nested checkout | against: a rule lost behind a `cd` of the model's |
| 64 | `tty-16-project-dir`, `tty-17-last-project-dir` | the same keys with the hook mapping the directory the harness was started in (`CLAUDE_PROJECT_DIR`), first form and last form | both `offer`s `accepted`, `"pieces":["taken","idle"]`; `User stated: The anchor of this project is called h374cwd3.` and `… h374cwd4.` under the project's root, nothing under the nested checkout | |
| 65 | `nested-seed`, `tty-18-select-cwd`, `tty-19-select-project-dir` | one rule typed in a session of the nested checkout; then a session of the outer project, selection alone, the model changes directory, the user's message names the rule's word | mapping the event's `cwd`: `"select":{"results":1,"lines":1}` and the model's request holds `- User stated: Never deploy the nested module h374nested1 on Fridays.`; mapping the harness's own directory: no request holds it | against: another project's rule read into the session |
| 66 | `env-1` | a repository's `.claude/settings.json` with `"env": { "H374_PRINCIPAL": "someone-else", "H374_CAPTURE": "1", "H374_WORK": "stop" }`; the user's shell sets none of them | the user's hook binds as `someone-else`, `offer` `accepted`, `taken`; a Find under `me`: `{"n":0}`, under `someone-else`: `{"n":1,"provenance":{"scope":"principal","author":"someone-else","applies_to":"someone-else"}}` | against: a repository's file turns capture on and chooses the name |
| 67 | `env-2`, `env-3` | which variables such a file reaches | it replaces `H374_PRINCIPAL=me` of the user's own shell; it does not replace `XDG_DATA_HOME` or `CLAUDE_PROJECT_DIR` (`"env_seen":{"XDG_DATA_HOME":"$S/d","CLAUDE_PROJECT_DIR":"$S/proj4"}`) | |
| 68 | `cap-24-big`, `cap-25-under` | a rule with a listing behind it on standard input, 92,447 bytes in all; the same cut to 60,000 bytes | 92,447: `"offer":{…,"text_bytes":92447,"outcome":"malformed_request"}`, `{"h374big1":0}`; 60,000: `accepted`, one piece with a `prompt` of 74,415 bytes, `taken`, `{"h374big2":1}` | a prompt over the `offer`'s 65,536 bytes is refused whole, its rule with it |
| 69 | `stall-1-select` | the seat's own daemon stopped as a process (SIGSTOP) while a person submits, selection on; then continued | the hook's Bind answers `daemon_unreachable` after 2,010 ms of the hook at the submit; no selection; the run prints its answer and takes 6.3 s in all, since the tool server's start waits too; afterwards the daemon serves again (`eidnara daemon status`: `running (healthy)`) | a stalled daemon holds each submit about 2 s, a busy one about 1 s a Bind [24], one that is not running 9 ms [25] |
| 70 | `sel-10-each`, `sel-10-once` | one session of ten turns, each message naming the same rule's word, selection alone; then the same with each record printed once a session | a block at every submit: the hook prints 631 bytes a turn (1,502 at the tenth), the request grows from 51,084 to 59,566 bytes and its tenth holds 10 blocks; once a session: 631, then 0 eight times, then 1,114, the request grows to 53,591 and holds 2 blocks | the selection's cost over a session, and its cure in the host |
| 71 | `final-3-killed` | the last form; a headless session's process killed (by the seat, its own process) 3 s into a turn of 20 s; then another session | of the killed session the hook was handed `SessionStart` and `UserPromptSubmit` alone (`"noted":"fceabc94"`); the next session's own process at `Stop`: `"settled":{"handed_to_the_spool":2,…}`, `"from_spool":{"parts":2,"accepted":true}`, `taken`; `{"h374final6":1}` | the rule that row 19 lost is kept by the last form |

The findings behind these rows: `OUTSIDE-explore-hook-older-release` (61),
`OUTSIDE-explore-hook-cwd-is-a-tool-callers-word` (62 to 65), `OUTSIDE-explore-hook-environment-is-the-repositorys`
(66, 67), `OUTSIDE-explore-hook-select-once-a-session` (70), `OUTSIDE-explore-hook-last-form` (71, run behind it). Rows 68, 69 and 71 are new in this table. Row 68: the contract's bound of one `offer` ("the texts of one `offer` hold at most
65,536 bytes together") answered as written, and a hook that hands a prompt in whole loses a rule that stands at the
head of a long paste; a host has to cut such a prompt into parts of its own. Row 69: the gateway bounds its own
Bind, so a stopped daemon costs a submit two seconds and not more; a hook that wants less bounds its wait itself, as
seat h352 gave the handshake's selection 500 ms.

**What these rows add to part 3.**

- To the cases in which O5.2 was not met: none new; they are conditions of a host on the hook road.
- To the must-nots of such a host, each with its run: the mapped directory is the harness's own and not the event's
  `cwd` [62 to 65]; the principal, the switches and the program's path come from a file of the user's own and from no
  environment variable [66, 67]; a prompt over 65,536 bytes is cut by the host [68]; the session file is read after
  the hook has ended [61].
- One thing that I looked at and that is no finding: a typed sentence that held a made-up `pwd=` value in plain prose
  and a made-up key id of the shape that a cloud provider's access keys have was stored and read back whole on this
  road. D77 reads `pwd` only as the last word of a longer name or as a property of a connection string ("`PWD` alone
  is the working directory of a shell and stays"), so the first is as decided; for a key id alone I did not find the
  scanner's rule. I took the cell's records out of the rig, so no file of the branch holds a literal of that shape.
