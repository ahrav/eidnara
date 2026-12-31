OUTSIDE use: the host's task ends with one status for "start me again later" and for "a person has to act"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, debug profile; the instrument `packages/e2e-tests/scripts/h412-second-start.ts` on `eid-outside/eid-1/outside-h412-ergonomics`; the rows are those of `OUTSIDE-use-table-1.md`, records `~/research/outside/h412/out/run1/`, `run2/`.

**What I saw.** The statement's task "resumes after a restart", and what starts a task behind a restart is a supervisor, which reads one thing of it: its exit status. The example `resumed_task` has three (its header: "The status is 0 behind the first half and behind a printed result, 2 for a usage error, and 1 otherwise"). Of the 32 second starts of my table, 17 kinds end with 1 at the tip. Read against the contract's own words on what a caller does, they are of two sorts, and the status is the same for both:

| Sort | Starts of the table | Starts with status 1 (two runs, four tellings) |
| --- | --- | --- |
| Starting again later helps: no daemon yet (`daemon_unreachable`, which the contract calls retryable), or a store that is still opening (`unavailable`, "resend a bounded number of times") | `f1`, `f2`, `f3` | 24 |
| Starting again changes nothing until a person acts: another directory, another data root, a state file that cannot be read or written, a program that does not start, a directory that Bind refuses | `b5` with no repository, `b7`, `b8`, `b9`, `c1`, `c4`, `c5`, `c6`, `c7`, `d1`, `d4`, `d5`, `e1`, `e2` | 108 |

Four of the second sort (`c1`, `c4`, `c5`, `c6`, 32 starts) carry the first sort's word, `daemon_unreachable`, and two of them its cause as well (`discovery_failed` in `c1` and `c5` as in `f1`): the root is another one, and no later start finds a daemon there. Two more ends have the status 0 and no result (`b8x` with the old decision and `d2` half way, 16 starts; they have their own requests).

**What that means for an operator.** A unit that starts the task again on failure (systemd's `Restart=on-failure`) covers the 24 and spins on the 108 until its start limit ends it; a unit or a crontab line that starts it once is right for the 108 and loses the 24, which are the ones a restart of the machine produces (`OUTSIDE-use-task-at-the-daemons-start-ends-1.md`: 2 of 3 starts on the walk's fixture and 16 of 17 beside a real daemon's start). The supervisor cannot be told which is which: the difference stands in the words on standard error alone. The gateway underneath is finer than the example above it: the README gives it four statuses (0 at the end of its input, 1 behind a lost daemon, 2 for its arguments, 3 where it cannot serve).

**Where it stands in the code.** `crates/portable-conformance/examples/resumed_task.rs`, `main` (line 104): every `Fault` ends with `ExitCode::FAILURE`. `Task::bound` (line 189) drops the refusal's word, so `daemon_unreachable` and `directory_unresolved` are one phrase and one status.

**What I would change.** The example ends with a status of its own, apart from 1, where the word that stopped it is one the contract lets a caller send again: a Bind refused with `daemon_unreachable` or `daemon_busy`, and a Read or a Find still `unavailable` behind its resends. 75, the `EX_TEMPFAIL` of `sysexits.h`, is the usual number for "try again later", and a unit can name it in `RestartForceExitStatus=`. The header's list of statuses gains the line. It does not split `c1` from `f1`, which only the root's name does (`OUTSIDE-use-refused-bind-names-no-data-root.md`). I did not prototype it: it is a choice of numbers that a host's author copies, and so a ticket's to make.

**What this leaves unestablished.** No supervisor ran here; the two policies are read from systemd's and cron's manuals. The example is the tree's stand-in for another system's host, so the finding is about the pattern that the tree shows a host's author, not about a shipped program. One host, two runs.
