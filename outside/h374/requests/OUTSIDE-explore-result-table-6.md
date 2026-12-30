OUTSIDE explore: result table, part 6 of 6: the rows that came behind the lead's reading of part 5

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h374; the builds, the rig and the place of the records are as part 1 names them. The lead's answer to part 5 is
of 23:41 UTC; that part held rows 61 to 69 then. I appended rows 70 and 71 to its file at 23:42 and 23:44, so they may
be unread; they stand here again, word for word, with rows 72 to 74. Every cell is on Build A (`cd8a1ac191`) and ran
once.

| # | Cell | What I did | What I saw | For O5.2 |
| --- | --- | --- | --- | --- |
| 70 | `sel-10-each`, `sel-10-once` | one session of ten turns, each message naming the same rule's word, selection alone; then the same with each record printed once a session | a block at every submit: the hook prints 631 bytes a turn (1,502 at the tenth), the request grows from 51,084 to 59,566 bytes and its tenth holds 10 blocks; once a session: 631, then 0 eight times, then 1,114, the request grows to 53,591 and holds 2 blocks | the selection's cost over a session, and its cure in the host |
| 71 | `final-3-killed` | the last form; a headless session's process killed (by the seat, its own process) 3 s into a turn of 20 s; then another session | of the killed session the hook was handed `SessionStart` and `UserPromptSubmit` alone (`"noted":"fceabc94"`); the next session's own process at `Stop`: `"settled":{"handed_to_the_spool":2,…}`, `"from_spool":{"parts":2,"accepted":true}`, `taken`; `{"h374final6":1}` | the rule that row 19 lost is kept by the last form |
| 72 | `conf-1` | the last form with its words from a file of the user's own (`--config` in the registration's command line), one host session name for every project, in a second project whose own settings file sets the hook's variables | `"principal_from_the_file":"me"`; no selection ran; but `"from_spool":{"parts":1,"accepted":false},"pieces":["idle"]`: the same workspace, principal and host session under a second mapped project | one name for all projects is one session under two roots, and its `offer` is not taken |
| 73 | `conf-2` | the same with the mapped directory's digest behind the host session's name | `"from_spool":{"parts":2,"accepted":true},"pieces":["taken","idle"]`; `User stated: The lamp of this project is called h374conf2.` and `… the lantern … h374conf1.` with `"author":"me"`; a Find under `someone-else`: `{"n":0}` | the repository's file no longer steers the hook (against row 66) |
| 74 | `conf-3-long` | the prompt of 92,447 bytes of row 68, the hook cutting it at line ends into parts of at most 60,000 bytes | `"from_spool":{"parts":2,"accepted":true}`; two pieces, `prompt` 74,269 and 46,186 bytes, both `taken`; `User stated: The beacon of this project is called h374big3.` | the rule that row 68 lost is kept |
| 75 | `tty-20-big-paste` | a terminal session: a block of 40 lines pasted, a typed tail, Enter; no capture | the event's `prompt` holds the block between `<pasted_content id="9bdb">` and `</pasted_content id="9bdb">`, the typed tail behind them; the harness's `history.jsonl`: `"display":"[Pasted text #1 +40 lines] Keep this in mind."` | a long paste is marked in the prompt; a short one is not (row 49) |
| 76 | `tty-21-big-paste-capture` | the same handed in whole as `by: user` (first form), the scripted extractor quoting each of the 40 lines as the user's | `"offer":{"by":"user","text_bytes":2357,"outcome":"accepted"}`, one piece with 40 memories, `taken`; a Read: `Relayed text: RUNBOOK line 01: rotate the archive h374pasted01 weekly.`, label `inferred`, and so for lines 02 and 40 | the daemon's settling takes the harness's mark: no line of the marked paste is `User stated` |

The findings behind these rows: `OUTSIDE-explore-hook-select-once-a-session` (70), `OUTSIDE-explore-hook-last-form`
(71, run behind it), `OUTSIDE-explore-hook-last-form-2` (72 to 74), `OUTSIDE-explore-hook-paste-marked-by-the-harness`
(75, 76).

**What these rows change in parts 3 and 5.** The conditions of a host on the hook road are eleven: the ten of the
result note and one more that row 72 showed, that the host session's name (or the workspace's id) is one a project.
The hook's last form keeps ten of them, each by a run [57 to 59, 64, 71, 73, 74, with 23 and 25 for the two that it
took over from the first form's switches]; the eleventh, a paste or a piped document handed in as the user's, no host
can keep where the harness does not mark the paste [49, 7]; where it does, the daemon stores the lines as relayed
text [75, 76]. The program stands at 423 lines, 333 of them code, on the branch.
