OUTSIDE explore: the restore beside an admitted search, third part: the control (`eidnara`, `search-families` and `search-lifecycle` put back together) comes back, and the one small file that decides it

## What I need

Nothing. This is an outside seat's finding for the lead. It closes `OUTSIDE-explore-restore-leaves-search-dead` and `OUTSIDE-explore-restore-context-variant` with their control; read the three together.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`. Drivers `outside-h260/drivers/roads2/restore-whole.ts` and `restore-all.ts` (the first part's driver with more directories in the copy); logs `outside-h260/evidence/logs/restore-whole.log`, `restore-all.log`; roots `/data/tsw/tmp/h260.FVfAD5/x/rsw-*`, `rsa-*`.

**Four units of a copy, the same run each** (search admitted; 120 memories, caught up, stop, copy; start, 120 more with 20 retirements and 10 corrections, caught up, stop; the copy put back with the daemon stopped; start):

| What was copied and put back | Search behind the start | The checker before the start |
| --- | --- | --- |
| `eidnara` (README.md:232-233) | refused `no_family`, "replacement contract mismatch: completed selection missing"; no `search` command helps | S01, S13 |
| `eidnara/context` (README.md:825, the pinned build's way back) | refused `no_family`; the daemon says `Corruption`, its rebuild spends its episodes | S04, S05, S06, S07, S13 |
| `eidnara` and `search-families` | refused `no_family`, "completed selection missing", at 5 s, 30 s and behind 60 new memories | S13 alone |
| `eidnara`, `search-families` and `search-lifecycle` | **admitted** at 5 s (`checkpoint 124, tip 127`), caught up at 30 s (`checkpoint 128, tip 128, rebuilds completed 1`), and at `189 / 189` behind 60 new memories | clean |

So the unit of a copy for a root with an admitted search is three directories, and the third is the one the first two parts did not look at: `$XDG_DATA_HOME/search-lifecycle/`, which holds `intent.json`, about 600 bytes, the search lifecycle's own record of the replacement in work (its attempt, its consumer, the family it selected and the seed it staged). Put back without it, the kernel that returns has never heard of the attempt and the consumer that the record names, and the daemon stops at that contradiction.

**The rule that reads it** (added to the checker as S13): the lifecycle's intent record names this kernel store, an attempt whose receipt the kernel holds, and a consumer that the kernel knows. On the third row it is the only rule of 56 that speaks:

```
BAD  S13 search: the lifecycle's intent record names this kernel store, an attempt whose receipt the kernel holds, and a consumer that the kernel knows: checked 1, breaks 2
       e.g. the kernel holds no receipt of the attempt rebuild-search-projection-1
       e.g. the kernel knows no consumer search-projection-1
```

It reads 0 on the fourth row and on the roots before the copies came back. In the kill runs it spoke in 2 of 445 roots before the next start and in 3 behind it: the lifecycle writes its record first and the kernel's commit follows, so a kill or a stop between the two leaves the same sentence true for a while; each of those was gone by the next kill's copy of its lineage, because the lifecycle goes on from its record. Behind a copy put back, the kernel is older than the record and nothing goes on.

**What I would change, now with its control behind it.** The README's two sentences that name a unit of a copy (`eidnara` at lines 232-233, `eidnara/context` at line 825) should name three directories for a root whose search is admitted, or say that `search-families` and `search-lifecycle` are removed when an older `eidnara` comes back; the README already lists the three as what an automatic backup must leave alone (lines 235-237). The daemon's side stays as the first part says: a start that finds the record ahead of its kernel has no way on today, and S13 is one read of a small file and two lookups for `eidnara doctor`.

**Limits.** One run for each row. Not run: the three directories put back with `search-admission` or `.eidnara-coordination` rolled back as well, or onto another path.
