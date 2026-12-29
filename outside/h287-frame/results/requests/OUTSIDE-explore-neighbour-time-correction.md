OUTSIDE explore: correction to OUTSIDE-explore-neighbour-time: the 3.9 s wait behind A's delete is the start from a cold store file, not every start

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This corrects one figure of the finding `OUTSIDE-explore-neighbour-time`.

The request `OUTSIDE-explore-neighbour-time` as I filed it at 21:46 UTC said that behind A's delete B's Finds are `unavailable` for 3.9 s "at each later start". That was wrong, and the file is rewritten since 21:57 UTC. My probe started a fresh copy of the root each time, and a fresh copy's store file is not in the page cache. The run that shows it (tip 205b64e83, the root behind the delete of A's 9,986 records, 358 MB):

```
== o4-04-delete, a fresh copy (its file not in the page cache):
start 0.75 s, first complete Find 3.88 s behind it, 13 not complete before
   start 2 of the same root, in place:   start 0.34 s, first complete Find 0.35 s behind it, 1 not complete before
   start 3 of the same root, in place:   start 0.34 s, first complete Find 0.35 s behind it, 1 not complete before
== o4-03-bulkbig (A's records alive, 270 MB), a fresh copy:
start 0.70 s, first complete Find 0.35 s behind it, 1 not complete before
   start 2 and 3 in place: 0.36 s and 0.36 s
```

What stands: the open checks every page of the one store (`PRAGMA quick_check(1)`, `crates/kernel/src/open.rs:1641`), 0.06 s for B alone and 0.35 s at 270 to 358 MB with the file cached; from a cold file the same check takes 0.35 s while A's records are alive and 3.88 s behind A's delete, which leaves the trees out of order (single-page reads: 64,254 `pread64` calls in two seconds). A cold file is what a first start behind a boot, a restored copy or a moved root meets. The Find and search times of that request are not touched by this: they are equal in all three passes of an asking (4.44, 4.38, 4.44 ms for the version 2 Find beside A's records).
