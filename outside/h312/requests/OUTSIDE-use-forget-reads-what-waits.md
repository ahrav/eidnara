OUTSIDE use: the README's way to delete a Pi session whose messages still wait has them read first, and `/eidnara-forget` then promises to take what no longer waits

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h312 (use, ergonomics), 30 December 2026, x86_64 Linux. Build: `origin/main` at `2879a144648bdb7da350e20e5b337a0eb3131741`, installed by the README's Install block; Pi 1.12.0 at its terminal in a tmux pane, Node.js 24.24.0; a scripted model of the seat's own that answers as Amazon Bedrock. Two persons (p1, p2), one run each, a third run with more refusals behind the messages (p1), one control run (p1), and one run of an order that keeps the promise (p2).

**What I saw.** A person types three rules in a Pi session while the provider refuses the reading for memory, so the three messages wait unread (Pi warns: "Eidnara could not read your last messages for memory: the provider refused the key. What still waits is tried again."). The person wants them gone before they become memories and closes Pi. The README has one way for that (lines 1378 to 1381, and under "What it deletes"): "open another session of the same project. Type `/resume` there, choose the session, press Ctrl+D and confirm, which deletes it in Pi. Then run `/eidnara-forget`." and "A message of yours that still waits to be read for memory goes as well, and no memory comes of it."

The first of these steps is what reads the messages. The README says so in another place (line 15: "Eligible text already queued is also tried when a session opens: a TUI or RPC session of Pi ..."). With the provider answering again, the three waiting messages were read within about a second of the other session's opening, before `/resume` could be typed. The person then did every step as written, `/eidnara-forget` asked with the sentence "A message that still waits to be read for memory goes with them", answered `Deleted`, and a new session of the project was served all three rules; the correction among them had replaced the earlier rule.

**The run (p1, cell 16; `out/cells/p1-cell-16-forget-W.json`, `.screens.txt`, the peer's `cell-16-forget-W.jsonl`).**

```
04:06:18  typed in a Pi session, the provider refusing each reading for memory with 403 (3 refusals):
          I prefer the qzpp16x palette for the charts of area toppp16.
          We decided that the release branch of area topdp16 is named qzdp16x.
          Deploy the service of area topcp16 from the branch qzcp16x from now on.
04:06:20  Pi closed; the provider answers again
04:06:31  pi opened in the project, at the terminal (the README's "open another session of the same project")
04:06:32.407 .488 .564   three readings for memory, answered: they name qzpp16x, qzdp16x, qzcp16x (the last with "replaces")
04:06:49  /resume, the session's name typed
04:06:53  Ctrl+D, Enter                       -> "Session deleted"
04:06:59  /eidnara-forget                     -> "Pi has no file of these sessions any more. Which one is to be deleted in Eidnara too?"
04:07:08  Enter on the first, the cell's file -> "... A yes deletes what Eidnara's daemon stored of this session: the summaries, the
                                                 messages and the text that the model was shown. A message that still waits to be read
                                                 for memory goes with them. It does not come back. What stays: the memories made of
                                                 what you typed there, ... Type yes to delete:"
04:07:12  yes                                 -> "## Eidnara: Deleted Session / Deleted: 1. .../2026-12-30T04-06-16-264Z_01a2c520-93c7-7486-ba5a-a036afc4b473.jsonl"
04:08     a new session: the block of its first request, the agent's search and the list (`block`) hold qzpp16x, qzdp16x and qzcp16x;
          the earlier rule qzep16x is on none of the three (`out/looks/p1-forget16.json`)
```

The second person's run agrees (p2, cell 16: Pi closed at 04:11:21, the three readings at 04:11:22.335 to .498, `Deleted`, all three served; `out/looks/p2-forget16.json`).

**The control (p1, cell 17).** The same, with the provider still refusing while the README's steps were typed and answering again only behind the `yes`: the footer read `Memory capture: unconfirmed`, `/eidnara-forget` answered `Deleted`, and a new session has none of the three rules on any surface; `grep -rla qzpp17x` over the data home finds no file; the earlier rule stands. So the command does what its sentence says when a message still waits. What decides between "gone" and "stands and is served" is whether the provider answers in the second after Pi opens, which is the ordinary case, and the person is shown neither that the messages were read nor, in the dialog, that none waits any more.

**Where it stands.**
- README line 15 (queued text is tried when a session opens) against lines 1378 to 1381 and the bullet "What it deletes" (open another session, then the command; a waiting message goes and no memory comes of it). The two hold together only while the reading fails.
- The dialog's text: `packages/pi-plugin/src/commands/eidnara-forget.ts:31`. It states the promise whether or not a message of the chosen session waits.
- `/eidnara-memory-mark drop-waiting` drops what waits, but is typed in a session too, which the opening has already read for; and the README's section on Pi's deleted session does not name it.

**What I would change, smallest first.**
1. The dialog of `/eidnara-forget` says how many messages of the chosen session still wait, and where none does and memories of that session exist, says so and names `/eidnara-memory-mark list` for them, in the place of the fixed sentence.
2. The README's section says that opening a session has waiting messages read, and gives an order that keeps the promise. One such order, tried once (p2, cell 18, the provider answering throughout): `"auto_capture": false` put under `memory` in the user file before Pi is opened for the delete. No reading for memory went out at the opening, the steps were typed as before, `/eidnara-forget` answered `Deleted`, the key was taken out again, and a new session has none of the three rules on any surface; `grep -rla qzpp18x` over the data home finds no file; the earlier rule stands. That is two steps more for the person (the file changed, and changed back), and it turns capture off for every project meanwhile.
3. The opening's reading leaves out the waiting messages of a session whose file Pi no longer has (the command's own list knows them: "each session of this project whose file is gone from every place where Eidnara has seen it"); here the file was still there at the opening, so this alone would not have helped: the person deletes the file only after Pi is open. A switch that opens Pi without the opening's reading (or a `eidnara` command that deletes a session's stored part with no harness open) would.

**Limits.** Five runs (three with the provider answering, one with it refusing, one with capture switched off for the delete), one scripted model, Pi 1.12.0 at a terminal in a tmux pane. The provider's refusal was a 403 on the reading for memory alone; the conversation's own requests were answered. How long a reading rests behind several refusals was not varied: here 3 refusals of the key stood behind the three messages together (the peer's records), and the opening read them at once. The README says (line 696) that a turn whose reading failed three times rests for up to six hours. A third run put 9 refusals of the key behind the three messages, over four sessions of the project, before the provider answered again (p1, cell 19): the opening read all three all the same, 2 s after Pi started (04:38:00; readings at 04:38:01.869 to 04:38:02.002), and all three are served. So refusals of the key did not bring that rest; behind failures of another kind it may, and the command would then take the messages: not walked. Records under `~/research/outside/h312/` on the seat's host and `outside/h312/` on the branch `eid-outside/eid-1/outside-h312-ergonomics`.
