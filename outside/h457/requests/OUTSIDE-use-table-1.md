OUTSIDE use: table 1, the operator's road step by answer (the erase, the delete and the five `search` commands, with two workspaces that hold the same bytes)

## What I need

Nothing. This is an outside seat's result table for the lead (part 1 of 2; part 2 is `OUTSIDE-use-table-2.md`).

## What I have

Seat h457 (use, usability; statement O3.5). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, built and installed by the README's Install block on x86_64 (`uname -m`), `eidnara-host 0.1.0`, `sha256: 9f3af4a1a7d2f03cac05abaaa71187659d88c8d6f3336dd771401d3477336d58`. The eight locked inputs of the payload were taken from the host tarball of the release `eidnara-2026.12.29` on GitHub and checked by the lock's sums (the README's `bun run inputs:fetch` asks huggingface.co, which this run may not ask). Each person is a HOME, a data root and a configuration directory of its own; the daemon was started with `eidnara daemon start`; memories were written with the README's seeding statement into the unmapped workspaces `ws-a` and `ws-b` and read through `eidnara-host gateway --tools`; the scan is `grep -a -o -F` for the made-up words and for the hex SHA-256 of the sentence over every file of the data root, and over file names. One run a row. Transcripts: `~/research/outside/h457/rec/<person>.transcript` and the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`.

Words: "erase" is `eidnara-host workspace erase-record --workspace <ws> --key <id> --operator seat-h457`; "road" is the README's three steps for `search_projection` (`search rebuild`, `search status` until `current`, the erase again); "twin" is the same sentence in the other workspace.

**A. Standard installation (person s).**

| Step | What | Answer, word for word | Count |
| --- | --- | --- | --- |
| s11 | `search status` | `"admission":{"reason":"no_manifest","state":"refused"}`, `"blocked":"admission closed: runtime-manifest.json is absent"`, `"record":{"state":"absent"}` | |
| s14 | scan, twin sentence in `ws-a` and `ws-b` | one artifact file for both, named by the sentence's SHA-256 | words 1 time in 1 file, 7 in the Kernel's log |
| s16 | erase in `ws-a`, first run | `{"joined":[],"state":"done"}`, status 0 | |
| s19, s20 | Find and Read | `ws-a`: `results: []`, Read of the key `missing`; `ws-b`: its record, `content`, whole | |
| s21 | scan behind that `done` | the twin's copy stands, as the README says ("unless something else in the store holds the same words") | words 1 in the artifact, 1 in `kernel.sqlite` |
| s24 | erase in `ws-b`, the last holder, first run | `done`, status 0 | |
| s25 | scan | `zorvex none`, `qvalen none`, digest `none` | 0, 0, 0 |
| s26 | `search rebuild` | `{"kind":"terminal","terminal":"not_current"}`, status 1 | |
| s27 | `search disable` | `{"kind":"terminal","reason":"replacement contract mismatch: search unavailable; no slice has run","terminal":"refused"}` | |
| s29, s30 | `search recover`, `search abandon` | `not_disabled`; `nothing_to_abandon` | |

**B. Ranked search set up (person r), the plain road.**

| Step | What | Answer | Count |
| --- | --- | --- | --- |
| r02, r03 | the repository's example writes the two records; `install-search-admission` | `installed` | 2,524 and 2,783 bytes |
| r05 | `search status`, 13 s later | `admitted`, `"cause":"Registration"`, `"state":"current"` | |
| r13 | scan | the words also in the search family's file | 5 in `search.sqlite-wal` |
| r16 | erase in `ws-a` | `{"cause":"search_projection","joined":[],"state":"pending"}`, status 1; standard error: "rebuild search as the README says, then run the same command again; ..." | |
| r17 | `search status` before any rebuild | `"state":"current"` | |
| r19, r20 | `search rebuild`; status | `{"attempt_id":"rebuild-search-projection-1","kind":"recorded","replayed":false}`; `intent`, then 1 s later `current` | `rebuilds.completed` 1 to 2 |
| r21 | the erase again | `done`, status 0 | 5 commands from first erase to `done` |
| r23, r24 | Find and Read | `ws-a`: none, `missing`; `ws-b`: whole | |
| r25 to r28 | erase in `ws-b`, the last holder, by the road | `pending`, `recorded`, `current`, `done` | |
| r29 | scan behind that `done` | words `none`; digest in the rebuilt family | 0, 0, 1 (`search.sqlite-wal`) |
| r30 to r32 | one more `search rebuild`, scan | digest `none` | 0 |
| b13 to b16 | `workspace delete-memory --workspace ws-a` by the road | `pending` with `search_projection`, `recorded`, `current`, `done` | |
| b17 to b20 | `workspace show`, Find, scan | `{"memories":0,...}`; `ws-a` none; `ws-b` whole; the sentence that `ws-a` alone held: text `none`, its digest 1 time in the rebuilt family's log | 0; 1 |
| b09, b10 | `eidnara daemon restart`, nothing removed | status 2 s behind: `current`, `refused` `lane_not_ready`; 3 s later `"cause":"CatchUpHoldLost"`, `admitted` | rebuild by itself in 5 s |

**C. Search disabled (person r).**

| Step | What | Answer | Count |
| --- | --- | --- | --- |
| r36 | `search disable`, consumer at the tip | `{"kind":"disabled","record":{..."deregistered":true,"state":"disabled","through":24}}` | |
| r40, r41 | erase; `search rebuild` | `pending`, `search_projection`; `not_current` | the disabled family's file holds the words 5 times (r45) |
| r44 | `search abandon` | `nothing_to_abandon` | |
| r46 to r48 | `search recover --authorization seat-h457-recovery-1`; status; erase | `recorded`; `current`, `"cause":"DisabledRecovery"`; `done` | 9 commands |
| r51, r52 | two writes and `search disable` in the same second | `{"kind":"terminal","reason":"outbox consumer has not reached the commit-log tip","terminal":"refused"}`, status 1; status: `"deregistered":false,"state":"disabled","through":30` | says refused, is disabled |
| r55, r58 | erase; `search rebuild` | `pending`, `search_projection`; `not_current` | |
| r59 to r62 | `search abandon`; the erase again; scan | `abandoned`, `"deregistered":true`; `pending`, `search_projection`; no search file holds the words | 0 in search files |
| r63 to r65 | `search recover`; status; erase | `recorded`; `current`; `done` | 11 commands |
| r66, r67 | Find and Read | `ws-b` whole; `ws-a` none, `missing` | |

**D. The search files and the store part (persons r, b, c, d), and the control (person e).**

| Step | What | Answer | Count |
| --- | --- | --- | --- |
| r70 to r73 | daemon stopped, `rm -rf search-families`, start; status twice, 10 s apart | `"state":"current"`, `"admission":{"reason":"no_family","state":"refused"}`, `"blocked":"did not advance: No such file or directory (os error 2)"` | |
| r75 to r78 | erase of a last holder; `search rebuild`; status 6 times in 10 s; erase | `pending`, `search_projection`; `recorded`; `intent`, `no_family`, `did not advance: ...; reconcile: No such file or directory (os error 2)`; `pending` | no end |
| r80 to r85 | `search disable`; status; `search recover`; `search abandon` | `refused`, `replacement contract mismatch: disabled selection differs from handoff`; `"state":"disabled","deregistered":false,"through":null`; `refused`, `No such file or directory (os error 2)`; `nothing_to_abandon` | |
| r86 to r93 | `eidnara daemon restart`; the same four | the same four answers | |
| r94, r95 | Find and Read of the erased record; scan | `results: []`, `missing`; the erased words 1 time in the artifact's file and 3 times in `eidnara/lifecycle/generations/681f.../search.sqlite` | 1 + 3 |
| r96, r97 | `mkdir -m 700 search-families`; `search recover` | `refused`, `No such file or directory (os error 2)` | |
| r99 | `eidnara daemon status` | `Check readiness.kernel: warn (kernel_lagging) remediation=inspect_kernel_projector` | |
| r101 to r106 | daemon stopped, `search-lifecycle` removed too, start; status 6 times; erase; scan | `"cause":"Registration"`, `intent`, `did not advance: source hold names a consumer that is not registered`, then `every episode of the allowance is consumed`; `pending`; as r95 | no end |
| r107 to r112 | `search rebuild`; `disable`; `recover`; erase | `not_current`; `refused`, `selection is unfinished` (record then `disabled`); `refused`, `recovery names another selection`; `pending` | no end |
| r113 | Find and Read of a live record of `ws-a` | whole | |
| b21 to b23 | daemon stopped, `cp -a "$XDG_DATA_HOME/eidnara" copy-eidnara` (the README's copy) | | |
| b26 to b30 | start; erase of the last holder by the road; scan | `done`; words `none`, digest 1 in the rebuilt family's log | 0; 1 |
| b31 to b36 | daemon stopped, the copy put back in `eidnara`'s place, start; status ten times in 18 s | `"state":"current"`, `no_family`, `did not advance: replacement contract mismatch: completed selection missing` | |
| b37 | Find and Read in `ws-b` | the erased sentence is back, `content` (as the README says of a copy) | |
| b39 to b42 | "erase again behind it"; `search rebuild`; status 5 times; erase | `pending`, `search_projection`; `recorded`; `intent`, `no_family`, `did not advance: replacement contract mismatch: old selection differs from intent; reconcile: No such file or directory (os error 2)`; `pending` | no end |
| b43 to b48 | `disable`; `recover`; `abandon`; erase | `refused` `disabled selection differs from handoff` (record then `disabled`); `refused` `recovery names another selection`; `nothing_to_abandon`; `pending` | no end |
| b49 | scan | the erased words 1 time in the artifact's file, 3 times in `eidnara/lifecycle/generations/19e9.../search.sqlite`; 0 in `kernel.sqlite` | 1 + 3 |
| b50 to b54 | both search directories removed under a stopped daemon, start; status; erase | `Registration`, `source hold names a consumer that is not registered`, `every episode of the allowance is consumed`; `pending` | no end |
| d01 to d03 | the copy of `eidnara` alone into a fresh data root, no admission records; status | `"record":{"state":"absent"}`, `no_manifest` | a standard installation's state |
| d05, d06, d08 | erase of the last holder, at 0 s, 3 s and 38 s | `{"cause":"search_projection","joined":[],"state":"pending"}` three times | no end |
| d07 | `search rebuild` | `not_current` | |
| d09 | scan | the erased words 1 time in the artifact's file, 3 times in `eidnara/lifecycle/generations/19e9.../search.sqlite` | 1 + 3 |
| c05, c06 | the same copy in a fresh root, `install-search-admission` again; status 9 times | `installed`; `Registration`, `intent`, `source hold names a consumer that is not registered`, then `every episode of the allowance is consumed` | ranked search cannot be set up again |
| c07 to c13 | erase; the five commands | `pending`; `not_current`; `refused` `selection is unfinished`; `refused` `recovery names another selection`; `nothing_to_abandon`; `pending` | no end |
| c16 to c20 | the three search directories removed under a stopped daemon; erase; scan | `pending`, `search_projection`; as d09 | no end |
| e07, e08 | control: daemon stopped, the whole data home copied (`eidnara`, `search-admission`, `search-families`, `search-lifecycle`) | | |
| e11, e12 | two erases by the road | `done`, `done` | |
| e14 to e18 | the whole copy put back, start; status | 6 s behind the start: `current`, `"cause":"CatchUpHoldLost"`, `admitted` | |
| e19 to e22 | Find; the two erases by the road again; scan | the sentence is back; `done`, `done`; words `none`, digest 1 in the rebuilt family's log | 0; 1 |

**What the table says for the statement O3.5.**

- Identical bytes under two grants: met in every row that asks it (A, B, C: the twin's Find and Read whole behind the other workspace's erase or delete in 5 of 5 looks: s20, r24, r50, r66, b19; the shared artifact file stands until its last holder's erase reaches `done`, and is gone then in 5 of 5: s25, r29, b30, e13, e22).
- Deletion followed by a rebuild, the plain road: met for the text in 5 of 5 roads (0 occurrences behind `done`); the hex SHA-256 of the ended text stands once in the rebuilt family's log behind `done` in 5 of 5 and is gone behind one more rebuild in 1 of 1.
- Deletion followed by a rebuild, where the search files and the store have parted (D): not met in 4 of 4 cases. The erase commits and is never `done`; the ended text stands in two files under `eidnara`; none of the five `search` commands, a restart, or the removal of the search directories changed it. The control (the four directories copied and put back together) is met.
- The documented road stops or misleads at: the setup of ranked search (no document, no release file); `not_current` and four more answers that the linked section does not hold; `search disable` that answers `refused` and disables; the `abandon` sentence that ends in `pending`; the wait for `current`, which reads `current` in the dead ends too.

**Limits.** One run a row on one host; unmapped workspaces written by the seeding statement (test support); ranked search set up with the repository's test-only records; no kill and no fault was laid; times are those of an idle 96-core machine with at most six memories.

**I. Added 18:44 UTC: the same bytes kept for two principals of one workspace (person f, ranked search set up; `f.transcript`).** The seeding statement with `"author":"alice","own":true` and with `"author":"bob","own":true`, the same sentence.

| Step | What | Answer | Count |
| --- | --- | --- | --- |
| f07 | tool mode, versions 1 and 2, as `alice`, as `bob`, as `me` | each of the two finds and reads its own (`"scope":"principal"`); `me` finds nothing | 1, 1, 0 |
| f08 | scan | an own memory publishes no artifact and stands in no search file | words 3 in the Kernel's log alone |
| f10 to f13 | erase of alice's with `--principal alice`, by the road | `pending` `search_projection`; `recorded`; `current`; `done` | |
| f14 | tool mode as `alice`; as `bob` | none, `missing`; bob's whole, `content` | |
| f15, f16 | erase of bob's key with no `--principal`; with `--principal alice` | no line on standard output; "no memory of that workspace has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>. ..."; status 1 | bob's stands (f17) |
| f19 to f22 | erase of bob's with `--principal bob`, by the road; scan | `pending`, `recorded`, `done`; `wendral none`, digest `none` | 0, 0 |

Identical bytes under two principals' grants: met (the erase of one leaves the other read whole, and a command that names the wrong principal or none writes nothing, as the README says).
