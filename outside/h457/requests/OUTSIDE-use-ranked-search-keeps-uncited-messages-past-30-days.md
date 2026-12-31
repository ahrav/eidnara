OUTSIDE use: where ranked search stands, a captured message that no memory cites does not end at its 30 days; on a standard installation it does, and a cited one outlives the sweep in both

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5, "expiry during citation"). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64; Pi 1.10.0; `"source_capture": {"enabled": true}`; a scripted model on this host in a provider's place (seat h303's rig). Two persons, each a HOME of its own: `p1` with ranked search set up by the repository's test-only admission records, `p2` a standard installation. Transcripts: `~/research/outside/h457/rec/p1.transcript` (p30 to p54) and `p2.transcript` (q01 to q19), on the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`.

**How the product's clock was moved.** The host's clock was not touched. As seat h303 did: the daemon stopped with `eidnara daemon stop`, then `serve` started by hand as the launcher starts it (`HOME` and `EIDNARA_CHECKED_GENERATION_START=1`, the launcher's envelope of 160 bytes on standard input, read with `strace -f -e trace=execve,write eidnara daemon start`), with a preload added that moves `clock_gettime(CLOCK_REALTIME)`, `gettimeofday` and `time` for that process alone (`outside/h457/rig/clockshim.c`, `H457_CLOCK_OFFSET_SECONDS`). The daemon's log then opened with `2027-02-01T17:46:24Z daemon: ...` (32 days), `2027-02-15T17:54:07Z` (46 days), and for `p2` `2027-02-01`, `2027-02-16` (47 days) and `2027-03-17` (76 days). No session was typed under the moved clock; the tool mode and `eidnara-host search` read the store.

**The documents.** README, "Erasing one memory": "A source message that the memory cites [...] stays for as long as its session holds it, which ends with the session's delete or, at the earliest, with the message's 30 days, or another memory cites it". README, on a value that must not be sent again: "where you turned `memory_reviewer.enabled` on, turn it off and leave it off for 30 days, since its reviews read what you said", and in "What it does": "its reviews read what you said from the store of sources, which keeps it that long". Ticket #2025: a capture is "kept 30 days unless a live row cites it".

**The texts.** In each person's live sessions: `Hello.` (typed, 6 bytes, no memory cites it), `Noted.` (the scripted model's answer, no memory cites it), for `p2` also "Please look at the brenlok file with me later today." (typed, no memory), and sentences that each became a memory that cites its message (`qvx01zed`, `qvx03zed`, `qvx05zed` for `p1`; `qvx06zed` for `p2`). Each captured text is one file under `eidnara/context/kernel/artifacts/objects/`, named by its SHA-256. The rows are read with `outside/h457/rig/evidence.ts` (the Kernel's `evidence_meta`, on a copy of the store's file).

**What I saw with ranked search (p1).**

| Clock | What ran | `Hello.` and `Noted.` of the two live sessions | The three cited messages |
| --- | --- | --- | --- |
| 32 days, 262 s of a running daemon (p34) | the start's own rebuild, `CatchUpHoldLost` | both files stand (14 of 14 objects) | stand |
| 32 days, 120 s behind `search rebuild` (p36, p37) | the operator's rebuild | both files stand (14 of 14) | stand |
| 46 days, 188 s behind a second start (p42) | the start's rebuild | both files stand (14 of 14) | stand |
| 46 days (p43) | the rows read | 2 of 4 rows of `Hello.` and 2 of 6 of `Noted.` read `ended=live`, `retain_until=2027-01-30`, `pins=2 held=1 last_release=2027-02-15T17:54` | `ended=live` |
| 46 days, 45 s behind `search rebuild` (p44, p45) | the operator's rebuild | `ended=live`, `held=1`, `last_release=2027-02-15T17:59` | live |
| 46 days, 75 s behind `search disable` (p46 to p48) | the disable, then the sweep | rows `ended=86 at=2027-02-15T18:00`, `pins=0`; both files gone (12 objects) | 3 of 3 files stand, rows `ended=live` (p53); the Find names the 3 memories and each Read answers `content` (p51, p52) |

So the search family's hold keeps an uncited capture past its deadline, each rebuild releases one hold and takes the next in the same act, and the 30 days ended only when ranked search was disabled: 16 days late in this run, and by the rows not at all while ranked search stays on.

**What I saw on a standard installation (p2).**

