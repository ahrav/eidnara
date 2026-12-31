OUTSIDE use: the result table, part 2 of 3: two harnesses on one data root by the order of their opening, and the install that the status names

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h410 (use, usability; for the source's statement O5.2). Build and rig as in part 1 (`OUTSIDE-use-table-1`): the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, records under `outside/h410/out/` on `eid-outside/eid-1/outside-h410-usability`. This part is `bun rig/table.ts 2` over the records of `rig/mix.ts` (`bash rig/lane-mix.sh <lane> <port> <cell>`) and `rig/up.ts` (`bash rig/lane-up.sh <lane> <port> <cell>`).

### A. Who opens first (`mx-*`)

One person, one HOME, one data root, one repository, two harnesses set up by the README's steps. A sitting is one session: hello, one typed rule, long turns of 40 KB until a summary stands in a request (ten at most), `/eidnara-status`. Order: the first harness (a1, which starts the daemon), the second (b1), the first again (a2), then `eidnara daemon stop` with both closed, the second harness first (b2), the first (a3). Under the data root, `eidnara/harness-closures` was measured behind a1, behind b1 and at the end.

| cell | sitting (harness) | notice of no copy at its opening | Eidnara's summary requests | first summary at long turn | the sitting's long turns | block in its last request |
|---|---|---|---|---|---|---|
| `mx-oc-pi12` | a1 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last request 299,907 bytes with a summary | 485b[ostrava] |
| `mx-oc-pi12` | b1 (Pi 1.12.0) | no | 2 | 7 | 7, the last 266,424 with a summary | 586b[ostrava,zq17] |
| `mx-oc-pi12` | a2 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,132 with a summary | 693b[ostrava,zq17,quillcheck] |
| `mx-oc-pi12` | b2 (Pi 1.12.0) | no | 2 | 7 | 7, the last 266,646 with a summary | 797b[ostrava,zq17,quillcheck] |
| `mx-oc-pi12` | a3 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,316 with a summary | 890b[ostrava,zq17,quillcheck] |
| `mx-pi12-oc` | a1 (Pi 1.12.0) | no | 2 | 7 | 7, the last 266,320 with a summary | 485b[ostrava] |
| `mx-pi12-oc` | b1 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,011 with a summary | 586b[ostrava,zq17] |
| `mx-pi12-oc` | a2 (Pi 1.12.0) | no | 2 | 7 | 7, the last 266,545 with a summary | 693b[ostrava,zq17,quillcheck] |
| `mx-pi12-oc` | b2 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,233 with a summary | 797b[ostrava,zq17,quillcheck] |
| `mx-pi12-oc` | a3 (Pi 1.12.0) | no | 2 | 7 | 7, the last 266,729 with a summary | 890b[ostrava,zq17,quillcheck] |
| `mx-oc-pi91` | a1 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 299,907 with a summary | 485b[ostrava] |
| `mx-oc-pi91` | b1 (Pi 1.9.1) | yes | 0 | none | 10, the last 389,960, no summary | 485b[ostrava] |
| `mx-oc-pi91` | a2 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,132 with a summary | 693b[ostrava,zq17,quillcheck] |
| `mx-oc-pi91` | b2 (Pi 1.9.1) | yes | 0 | none | 10, the last 390,179, no summary | 693b[ostrava,zq17,quillcheck] |
| `mx-oc-pi91` | a3 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,316 with a summary | 890b[ostrava,zq17,quillcheck] |
| `mx-pi91-oc` | a1 (Pi 1.9.1) | yes | 0 | none | 10, the last 389,464, no summary | 0b[] |
| `mx-pi91-oc` | b1 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,011 with a summary | 586b[ostrava,zq17] |
| `mx-pi91-oc` | a2 (Pi 1.9.1) | yes | 0 | none | 10, the last 390,075, no summary | 586b[ostrava,zq17] |
| `mx-pi91-oc` | b2 (OpenCode 1.19.6) | no | 2 | 7 | 7, the last 300,233 with a summary | 797b[ostrava,zq17,quillcheck] |
| `mx-pi91-oc` | a3 (Pi 1.9.1) | yes | 0 | none | 10, the last 390,273, no summary | 797b[ostrava,zq17,quillcheck] |

`eidnara/harness-closures` under the data root, behind a1, behind b1, at the end: `mx-oc-pi12` 206, 349, 349 MB; `mx-pi12-oc` 143, 349, 349 MB; `mx-oc-pi91` 206, 206, 206 MB; `mx-pi91-oc` 1, 206, 206 MB.

What it says. The order makes no difference: a pinned harness that joins a daemon which the other harness started gets Eidnara's summaries in its first sitting (first summary at long turn 7 in 15 of 15 sittings of a pinned harness), and the daemon takes its copy from the joining session (206 to 349 MB with Pi 1.12.0 joining; 1 to 206 MB with OpenCode 1.19.6 joining a daemon that Pi 1.9.1 started). A harness with no copy gets none in any order (0 summaries in 5 of 5 sittings of Pi 1.9.1), is told so at each opening (5 of 5), and takes nothing from the pinned harness beside it. The rules cross between the harnesses in every cell: a rule typed in one stands in the other's next block. This is for the statement: each harness is given what its own release supports, alone.

### B. The install that the status names (`up-*`)

The status of a session on a harness with no copy ends: "If this stays, install the release of Pi that Eidnara's README names, and open Pi again." (for OpenCode: "... of OpenCode ..."); the doctor of OpenCode: "Install opencode-ai@1.19.6 with npm, and open OpenCode again." I did that to the letter: a session on the first release (a1), then the pinned release first on the PATH in the first one's place and the same session opened again (b1), with no `eidnara daemon stop` and no setup, since neither text names one. Two forms: turns a second or two apart (the first two cells), and the person's pace (`-r2`: 24 turns of 10 KB 20 s apart on the first release, then 14 turns of 40 KB 10 s apart).

| cell | sitting (harness) | Eidnara's summary requests | first summary at long turn of the sitting | requests of the sitting, bytes |
|---|---|---|---|---|
| `up-pi91-pi12` | a1 (Pi 1.9.1) | 0 | none | 8 turns, 19,100 to 307,160 |
| `up-pi91-pi12` | b1 (Pi 1.12.0, the same session, 8 turns in 12 s) | 0 | none | 348,418 to 636,482; the status still says "The last try to summarize this session failed. ..." |
| `up-pi91-pi12` | b2 (behind the README's update steps: stop, doctor --force, setup) | 2 | 8 | 677,740, 718,892, 760,043, one request refused as too long, Pi's own summary, 101,420 ... 184,155 with a summary |
| `up-oc195-oc196` | a1 (OpenCode 1.19.5) | 0 | none | 8 turns, 52,669 to 340,729 |
| `up-oc195-oc196` | b1 (OpenCode 1.19.6, the same session, 8 turns in 12 s) | 0 | none | 381,987 to 670,051 |
| `up-oc195-oc196` | b2 (behind stop and setup) | 1 | 8 | 711,309, 752,461, 793,613, four requests refused as too long, 712,205 with two summaries |
| `up-pi91-pi12-r2` | a1 (Pi 1.9.1, 8 minutes) | 0 | none | 24 turns, 19,103 to 259,186; the daemon's log: a failed try at 06:18:53, 06:19:53, 06:20:54 (`host.harness_unavailable`) |
| `up-pi91-pi12-r2` | b1 (Pi 1.12.0, the same session) | 9 | 1 | 166,535 with 5 summaries in the first request, then up to 413,447, 145,505 with 13 summaries ... 392,531 |
| `up-oc195-oc196-r2` | a1 (OpenCode 1.19.5, 8 minutes) | 0 | none | 24 turns, 52,678 to 292,761; failed tries at 06:19:27, 06:20:28, 06:21:28, 06:22:28 |
| `up-oc195-oc196-r2` | b1 (OpenCode 1.19.6, the same session) | 10 | 5 | 303,307, 344,459, 385,611, 426,763, 385,485 with 4 summaries ... 426,037 with 13 |

The daemon's log in `up-pi91-pi12-r2`: "06:22:08Z eidnara-host serve: pi model calls run on @earendil-works/pi-coding-agent 1.12.0, closure 216eca5d..." and the first "history_summarizer firing finished" at 06:22:09; in `up-oc195-oc196-r2`: "06:23:12Z ... opencode model calls run on opencode-ai 1.19.6, closure e6d62f83..." and the first finished firing at 06:23:36.

What it says. The advice works, with no stop and no setup: the reopened session gives the running daemon its copy at its first request, and the summaries follow, in the session's whole earlier history too. In the first form they did not come within the 12 seconds of b1: a try that failed is followed by a rest of 60 seconds (`HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS` in `crates/daemon/src/history_summarizer.rs`), the copy's arrival does not end it, and the rest outlasted a `eidnara daemon stop` too; at the script's pace the session then ran into the window (one and four refused requests) before the first summary. At a person's pace (`-r2`) the rest had passed. I file no finding on it: the rest is one minute and does not grow (three and four tries, 60 or 61 s apart). One line for the lead in the result's avenues: have a copy's arrival end the rest of sessions whose last failure was `harness_unavailable`.

**Limits.** One run a cell; the scripted model; OpenCode headless; the "install" is the pinned release put first on the PATH of the same HOME, which is what `npm install -g` of the release does to a person's PATH.
