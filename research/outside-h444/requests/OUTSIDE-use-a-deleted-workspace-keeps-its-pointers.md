OUTSIDE use: behind an operator's delete of a workspace's memory its pointers and their fields still stand and are found, and no sentence says which

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch's tip `0ca1ba89e8`. The chair: the developer of a second provider that serves `host_references`.

**The place where I had to guess.** A provider implements the setup statement `delete` ("An operator's delete of the memory of a workspace that is no existing project: an erase of each of its memories, those that a principal keeps for itself among them", the crate's page of `Statement::Delete`). My provider keeps the workspace's pointers in the same store, with the fields that the host handed in, which can hold a title, a label or a reader's name. The three texts do not say what a delete does with them. `docs/portable-contract.md` gives the delete in Deployment (lines 2093 to 2121): "A delete is an erase of every record of the workspace, the records that one principal alone reads among them", and then a list of what it takes and what it leaves (statement records, waiting messages, the write-ahead log, source descriptors, observations, session histories). No line there names a reference. The README's "Deleting one project's memory" (line 1780) says the delete "does the same for the list of files that your messages named", the product's own pointers, and nothing of a host's. The section on references gives one way out of the store for a pointer, the host's own `retire`, on a binding of the workspace and the principal.

**What I did.** One case file of my own, `research/outside-h444/probes/p2/pointer-behind-a-delete.json` (branch `eid-outside/eid-1/outside-h444-usability`): a memory with the word `quarry` in workspace `a`; a Bind of version 2 that lists `memory` and `host_references`; a `refer` of `doc-1` at revision 7 with the fields `["quarry", "the title of a record of the host"]`; a Find of `quarry` over both sources, which expects the memory and the pointer; a close; `{"delete": {"workspace": "a"}}`; a new Bind; a Find of `quarry` over both, which expects one result, the pointer and not the memory; a Find of `title`, which expects the pointer. Run through the crate's public interface (`run_dir`) on my provider and on the crate's scripted provider in the mode its page names (`ScriptedProvider::optional_operations().with_write()`):

```
$ ./probe.sh p2
p2  second    pass
p2  scripted  pass
```

So on both providers the delete takes the memory and leaves the pointer: it is found by a word of its fields, with its key and revision, on a binding made behind the delete. In the scripted provider that is `Statement::Delete` at `crates/portable-conformance/src/scripted.rs` line 920, which marks the workspace's rows and does not touch `store.references`.

The other reading passes every published case as well: my provider under `SECOND_MUT=deleterefs`, which drops the workspace's pointers at a delete, answers the 83 files of `fixtures-version-2` as the first does (62 pass, 6 fail, 15 not served, the same six files, 0 of 10 reference files failed, two runs; `variants-final-a.tsv`). `deleted-beside-a-workspace.json` binds version 1 and holds no pointer. So the documents state neither reading and the cases hold neither.

**Why it matters for O3.2.** The statement's first half is about what stays in the store. After #2434 a real build will hold, for each pointer, the key and the fields "as the host handed them in" (line 1629). Where a team is dissolved and an operator deletes its workspace, the host that handed the pointers in may be gone with it, and with it the only caller that can `retire` them: a `retire` needs a binding in the principal's name, one for each principal. By the two providers that exist, the identifiers and the metadata of the host's records then stand for as long as the store stands, behind a command whose README section says it "erases every memory of one workspace", and `workspace show`, which "tells the holder of the daemon's key how many live memories a workspace holds" (line 2122), has no count of them. Outside seat h423 reported that retired keys stay (`OUTSIDE-use-retired-keys-stay-and-a-key-may-hold-anything.md`); this is the standing pointers, fields included, behind the operator's own act.

**What I would change.** Decide it in the text, ahead of the real build: either a delete of a workspace's memory takes the pointers handed in for that workspace, under every principal, with their orders, or it leaves them, and then Deployment's list of what a delete leaves names them, the README's section says so, and the operator is given an act for them. One case file holds whichever is chosen (mine is the second reading as it stands; with the last two Finds expecting `"references": []` it is the first).

**The limits.** Two providers, neither a real build; one run each of the probe, and it is deterministic on both. I did not run an erase of one memory against a pointer, since an erase names a memory's pair and a pointer is none. An archive (`eidnara-host workspace archive`) is not a statement of the suite; what the sentences give for a pointer of an archived workspace is in my finding on memory turned off.