| Clock | `Hello.`, `Noted.`, the `brenlok` message | The cited message (`qvx06zed`) |
| --- | --- | --- |
| before the move (q08) | rows `ended=live`, `retain_until=2027-01-30T18:06` | live |
| 32 days, 55 s behind the start (q11, q12) | rows `ended=25 at=2027-02-01T18:10`; the files of `Hello.` and `Noted.` gone; the file of the `brenlok` message stands (4 objects) | live, file stands |
| 47 days, 60 s behind the start (q13, q14) | the `brenlok` file gone (3 objects); `brenlok` 0 times under `kernel/`, 1 time in `store.db` (the live session's stored history) | live, file stands |
| 76 days (q15 to q18) | as at 47 days | row `ended=live`; the file holds the sentence; the Find names its memory and the Read answers `content` |

**For the statement O3.5, expiry during citation.** Met in both: a cited capture is read after its deadline and after the sweep that took its uncited neighbours (3 of 3 cited messages at 46 days with ranked search, 1 of 1 at 32, 47 and 76 days without). What is not met is the expiry itself where ranked search stands.

**Which sentences the run touches.**

1. "the store of sources, which keeps it that long" and "leave it off for 30 days": with ranked search the store of sources kept two uncited texts at 46 days as live evidence. A person who follows the 30 days and turns the memory review on again at day 31 hands it texts that the sentence says are gone. (I did not run a memory review; the rows read `ended=live`, which is what a reader of the store is served from.)
2. "at the earliest, with the message's 30 days": true as worded, and silent on the two things a person needs: that with ranked search the end waits for as long as the search holds the message, and that on a standard installation the file of an ended message stands 14 days more (32 days: file stands; 47 days: gone). The README says "some weeks more" of a listed file's copy alone.
3. No command or status line shows a kept source, its date, or that a search holds it. `eidnara-host search disable` was the only act that ended it, and the documents do not name it for that.

**Nearest earlier work.** Seat h328 (explore, system) prototyped "a search projection's source hold does not keep a capture past its deadline" (`4390d847e3`, three lines of `crates/kernel/src/local_file.rs`); the default branch's tip does not hold it. Seat h303 saw a dropped sentence's source file at 32 days on a standard installation, which the 14 days of grace would explain.

**Where it stands in the code.** `crates/kernel/src/local_file.rs:524-532` (`EXPIRED_UNPINNED_SQL`: the sweep takes no capture that a live hold pins); `crates/daemon/src/memory_reviewer/lifecycle.rs:430-465` (`kernel_slice`: the sweeps and the collector at each pass) and `:31-35` (`ENDED_BY`: an expiry is not among the ends that are asked of the collector at once); `crates/kernel/src/cas/gc.rs:37` (`REFERENCED_GRACE_MS`, 14 days) and `:795-822`.

**What I would change.** A projection's hold does not keep a capture past its `retain_until` (h328's prototype), or the README says in the two places above that with ranked search a captured message is kept for as long as the search index holds it and names `search disable` or a rebuild as the act. In either case one sentence where the 30 days stand: "the file of an ended message leaves the disk 14 days later".

**Limits.** One run a person; a clock moved by a preload for a daemon started by hand, so what the launcher does behind `serve` was not run; minutes of a running daemon at each date, not days; the sessions were typed on 31 December and nothing was typed under the moved clock; the scripted model keeps a marked sentence whole.

**Added 18:32 UTC: who reads such a message.** On a fourth person (`p4`, ranked search set up, the host's clock; `p4.transcript`, u02 to u05) a new session's agent called `eidnara_search` with words of an uncited captured message ("krelvun file"); the tool's result, as the model was sent it: "Memory: the fused ranking matched no current memory decisions. Memory: the fused ranking is degraded: dense incomplete (coverage_shortfall). No results found for \"krelvun file\" in the memories of /data/tsw/tmp/h457.uzp8jB/p4/work/shop." So the agent's search tool is no reader of an uncited message, on day 0 as well; the readers that the documents name are the memory review and whoever holds the files. The finding above is therefore about what the store keeps live and on disk past the 30 days, and about the README's 30 days for the memory review; it does not show a session being served the text.

**Added 18:40 UTC: a second run of the ranked arm (person `p4`, `p4.transcript`, u14 to u21).** Another HOME with ranked search set up and one typed message of a live session that no memory cites ("Please look at the krelvun file with me later today."). `serve` started by hand 32 days ahead; 150 s later (u16) the rows of that message and of `Hello.` read `ended=live`, `retain_until=2027-01-30T18:30`, `pins=2 held=1`, and the scan (u17) found the message whole in its object and 8 times in the search family's `search.sqlite`. `eidnara-host search disable` (u19: `{"kind":"disabled","record":{..."deregistered":true,"state":"disabled","through":39}}`); 75 s later (u20) both rows read `ended=41 at=2027-02-01T18:38`. So the first run's two central rows repeat: live and held at 32 days, ended once the search lets go. One thing differs and corrects the first table's last row: here the message's object still stood 75 s behind the disable (u21), as on the standard installation at 32 days, where the file of a swept message stood until day 47. In the first run the files of `Hello.` and `Noted.` went at once because deleted sessions had held the same bytes too. And with the search disabled the family's own `search.sqlite` still held the message 8 times: a disabled family's file stands until a recovery replaces it.
