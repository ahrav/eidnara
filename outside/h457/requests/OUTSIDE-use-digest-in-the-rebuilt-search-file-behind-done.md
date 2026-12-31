OUTSIDE use: behind `done` on the README's road the rebuilt search file holds the SHA-256 of the erased text, and the README does not name the second rebuild that takes it away

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5, "deletion followed by a rebuild"). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64; ranked search set up with the repository's test-only admission records. Transcripts: `~/research/outside/h457/rec/r.transcript`, `b.transcript`, `e.transcript`, and the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`.

**The road, as the README gives it.** "Erasing one memory", cause `search_projection`: "Run `eidnara-host search rebuild`, run `eidnara-host search status` until its `record` has the state `current`, and run the same command again." The command then "exits 0 for `"state":"done"` alone, which says [...] that no search file stands that may have been built before the erase, and that no copy made for search stands, unless something else in the store holds the same words."

**What I did.** The same made-up sentence in two workspaces, `ws-a` and `ws-b` ("the zorvex ledger closes at noon on qvalen street", SHA-256 `a88d1204267224be5192529ff3a88552a8452063684205ade26a01621bc620fb`). The erase in `ws-a` by the road to `done` (r16 to r21); then the erase in `ws-b`, the last holder, by the road (r25 to r28):

```
r25 $ eidnara-host workspace erase-record --workspace ws-b --key mem_233d4dbf91b05e6b8085f92a6ae72216 --operator seat-h457
    {"cause":"search_projection","joined":[],"state":"pending"}      status 1
r26 $ eidnara-host search rebuild
    {"attempt_id":"rebuild-search-projection-2","kind":"recorded","replayed":false}
r27 $ eidnara-host search status     (second read, 1 s later)  "state":"current", "attempt_id":"rebuild-search-projection-2"
r28 $ the same erase
    {"joined":[],"state":"done"}                                     status 0
```

**What I saw.** r29, `scan.sh "$XDG_DATA_HOME" zorvex qvalen a88d1204...` (`grep -a -o -F` over every file of the data root) right behind that `done`:

```
zorvex	none
qvalen	none
a88d1204267224be5192529ff3a88552a8452063684205ade26a01621bc620fb	search-families/940ec79a07ba404b084ef0785f0718ba4866af0bd4789a0681e6e4fd57c461c3/search/search.sqlite-wal	1
```

The family `940ec...` is the one that the rebuild of r26 built, behind the erase's commit. `strings` around the hit shows the row: `2066a95e...648f` `source` `srcdesc:8e5d713c...8da1:1` `a88d1204...20fb` `removed`, that is the new family's receipt for what the removal of the family before it (`2066a95e...`) took out. The row beside it, for the copy that `ws-a` had held and whose erase had reached `done` before this rebuild, reads `srcdesc:778dd244...3370:1` `bc0361d84c52ac1b6635697463c29fee00000000000000000000000000000000` `removed`, which I read as the address overwritten as Section 7.16 of the wire document describes.

r30 to r32, one more `eidnara-host search rebuild` behind the `done`, `search status` until `current`, the scan again: `a88d1204...	none`. 

The same 1 occurrence stood behind `done` in every run of the road: 4 of 4 erases of a last holder and 1 of 1 deletes (r29; b30 and e13 and e22 for a second sentence, SHA-256 `cf8f237c...cf86`, in `search-families/f991a9a3.../search/search.sqlite-wal`, `425593c2...` and `ce5b7ffb...`; b20 behind `workspace delete-memory --workspace ws-a`, for the sentence that `ws-a` alone held, SHA-256 `3c248ca4...87b2`, in `search-families/19e93392.../search/search.sqlite-wal`). The text itself stood 0 times in each.

**Which sentences this touches.**

- The contract's section Deployment says it, in one clause far from the road: "Where the daemon published an erased text as an artifact, the SHA-256 of the published bytes can still stand in a search projection's receipt for the removal of an earlier family until a rebuild behind the overwrite described in Section 7.16 of `docs/host-wire-protocol.md`." The run agrees with it: the second rebuild took the digest away.
- The README's road ends at `done` and names no second rebuild. Its sentence on `done`, "no search file stands that may have been built before the erase", is true of the file and says nothing of the digest in the file built behind the erase. The README's own sentence on a digest speaks of another case alone ("A memory that an earlier release erased needs the command once more, and until then the store keeps a fingerprint and the length of its text").
- Ticket #2025, group 2, words the contract as "a rebuilt search family holds neither the ended text nor the hex of its SHA-256". On the README's road the rebuilt family held the hex of the SHA-256 in 5 of 5 runs, for as long as no further rebuild is made. So for the statement O3.5, deletion followed by a rebuild: met for the text (0 occurrences in 5 of 5), not met for the digest at the road's last step, met behind one more rebuild (1 of 1).

**Why the order matters.** The digest is in the receipt because the rebuild of the road runs between the erase's commit and the overwrite of the retired evidence's address, which the second run of the erase makes (`forget_addresses`, `crates/daemon/src/kernel_routes/erase.rs:307`). The road cannot be walked in another order: the first run answers `pending` until a rebuild is made.

**Where it stands in the code.** The receipt's row and its size: `crates/retrieval/src/retirement.rs:59` (`fact.kind`, `fact.identity`, `fact.artifact_digest`, `"removed"`); the erase's order of checks: `crates/daemon/src/kernel_routes/erase.rs:270-312`; the operator's hint: `crates/daemon/src/bin/eidnara-host.rs:1163` ("rebuild search as the README says, then run the same command again").

**What I would change.** The smallest: the README's bullet ends "Where the digest of the text is to go as well, run `eidnara-host search rebuild` once more behind `done`", with the contract's clause as its reason. Better: the removal receipt of a retired row carries the overwritten address where the erase's commit already stands (the erase is committed before the rebuild reads), or the erase's last run asks for the rebuild that clears it and says so, so that `done` is the road's end for the digest too.

**Limits.** One run each of 5 roads, unmapped workspaces, texts published by the seeding statement; a party needs the search file to use the digest, and can then confirm a guess of the erased text and no more.
