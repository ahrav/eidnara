OUTSIDE use: a report on a session whose lines stand more than 4 MiB back in the log holds none of its passes, and does not say that it read no further

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, the repository's pinned Pi 1.10.0, fixture daemon, mock provider. Three runs alike (`outside/h416/records/n1`, `n2`, `n3` on `eid-outside/eid-1/outside-h416-ergonomics`).

**What I did.** A real Pi session of a rule and twelve turns, in one of which the daemon's process was held, so that its request went out as Pi made it (13 `pass` facts, one of them `applied false`). Behind it the rig appended 5 MiB of free-text lines under another session's tag to the same log, as a second session of the same harness writes them while it works (13,798 lines; at the 2.8 KB that a pass of these runs wrote, the lines of some 1,900 passes; the rig wrote them, no Pi did), and a new session of two turns ran. Then `eidnara doctor --issue --harness pi` at a pseudo terminal with the first session picked in the list, where it stood as the second of two.

`cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_NAME=n1 H416_TURNS=12 H416_SESSIONS=paused,neighbor,short1 H416_DOCTORS=each,all bun outside-h416/walk.ts`

**What I saw, word for word** (`n1/doctor-session-2.eidnara-pi-issue-*.md`):

```
## Log
- a file of 5166 KB
- lines read from its end: 11069
- 0 lines of free text, as each line of an earlier version is, are not in this report

What stands in it, by kind, in UTC:
- configuration, state admitted, enabled true: once, 2026-12-31 08:16, warnings 0 at most
- fold_authority, kind eidnara: once, 2026-12-31 08:16
- connection_let_go, how release: once, 2026-12-31 08:16
```

0 of the session's 13 passes are told, the unapplied one among them. The three lines that are told are of the newest Pi process, another session's. The report on all sessions of the same run tells the three passes of the newest session and no other, and no `request_deadline`.

**The documents.** `packages/cli/README.md` says "It reads the last 4 MiB of the log", and the run agrees with it. What the report itself says is less: a reader of the file sees "a file of 5166 KB" and "lines read from its end: 11069" and has to know the bound and the size of a line to conclude that most of the file was not read. "0 lines of free text" reads as if the session had written nothing. The person at the terminal picked that session by its id, was told "Report written", and nothing said that the report holds nothing of it.

Beside it, one thing that held and reads oddly: where the plugin had set the log aside at its 16 MiB in the middle of a session (`records/r1` to `r3`), the report told all 14 facts of the session, because `readLogTailLines` of `packages/cli/src/lib/log-tail.ts` reads on into the file that was set aside. Its Log section then says "a file of 19 KB" above "lines read from its end: 11125".

**Where it stands in the code.** `readTail` of `log-tail.ts` knows whether it began behind the file's start (`start > 0`) and gives that to nobody; `logSection` of `packages/cli/src/lib/report-log.ts` writes the size of `eidnara.log` alone.

**What I would change.** `readLogTailLines` says whether older lines stand ahead of what it read, and the Log section then holds one more line of its own words, such as "- older lines stand ahead of these and were not read", and gives the size of both files where it read both. A report on one session that finds no line of it says so in a line as well. The cell `neighbor` is the test: the report must hold one of those lines.

**The change, as a prototype** (added at 09:17 UTC, behind the lead's answer "taken" of 09:11). Commit "Prototype (outside seat h416): the report says what it did not read" on the branch; as a file, `~/research/outside/h416-report-says-what-it-did-not-read.patch`. `hasLinesAhead` in `log-tail.ts` (the sizes of the log and of the one set aside against the 4 MiB), two lines of the Log section in `report-log.ts`, one argument more in the two callers; 45 added and 4 changed lines in four files of `packages/cli`, comments among them. The test of `logSection` fails at the tip for want of the two lines; the test that already reads on into the log set aside holds `hasLinesAhead` to the bytes of its two files; one existing test of the Pi report, whose log holds no line of its session, got the new line in its expected list. With the change the same cell reads, three runs alike (`outside/h416/proto/np1` to `np3`):

```
## Log
- a file of 5166 KB
- lines read from its end: 11069
- older lines stand ahead of these in the log and were not read
- 0 lines of free text, as each line of an earlier version is, are not in this report
- no line of the session of this report stands among those that were read
```

Checks with it: `bun run typecheck` of `packages/cli` exit 0, `bun run lint` with the one warning that the tip has, `bun run test` 1051 pass, 3 skip, 0 fail (`outside/h416/proto/checks-3.txt`). The size of both files in the first line I left as it is.

**Limits.** The 5 MiB were written by the rig in one piece, as lines of the plugin's form with another session's tag; a real second session would bring its `fact` lines among them, which changes nothing for the first session. Pi's flow alone. How many passes a day of work writes on a person's machine I did not measure: 2.8 KB a pass is the figure of these short scripted turns (73 KB for 26 passes in `records/u1`), by which the 4 MiB hold some 1,500 passes of all sessions of one harness.
