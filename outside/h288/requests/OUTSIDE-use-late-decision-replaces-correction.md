OUTSIDE use: a decision that waited unread replaces the correction that was typed after it, in both harnesses and in a host's Read

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h288 (use, usability), host x86_64, 29 December 2026. Builds: the release `eidnara-2026.12.28.4` (a932e6fb7) and the default branch's tip 64398ec5b, each built and installed by the README's Install block; Pi 1.12.0, OpenCode 1.19.6; a scripted model behind Bedrock's name (rig of seat h225, `peer.ts`). Records: `~/research/outside/out/{PO-repo-H-rel,PO-repo-H-tip,PO-plain-H-tip,OP-repo-H-tip}-late.json` and the same cells' logs; branch `eid-outside/eid-1/outside-h288-usability`, `outside/h288/`.

**What I saw.** The source's story with one ordinary fault in it: the summarizer model is slow once, while the first harness is open. Four tellings (Pi first in a checkout on the release and on the tip, Pi first in a folder with no repository on the tip, OpenCode first in a checkout on the tip), 4 of 4 the same. Word for word from `PO-repo-H-rel-late`:

1. Pi, `We deploy from the release branch only.` The capture request gets no answer while the session is open. `/eidnara-memory-mark list`: `.../repo has no memory to list. A rejected memory is not listed ... The daemon may read memory as off for this project.` Pi is closed.
2. OpenCode, `Which branch do we deploy from?`: `No results found`. So the person states it there: `We deploy from the main branch only.` The list: `1 memory ... mem_4f956af10f96037dfcd51e88037dfa29  block: User stated: We deploy from the main branch only.`
3. The host's task (my `host_task`, the reference client with a mapped Bind and a state file) starts, reads `User stated: We deploy from the main branch only.`, is killed, resumes: `RESULT: User stated: We deploy from the main branch only. [the Read of the saved pair answered content: unchanged since the task read it]`.
4. Pi is opened again and asked the question. Its opening reads what waits. The capture request holds `{"existing_memories":[{"id":"m1","category":"PROJECT_RULES","content":"User stated: We deploy from the main branch only.","can_replace":true,"user_statement":true}],"messages":[{"id":"source_1","role":"user","text":"We deploy from the release branch only."},...]}`: no time on either, and the newer memory offered as replaceable. The model answers as the capture prompt asks of a user's sentence that gives the same fact another value: `"replaces":"m1"`. The list in Pi: `1 memory ... mem_3e635437ab8728da11c29d0a46bcae24  block: User stated: We deploy from the release branch only.`
5. The host's task resumes once more: `RESULT: User stated: We deploy from the release branch only. [the Read of the saved pair answered changed, followed 1 time(s); the task had read: User stated: We deploy from the main branch only.]` The contract's Read answers `changed` and hands the older sentence as the record's current content.
6. OpenCode's next session: its `<project-memory>` block holds the release sentence and not the main one, and `eidnara_search` finds `mem_3e63...: User stated: We deploy from the release branch only.` alone.

Counts: 4 tellings of 4; in each, the list of both harnesses, the block of the second harness's next session and the host's resumed result hold the old value, and no surface says that the sentence now served was typed before the one it replaced.

**The same without my delay.** In 2 of 40 tellings in which Pi spoke first and nothing was delayed (`PO-plain-H-tip-stale`, `PO-plain-H-tip-sg`; both the tip, both a folder with no repository) the first typed decision stayed unread by itself: see the finding `OUTSIDE-use-first-message-waits`. In `PO-plain-H-tip-stale` the rest followed with no help of mine: the correction was stored through OpenCode at 21:14:47, Pi's next session read the waiting decision at 21:16:22 with `"replaces":"m1"`, and its list then held `mem_85eeeb2e28a5309e84f04bd224406a80  block: User stated: We deploy from the release branch only.` alone.

**Where it stands.** `crates/daemon/src/memory_capture.rs`, the builder of `existing_memories` (near line 5935 at 64398ec5b): `can_replace: is_replaceable(&row.object) && project.may_change(decision.scope_id.as_deref())`. The source message's time is at hand there (`said_at_ms`, line 186), and nothing compares it with the time of the message that the candidate memory rests on. `checked_capture_target` (near line 5984) checks kind, scope, sensitivity and that the row is unchanged since it was offered, and no order.

**What I would change.** A message may replace only what was said before it: where the candidate rests on a user's message with a later `said_at_ms` than the message being read, offer it with `can_replace: false` (and refuse the replacement in `checked_capture_target` for the same reason), so that the late sentence is stored beside the newer one as history or named `duplicate_of`/contested, never above it. The README's sentence "Eligible text already queued is also tried when a session opens" would then gain: "A sentence that waited is never taken as the correction of one you typed after it."

**Limits.** The `replaces` came from a scripted model that follows the capture prompt's rule; what a provider's model answers to the same request is not established here, and the request gives it nothing to tell the order by. One store, one person, no `principal`. The delay was made in the scripted model (its answer to the capture request held back 100 s); the two tellings without the delay are the product's own.
