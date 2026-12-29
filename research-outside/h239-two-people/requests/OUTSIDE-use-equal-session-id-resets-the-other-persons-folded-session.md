OUTSIDE use: on one data root, a second person's Pi session with the same chosen id, opened in another folder, resets the first person's folded session: her six stored summaries are removed, and neither is told

## What I need

Nothing. This is an outside seat's finding for the lead. It is the heaviest of this seat's findings: an act of one person in their own folder takes summarized history out of another person's session in another folder.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, installed by the README, Pi 1.10.0, x86_64, a scripted model, made-up text. Two people, mira and otto: a home, a user file (a `principal` each) and a project `~/work/harbor` each (two different absolute paths), both with `XDG_DATA_HOME` on one directory (arrangement 2 of the bet; both are one uid). Eidnara folds the sessions (the standard setup with a summarizer model).

To have a fold in a short run, the scripted model answered each typed line `FILL 24 <word>` with 24 KB of prose that holds the word, reported 120,000 input tokens for mira's turns, and answered the summarizer with one short segment for every five presented lines (the seat's proxy, `rig/proxy.ts`).

**The run (session id `fold-c2`, name `daily`, both people), with a control.**

```
t0 07:16-07:17  mira, in her folder: pi --session-id fold-c2 --name daily; ten lines FILL 24 ashgrove … FILL 24 jedburgh
                store: 6 rows in history_segments for fold-c2; her last request (seq 339): five headings, "## 1-2" … "## 11-12", 75,375 bytes
t1 07:17:43     control: mira closes Pi, opens the session again, types one line
                store: 6 rows; summarizer calls: none new; her request (seq 342): six headings, "## 1-2" … "## 13-14", 75,491 bytes
t2 07:18:23     otto, in HIS folder: pi --session-id fold-c2 --name daily; types "Which file holds the harbour chart code"
                daemon's log: daemon: revert before the first anchor reset fold-c2: removed history_segment sequences 1..=6; epoch 1
                store: 0 rows in history_segments for fold-c2
                otto's screen: Warning: This session's memory belongs to another folder, so its messages are not queued for new memory here.
                               Eidnara can still keep other records of the session for this folder. To save memory here, fork this session.
                otto's request: <session-history></session-history>, none of mira's words (no text crossed)
t3 07:18:44     mira opens her session again, types one line: no notice on her screen; her request (seq 344): the six headings still (they stand in Pi's own session file), 100,428 bytes (24,937 more than at t1);
                one more summarizer call
t4 07:18:52     mira's next line: her request (seq 347): one heading, "## 1-4 · messages 1 to 4", made from Pi's own compaction note and the
                messages behind it; of her ten words, six (ashgrove, bellwether, corrieglen, dunmere, eskdale, fernhollow) stand nowhere in the request;
                store: 1 row
```

The first run (session id `fold-b2`, 07:13-07:15) gave the same line in the daemon's log (`removed history_segment sequences 1..=6`) and the same 0 rows. So did a run in ONE folder with no `principal` (session id `fold-d3` in `…/shared/harbor`, 07:23-07:24: mira's ten lines, 6 rows; otto opens the id there and types one line; `revert before the first anchor reset fold-d3: removed history_segment sequences 1..=6; epoch 1`; 0 rows): there otto's screen had no warning at all, and his request again held none of her words. And so did arrangement 2 as first walked, a folder each and no `principal` (session id `fold-e2`, 07:30: 6 rows, otto's one line, `revert before the first anchor reset fold-e2: removed history_segment sequences 1..=6; epoch 1`, 0 rows).

**The count.** Summaries of mira's session in the store: 6 before otto's one typed line, 0 after it, 1 two turns later. Of the ten words of her turns, her model's request held ten at t1 and four at t4. Model calls that otto's line cost mira: one summarizer call more and 24,937 bytes more in one request. Words on mira's screen about any of it: 0. Words on otto's screen that his session touched someone else's: 0 (the warning speaks of memory capture and of "another folder").

**What is the script's and what is the product's.** The removal of the six stored summaries, the daemon's line and the missing notice are the product's. That six words stand nowhere at t4 is partly the script's: the scripted summarizer cuts each presented line at 70 bytes, so its new summary of Pi's compaction note lost the note's content; a real model would have written a summary of the summary there. What a real session loses is the six summaries as they were written, what `eidnara_search` found in them, and whatever the second summary drops.

**Why.** The store keeps a folded session under its harness session id alone: `cache_state` has one row for `fold-c2`, `history_segments` are read by the id (`crates/memory-store/src/lib.rs:13318`, `load_history_segments`), and `transform_session_roots` then holds two rows, `fold-c2|…/h/mira/work/harbor` and `fold-c2|…/h/otto/work/harbor`. Otto's first request under the id is another transcript, so the daemon reads it as the same session gone back ahead of its first summary and resets it (`crates/daemon/src/transform.rs:2705`, the acceptance in `crates/daemon/src/transform/window_admission.rs:464`). The refusal that #2116 and the capture path give a session "of another folder" covers memory capture; the pass that folds is served.

**Where the documents stand.** For people: nothing. For organizations, in the pinned build's section: "a harness's session id and an object id are names of the whole store. So the names that two organizations choose must differ there" (README lines 579-580). The README's sentence on what goes when summaries are gone ("a session file whose store is gone, do not get them back", line 249) is about a fold of an earlier version.

**What I would change.** (a) Refuse the folding pass, as capture is refused, for a session id whose stored lineage is another project root (or another principal), and leave the stored session as it is; a session that the person really moved can be told to fork, as the warning already says. (b) Until then, say it where a person chooses the id: one README sentence at `pi --session-id`, and the warning in the second person's session should say that the id is taken on this data root. (c) Tell the session whose summaries were reset, once, at its next request.

**Limits.** Four runs and one control on one host; Pi alone (OpenCode makes its own session ids); a scripted summarizer; both people one uid. Not run: a real model's second summary; the same id under two names in one folder with a fold.

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`, under `research-outside/h239-two-people/`: `shots/typed.log` (07:13 to 07:19), `shots/fold3-otto-first-screen.txt`, `shots/fold3-mira-reopen-screen.txt`, `runs/fold-store-and-log.txt` (the store's rows and the daemon's lines for `fold-b2` and `fold-c2`), `proxy-mira/model-requests.digest.jsonl` (requests 339, 342, 344, 347), `rig/proxy.ts`.
