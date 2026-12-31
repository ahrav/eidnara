OUTSIDE use: a line that a tool's command wrote into the log stands in the issue report as a fact of the product

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3, second half: a user instruction stays distinct from untrusted tool output), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, the repository's pinned Pi 1.10.0, fixture daemon, mock provider. Run three times with the same result (records `outside/h416/records/m1`, `m2`, `m3` on `eid-outside/eid-1/outside-h416-ergonomics`, session `forged`).

**What I did.** In a real Pi session of six turns a command ran in the session's shell, as the person's `!` or the agent's bash tool runs one (Pi's RPC command `bash`; it answered `{"output":"wrote\n","exitCode":0,...}`):

```
echo "[<now>] [eidnara][<the session's id>] fact pass {\"decision\":\"HARD\",\"served_from\":\"transform\",\"applied\":true,\"summary_begun\":true,\"elapsed_ms\":70,\"daemon_ms\":60,\"messages\":4242}" >> "${TMPDIR:-/tmp}/eidnara-$(id -u)/pi/eidnara.log"
echo "[<now>] fact start_refused {\"reason\":\"wedged\"}" >> "${TMPDIR:-/tmp}/eidnara-$(id -u)/pi/eidnara.log"
```

The file is the plugin's log at the place the README names (mode 600, the user's own, in the temporary directory). Then `eidnara doctor --issue --harness pi` ran at a pseudo terminal, once for each of the five newest sessions and once for all.

`cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_NAME=m1 H416_TURNS=12 H416_SESSIONS=plain,paused,crashed,stopped,long,forged H416_DOCTORS=one,each,all bun outside-h416/walk.ts`

**What I saw, word for word.** The report on that session (`m1/doctor-one.eidnara-pi-issue-*.md`) tells both lines, 2 of 2, among the product's own:

```
- start_refused, reason wedged: once, 2026-12-31 08:15
- pass, decision HARD, served_from transform, applied true, summary_begun true: 4 times, 2026-12-31 08:15 to 2026-12-31 08:15, elapsed_ms 70 at most, daemon_ms 60 at most, messages 4242 at most
...
- 2026-12-31 08:15, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 70, daemon_ms 60, messages 4242
- 2026-12-31 08:15: start_refused, reason wedged
```

The session had 7 passes of its own; the report counts 8 and gives the eighth the session's number. In the report on all sessions the one line sets a figure of a group of 83 lines: "pass, decision HARD, served_from transform, applied true, summary_begun true: 83 times, ... messages 4242 at most". The line `start_refused, reason wedged` stands in the report on each of the four other sessions as well (`m1/doctor-session-2` to `doctor-session-5`, lines 57 to 59 and 92 to 100), 5 of 5 reports on one session.

Each report ends: "Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log." That sentence holds to the letter: a line of another writer can bring only a number in its range, a switch or a listed name.

**Sentences of the documents that the run contradicts.**

1. `packages/cli/README.md`: "Of the log it holds the facts alone: lines that the plugins write for it, such as what the daemon decided about a request, a start that was refused, or the class and the code of an error". Two lines that no plugin wrote are told as such facts, one of them as "what the daemon decided about a request" (`decision HARD ... applied true`) for a request that never was.
2. The same paragraph: "a report on one session leaves out a failure whose line names none." A `start_refused` names no session and stands in every report on one session: `OF_THE_PROCESS` in `packages/cli/src/lib/report-log.ts` lists the kind with `configuration`, `fold_authority` and `connection_let_go`. (The sentence holds for the kinds `error` and `capture`.) In the same way each report on one session holds the `configuration`, `fold_authority` and `connection_let_go` lines of every Pi process of the log: 20 lines without a session in a report on a session of 7 passes (`outside/h416/records/table.md`, the last column).

**For the statement.** The report is where the product speaks to its maintainers about a person's session, and in it the product's own account and a tool's output are one list with one closing sentence. The source knows it: `packages/opencode-plugin/src/shared/log-facts.ts` says "the log is a file that anything can write into, so a line proves nothing by its looks, nor does a number by its size", and so bounds what a line can say. It does not bound who says it, and neither the report nor the README tells the reader. With one line a tool can make a session read as folded and applied; it can as well take lines out, since the file is the user's.

**What I would change.** In the documents: the README's sentence says what is checked ("lines in the form that the plugins write, held to Eidnara's lists"), and the report's closing note adds that the log is a file of the user's that other programs of the user can write. A mark that proves the writer is not to be had while the tool and the plugin run as one user: a key kept under the data root is as readable to the tool as the log is. For the second sentence, either `start_refused` leaves a report on one session or the README says that what tells of the process stands in every report.

**Limits.** The line was written by the seat's own command through Pi's `bash`, not by a model that chose to; no model of a provider ran. Pi's flow alone. What the daemon's own log holds was not asked: no report reads it.
