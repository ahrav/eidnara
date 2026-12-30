OUTSIDE use: what a person types while the workspace is archived becomes memory behind the restore, 12 of 12 sentences, though the README and the status say that nothing is taken, and the drop command does not reach it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 made and installed by the README's Install block (payload-manifest.json sha256 55321527a105...), Pi 1.12.0, OpenCode 1.19.6, a scripted model that takes each sentence beginning "We always" for a rule. One data root, two projects (`alpha`, the one acted on, and `beta`, the neighbour), a Pi and an OpenCode session open in each.

**What the documents say.** README, "Turning Eidnara off": "To take one workspace's memory out of use and keep it, archive it [...]. Its people are then served as with memory off". README, "Configuration", of memory off: "What is said while it is off is not read later either: once capture is on again, each session is read from the last change of your file on. [...] `memory.enabled` [...] count the same way [...]. So to keep an evening out of memory, turn capture, memory or Eidnara off in your own file". A reader takes from the two that what is said during an archive is not read later.

**What ran.** `eidnara-host workspace archive --workspace any --directory $S/w/alpha --operator ops-h342` printed `{"state":"archived","at":"2026-12-30T14:40:42Z"}` and exit 0. In the open Pi session of alpha I typed "We always pin alpha dependencies zq1a3." and in the open OpenCode session "We always review alpha migrations twice zq1a4."; each was answered, and no capture request went to the model. Pi's `/eidnara-status` said, word for word: "- Memories: 0 [...] **Memory:** Automatic capture is off: it takes nothing from what you say in this session now." OpenCode's said the same sentence and went on: "2 earlier messages are still stored for it [...]. To drop them, run: /eidnara-memory-mark drop-waiting" (the two it counts are a closed session's; the sentence just typed is not among them, see below).

`eidnara-host workspace restore --workspace any --directory $S/w/alpha --operator ops-h342` printed `{"state":"open"}`; `workspace show` read `"memories":2`. One further turn in each open session ("what do we do before a commit?"), and 8 s later `workspace show` read `"memories":4`; a new session's block held

```
mem_4d950eb33005563e9c2ab43858f0927e: User stated: We always review alpha migrations twice zq1a4.
mem_a65eee360fc3ae8850d0a10d5d44e669: User stated: We always pin alpha dependencies zq1a3.
```

beside the two rules from before the archive. Pi said nothing at the restore.

**Every way I tried it, the sentence came back at its session's next turn behind a restore.**

| Sentences typed while alpha was archived | Session | Behind the restore |
|---|---|---|
| zq1a3, zq1a4 | Pi and OpenCode, open at the archive, open at the restore | stored at the next turn (`"memories":2` to 4) |
| zq1a9, zq1a10 | the same two, behind a daemon restart with the archive standing | stored at the next turn |
| zq1a80, zq1a81 | open at the archive; the person ran `/eidnara-memory-mark drop-waiting` before the restore | stored at the next turn (2 to 4) |
| zq1a90, zq1a91 | open at the archive, closed before the restore, continued behind it (`pi --session <id>`, the same OpenCode session) | `"memories":4` for 30 s behind the restore, 6 behind one typed line in each |
| zq1a95, zq1a96 | opened while archived, open at the restore | stored at the next turn |
| zq1a30, zq1a31 | opened and closed while archived (15:00 UTC), continued 25 minutes and two more archives and restores later | stored at the first turn of each (10 to 11 to 12) |

12 of 12. Four more sentences were under way when an archive came (two whose request was at the model, two whose capture was at the model): none was stored while the archive stood, all four were behind the restore; these wait in the daemon's queue (`eidnara daemon status`: "Capture queue: waiting 2, leased 0, retrying 2"). The one thing that kept a sentence out was never to go on with its session: for 90 s behind a restore with no session of alpha taking a turn, nothing was stored.

**The remedy that the status names does not reach them.** With alpha archived, zq1a80 typed in Pi and zq1a81 in OpenCode: Pi's `/eidnara-memory-mark drop-waiting` answered "## Eidnara Memory: Nothing Waits / No message of this project in Pi (<path>) waits to be read for memory." OpenCode's asked "Drop 4 messages of this project in OpenCode [...] that wait to be read for memory?" and with its `--yes` form answered "4 messages of this project in OpenCode (<path>) dropped. [...] Capture makes no memory of them". Both sentences were memories behind the restore. The store shows why: the four rows that the drop marked `dropped_by_user` belong to two closed OpenCode sessions of the project (a "hello" and its answer each); for the two sentences typed during the archive `store.memory_capture_jobs` held no row until 15:19:30, the second of the first turn behind the restore, when each session's plugin offered them.

**What does keep them out today.** A change of the user file behind the restore and before the session goes on. With zq1a101 (Pi) and zq1a102 (OpenCode) typed while archived, I restored, added two spaces behind a value in `eidnara.jsonc`, and let each session take a turn 3 s later: the capture request held the new message alone, and `workspace show` read `"memories":12` before and after. The README's rule for the file ("what was typed before the last change of the settings file is not read into memory later") does it; nothing sends the operator or the person there from the archive, and the file is the whole data root's: by the same rule a neighbour's messages that were not yet read would be passed over with it, which I did not measure.

**The control, the user file's switch, same build, a data root of its own.** `"enabled": false` written into `memory` of the user file, four sentences typed in an open Pi and an open OpenCode session (zq3c3 to zq3c6), the line taken out, one more turn each: `workspace show` read `"memories":2` before and after, the capture request held the new message alone, and Pi told the person: "Eidnara takes what you say into memory again. It was off [...]. Capture passes over what you said while it was off." 0 of 4 became memory.

**Where it stands.** `docs/host-wire-protocol.md` section 7.20: "While the project is archived, its memory switch is off on every route, including routes already open [...]; restore puts back the switch each route was opened with", and "`memory.capture` can queue a message; once the archive is known, `memory.capture.next` hands out no work for the project". So a message offered before the archive waits in the queue, and a message typed while it stands is offered by the session's plugin at its next turn behind the restore, since nothing moves the point from which a session is read, as a change of the user file does ("each session is read from the last change of your file on"). In the code the rule of the file is `ReadFrom` in `crates/daemon/src/memory_capture/switch.rs`: a message is read only where it was said later than both the time at which capture came on again behind a no of the user's file (`since_ms`, from the store's one `CaptureMark` for the user) and that file's last change (`changed_ms`); an archive or a restore of a project moves neither. README lines 1349 to 1355, the status text of both harnesses and their drop command do not say it.

**What I would change.** One of two. Either an archive and its restore move the point from which each session of the project is read, as a change of the user file does, so that "served as with memory off" holds for what is said as well; the control shows that the product has that rule and its notice. Or the documents and the product say what happens: the README's archive paragraph ("what its people type while it is archived is read for memory once they go on with their session behind the restore"), the status in place of "it takes nothing from what you say in this session now", and a drop command that takes those messages.

**Limits.** One host, one build, one run of each row; the longest wait between a sentence and its session's next turn behind a restore was 25 minutes, so the 48 hours and the 30 days that the README names for messages that wait were not reached. The rig's OpenCode is `opencode serve` without a terminal: what OpenCode's terminal would have said at the restore was not seen. Records: `walk.log` (acts 2.1, 3.1, 2.2, 2.3, 3.2, 2.4, 2.5, 2.5b, 2.9, 2.10, 2.11, 3.5 and CONTROL) in `~/research/outside/` and under `outside/h342/out/` on the branch `eid-outside/eid-1/outside-h342-usability`.

**Replay.** The finding was walked once more from its start on a fresh data root with a fresh home and fresh checkouts (15:45 UTC, `replay.log` beside `walk.log`, part R3): two sentences typed in the open Pi and OpenCode session while archived; `/eidnara-status` in Pi "Automatic capture is off: it takes nothing from what you say in this session now."; `/eidnara-memory-mark drop-waiting` answered "Nothing Waits" in Pi and, with no other session's message waiting there, in OpenCode as well; behind the restore and one turn each `workspace show` went from `"memories":2` to `"memories":4` and the next session's block held both. With it, 14 of 14.
