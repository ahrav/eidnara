OUTSIDE explore: second addendum to the missing search file: a root with every search file removed comes back only if it was never restarted; after one restart the same removal leaves the search dead

## What I need

Nothing. This is an outside seat's addendum to `OUTSIDE-explore-one-missing-search-file.md` and its first addendum. It settles the one cell in which my runs and seat h232's disagreed, and it narrows what the README's list of directories to delete gives a person who deletes only the search files.

## What I have

Seat h268 (explore, system), host x86_64, tip `bdfe76a8f`, 29 December 2026, 16:53 to 16:57 UTC. The product's own daemon (`eidnara-host start` of the built payload, a data root, a configuration directory and a home of its own; `lab/run-real.sh`, `lab/run-real2.sh`), no session and no model.

Seat h232 reported that a root with `search-families`, `search-lifecycle`, the seed and the selection file all removed builds its projection again at the next start ("the Kernel rebuilds all of it in 180 ms"). My week's root did not, on either daemon (`is16`, `s16`, `hs16`). The difference is the root's history, and three roots show it:

| root | what stood behind it when the four were removed | the daemon's lines at the next start | `search status` |
|---|---|---|---|
| `fs16` | a fresh root: one day of two sessions on the fixture host, never restarted, no erase, no operator's rebuild. Its record: `"cause":"Registration"`, consumer `search-projection` | `search lifecycle rebuild completed: attempt=registration-a98020784fd1953031554e71dac04e7d consumer=search-projection cause=Registration target=79 elapsed_ms=140` | admitted, checkpoint 79 = tip 79 |
| `fhs16` | the same fresh root started once more and stopped (that start's own rebuild: `attempt=rebuild-search-projection-1 consumer=search-projection-1 cause=CatchUpHoldLost`) | `did not advance: source hold names a consumer that is not registered`, and 60 s later `did not advance: every episode of the allowance is consumed` | refused `no_family` |
| `js16` | the week's root (six operator rebuilds behind its five erases; consumer `search-projection-6`) | `did not advance: source hold names a consumer that is not registered` | refused `no_family` |

`evidence/real-daemon/real2-fs16.txt`, `real-fhs16.txt`, `real2-js16.txt`; the fresh root's control `real2-fctl.txt` reads `CatchUpHoldLost`, admitted.

So h232's result and mine are both right, and the rule between them is: a registration after the loss takes the consumer name `search-projection`; it finishes where the Kernel's source hold still names that consumer, which is only a root whose projection was never replaced; every start that finds the Kernel's tip moved replaces it (`search-projection-1`, `-2`, ...), and from then on the Kernel's hold names a consumer that a new registration does not know. In my runs that is every root that was started twice.

**What it means for a person.** The README lists `~/.local/share/search-families` and `~/.local/share/search-lifecycle` as "the search files built from that memory", in the list of what to delete to remove all that Eidnara stored. A person who deletes only those two to have the search built anew (they are called built from the memory, and the document calls the projection "a rebuildable derived family") gets the dead state of row A10 of the table, on a fresh root and on an old one (seat h232's finding; here `fs15`: `did not advance: replacement contract mismatch: old selection differs from intent; reconcile: No such file or directory (os error 2)`). A person who also deletes the seed and the selection file inside `eidnara` gets the search back only on a root that was never restarted. For the other roots the one road that worked in my runs was `eidnara-host search disable` (which answers `refused`, exit 1, and leaves the record disabled) followed by `eidnara-host search recover --authorization <ref>` (`ops16`).

**Limits.** One run a root. I did not read the code path that takes the hold for a registration; the line above is from the three runs and the daemon's own words.
