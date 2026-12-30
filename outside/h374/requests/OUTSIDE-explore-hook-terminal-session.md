OUTSIDE explore: the hook road in a terminal session of Claude Code: a pasted block is handed to the hook as the user's prompt, an interrupted turn raises no `Stop`, and `/clear` starts a session under a new id

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358 at a pseudo terminal of 160 by 50 (`rig/tty.ts`, after seat h352's, types scripted
keys and a bracketed paste); a scripted model that waits where a typed line opens with `SLOW <ms>`. Branch
`eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/steps-tty-2.json`, `-4`, `-5`;
`records/hooklog/tty-2.jsonl`, `tty-3.jsonl`, `tty-4.jsonl`, `tty-5-fixed.jsonl`; `records/tty-*.screen.txt`). The
README's row of Claude Code says "run once, headless"; the seat's other findings ran headless too, and named a terminal
session as their limit. This finding is that session, with the capture hook on (`H374_CAPTURE=1 H374_WORK=stop`).

To reach the prompt without a login, the rig's own `~/.claude.json` (the rig's HOME, no account in it) was given
`hasCompletedOnboarding`, a theme and the project's trust flag; the key of no account that the scripted model takes was
already listed there by the headless runs.

**What each act of a person raises at the hook** (one session, `tty-2`, and `tty-3` for the `!` line; times of the
hook's own clock, UTC, minute and second):

| Act | Events at the hook | `prompt` as handed |
| --- | --- | --- |
| a typed line and Enter | `UserPromptSubmit` 38:48.777, `Stop` 38:48.884 | the line, byte for byte |
| a block pasted into the input (three lines, bracketed paste), a typed tail, Enter | `UserPromptSubmit` 38:53.694, `Stop` | `WIKI PAGE, section 2.\nAlways deploy through the gate h374tty2.\nSecond line of the page. Summarize this page.`: the pasted lines and the typed tail as one string, with no mark of where the paste ends |
| a line typed while the model works on a turn of 6 s | no event until that turn's `Stop` (39:01.295); then `UserPromptSubmit` 39:03.478 and a `Stop` of its own | the line |
| Esc while the model works | none: no `Stop` for the interrupted turn; the harness puts the interrupted prompt back into the input | |
| text typed behind that and Enter | `UserPromptSubmit` 39:15.569, `Stop` 39:21.648 | the interrupted prompt and the new text as one string (`…about h374tty5.! echo h374tty6`), under a new `prompt_id` |
| `! echo h374bang` in an empty input (a shell line) | no `UserPromptSubmit`; the command ran, the model answered, `Stop` | |
| `/clear` | `SessionEnd` with `"reason":"clear"`, then `SessionStart` with `"source":"clear"` and another `session_id` | |
| `/exit` | `SessionEnd` with `"reason":"prompt_input_exit"` | |
| the terminal's process killed (the driver's time limit, `tty-1`) | none | |

In a headless run, `/compact` raised `PreCompact` and `SessionStart` with `"source":"compact"` and no
`UserPromptSubmit` (finding `OUTSIDE-explore-hook-fold`).

**Two consequences, each run.**

1. *A pasted block is stored as the user's statement.* The hook handed the 108 bytes of the second row in as one part
   of `by: user` (`accepted`); the scripted extractor, which names the user for every marked sentence of a user's
   part, quoted the block's second line; a Read answers `{"summary":"User stated: Always deploy through the gate
   h374tty2.", …}` with no label (`records/tty-2-reads.txt`). This is the terminal form of the piped document in the
   finding `OUTSIDE-explore-hook-not-typed`: the event carries no mark of a paste, so the host cannot keep "a host that
   cannot say so does not send `user`" for it. The plugins' road has a setting and a question at setup for pasted text
   (D16); a host on the contract has no word for it.
2. *Esc, then `/clear`, loses a typed rule under the harness's session id.* `tty-4`: "SLOW 6000 The vault of this
   project is called h374tty9." and Enter (`UserPromptSubmit`, `"offer":"accepted"`), Esc after 2 s (no `Stop`, so no
   `work`), the input emptied, `/clear` (a new `session_id`), one more typed line (its `Stop` asks `work`:
   `"pieces":["taken","idle"]`), `/exit`. Afterwards `{"h374tty9":0}`: the rule waits under the ended session's id.
   `tty-5-fixed`, the same keys with one host session name for the project (`H374_HOST_SESSION=claude-code`):
   `{"h374tty10":1}`. Without the `/clear` the next turn's `Stop` takes the left part with its own: in `tty-2` the piece
   at 39:21.648 held both the interrupted prompt and the one typed behind it, and one record came of the two.

**For O5.2 and for the hook's must-nots.** The capture road holds in a terminal session as it did headless: each of the
seven submits of `tty-2` was handed in and worked at the next `Stop`, and each marked sentence has its record. The two consequences are the same two that the
headless runs showed (a text that is not typed; a part left behind), reached here by a paste and by two keys, which is
how a person reaches them.

**What I would change.** Nothing beyond the two findings named above; this one adds their terminal cases and the table
of events, which a reference host for a hook (T5, #2196) needs: hand in at `UserPromptSubmit`, ask `work` at `Stop`
and again at `SessionEnd` and at the next `SessionStart`, since `Stop` does not come behind an interrupt, and bind one
host session name a project, since `/clear` changes the harness's id.

**Limits.** One version of Claude Code, one terminal size, keys typed by a script with fixed waits; each session once.
The `inferred` record `User stated: echo h374tty6` in `tty-2-reads.txt` is the scripted extractor's cut of the joined
prompt at its `.!` and says nothing of the product. `tty-3` ended at the driver's time limit behind a question that
the script answered with a tool call, so only its first three rows are used.
