OUTSIDE use: with ranked search an ended listed file's exact text stays in the search file, and its bytes under the projection's hold, until the next rebuild; the README's paragraph on listed files has no word of a rebuild

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h573 (use, usability; for the source's statement O3.5, "deletion followed by a rebuild"), build `e3c773141c3a555ed2e1fc34af4bdb7dab2ce98f` by the README's Install block, Pi 1.10.0, a scripted model of my own. Person `p3`, the default list, `"source_capture": {"enabled": true}`, ranked search set up as seat h457 set it up (`eidnara-host install-search-admission` with the two records of `crates/daemon/examples/search_admission_records.rs`; no published document gives a person this road, which is h457's finding and not mine). `search status`: `"admission":{"state":"admitted"}`, `"state":"current"`. Project `shop`, `ARCHITECTURE.md` with "The zarnpike gateway owns every write to the ledger." (`62e24d11...`).

**What I did and saw.**

1. A session with a message: the file is one object in the Kernel's artifacts and, in the search family, in `payloads.bytes`, in the lexical tables and in `occurrences` by its digest (`rig/cells.ts`, on a copy of `search-families/<id>/search/search.sqlite`). The Kernel row carries one pin, `pin_kind` `source_hold`, owner `search-projection source-policy.v1`.
2. 17:30:13 UTC: the file deleted, the list emptied, a new Pi, a new session, "Hello.", answered. The Kernel row: `ended=26 at=2027-01-01T17:30 ... pins=1 held=1`. `search status`: `current`, checkpoint 28 of tip 28.
3. 75 s and about 5 minutes behind the end, the daemon running, no restart, no rebuild:
   ```
   The zarnpike gateway  search/search.sqlite  payloads.bytes  1 rows
   62e24d11675dffa1b4570af7  search/search.sqlite  occurrences.payload_id  1 rows
   62e24d11675dffa1b4570af7  search/search.sqlite  occurrences.source_artifact_digest  1 rows
   62e24d11675dffa1b4570af7  search/search.sqlite  payloads.payload_id  1 rows
   ```
   The lexical tables have let the text go; `payloads.bytes` keeps the whole file. The pin is held.
4. `eidnara daemon restart` (17:34:31). The daemon rebuilds by itself (`"attempt":"rebuild-search-projection-1","cause":"CatchUpHoldLost"`). 30 s later: `The zarnpike gateway  search.sqlite  no cell`; the digest stands in one place, `retirement_dispositions.artifact_digest  1 rows`, which is the limit that #2025 rules; the earlier family's `search.sqlite` is gone from the disk; the pin reads `released_at` 17:34. So the statement holds behind the rebuild: the rebuilt family holds no byte of the ended text.
5. The object in the Kernel's artifacts stood behind the rebuild and was gone with the daemon's clock 14 days on (17:36 to 17:38, 14 days and 2 minutes behind the pin's release; `rig/clock.sh`). A second project's file that ended at 17:35, and whose pin that start released under the moved clock, stood: the 14 days count from the later of the end and the release of the projection's hold.
6. A second run (person `p6`, the same setup, word `zarnreef`): 60 s behind the end `payloads.bytes 1 rows` and the pin held, as in step 3; then the command that the README names for an erase, `eidnara-host search rebuild`: `{"attempt_id":"rebuild-search-projection-1","kind":"recorded","replayed":false}`, and 5 s later `search status` reads `current` with that attempt and the cause `OperatorRequest`. The rebuilt family: `The zarnreef gateway  search.sqlite  no cell`, the digest in `retirement_dispositions.artifact_digest` alone, the pin released.

**Where the path stops.** The paragraph on listed files says "Its bytes can lie on the disk for some weeks more" and stops there. With ranked search the end of a listed file leaves its whole text in the search file and its object pinned until a rebuild, and nothing of the recipe brings one: it asks for a new harness and a message, and a daemon that stays up builds nothing anew (5 minutes measured; I could not measure longer without a restart, since my clock moves only with one). The README knows the case for a deleted Pi session ("and with ranked search at the first passes behind the next rebuild of the search index") and for an erase (`search_projection`, "Run `eidnara-host search rebuild`"); for a listed file it has neither the clause nor a `pending` that would say so.

**What I would change.** One clause in the paragraph, as the session's section has it: "with ranked search its text also stays in the search files until the next rebuild of the search index, which a start of the daemon or `eidnara-host search rebuild` brings, and the some weeks count from then".

**Limits.** Two persons, one file each, one run each (a rebuild by a start of the daemon and one by the command); ranked search by the repository's test-only admission records, which a standard installation does not have. How long a daemon that is never restarted keeps the hold was not measured (the pin's `expires_at` reads 30 days behind its creation; whether it is renewed I did not run). Records: `~/research/outside/h573/out/p3-*.txt`, `out/p6-*.txt`.
