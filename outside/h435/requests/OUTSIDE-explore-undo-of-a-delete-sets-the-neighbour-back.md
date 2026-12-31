OUTSIDE explore: the one way back from a workspace's delete sets its neighbour back as well: with the older copy of the store put back, as the README says, the deleted workspace has its 300 memories again and the neighbour has 201 of its 211, and a Find of the ten that it lost answers `complete` with nothing; with a data root each the neighbour keeps 211

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h435 (explore, fields), host x86_64, default branch at `9946d526c0`, release build (payload-manifest digest `b911c35f...`). For O2.6: a case in which one workspace's memory cannot be brought back without touching another workspace.

**The sentence.** README, "Deleting one project's memory": "No command brings it back; an older copy of the store does, if you put it back." (The same sentence stands under "Deleting what is stored of one Pi session" and "Erasing one memory".) The store is one for every workspace of the data root, so the copy is of all of them. The other road that the section names ("send each memory's text in a seeding `put` under a new `name`") is the seeding mode, which the README calls "test support and is to be removed", and seat h342 found that what it puts back stands in no session's block. `workspace export` writes a file that no command of this build reads ("the command that reads one into another data root is not in it yet").

**The run** (`outside/h435/rig/undo.sh shared u1`, and once more as `u2` with the same lines; records in `outside/h435/runs/undo-shared-u1/` and `undo-shared-u2/`). One data root, one daemon. B (`ws-b`) holds 201 memories, A (`ws-a`) 300, written through `eidnara-host gateway --seed`.

```
$ eidnara-host workspace show --workspace ws-a      -> {"memories":300,"kept_for_one_person":0,"state":"open"}
$ eidnara-host workspace show --workspace ws-b      -> {"memories":201,"kept_for_one_person":1,"state":"open"}
$ eidnara-host stop; cp -a <root> <root>.bak; eidnara-host start ...          # the operator's older copy, taken stopped
  (B stores ten more memories)
$ eidnara-host workspace show --workspace ws-b      -> {"memories":211,"kept_for_one_person":1,"state":"open"}
  B's Find for two of the ten                        -> complete, complete; 2 results
$ eidnara-host workspace delete-memory --workspace ws-a --operator op1        -> {"joined":[],"state":"done"}
$ eidnara-host workspace show --workspace ws-a      -> {"memories":0,"kept_for_one_person":0,"state":"open"}
$ eidnara-host stop; mv <root> <root>.gone; mv <root>.bak <root>; eidnara-host start ...     # the copy put back
$ eidnara-host workspace show --workspace ws-a      -> {"memories":300,"kept_for_one_person":0,"state":"open"}
$ eidnara-host workspace show --workspace ws-b      -> {"memories":201,"kept_for_one_person":1,"state":"open"}
  B's Find for the same two                          -> complete, complete; 0 results
```

A is whole again, and B has lost the ten memories that it stored between the copy and the delete. Nothing tells B's people: the Find answers `complete` with no result, as for a word that was never stored; `eidnara-host start` answers `"ok":true,"state":"running","reason":"started"`; and the daemon's log of that start holds three lines (the configuration file, the reviewer's gate, the search lifecycle), none of a store that went back (`runs/undo-shared-u2/eidnara-log-of-the-root-put-back.txt`).

**The same steps with a data root each** (`rig/undo.sh each u1` and `u2`; `runs/undo-each-u1/`, `undo-each-u2/`): A in a root and a daemon of its own, B in another; the older copy is a copy of A's root alone.

```
$ (A's root) workspace show --workspace ws-a        -> {"memories":300,...}   behind the copy put back
$ (B's root) workspace show --workspace ws-b        -> {"memories":211,"kept_for_one_person":1,"state":"open"}
  B's Find for two of its ten newer memories         -> complete, complete; 2 results
```

**Where it stands.** In the layout, not in a line of code: the Kernel store `eidnara/context/kernel/kernel.sqlite` and the Memory Store `eidnara/context/store.db` hold every workspace of the root, so a copy of the store is a copy of every workspace at one moment.

**What I would change.** In the README's sentence, say what else comes back: "The copy is of every workspace of the data root: put back, it takes each of the others back to the time of the copy as well, and what they stored since is gone." That sentence is in the first commit of my branch (`90c16bf35c`, `README.md`), with a paragraph on a workspace in a data root of its own. For a way back that touches no neighbour there are two roads: the import that ticket #2304 has in work, for what an export carries (it leaves out what a read hides, what is marked stale or disputed, the reviewed and the merged, and whatever was typed and is no memory); or a store of its own for the workspace, where the older copy is the workspace's alone (`OUTSIDE-explore-store-per-workspace`).

**Limits.** Two runs of each layout, 300 and 201 memories, seeded; the copy was taken with the daemon stopped, the one way the README allows. I did not run a copy that holds a workspace which was created after it was taken, nor a copy put back under a running daemon (seats h155 and h316 walked copies for one person's own memory).
