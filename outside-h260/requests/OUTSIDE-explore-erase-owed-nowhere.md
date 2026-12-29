OUTSIDE explore: an erase that is not sent again leaves the record's words in an object file and in the search file, and nothing on disk says that the rest is owed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`. Driver: `outside-h260/drivers/roads2/erase-kills.ts` and `erase-cut-one.ts`; lines of the run: `outside-h260/evidence/logs/erase-kills.log`; roots `/data/tsw/tmp/h260.FVfAD5/x/ek-half-after` (also on the branch as an archive) and `x/ek-final`.

**What the wire document says, and what follows from it.** An `erase_decision` overwrites the record's text in one commit and then, "on each call, behind the commit and outside it", ends the descriptors and evidence published from that text, removes their artifacts, and waits for the search projection; it "stores nothing of" that state and answers `pending` until a later call finds all of it done (docs/host-wire-protocol.md, section 7.16). So the erase is finished by its caller's repeats. A caller that is cut off between the first call and a `done` leaves the words on disk, and the root holds no record that anything is owed: no pending unlink, no tombstone, no open barrier, and no start of the daemon goes on with it.

**The run.** A copy of the `search-rebuild` root (240 memories, search admitted and caught up). For 16 live memories in turn: `erase_decision` over the wire, SIGKILL of the daemon 0 to 120 ms behind the send, the stopped root scanned for the memory's own words (as bytes, in the kernel file and its log, the object files, the search families); a start, 3 s, a clean stop, the same scan; then the erase sent again until `done`.

| Kill behind the send | Erases | First answer | Where the words stood behind the next start and stop |
| --- | --- | --- | --- |
| 0 to 2 ms | 4 | none | kernel file, object file, search file (nothing had been applied) |
| 4 to 12 ms | 6 | none | object file, search file (the kernel's rows were overwritten) |
| 16 to 120 ms | 6 | `{"state":"pending","cause":"search_projection","joined":[]}` | object file, search file |

Each of the 16 answered `{"state":"done","joined":[]}` at its second send, and at the end the words of none of them stood in any file. One more erase (memory `mem_4f5be6e8f169884d85dc81802c694e29`, kill 6 ms behind the send) was left unsent on purpose. Behind the next start and a clean stop the kernel says of it:

```
decisions: ended at commit 413, payload {"summary":"[redacted:operator]","rationale":""}
change events at 413: operator_remediation, decision_retire
its two descriptors and their evidence rows: ended at commit 414
artifact_purge_tombstones 0 | artifact_pending_unlinks 0 | open deletion barriers 0
```

and the words still stand in `artifacts/objects/ab/0d837c7b9c...` and in the selected family's `search.sqlite`. The 54 rules that my checker held until then read that root with no break: every row agrees with every other, since the ended evidence's file is inside the collector's 14 days (`crates/kernel/src/cas/gc.rs:33`) and the search row waits for its pass. I added the rule that names it:

```
BAD  E01 erase: of a memory whose text was erased, no object file of its descriptors' evidence stands, and no payload of its search rows: checked 17, breaks 2
       e.g. mem_4f5be6e8f169884d85dc81802c694e29 ab0d837c7b9c... object file stands
       e.g. mem_4f5be6e8f169884d85dc81802c694e29 ab0d837c7b9c... search payload stands
```

E01 reads 0 on every root where the erases were carried to `done`: `ek-final` (16 erased), `erase-decision` (27), `erase-project` (609), and seat h227's three roots with an erase.

**What a person is told.** Nothing untrue: the cut call gave no answer or `pending`, and the launcher's `workspace erase-record` "exits 0 only where that line says done". What is missing is a second place that knows. A person whose machine went down inside an erase (which is what the kill stands for), or whose script stopped at the first `pending`, finds a daemon whose `status` reads healthy and a record that no longer shows in any list, while its text stands in two files until the collector's 14 days and the next rebuild of the search, or longer.

**What I would change.** The erase's commit could leave one durable row that the daemon's start and its maintenance pass read ("erase of record R owes its artifacts and the search": the kernel already has `artifact_pending_unlinks` for a purge), so that the rest goes on without the caller; or, smaller, `eidnara doctor` could ask the checker's E01 (one join of the erased records' descriptors with the object files and the payloads: 3 ms on the half-erased root, 12 ms on the root with 609 erased records) and say "send the erase of R again".

**Limits.** 17 erases on one root; the search was caught up before each; no model, no other load. The scan looks for the record's first words as plain bytes, so it would miss a compressed or split copy; the kernel's and the search's SQLite pages are plain. Not run: `erase_project` cut the same way; an erase on a root with no admitted search (no `search_projection` cause there).
