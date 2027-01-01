OUTSIDE explore: result table, part 2 (for and against O4.2, the sentences, the bet's expectations, what is not established)

## What I need

Nothing. This is part 2 of an outside seat's result table for the lead.

## What I have

Seat h529 (explore, fields), for the source's statement O4.2: "a local index of host-owned records is a disposable copy, reconciled for changed and deleted records after a restart". Part 1, `OUTSIDE-explore-result-table.md`, holds the runs. Builds: the default branch at `e2a98aa3ad` and my branch `eid-outside/eid-1/outside-h529-fields`; real processes through `eidnara-host gateway`; one made-up host.

**K. For and against the statement, case by case, on the tip's build.** "Reconciled" here means: behind the restart and everything the documents leave the host to do, the copy holds the host's records and no other.

| case | what the host did behind the restart | changed record | deleted record | new record | what says so |
| --- | --- | --- | --- | --- | --- |
| level | nothing | none | none | none | nothing; the report is `stale` |
| away, journal and list kept | replayed 3 writes | reconciled | reconciled | reconciled | nothing; `stale` ahead of the replay and behind it |
| lost-list | handed in every record, 12 writes | reconciled | not reconciled: its reference stands | reconciled | nothing |
| lost-retire | nothing, its journal is empty | none | not reconciled | none | nothing |
| rolled-back (the stores put back from an earlier copy) | nothing, its journal is empty | not reconciled: the earlier fields stand | none | not reconciled: no reference stands | nothing |
| emptied (the stores made anew) | nothing | all twelve references gone | | | nothing; a Find names no key under `complete` and `stale` |
| deleted (the operator's `workspace delete-memory` under a running daemon) | nothing | all twelve references gone | | | the operator's command says "the delete is applied"; no answer to the host |
| second-writer (another program of the host handed in a record) | nothing | | | one reference more than this program's records | nothing |

For: one case of eight, `away`, and the landed test `a_host_hands_each_record_in_once_and_shows_what_its_own_fetch_gives` holds the same case. The landed test `a_store_put_back_from_a_copy_is_level_once_the_host_hands_in_and_retires_again` holds the means for `rolled-back` (each record handed in again at a higher order, each retirement sent again) for a host that knows the store was put back; no run and no answer gives a host that knowledge, and my host, which acted on its journal, sent nothing there. Against: six cases in which the copy is not level behind the host's journal and list and no answer tells it from the level case; for a host that hands every record in again at every start, the README's act, the count is three (`lost-list`, `lost-retire` and `second-writer`, each a reference that the host has no record for and no list to retire from). In none of them is a reader shown a wrong record, since the host's fetch stands between a result and its reader; what is lost is that a record is found (`rolled-back`, `emptied`, `deleted`: a Find misses records that the reader may read, under `complete`) and that a dead reference takes a place at the limit (`lost-list`, `lost-retire`, `second-writer`).

With the prototype the last column reads, in the same eight cases: `current` in `level` and in `away` behind the replay, `stale` in every other row, 14 of 14 rows right. The statement is then met in the sense the contract words for a later build ("it reports `stale` for a source while the copy is behind"), and the deleted record of `lost-list` and `lost-retire` is still not reconciled: the level tells the host that a reference stands which it has no record for, and no request names it.

**L. Sentences of the documents, each against a run.**

1. `docs/portable-contract.md`, records the host owns: "The host keeps them level from its own list of the keys it handed in and from its own access to the records, after a restart as at any other time." Held in `away`. Contradicted as the whole means in `rolled-back`, `emptied`, `deleted` and `second-writer`: a host that does exactly this sends 0 writes and the copy is not level.
2. `README.md`, lines 1478 to 1479: "Where the store is put back from an earlier copy or made anew, the references stand as that store holds them, and no answer says so: the host hands each record in again and retires again what it retired since." First half confirmed word for word. The second half has no moment: with no answer to say so it is due at every start. Measured price for each record, at the tip: 1.9 ms and 1.5 KB of store that stays where the host kept its orders, 12.1 ms and 8.4 KB where it did not.
3. The same README sentence leaves out the operator's delete of the workspace's memory, which takes the references too (`docs/portable-contract.md`: "unless the host retires it or an operator deletes the workspace's memory"), and a Find behind it names no key under `complete` with no word for the host.
4. `docs/portable-contract.md`: "A `reference` source reports `stale` wherever a term was searched: the provider is not told what the host's records are." Confirmed in 14 of 14 rows on the tip. The prototype is the case in which the provider is told, by 64 digits, and the sentence would then read "wherever a term was searched and the host stated no level, or another than the copy's".
5. `docs/portable-contract.md`, the caller's action for `stale`: "For `host_references`, `stale` says the provider cannot vouch for the host's record; reread it through the host's own access for this reader instead of sending Read." Not contradicted; the reread stays due under `current` as well, since the level speaks of keys and fields and not of a record's body or of who may read it.
6. The landed test's own words (`crates/daemon/tests/portable_build/host_references.rs`): "Rejects an index in the gateway or in the daemon's memory, `current` behind a searched term". The prototype keeps a level in the daemon's memory and answers `current` behind a searched term only to a Find that states a level; that test passes unchanged on the prototype (part 1, table G), since its Finds state none and a restart loses no hand-in.

**M. The bet's three expectations.**

1. Found. The first Find behind a restart reports `stale` in the level case and in each case in which the copy is behind or ahead; the only reading of the copy inside the contract is one `write` a key (a hand-in again as it stands answers `written` and costs a commit: 1.9 ms, 1.5 KB). Two cases came beyond the bet's list: the operator's delete and a second program of the host.
2. Found, with one number wrong: the prototype is 379 added lines in nine files, not about 200. It reports `current` exactly in the level rows and again once the host has reconciled (`away`).
3. Found for the commit (no difference against the tip outside the 1 to 2 percent between two runs of one build) and for the scan (1.5 to 2.0 microseconds a reference at a daemon's first ask). The comparison with "a listing of the whole copy (h472's prototype)" I did not run as such: h472's page is not on this tree. What I measured in its place is the product's own reading of every reference for one Find, about 19 microseconds a reference, which is what a listing by pages would pay at the least.

**N. Not established.** A production build (both binaries have debug assertions on). More than one principal under load. A daemon killed inside a commit. A restore under a running daemon. A host with more than 100,200 records. Whether hosts want the word at all: no host of the repository hands in references today (no example of `crates/portable-conformance/examples` and no package under `packages/` names `host_references`; the tests and the case files alone do). Whether `current` should also be sent where the Find searched no term (today that Find reports `complete` and `current` by the rule "No term", whatever the copy holds).
