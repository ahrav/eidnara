OUTSIDE use: a slip in the window's no rests capture too, and the status says that capture is on

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h434 (use, usability; O5.2), host x86_64, the default branch built at `9946d526c0a1c9690313d61874b846111ec8eff5` by the README's Install block, Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model; rig and records on the branch `eid-outside/eid-1/outside-h434-usability`, `outside/h434/`.

**What I did.** A person wants Eidnara's summaries and edits off and the rest on, which the README's row `compaction.enabled` offers ("Eidnara's management of the context window"), and writes it into the file that setup wrote with a slip of type or shape: `"compaction": { "enabled": "false" }` (cells `pi-t-win-str`, `oc-t-win-str`, each twice), `"compaction": { "enabled": 0 }` (`pi-t-win-num`, `oc-t-win-num`), `"compaction": false` (`pi-o-win`, `oc-o-win`). In OpenCode the README's row is followed: setup run again behind the change. Then the scripted hour of four sessions. Command of one cell: `bash rig/lane-slip.sh L1 18401 pi-t-win-str`.

**What I saw, by the scripted model's request log and the store.**

| | summaries | `eidnara_reduce` offered | extraction requests | rows of the capture queue at the end | block in the 2nd / 4th session |
|---|---|---|---|---|---|
| the no written right (`pi-ok-win`, `oc-ok-win`, each twice) | 0 | no | 29, 29, 31, 32 | 83 stored, 0 waiting | 586 / 693 bytes |
| the no with the slip (8 cells) | 0 | no | 0 in 8 of 8 | 0 stored, 83 waiting (29 of the user's, 54 of the assistant's, 497,347 to 497,451 bytes) | 0 / 0 bytes |
| the slip mended behind the first session (`pi-t-win-str-fix`, `oc-t-win-str-fix`) | 0 | no | 24, 26 | 83 stored | 586 / 693 bytes |

So the no takes, and capture rests with it for as long as the slip stands: no typed rule reaches a later session, and what was said waits in the store. Nothing is lost: once the quotes are taken away, the waiting messages are read (24 and 26 requests) and both rules stand in the next session's block.

**What the person is told.** The cause is named well in three places: Pi's notice at each start (`Eidnara config warning: configuration unresolved. ... (.../eidnara.jsonc: compaction.enabled is not a literal boolean) Run eidnara doctor for details. Restart Pi after fixing the file to retry loading it.`), OpenCode's second setup (`Setup edits no host setting because the proposed user Eidnara config does not load: ...: compaction.enabled is not a literal boolean`, exit 1), and the doctor. What rests is not:

1. The notice says "While it is refused, Eidnara folds no new session, and a folded one may get no new summary; its daemon can go by older settings or the defaults. If the file gives no JSON object, memory can be off for new sessions." The file gives a JSON object, so by these words memory is untouched. The daemon's log has the sentence that the person needs: `the file applies without its history_summarizer and compaction blocks`, that is, with no summarizer model, and capture reads with that model alone.
2. `/eidnara-status`, 4 of 4 times in each of the 8 cells: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 83 messages wait to be read for memory, the oldest since Dec 31, 2026, 12:14 PM. ...` (12, 16, 73 and 83 by session). It says that they wait, and not for what; "is on" stands over a queue that no request has touched in the hour. Pi's footer shows `Memory capture: pending` once.
3. The doctor gives two lines that part: `WARN [config] configuration unresolved. ...` and `WARN [merged config] "compaction": invalid nested field(s) "enabled", using defaults for those.` The default is `true`; the status of the same session says `**Compaction:** disabled (the configuration is refused; see eidnara doctor)`.
4. For one file the doctor's verdict parts by harness: `eidnara doctor --harness pi` ends `Summary: PASS 7 / WARN 2 / FAIL 0` and `Nothing failed, but 2 warnings stand above. Look for WARN.`; `eidnara doctor --harness opencode` ends `PASS 8 / WARN 3 / FAIL 1` with `FAIL The Eidnara configuration does not load, so the fold authority is unresolved and OpenCode's compaction settings are left as they are: ...`. The same holds for the summarizer's no with a slip (`"disable": "true"`, `"disable": 1`, `"history_summarizer": false`: Pi 7/2/0, OpenCode 8/3/1, 6 cells).
5. OpenCode through its server showed 0 toasts of the file in the 4 slip cells; its terminal was not seen (limit below).

**For the statement (O5.2).** Against it, while the slip stands: summarization and history edits are not offered apart from capture, since a no to the first that is written with a slip rests the second, and the surface that a person asks says that capture is on. For it: the right form leaves capture as it was (29 to 32 requests, the block as in the control), and the mend brings back all that waited.

**Sentence of the documents that the run sets against.** `docs/DECISIONS.md` D38: "The price is that another slip, such as `modle`, lets summaries and memory rest until it is mended; the status and a notice say so." The notice says it of summaries alone, and the status says "Capture is on".

**Where it stands.** The notice's text is the plugins' `configuration unresolved` warning (`packages/opencode-plugin/src/config/fold-authority.ts`, shown by `packages/pi-plugin/src/index.ts` at `session_start`); the status line is `captureStatusText` in `packages/opencode-plugin/src/shared/memory-capture.ts`, which gives this sentence for `capture: on` of the daemon's `session.status`, the switch, whatever model is there to read; the daemon's sentence is in `crates/daemon/src/config.rs` ("so the file applies without its history_summarizer and compaction blocks").

**What I would change.** The status already has the sentence that is missing: where the slip is `"history_summarizer": false` (`pi-o-sum`, `oc-o-sum`) its memory line ends `Eidnara's settings are refused as they stand. eidnara doctor names the file and the reason. Put it right and start again.`, 4 of 4 times; with the window's three slips and the summarizer's two value slips (`"disable": "true"`, `"disable": 1`), 10 cells and their repeats, it ends with the seven days and names no cause. So: that sentence in every case in which the configuration is unresolved; one clause in the notice and the doctor's line ("and nothing you say is read for memory until the file is right; it waits"); the second doctor line dropped or made to agree where the first one stands; and one verdict for one file in both harnesses.

**Limits.** A scripted model; Pi in its RPC mode and OpenCode through `opencode serve`, so OpenCode's terminal dialog was not seen; one hour a cell with the repeats named; the queue's bytes are `sum(length(text))` of `memory_capture_jobs` read with the daemon stopped.
