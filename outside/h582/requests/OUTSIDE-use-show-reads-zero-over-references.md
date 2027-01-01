OUTSIDE use: the operator's two commands read the same over 86 references and over an id that was never used

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, debug build of `eidnara-host`, host x86_64, a daemon over a development payload under a data root of its own. Runs: `outside/h582/run-all.sh` on `eid-outside/eid-1/outside-h582-ergonomics`; three runs with the same lines (`out/run2/op/`, `out/run3/op/`, and the first by hand).

**What I did.** Through `eidnara-host gateway`, on bindings of version 2, a host handed in 86 references for the workspace `ws-i` and 52 for `ws-j` (each answered `written`, each found by a Find), and stored no memory in either. Then, as the operator of the data root, with the README's commands:

```
$ eidnara-host workspace show --workspace ws-i
{"memories":0,"kept_for_one_person":0,"state":"open"}
eidnara-host workspace: read; nothing was written; data root: <data root>
$ eidnara-host workspace show --workspace ws-j
{"memories":0,"kept_for_one_person":0,"state":"open"}
$ eidnara-host workspace show --workspace ws-never-used
{"memories":0,"kept_for_one_person":0,"state":"open"}
$ eidnara-host workspace delete-memory --workspace ws-never-used --operator op-1
{"joined":[],"state":"done"}
eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, ...
$ eidnara-host workspace delete-memory --workspace ws-j --operator op-1
{"joined":[],"state":"done"}
eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, ...
```

Each command ended with status 0. The delete of `ws-j` did take its 52 references, as the README says it does: a Find for one of them then held no result (`"results":[]`, `complete`, `stale`; case d01), the same `refer` at its order 1 answered `missing` and at order 2 `written` (d02, d03), and a search of the data root for three of the fields that had stood there finds 0 bytes (`out/run2/scan-behind-the-stop.tsv`, the rows `authority=finance`, `vault_path=secret/data/reports`, `keyword=harbor`).

**What the engineer who operates the data root cannot do.**

1. See that a workspace holds references at all, how many, or for whom. The line of `workspace show` is the same, byte for byte, for 86 references, for 52 and for an id under which nothing was ever stored. The statement this seat is dealt for says what a reference-only source leaves in the store; the operator has no command that shows that it left anything. The README says so in one clause, in the section on the hand-over between data roots ("The file holds no reference that a host handed in, and no command's line counts them"); the paragraph on `workspace show` and the delete's advice to check the id do not, though the delete's section says that it takes the references ("It takes the references that a host handed in for the workspace too, and keeps of each its order and a digest of its key").
2. Check the id ahead of a delete, as the README tells him to. README, "Deleting one project's memory": "A workspace for which nothing was ever stored prints `done` as a rule, so check the id, and read the workspace first with `eidnara-host workspace show`, which prints how many memories it holds: an id under which nothing is stored reads zero there and prints `done` here." For a workspace whose binding lists `host_references` alone, which the contract names as a deployment ("A host may hand in a reference under a principal that names a group of readers, on a binding that lists `host_references` alone"), the right id reads zero there too, so the check that the sentence gives tells the right id from a wrong one in 0 of 2 cases, and "an id under which nothing is stored reads zero" reads to a person as its converse, which the run contradicts: zero is read over 86 stored references.
3. Learn from the delete's line that it took something. The line for 52 references taken equals the line for nothing taken. The host is not told either (a Find answers `complete` with no result; the contract: "No request of this contract lists all the references that stand, and no answer says whether they agree with the host's records"), so the one who could tell the host's engineer to hand the records in again, at a higher order, is the operator, and his line does not say that there is anything to tell.

**Where it stands in the code.** `crates/portable-gateway/src/show.rs` (`Shown`: `memories`, `kept_for_one_person`, `state`; one `kernel.project.show`, `docs/host-wire-protocol.md` Section 7.19); the delete's line in `crates/portable-gateway/src/delete.rs`; the references' rows in `crates/daemon/src/kernel_routes/reference.rs` (the domain `host-references`).

**What I would change, small.**

- Words of the README (no code), in "Deleting one project's memory", behind the sentence quoted under 2: "A workspace that holds only references that a host handed in reads zero there as well, and the delete takes them: for such a workspace the host's own list of what it handed in is the check of the id." And in the paragraph on `workspace show` ("The count is of the memories that stand ..."): "It counts no reference that a host handed in."
- One number (wire and code, the lead's to weigh): `references`, the count of the references that stand for the workspace, in the answer of `kernel.project.show` and on the line of `workspace show`, and the count taken on the line of a delete. A count tells no key and no field. I did not prototype it, since the method is a wire name with a document of its own.

**For the statement.** Nothing here shows O3.2 unmet: the delete took what the host had handed in (0 bytes of three of its fields behind it). The finding is that the operator's published commands show neither that references stand nor that a delete took them.
