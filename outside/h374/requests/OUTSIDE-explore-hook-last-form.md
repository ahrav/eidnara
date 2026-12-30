OUTSIDE explore: the hook's last form, in which a submit is only noted and the turn's end settles it: of the six cases that the first form lost, held or misnamed, five are kept and one cannot be

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358, headless and at a pseudo terminal; a scripted model. Branch
`eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/hook.ts` whole; `records/hooklog/final-1.jsonl`,
`final-2.jsonl`, `tty-14-final.jsonl`; `rig/steps-tty-14.json`). Several findings of this seat ended with an order that
I had not built. This is that order, built and run, so that what I would change stands on a run.

**The last form** (`H374_CAPTURE=1 H374_OFFER_AT=stop H374_WORK=detach H374_HOST_SESSION=claude-code H374_SPOOL=1`):

1. At `UserPromptSubmit` the hook notes the event's `prompt_id`, the session file's path and the text in a file of
   its own, and ends. No gateway is started for capture. (The selection, where it is on, still makes its Find there.)
2. At `Stop` the hook starts a process of its own and ends. That process settles each noted prompt by the harness's
   session file: what the file calls `typed` or `sdk` is handed in as a part of `by: user`; what it calls the
   harness's own (`system`, `task-notification`) is dropped; a prompt with no entry yet stays noted. Then it binds
   under the project's one host session name, hands in, and asks `work` until `idle`.
3. At `SessionEnd` the hook settles and asks in its own process, since no `Stop` comes behind an interrupt.
4. A part that finds no Bind waits in the spool for the next one.

**The runs.** `final-1` (headless, the selection on: a typed sentence, and a line that makes the scripted model start a background
subagent which says a marked sentence), the hook's lines in the order written:

```text
{"event":"UserPromptSubmit","ms":32,"noted":"6b77afc3","select":{"results":8}}
{"event":"Stop","ms":4,"detached":127064,"transcript_origin":{"promptSource":"sdk","kind":null}}
{"event":"UserPromptSubmit","ms":1,"noted":"85c5817b"}
{"event":"Stop","ms":4,"detached":127113,"transcript_origin":{"promptSource":"system","kind":"task-notification"}}
{"event":"Stop","ms":12,"settled":{"handed_to_the_spool":0,"dropped_as_the_harness_own":1,"kept_without_an_entry":0},"detached_child":true,"pieces":["idle"]}
{"event":"Stop","ms":193,"settled":{"handed_to_the_spool":1,"dropped_as_the_harness_own":0,"kept_without_an_entry":0},"detached_child":true,"from_spool":{"parts":1,"accepted":true},"pieces":["taken","idle"]}
```

Afterwards a Read answers `User stated: The courier of this project is called h374final1.`, and a Find for the
subagent's word answers `{"word":"h374final2","n":0}`: the notice was never handed in. `final-2` (headless, the
selection off): `"UserPromptSubmit","ms":1,"noted":"58d7900e"`, `"Stop","ms":4`, and the process of its own
`"from_spool":{"parts":1,"accepted":true},"pieces":["taken","idle"]` in 190 ms; `{"h374final5":1}`.

`tty-14-final` (a terminal session: a typed rule; a second rule whose turn is interrupted with Esc after 2 s; the
input emptied; `/clear`; a line; `/exit`):

```text
{"at":"12:38.934","event":"UserPromptSubmit","session":"f151","ms":32,"noted":"ff22212e"}
{"at":"12:44.203","event":"SessionEnd","session":"f151","ms":196,"reason":"clear","settled":{"handed_to_the_spool":1,"dropped_as_the_harness_own":0,"kept_without_an_entry":0},"from_spool":{"parts":1,"accepted":true},"pieces":["taken","idle"]}
```

and afterwards `{"word":"h374final3","n":1}`, `{"word":"h374final4","n":1}`: the rule of the interrupted turn is
stored, settled at the `/clear`.

**The six cases, first form against last form.**

| Case | First form: handed in at the submit, work inside the `Stop` hook, host session the harness's id | Last form |
| --- | --- | --- |
| the harness's notice of a background subagent | handed in as `by: user`; the daemon stored it `Relayed text`, `inferred` (`cap-7-subagent`) | dropped by the session file's word; no record (`final-1`) |
| Esc, then `/clear` | the rule is not stored (`tty-4`: `{"h374tty9":0}`) | stored (`tty-14-final`: `{"h374final4":1}`) |
| a second session ends while the first one's lease stands | the second one's rule is not stored (`cap-16-two`) | stored by the first one's loop (`cap-16b-two-fixed`, the same host session name) |
| no Bind to be had (sixteen connections in use; the daemon stopped) | the rule is lost (`cap-15-busy`) | spooled and handed in at the next Bind (`cap-17-busy-spool`, `cap-18-down-spool`) |
| a second message typed during the work | its turn ends 8,399 ms behind its submit (`tty-11-work-wait`) | 78 ms (`tty-12-detached`); the `Stop` hook takes 4 ms |
| a pasted block, a piped document | handed in as `by: user`, stored `User stated` (`tty-2`, `cap-5-piped-doc`) | the same: the session file calls the first `typed` and the second `sdk` |

At the submit the capture's share of the hook falls from a gateway's start, a Bind and an `offer` (the hook's clock:
12 to 20 ms) to one appended line (1 ms in `final-2`); the hook's process itself, about 27 ms of Bun's start, stays.

**What it comes to.** The program is 357 lines, 289 of them code, over the line client of 106 (90); the first form was
198 (162). Every line of the growth answers a run that lost, held or misnamed something. That list of runs is what a
reference host for a hook (T5, #2196) can start from, and the one case that stays open is not the host's to close: it
needs a word of the contract for a text of the user's turn that the host cannot call typed (finding
`OUTSIDE-explore-hook-not-typed`).

**Limits.** Each cell once; a scripted model. The noted prompts and the spool are plain files without a lock: two of
the hook's own processes that settle at the same instant can race, and no run here made them. The settling reads the
harness's session file, whose members no document of the harness promises. In `final-1` and `final-2` the headless
harness had ended before its hook's process finished the work; that process is detached and went on.
