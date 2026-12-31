OUTSIDE use: with search disabled, the erase's road needs a command the README does not name there, `search disable` says `refused` while it disables, and the `abandon` sentence ends in `pending` again

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64; ranked search set up with the repository's test-only admission records. Transcript: `~/research/outside/h457/rec/r.transcript`, steps r33 to r68, and the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`. Two workspaces `ws-a` and `ws-b` hold the same made-up sentence each time; one run a case.

**The documents.** README, "Erasing one memory": for `search_projection`, "Run `eidnara-host search rebuild`, run `eidnara-host search status` until its `record` has the state `current`, and run the same command again. [...] Where the rebuild answers `not_current` or `unavailable`, see [Disable and recovery](docs/search-projection.md#disable-and-recovery)." For `claim_artifacts`: "`eidnara-host search status` shows whether search is blocked or was disabled. Where its `record` has the state `disabled` and `deregistered` is `false`, run `eidnara-host search abandon --operator <id> --reason <text>` [...]; where it answers `abandoned`, run the same erase command again." `docs/search-projection.md`, "Disable and recovery": a table of five commands, with "`eidnara-host search disable` | Closes admission and reconciles the consumer." and "`eidnara-host search recover --authorization <ref>` | Records an authorized recovery of a Disabled record."

**Case 1: disabled, `deregistered` true (r36 to r50).**

```
r36 $ eidnara-host search disable
    {"kind":"disabled","record":{"consumer_id":"search-projection-3","deregistered":true,"state":"disabled","through":24}}
r40 $ eidnara-host workspace erase-record --workspace ws-a --key mem_e970faa3e6e2609de8fca389ea74e034 --operator seat-h457
    {"cause":"search_projection","joined":[],"state":"pending"}       status 1
    (standard error: rebuild search as the README says, then run the same command again; ...)
r41 $ eidnara-host search rebuild
    {"kind":"terminal","terminal":"not_current"}                      status 1
r43 $ the same erase                      pending, search_projection
r44 $ eidnara-host search abandon --operator seat-h457 --reason trial
    {"kind":"terminal","terminal":"nothing_to_abandon"}               status 1
r46 $ eidnara-host search recover --authorization seat-h457-recovery-1
    {"attempt_id":"recovery-search-projection-4","kind":"recorded","replayed":false}
r47 $ eidnara-host search status          second read, 1 s later: "state":"current", "cause":"DisabledRecovery", admitted
r48 $ the same erase                      {"joined":[],"state":"done"}   status 0
```

The scan behind r40 (r45) found the erased sentence's two made-up words 5 times each in `search-families/9046c09f.../search/search.sqlite`, the file of the disabled family, which no command but a recovery replaces.

**Case 2: disabled, `deregistered` false (r51 to r68).** Two writes and the disable in the same second:

```
r51 $ eidnara-host search disable
    {"kind":"terminal","reason":"outbox consumer has not reached the commit-log tip","terminal":"refused"}   status 1
r52 $ eidnara-host search status
    "admission":{"reason":"recovery_required","state":"refused"}, "record":{"consumer_id":"search-projection-4","deregistered":false,"state":"disabled","through":30}
r53 $ eidnara-host search disable         the same refusal again, 12 s later; the status the same (r54)
r55 $ the erase of the third sentence in ws-a     {"cause":"search_projection","joined":[],"state":"pending"}; the same 3 s later (r56)
r58 $ eidnara-host search rebuild         {"kind":"terminal","terminal":"not_current"}
r59 $ eidnara-host search abandon --operator seat-h457 --reason trial
    {"consumer_id":"search-projection-4","kind":"abandoned","record":{"consumer_id":"search-projection-4","deregistered":true,"state":"disabled","through":30}}
r61 $ the same erase, as the README says behind `abandoned`
    {"cause":"search_projection","joined":[],"state":"pending"}       status 1
r63 $ eidnara-host search recover --authorization seat-h457-recovery-2     recorded
r64 $ status, second read                 "state":"current", admitted
r65 $ the same erase                      {"joined":[],"state":"done"}   status 0
```

The scan at r62, behind the `abandoned` and the `pending`: the erased words stood in no search file (1 time each in `kernel.sqlite` and in the artifact's object, both for the live copy of `ws-b`). The erase stays `pending` there all the same, since the disabled family's file was built before the erase.

**What the twin read.** In both cases the Find and the Read of `ws-b` answered its own record whole before and behind (`outcome: content`, r38, r50, r66), and the Find of `ws-a` answered no result with `missing` for the erased key (r67). For the statement O3.5, identical bytes under two grants: met in both cases.

**Where the path stops, misleads or wastes a step.**

1. `search disable` answered `refused`, with status 1, twice, and the record read `disabled` with the admission closed behind the first (r51 to r54). A person who reads `refused` takes the search for still on. `docs/search-projection.md` words the command as "Closes admission and reconciles the consumer" and has no word for an answer that did the first and not the second. (The same shape in the dead ends of the other request: `refused` with `disabled selection differs from handoff` or `selection is unfinished`, and the record `disabled` behind it: r80, b43, c09.)
2. With search disabled, the erase answers `search_projection` in both cases, never `claim_artifacts`. So the README's `abandon` sentence, which stands under `claim_artifacts`, is not on the person's way; and where the person takes it all the same, its last words, "where it answers `abandoned`, run the same erase command again", lead to `pending` once more (r61). The README has no sentence for that.
3. The only command that ended the `pending` was `search recover` (r46, r63). The `search_projection` bullet does not name it. It sends the person from `not_current` to "Disable and recovery", whose text holds neither `not_current` nor a sentence that a disabled search keeps an erase `pending` until a recovery (that sentence stands in `docs/host-wire-protocol.md`, Section 7.8: "a consumer left registered so keeps an `erase_decision` or an `erase_project` at `pending`", for the consumer, not for the family's file).
4. `--authorization <ref>`: no document says what a person writes there or who authorizes. `docs/search-projection.md` says "Restart and elapsed time grant no authorization"; the command took the two values that I made up (r46, r63). The rule of its spelling stands in the wire document alone (1 to 128 ASCII letters, digits, `-`, `_`, `.`, `:`).
5. A person who disabled ranked search on purpose cannot bring an erase to `done` and keep search off: the road goes through turning it on again. Counted in the commands that I typed from the first erase to `done`, the disabled road took 9 (case 1, r40 to r48) and 11 (case 2, r55 to r65) against 5 on the plain road (r16 to r21).

**Where it stands in the code.** `crates/kernel/src/open.rs:90` (`outbox consumer has not reached the commit-log tip`, raised behind the disable's record); `crates/daemon/src/bin/eidnara-host.rs:1163` (the hint for `search_projection` names a rebuild alone); `crates/daemon/src/search_replacement/selection/residue.rs:14` (`built_from`: the disabled family's file keeps the cause at `search_projection`); README lines 1720 to 1735; `docs/search-projection.md` lines 480 to 498.

**What I would change.** The `search_projection` bullet says: "Where `search status` shows the `record` as `disabled`, run `eidnara-host search recover --authorization <a note of your own, 1 to 128 letters, digits and `-_.:`>`, wait for `current` with the admission `admitted`, and run the erase again; where `deregistered` is `false`, run `search abandon` first." The `abandon` sentence moves there. `search disable` answers `disabled` with the record wherever it wrote the disabled record, and carries the unfinished part as a member (`deregistered: false` already says it), keeping `refused` for a call that changed nothing. The hint on standard error names the recovery where the record is disabled.

**Limits.** One run a case; the second case needs a write within the same second as the disable.
