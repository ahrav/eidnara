OUTSIDE explore: in a terminal session the leased work inside the harness's `Stop` hook holds the person's next message for the model's time: 8.4 s here against 0.08 s with the work in a process of its own

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2, and the deadline side of O5.4), host x86_64. Build: the head of
`eid/eid-1/2167-gateway-serves-capture` (`cd8a1ac191`); Claude Code 2.1.358 at a pseudo terminal (`rig/tty.ts`); a
scripted model, with a wait of 5 s behind each piece of leased work (`H374_INFER_DELAY_MS=5000`) in the place of a
real model's time. Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/steps-tty-11.json`,
`rig/steps-tty-12.json`, `records/hooklog/tty-11-work-wait.jsonl`, `tty-12-detached.jsonl`).

**What I saw.** The first finding of this seat said of the headless runs that the work at `Stop` "stands behind the
turn's answer, not ahead of the model's request". In a terminal session that holds for the turn that was answered and
not for the next one. A person who types the next message while the `Stop` hook still runs the leased work has that
message handed in at once and answered only when the hook has ended.

**The run.** Two typed lines in one session: the first and Enter; the second 1.5 s later, its Enter 0.5 s after that,
while the first turn's `Stop` hook runs. Cell `tty-11-work-wait` (`H374_CAPTURE=1 H374_WORK=stop`), the hook's lines:

```text
{"at":"56:46.405","event":"UserPromptSubmit","ms":17,"prompt":"The ledger of this project is called h374tty21.","offer":"accepted"}
{"at":"56:48.538","event":"UserPromptSubmit","ms":16,"prompt":"The second line, typed while the work of the first","offer":"accepted"}
{"at":"56:46.512","event":"Stop","ms":10346,"pieces":["taken","taken","idle"]}
{"at":"56:56.937","event":"Stop","ms":13,"pieces":["idle"]}
```

The first turn's `Stop` hook began at 56:46.512 and ran 10,346 ms: its loop, which asks until `idle`, took the second
message's part as a second piece. The second message was submitted at 56:48.538 (the screen: `Queued · ctrl+x ctrl+s
to send`) and its own turn ended at 56:56.937: 8.4 s for a turn that the scripted model answers in milliseconds.

Cell `tty-12-detached`, the same keys with `H374_WORK=detach`: at `Stop` the hook starts a process of its own, hands it
the event and ends; that process binds and asks for the work.

```text
{"at":"57:53.150","event":"UserPromptSubmit","ms":18,"offer":"accepted"}
{"at":"57:53.258","event":"Stop","ms":4,"detached":123525}
{"at":"57:55.287","event":"UserPromptSubmit","ms":17,"offer":"accepted"}
{"at":"57:55.365","event":"Stop","ms":4,"detached":123607}
{"at":"57:55.400","event":"Stop","ms":12,"detached_child":true,"pieces":["idle"]}
{"at":"57:53.293","event":"Stop","ms":10348,"detached_child":true,"pieces":["taken","taken","idle"]}
```

The second message's turn ended 78 ms after its submit. The first turn's process did both pieces in 10,348 ms beside
the session; the second turn's process read `idle`, since the first one's lease stood. All four sentences have their
record (`{"word":"h374tty21","n":1}`, `h374tty22`, `h374tty23`, `h374tty24`, each 1).

| Where the leased work runs | The `Stop` hook's own time | From the second message's submit to the end of its turn |
| --- | --- | --- |
| inside the `Stop` hook (`tty-11-work-wait`) | 10,346 ms | 8,399 ms |
| in a process that the `Stop` hook starts (`tty-12-detached`) | 4 ms | 78 ms |

**Where it stands.** In the host, not in the product: the contract leaves the time of the work to the host ("The host
runs it on a model of its own, under its own accounting, deadline and cancellation"). It belongs with the other
conditions of a hook host: a reference host for a hook (T5, #2196) that asks `work` at `Stop` should not do the model
run in the hook's own process.

**What I would change.** Where the hook road is documented: the hook hands in at `UserPromptSubmit` (12 to 20 ms here)
and starts the work at `Stop` in a process of its own, bound under the project's one host session name, so that a
second such process reads `idle` and the first takes its part (as the last two lines of `tty-12-detached` show).

**Limits.** One run of each cell; the 5 s are a set wait and no model's time; a real extraction can take longer or
shorter, and the hold follows it. One version of Claude Code, one terminal size. The driver sent the second line
without waiting for a quiet screen (`"now": true`); five earlier runs of the driver that typed a line and its Enter in
one burst settle nothing and stand under `records/broken/driver/` with a note, their control among them.
