OUTSIDE explore: the harness's own session file says who wrote a prompt, by the turn's end and not at the submit; it tells a notice of the harness from a person's prompt and does not tell a paste or a piped document from typing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358; a scripted model. Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/`
(`rig/hook.ts`, the function `origin` and the guard `source`; `records/hooklog/cap-19-notice-guard.jsonl`,
`cap-20-origin.jsonl`, `tty-13-origin.jsonl`). This adds to the finding `OUTSIDE-explore-hook-not-typed`, which said
that the event names no origin of its text.

**What I saw.** Every hook event names the session's file (`transcript_path`). Claude Code 2.1.358 writes there, for
each prompt, an entry under the event's `prompt_id` with a member `promptSource` and an `origin`. Read from the files
of the cells that ran:

| The prompt | `promptSource` | `origin` |
| --- | --- | --- |
| a line typed in a terminal session (`tty-2`) | `typed` | `{"kind":"human"}` |
| a block pasted into that session with a typed tail (`tty-2`) | `typed` | `{"kind":"human"}` |
| the argument of `claude -p` (`cap-20-origin`) | `sdk` | none |
| the argument with a document on standard input (`cap-5-piped-doc`) | `sdk` | none |
| the harness's notice of a background subagent's end (`cap-20-origin`) | `system` | `{"kind":"task-notification","producer":"session-task",…}` |

So the file tells the one case in which the daemon's own settling had to step in (the notice) and does not tell the
two in which nothing stepped in (the paste, the piped document).

**When the hook can read it.** Not at the submit. The hook looked for the entry of its event's `prompt_id` at
`UserPromptSubmit` and at `Stop` (`cap-20-origin`, a typed line that starts a subagent, then the notice):

```text
{"event":"UserPromptSubmit","transcript_origin":"no entry yet","offer":"accepted"}
{"event":"Stop","transcript_origin":{"promptSource":"sdk","kind":null},"pieces":["taken","idle"]}
{"event":"UserPromptSubmit","transcript_origin":"no entry yet","passed_over":"source"}
{"event":"Stop","transcript_origin":{"promptSource":"system","kind":"task-notification"},"pieces":["idle"]}
```

and in a terminal session (`tty-13-origin`): `"UserPromptSubmit","transcript_origin":"no entry yet"`, then
`"Stop","transcript_origin":{"promptSource":"typed","kind":"human"}`. At the submit the entry is not written yet, so
the hook's guard there goes by the notice's opening (`<task-notification>`), which passed the second submit over
(`"passed_over":"source"`; afterwards `{"h374kilo2":0}`, `cap-19-notice-guard`).

**What follows for a host of this kind.** A host that wants the harness's own word on a prompt's origin hands the
prompt in at the turn's end and not at the submit: it keeps the event's `prompt_id` and text, and at `Stop` reads the
entry and hands in what the file calls `typed` or `sdk`. That also takes the gateway's start out of the path to the
model's request (22 ms a submit in the timing table of the first finding). I did not build that order; the hook here
hands in at the submit and guards by the opening.

**Where it stands.** In the harness's file format, which no document of the harness that I read promises; a later
release can change the members. That is the usual price of a harness's own files (seat h167 took OpenCode's).

**What I would change.** In the reference host for a hook (T5, #2196): take the origin from the session file at the
turn's end where the harness writes one, and say in its text that a paste and a piped document are still handed in as
the user's, with the consequence that the finding `OUTSIDE-explore-hook-capture-reaches-pi` shows.

**Limits.** One version of Claude Code; the entries were read in the files of five cells; the pasted block of
`tty-13-origin` got its submit and no `Stop` in that run (the script answered its question with a tool call that the
terminal asked about), so the paste's row is from `tty-2`'s file, read after the session.
