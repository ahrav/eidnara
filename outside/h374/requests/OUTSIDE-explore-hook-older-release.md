OUTSIDE explore: the hook road on an older release of the harness (Claude Code 2.1.200): the events and the capture hold, and the session file's word on a prompt comes later there

## What I need

Nothing. This is an outside seat's finding for the lead, and row 61 of its result table.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.200 from npm in a directory of its own, for the session and for the hook's inner run
alike; a scripted model. Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/cc-run-old.sh`,
`records/hooklog/old-cap-1.jsonl`, `old-final-1.jsonl`). Every other run of this seat is on 2.1.358, the release that
the README's table names; seat h352 found the tool server's handshake cut at 2,048 characters in 2.1.200 against 4,096
in 2.1.358, so the older release is the nearest check of how much of the hook road is one release's doing.

**What I saw.** The road holds on 2.1.200, in the hook's first form and in its last.

Cell `old-cap-1` (first form, `claude -p "The pier of this project is called h374old1."`), the hook's lines:

```text
{"event":"UserPromptSubmit","keys":"cwd,hook_event_name,permission_mode,prompt,prompt_id,session_id,transcript_path","ms":20,"transcript_origin":"no entry yet","offer":{"id":"cc:639f26f6-9f51-4e60-a2ba-472a02e7c85f:39475557-380b-4a76-b…","outcome":"accepted"}}
{"event":"Stop","keys":"background_tasks,cwd,effort,hook_event_name,last_assistant_message,permission_mode,prompt_id,session_crons,session_id,stop_hook_active,transcript_path","ms":526,"transcript_origin":"no entry","pieces":["taken","idle"]}
```

The members of `UserPromptSubmit` are the same seven as in 2.1.358, `prompt_id` among them. `Stop` lacks the two
members `model` and `context_window` that 2.1.358 adds; the hook uses neither. The inner run that does the leased work
took the older release 526 ms of the `Stop` hook against 147 to 177 on 2.1.358.

Cell `old-final-1` (last form, "The quay of this project is called h374old2."):

```text
{"event":"UserPromptSubmit","ms":1,"noted":"d7816719","transcript_origin":"no entry yet"}
{"event":"Stop","ms":4,"transcript_origin":"no entry"}
{"event":"Stop","ms":560,"settled":{"handed_to_the_spool":1,"dropped_as_the_harness_own":0,"kept_without_an_entry":0},"detached_child":true,"from_spool":{"parts":1,"accepted":true},"transcript_origin":{"promptSource":"sdk","kind":null},"pieces":["taken","idle"]}
```

Afterwards `{"word":"h374old1","n":1}` and `{"word":"h374old2","n":1}`.

**The one difference that matters.** In 2.1.358 the session file holds the prompt's entry when the `Stop` hook starts
(`cap-20-origin`: `"Stop","transcript_origin":{"promptSource":"sdk","kind":null}`). In 2.1.200 it does not yet
(`"Stop","transcript_origin":"no entry"` in both cells), and it does some tens of milliseconds later, when the hook's
own process settles. The entry of 2.1.200 has `promptId` and `promptSource` (`sdk` here) and no member `origin`. The
last form is built for that: a noted prompt with no entry stays noted for the next event, so a late entry costs a
delay and no loss. In this run the hook's own process came late enough to find it.

**What follows.** The two things the hook road stands on, the event's `prompt` with its `prompt_id` and the session
file's `promptSource`, are both there in a release whose patch number is 158 lower. The file's `origin` is the newer
release's alone, and when the entry is written moved between the two. A reference host for a hook (T5, #2196) reads
the file after the hook has ended, as the last form does, and takes `promptSource` and not `origin`.

**Limits.** One run of each cell, headless, a scripted model; no terminal session and no notice of a background task
on 2.1.200, so `promptSource` was seen there as `sdk` alone. Two releases are no history of the format.
