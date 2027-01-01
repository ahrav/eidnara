OUTSIDE explore: behind a restart the report of `host_references` reads the same for a level copy and for one that is not, and four of six cases end not level

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h529 (explore, fields), for the source's statement O4.2. Filed 11:06 UTC on 1 January 2027.

**What I ran.** Real processes of the default branch at `e2a98aa3ad`: `eidnara-host` as the daemon and as the gateway over a data root of each case's own, and a made-up host with twelve records (`rec-000001` to `rec-000012`, one field each: the word `harbor` and a word of the record's own), bound under version 2 with `["memory","host_references"]` and `["find","read","write"]`, one principal. The binary: `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release --locked -p daemon --all-features --bin eidnara-host` at `e2a98aa3ad` (sha256 `ac154a002d05bdfe6ff95da888e7400da6bc3f9c5a72d3d20ed188b263346209`); the release profile with debug assertions, since a plain release build refuses the suite's development payload ("--payload-dir requires --payload-manifest-digest in a release build"). The driver is on my branch `eid-outside/eid-1/outside-h529-fields`, `crates/daemon/tests/portable_build/outside_h529.rs`:

`H529_BIN=<that binary> cargo test --release --locked -p daemon --all-features --test portable_build h529_cases -- --ignored --nocapture --test-threads=1` (6 s; the record is `~/research/outside/records/cases-tip-e2a98aa3ad-run1.log`).

Each case starts from a copy that is level (twelve hand-ins, each `written`). "Level" in the third column is the driver's own reading by requests every build takes: the Find of `harbor` names the host's keys and no other, and the Find of each record's own word names that record.

**What I saw, word for word.** In all eleven rows the Find of `harbor` answered `"sources":[{"freshness":"stale","outcome":"complete","source":"host_references"}]`.

| case | moment | the copy against the host's records | what differs |
| --- | --- | --- | --- |
| level | behind the daemon's restart, nothing changed | level | |
| level | the next Find on that gateway | level | |
| level | on a new gateway | level | |
| away | behind the restart, ahead of the host's replay (while the daemon was down the host changed one record, deleted one, made one) | differs | `rec-000002` stands and the host has no such record; `rec-000001` stands with other fields; `rec-000013` does not stand |
| away | behind the replay of the host's journal, 3 writes | level | |
| lost-list | the same work while away, the host's journal and its list of hand-ins lost; behind the restart | differs | as in `away` |
| lost-list | behind a hand-in of every record, 12 writes, each `written` | differs | `rec-000002` stands and the host has no such record |
| lost-retire | the host deleted a record, took the key from its list and ended ahead of the `retire`; behind the restart and its replay, 0 writes | differs | `rec-000003` stands and the host has no such record |
| rolled-back | ahead of the restore, behind 2 writes of the host | level | |
| rolled-back | `eidnara/context` put back from a copy taken ahead of those 2 writes, daemon stopped meanwhile; behind the host's replay, 0 writes | differs | `rec-000001` stands with other fields; `rec-000013` does not stand |
| emptied | `eidnara/context` removed while the daemon was stopped; behind the restart and the host's replay, 0 writes | differs | none of the twelve stands |

Counts: 11 rows, 1 distinct report, 5 rows level and 6 not. The daemon started over the emptied stores with no word, and the Find there named no key under the same report.

**For and against O4.2** ("a local index of host-owned records is a disposable copy, reconciled for changed and deleted records after a restart"). For, on the real build: `away`, where the host's own journal of 3 writes brought the copy level. Not met, each a case in which the copy differs from the host's records behind everything the documents leave the host to do, and no answer says so: `lost-list` (the changed and the new record are reconciled by the hand-in of every record, the deleted one is not: its reference stands until a Find happens to name it and the host's fetch retires it); `lost-retire` (a deleted record, nothing sent); `rolled-back` (a changed and a new record, nothing sent); `emptied` (the copy was disposed of and nothing made it again).

**Sentences of the documents.**

1. `docs/portable-contract.md`, the section on records the host owns: "The host keeps them level from its own list of the keys it handed in and from its own access to the records, after a restart as at any other time." It held in `away`. In `rolled-back` and `emptied` a host that does exactly this sends 0 writes and the copy is not level: the list and the records say what the host sent and never what the copy holds.
2. `README.md`, lines 1478 to 1479: "Where the store is put back from an earlier copy or made anew, the references stand as that store holds them, and no answer says so: the host hands each record in again and retires again what it retired since." The run agrees with the first half word for word. The second half names an act and no moment for it: with no answer to say so, the act is due at every start of a host, whatever happened. Its price on this build through the gateway, 1,000 records, one run (`costs-tip-1000-a.log`): each record handed in again as it stands, 1.87 ms at the median (p99 10.4 ms) and 1,654 bytes that stay in the store for each write; each under a new order, which a host that lost its orders has to take, 12.07 ms (p99 18.7 ms) and 8,281 bytes for each write. A first hand-in is 4.01 ms. "Retires again what it retired since" asks for the list that `lost-list` and `lost-retire` have lost.
3. The same section, for a later build that keeps an index: "it reports `stale` for a source while the copy is behind the source's records that are visible to the binding". On this build the word is `stale` wherever a term was searched, so it says nothing of behind or level; the sentence is not contradicted, and its half of the statement has no run behind it yet.

**What I would change.** One sentence of the README, so that it says when: for example "Since no answer says so, a host that cannot rule either out hands each record in again at its start; a reference of a record that it has deleted and no longer lists goes only when a Find names it and the host's fetch retires it." And the idea of my lens, which is the next finding: the copy gets a digest of its own that moves with each hand-in, so that one word of a Find tells level from not level. The prototype and its table follow in `OUTSIDE-explore-a-level-of-the-copy-closes-the-loop.md`.

**Limits.** One host (x86_64, 96 cores, NVMe), one principal, twelve records, one run of each case on this build and one on my prototype's build with the same third and fourth columns. The binary has debug assertions on. "Differs" is read by Finds of at most 32 results, so the driver's reading holds for hosts of at most 32 records. The host is made up and does no read repair: it retires no reference that a Find names. Not run: an operator's delete of the workspace's memory under a running daemon, a host whose count of orders fell back (h485 ran it), a second principal.

**Added 11:46 UTC, a correction of my own, behind the lead's receipt of 11:13 UTC.** My words "behind everything the documents leave the host to do" are too wide for two of the four cases. In `rolled-back` and `emptied` my host acted on its journal alone, which was empty. The README's sentence gives more: "the host hands each record in again and retires again what it retired since", and the landed test `a_store_put_back_from_a_copy_is_level_once_the_host_hands_in_and_retires_again` (`crates/daemon/tests/portable_build/host_references.rs`; it passes on the tip and on my branch) holds that a host which does so, at a higher order, has a level copy again. So the means for these two cases stands and is tested, for a host that knows the store was put back; what no run and no document gives is the moment, since "no report says so" (the test's own words). For a host that applies the README's act at every start the count is: two of six cases end not level (`lost-list` and `lost-retire`, a dead reference each, since "retires again what it retired since" needs the list), at the price of sentence 2 for every record at every start. For a host that acts on its journal and its list, as the contract's sentence has it, four of six. A later run added two cases with the same word, `stale`, and a copy that is not level: the operator's `workspace delete-memory` under a running daemon (none of the twelve stands behind it, and the host is told nothing), and a hand-in by a second program of the host (one reference more than this program's records); they stand in `OUTSIDE-explore-a-level-of-the-copy-closes-the-loop.md` and in the result table.
