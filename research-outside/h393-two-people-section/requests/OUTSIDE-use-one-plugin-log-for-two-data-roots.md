OUTSIDE use: one plugin log for all data roots of a login: doctor and the issue report of one person show the other person's session as their own "session 1"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, a scripted model.

**The sentences.** README, "Two people on one machine": "To keep two people apart, give each a login, or an `XDG_DATA_HOME` of their own ... Under one login this keeps the memories and sessions of the two from mixing, and each can still read the other's files." And under "Removing what Eidnara stored": "the logs of the plugins, for each harness an `eidnara.log` and at most one full `eidnara.log.1`, one for all your data roots".

**What I did.** One login (one `HOME`, one `TMPDIR`), a data home and a Pi directory each, the same folder `$S/work/harbor`, the same session id: both ran `pi --session-id standup-notes --name daily`. Mira typed three rules at 01:50 UTC; otto typed three messages at 01:52 UTC. Then, as otto, in the folder: `eidnara doctor --harness pi` and `eidnara doctor --harness pi --issue` (title "memory does not come back", description "my rules are missing in a new session").

**What I saw, word for word.**

1. Otto's `eidnara doctor --harness pi`, run before his own Pi had Eidnara loaded at all (`~/research/outside/runs/k-otto-naive-doctor.txt`):
   `●  INFO Log file: /data/tsw/tmp/h393.sltjlF/tmp/eidnara-1001/pi/eidnara.log (10 KB)`
   `●  INFO Last plugin log line: [2026-12-31T01:50:35.228Z] [eidnara][standup-notes] fact pass {"decision":"SOFT+","served_from":"transform","applied":true,"summary_begun":false,"no_summary":"trigger_false","elapsed_ms":19,"daemon_ms":9,"messages":5}`
   That line is of mira's session, on mira's data root. Otto's data root held 0 files then. The id in the line is the id that otto chose too.
2. Otto's issue report (`runs/k-otto-issue-report.md`, 62 lines, 3,234 bytes), section "Log", "The last 12 of these in their order":
   `- 2026-12-31 01:50, session 1: pass, decision HARD, served_from transform, applied true, summary_begun false, no_summary trigger_false, elapsed_ms 49, daemon_ms 14, messages 1`
   `- 2026-12-31 01:50, session 1: pass, decision SOFT+, ... messages 3`
   `- 2026-12-31 01:50, session 1: pass, decision SOFT+, ... messages 5`
   `- 2026-12-31 01:52: configuration, state admitted, warnings 0, enabled true`
   `- 2026-12-31 01:52: fold_authority, kind eidnara`
   `- 2026-12-31 01:52, session 1: pass, decision HARD, ... elapsed_ms 43, daemon_ms 19, messages 5`
   `- 2026-12-31 01:52, session 1: pass, decision SOFT+, ... messages 7`
   `- 2026-12-31 01:52, session 1: pass, decision SOFT+, ... messages 9`
   The three passes of 01:50 are mira's, on her data root; the three of 01:52 are otto's, on his. The report calls both `session 1`. Read as one session it shows a second `HARD` pass at `messages 5` behind a `SOFT+` pass at `messages 5`: a session that lost its state, which happened to neither. The report's own "Daemon" section already knows the case for one field: `- last failed summary: left out, since it can be of another session`.
3. The plugin log after both walks: 167 lines; lines that name a data root: 0 (`grep -c -E 'h393.sltjlF/d/(mira|otto)'`); lines tagged `[eidnara][standup-notes]`: 80, of two sessions of two data roots, told apart by their minute alone.

**Counts.** Of the 12 facts that otto's report lists in order, 7 are of the other person's data root (4 configuration and fold_authority lines of 01:49 and 01:50, 3 passes). Of the 6 passes under `session 1`, 3 are the other person's. Text of either person in the log or the report: 0 lines hold one of the 25 made-up words (the log keeps no typed text; modes 0700 for the directory, 0600 for the log and the report).

**What it means for O2.3.** No content crosses. What crosses is the record that an operator and a maintainer read: with two data roots under one login and equal session ids (two organizations' checkouts at one path with one naming habit), `doctor`'s "Last plugin log line" and the issue report's log section answer for the login, not for the data root they were asked about, and the report folds two sessions into one number.

**Where it stands.** `packages/opencode-plugin/src/shared/data-path.ts:54` (`getEidnaraTempRoot`: `eidnara-<uid>` under the temporary directory, then the harness, no data root); the readers `packages/cli/src/commands/doctor-pi.ts:574` and `packages/cli/src/lib/diagnostics-pi.ts:589`; the log's lines carry `[eidnara][<session id>]` and no data root.

**What I would change.** The smallest: each plugin process writes its data root once at its `loaded` line (it already writes `dir=`), and the readers (`doctor`'s last line, the report's log section) keep the lines between a `loaded` line of their own data root and the next `loaded` line of another one, or say "of another data root" as the report says "can be of another session". The README's sentence then holds as it stands.

**Limits.** One run, Pi alone, two people as one uid. The lines of two Pi processes that write at the same second were not interleaved in this run; a filter by `loaded` lines would need the process id on each line for that case, which the log does not carry today.
