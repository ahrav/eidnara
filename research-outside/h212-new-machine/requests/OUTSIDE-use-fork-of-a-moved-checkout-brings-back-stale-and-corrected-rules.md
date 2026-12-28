OUTSIDE use: the README's cure for a moved checkout (fork the Pi session) brings back a rule marked stale, a rejected rule and the old value of a corrected rule, and leaves the correction behind

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h212 (use, ergonomics), 28 December 2026, build of the default branch at `7622ca9cf` made and installed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, x86_64, a scripted model behind the seat's proxy, made-up text. One run, each cell once, Pi alone.

**What the README says.** Line 101 to 103, "Moved and copied checkouts": "A session that began in another folder can be refused in this one: its messages are then not queued for new memory. Eidnara says so. Fork the session (Pi) or start a new one (OpenCode) to save memory in this folder." Pi itself offers the same act when a session's folder is gone: "Session cwd does not exist: ..." with "Fork into ... (new session ID, original kept)".

**The run, on one machine and one data root** (`shots/typed.log` from 20:37 UTC, labels `nM-*`).

1. In `~/src/ledgerbook`, session A, three typed rules: "Print every ledgerbook timestamp in UTC.", "Keep the ledgerbook test database named gullwing.", "Sort every ledgerbook import block alphabetically."
2. Still in A: `/eidnara-memory-mark list timestamp`, then `/eidnara-memory-mark mark_stale mem_f661...`, confirmed: "Disposition active -> stale, by mark_stale on mem_f661cbba86bf5e8b26e6edd3340b2c1f".
3. Session B, same folder: "Keep the ledgerbook test database named petrel, not gullwing." The status said `memories 3, 1 by search alone`.
4. Session C, same folder, one question. Its request held 2 rule lines: the import rule and the petrel rule. The timestamp rule was out, the gullwing rule was replaced (`runs/140-one-machine-block-before-the-move.txt`).
5. `mv ~/src/ledgerbook ~/src/ledgerbook-moved`, then in the moved folder `pi --session <session A's file>`. Pi asked as above; I chose "Fork into .../src/ledgerbook-moved". One typed question in the fork. One capture request followed; no notice.
6. `/eidnara-status` in the fork: `memories 3`, "Memory of .../src/ledgerbook-moved". A new session there, one question: the request held 3 rule lines (`runs/142-one-machine-block-behind-move-and-fork.txt`):

```
mem_1745f2da0d9fded59719af5a687506a7: User stated: Print every ledgerbook timestamp in UTC.
mem_8ff150aed5494e6e5865f8342cb4a927: User stated: Sort every ledgerbook import block alphabetically.
mem_b87601b1cf7b53f5d9417bfa920be616: User stated: Keep the ledgerbook test database named gullwing.
```

So the moved checkout's agent is given the rule the person had marked stale and the value the person had corrected, each as "User stated:", and is not given the correction. Before the move it was given neither of the two and had the correction.

7. A rejected rule comes back the same way. In `~/src/ledgerbook-moved` I ran `/eidnara-memory-mark explicit_reject mem_8ff1...` on the import rule ("Disposition active -> rejected ... The memory's text stays in the store and is hidden from every read while the memory is rejected."); the next request there held 2 rule lines, without it. Then `mv ~/src/ledgerbook-moved ~/src/ledgerbook-moved2`, `pi --fork <session A's file>` there, one typed question; a new session's request held 3 rule lines, the import rule among them (`runs/144-one-machine-block-behind-second-move-and-fork.txt`). The README says of a rejected rule that "the same words stated again are normally kept out as well"; in the moved folder nothing keeps them out.

**The same across two machines.** With the old machine's store copied to a new machine and the project at another path, the old machine's `harborlight` had one rule marked stale and one corrected in a later session (its request then held 31 rule lines, without both, with the correction). The project's first session file, carried over and forked in the new clone with one typed question, gave `memories 30` there, with "Print every harborlight timestamp in UTC." and "Keep the harborlight test database named gullwing." in the next request and no petrel rule (`runs/133-new-block-harborlight-behind-the-fork.txt`).

**Counts.** Rules the person had taken out of service that the fork brought back as live: 3 of 3 on one machine (one marked stale, one corrected, one rejected), 2 of 2 across two. Corrections made in another session that the fork brought: 0 of 1 and 0 of 1. Words on the screen about what the fork read for memory: 0.

**Why.** The fork is a new session of the new folder, and with its first turn Pi's adapter offers the branch's earlier entries of the last 48 hours for memory (`packages/pi-plugin/src/index.ts`, the comment near line 1795: "The offer first holds what the daemon may not have taken of the last 48 hours ... or from the branch's start where this process holds none"). The new folder is another project to the store, so nothing there knows what the old folder's store did with those sentences since: a mark, a rejection and a correction made in another session are rows of the old project. `docs/DECISIONS.md` D40 keeps a fork's copies out of capture for OpenCode ("A fork of the user's own session does not offer the copies either"); no decision speaks of Pi's fork into another folder.

**Limits.** A scripted model, which states each scripted sentence it is shown and does not state again what the block already holds. The sessions were minutes old; the bound of 48 hours is read from the code and the README, not run.

**What I would change.** One of these, in the order of their size. (a) Say it where the cure is named: README line 103 and the warning ("To save memory here, fork this session") could add that a fork has what was typed in the session read for this folder's memory again, also a rule that was marked stale or corrected since. (b) Let the first turn of a fork into another folder say once how many earlier messages were offered for memory there. (c) Offer from such a fork only what is typed in it, as D40 does for OpenCode's fork, and name the other session's rules as the old folder's; that changes what a fork gives a moved checkout (today: every rule typed in that session within 48 hours, 30 of 30 in my runs), so it wants the owner's word.

Files: `~/research/outside/shots/nM-a1.txt` to `nM-a3.txt`, `nM-stale-yes.txt`, `nM-b1.txt`, `nM-b-status.txt`, `nM-f-ask.txt`, `nM-f-q.txt`, `nM-f-status.txt`, `runs/140-one-machine-block-before-the-move.txt`, `runs/141-one-machine-move.txt`, `runs/142-one-machine-block-behind-move-and-fork.txt`, `runs/143-one-machine-move-again.txt`, `runs/144-one-machine-block-behind-second-move-and-fork.txt`, `shots/nM2-reject-yes.txt`, `runs/133-new-block-harborlight-behind-the-fork.txt`, `shots/oR-harb-stale-yes.txt`, `shots/nR-fR-list-*.txt`, `shots/typed.log`.
