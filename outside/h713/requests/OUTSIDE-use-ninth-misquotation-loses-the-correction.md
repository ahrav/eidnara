OUTSIDE use: a correction that the reader misquotes nine times is given up: her words leave the queue, the rule that she corrected stands for good, and the one notice names neither the message nor its cause

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h713 (use, usability; for the source's statement O5.5). Host x86_64, default branch at `41390cbc6598192a1b0969810e7de421b24ae880`, the build and rig of my finding `OUTSIDE-use-unusable-answer-rests-unsaid`, of which this is the end: what that correction meets at its ninth failed reading. No real model; the repository's scripted Bedrock peer answers. From `packages/e2e-tests` of my branch `eid-outside/eid-1/outside-h713-usability`:

    TMPDIR=<a short directory> READING_OUT=<a directory> bun scripts/reading-fails.ts Pi:misquote:more=2:gap=6:rounds=6:rr:obs=130 Pi:noanswer:more=2:gap=6:rounds=6:rr:obs=130

Records: `Pi-misquote-more=2-gap=6-rounds=6-rr-obs=130.json` and `Pi-noanswer-more=2-gap=6-rounds=6-rr-obs=130.json` under `outside/h713/records/` of the branch. The rows are read from `<data root>/eidnara/context/store.db` with `sqlite3 -readonly`.

**The walk.** Session 1 stores "Name every temporary file with the prefix zq17." In session 2 she types "Name every temporary file with the prefix kw83." and two more turns. The reader answers every message well but hers, which it quotes each time as "Name every temp file with the prefix kw83." Then six further Pi sessions of one turn each, 134 s apart; ahead of each the daemon is started anew (`host.restartHost()` of the rig), which ends the six hours' rest early, as the store's own comment says ("Reopening the store clears the pause early and keeps the count", `crates/memory-store/src/memory_capture.rs:58-59`). Without a new start the same nine tries take two rests of six hours: the loss then comes twelve hours or more behind the typing. A reboot, an update or `eidnara daemon restart` is such a new start.

**What I saw (seconds from the typing, at each reading of the correction; the row of her message as the next sample of the queue showed it).**

| s | session | row of the correction | what Pi showed unasked |
|---|---|---|---|
| 0.1 | 2 | `attempts 1, failures 1, extraction_failed` | status line `Memory capture: pending` |
| 6.1 | 2 | `attempts 2, failures 2` | the same |
| 12.1 | 2 | `attempts 3, failures 3`, paused 21,599 s | the same |
| 148.6 | 2.1 | `attempts 4, failures 4` | the same |
| 282.6 | 2.2 | `attempts 5, failures 5` | the same |
| 416.5 | 2.3 | `attempts 6, failures 6`, paused 21,599 s | the same |
| 550.4 | 2.4 | `attempts 7, failures 7` | the same |
| 684.4 | 2.5 | `attempts 8, failures 8` | the same |
| 818.4 | 2.6 | `attempts 9, failures 9`, given up; its text is empty | one notice, below; the status line is cleared |
| 951.8 | 3 | gone | nothing; first request `User stated: Name every temporary file with the prefix zq17.`; search: zq17 alone |
| 996.3 | 4 | gone | nothing; first request and search: zq17 alone |

Over those 818 s the reader read 17 other messages of the same sessions (`completed` 2 to 19, and 31 at the walk's end), and Pi showed no notice of a failed reading (finding `OUTSIDE-use-unusable-answer-rests-unsaid`). The one notice, at 818.4 s in session 2.6, word for word:

> Eidnara gave up on 1 message or part of a long one on Jan 2, 2027: saving memories from them failed nine times, or they waited for more than seven days. Capture saved no memory from them. Check the key or sign-in of the summarizer model, and that its account has credit; for another model, run `eidnara setup`.

Behind it: `eidnara projects` reads `memories stored: 1  waiting: none`; the store holds `User stated: Name every temporary file with the prefix zq17.` alone; `/eidnara-status` repeats the notice's first two sentences when asked.

**What is lost, and what she cannot learn.** Her correction is not in memory and no longer in the queue, and every later session is given the rule that she corrected, as her own statement. The notice does not say which message, of which session, or what it said, so she cannot type it again from the notice; it does not say that a rule of hers now stands uncorrected. Its advice names the key, the sign-in and the account's credit, and all three were in order: the same model read 17 other messages in the same minutes. The cause that the store holds (`extraction_failed`, nine times) is told nowhere.

**At OpenCode's own terminal, the same walk** (`Term:misquote:more=2:gap=6:rounds=6:rr:obs=130`, OpenCode 1.19.6 started as `opencode <folder> --port …` at a pseudo terminal from session 2 on, the tip's plugin, on the daemon of the first prototype of my other finding, whose new field that plugin does not read; record `outside/h713/records-terminal/Term-misquote-more=2-gap=6-rounds=6-rr-obs=130.json`): the nine misquoted readings at 1.0, 6.3, 12.4, 153.4, 293.1, 432.7, 571.2, 710.8 and 850.2 s; behind the first eight (sessions 2 to 2.5) 0 toasts, and the terminal drew no line that names Eidnara in any of those six sessions; behind the ninth, at 851.6 s, one toast with the same words as Pi's notice ("Eidnara memory capture: Eidnara gave up on 1 message or part of a long one on Jan 2, 2027: […] Check the key or sign-in of the summarizer model, and that its account has credit; for another model, run `eidnara setup`."); behind it `eidnara projects` reads `memories stored: 1  waiting: none`, and sessions 3 and 4 are given zq17 alone, in the block and by the search.

**With an answer that is no answer** (`Pi:noanswer:…`, the reader says "I can't help with that." throughout): the same notice at 818.4 s, "gave up on 1 message"; by the end of the walk six rows were given up (three typed messages, her correction among them, and three answers), and the five behind the first were told unasked by nothing. `/eidnara-status` in session 4 says "Eidnara gave up on 6 messages or parts of long ones on Jan 2, 2027". The README's line 977 says so ("One that has shown the number does not show it again"); the number that she was shown was 1.

**Against the statement.** O5.5's second half asks that her waiting is told to her. At the end of the waiting she is told a count and a date. The correction is lost with no way from the product's words back to it.

**Where it stands in the code and the records.** `docs/DECISIONS.md`, D134, records the one count with its two answers and says under its known limits that the daemon "cannot say how many waited for their own session or elsewhere"; of the cause and of the message it records nothing. `MAX_CAPTURE_ATTEMPTS = 9` (`crates/memory-store/src/memory_capture.rs:41`); the abandonment empties the row's text (the table's `CHECK (abandoned_at_ms IS NULL OR (… text='' …))`); the notice is `givenUpParts` of `packages/opencode-plugin/src/shared/memory-capture.ts:1621`, shown at `packages/pi-plugin/src/index.ts:2405` (`onGivenUp`). Its advice goes by the configuration alone, and the comment above it says so: "its key is the first thing to check. That can be the wrong step, since no answer of the daemon says why it gave one of these up."

**What I would change, small.** (1) At the giving up, keep and show what a person needs to say it again: the session and the time of the message, and its first words where that session's history is still the harness's (Pi's file, OpenCode's store); or keep the row's text until she has seen the notice. (2) Choose the advice by the stored cause: for `extraction_failed` say that the model's answers could not be used for that message and that another summarizer model may read it, not that the key or the credit may be at fault. (3) Where the given-up message was typed by her and a rule of hers of the same project stands, say that a later statement of hers was not read and that stored rules may be out of date.

Not shown: a real model's rate of misquotation; the twelve hours without a new start of the daemon, which no run of mine waited.
