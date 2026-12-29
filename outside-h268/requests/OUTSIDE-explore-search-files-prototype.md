OUTSIDE explore: a prototype for the missing search files: one predicate of 18 lines brings 3 of the 11 dead roots back by the rebuild the daemon already has, and shows where the other 8 stop

## What I need

Nothing. This is an outside seat's prototype with its measured comparison, for the idea in `OUTSIDE-explore-one-missing-search-file.md`.

## What I have

Seat h268 (explore, system), host x86_64, 29 December 2026. The prototype is one commit on `eid-outside/eid-1/outside-h268-system` over the tip `bdfe76a8f` ("Prototype: a Current search family whose files are gone earns a rebuild"), `crates/daemon/src/search_lifecycle_owner.rs`, +18 -1. It opens no pull request and is not for landing as it stands.

**The change.** `rebuild_cause` gives a Current family's refusal a rebuild where `damages_family` says the family's database is damaged. The prototype adds a second predicate beside it, `family_files_gone`, true for the four errors that a missing file arrives as: `BuildError::Io` of kind NotFound, `BuildError::Invalid` with "selected database missing", "bootstrap certificate missing", "bootstrap corrupt" or "completed selection missing", and `BuildError::Generation(NativePayloadInvalid)`. Such a refusal then reports `SliceOutcome::Rebuild(Cause::Corruption)` in place of `Blocked`, and the slice loop records and runs the rebuild as it does for a damaged database. `damages_family` and its test are untouched.

**The comparison.** The same labs as the finding's table, each one run: a copy of the week's root started, stopped, ONE thing removed where the root lies, started again; the status 10 s later and at the lab's end about 3 minutes later. Tip: labs `is01` to `is19`. Prototype (the same lab code and the same `eidnara-host` commands, with the fixture host built from the prototype commit in a target directory of its own): labs `xs01` to `xs19` (first form, without "completed selection missing") and `ys01`, `ys02`, `ys03`, `ys11`, `ys12`, `ys13`, `ys14` (the form on the branch).

| what was removed | tip | prototype | the prototype's own line |
|---|---|---|---|
| nothing (control, `ip` / `xip`) | current, `CatchUpHoldLost`, 314 ms | current, `CatchUpHoldLost`, 342 ms | |
| the family's `search.sqlite` | dead: `selected database missing` | **current**: `rebuild completed: attempt=rebuild-search-projection-8 ... cause=Corruption target=460 elapsed_ms=341` (`xs01`), 400 ms (`ys01`) | |
| the selection file `search-profile.json` | dead: `completed selection missing` | **current**: `cause=Corruption ... elapsed_ms=412` (`ys11`) | |
| the seed directory `generations/` | dead: `generation directory is missing or insecure` | **current**: 336 ms (`xs12`), 406 ms (`ys12`) | |
| the seed's `search.sqlite` cut to 0 bytes | dead: `file size diverges from the manifest` | worse: a rebuild is recorded and its family admitted, then `did not advance: native payload invalid: file size diverges from the manifest`; at the lab's end `admitted`, `"blocked":"did not advance: every episode of the allowance is consumed"`, checkpoint 460 against tip 573 (`xs13`) | the new family cannot finish while the old seed stands damaged |
| the seed's `manifest.json` | dead: `generation manifest is missing` | the same as the row above (`xs14`) | |
| `search-families/` | dead: `No such file or directory` | dead: `rebuild required: Corruption`, then `did not advance: No such file or directory (os error 2); reconcile: No such file or directory (os error 2)` (`xs02`, `ys02`) | the rebuild's own selection step reads the predecessor's directory |
| the family's `bootstrap.json` | dead, the same line | dead, the same two lines (`xs03`, `ys03`) | the selection step reads the predecessor's certificate |
| `search-lifecycle/` | dead: `source hold names a consumer that is not registered` | unchanged (`xs09`): not a Current record, so `rebuild_cause` is never asked | |
| `intent.json` unreadable | dead: `malformed record` | unchanged (`xs10`) | |
| families and lifecycle record | dead | unchanged (`xs15`) | |
| all four | dead | unchanged (`xs16`) | |
| the seven kinds of damage inside the family's database | current | current (`xs04` to `xs08`, `xs18`, `xs19`) | |

So 3 of the 11 come back with no operator, in 0.34 to 0.41 s, through code that exists; 2 change into a state that is worse than the tip's, because the tip's block is at least plain (`refused`, `no_family`) and the prototype's reads `admitted` on a family 113 commits behind; 6 are untouched. The surfaces of the three mended roots read as the control's: the block, the list, and every Find and Read equal line for line, the search answered from the fused ranking in 20 or 21 of its 21 answers, as in the controls, with 4 to 6 of 21 answers differing from the control, inside the spread of two equal starts (`bun tools/cmp.ts xip xs01`, `bun tools/needles.ts xip xs01 ys11 xs12 ys12`).

**What the eight tell about the shape.** The rebuild is one transaction over five things that each name the others: the lifecycle record names the selected generation, the selection file names the seed, the seed's manifest names its files, the family's certificate names the record's attempt and the seed, and the Kernel's source hold names the record's consumer. A start throws the family away and still has to read every one of the old names to do so: `select_candidate` compares the old selection with the intent (`selection.rs:486`), the retirement reads the predecessor's certificate (`selection/retirement.rs:58`, `:371`), the pin validates the predecessor's seed (`selection.rs:758`), and a registration with no record meets the hold of a consumer it does not know. A simpler shape that the built system suggests: the Kernel is the one authority, so the record needs to name only the Kernel's consumer, and everything under `search-families`, `search-lifecycle/replacement` and `eidnara/lifecycle/generations` is a cache that a start may find in any state and replace. In that shape the eight are one case, "no usable predecessor", and the retirement of a predecessor is "retire what the Kernel says this consumer was shown", which the Kernel can answer without the predecessor's files.

**Limits.** One run a cell, the fixture host, a root of 402 search rows. The prototype has no test of its own and I ran none of the daemon's test suite against it (`cargo test -p daemon` was not run; the change compiles in the release profile, 1 m 48 s). The worse state of the two seed rows is the reason it must not land as it is. Not tried: a cause of its own in place of `Corruption`; the same change for an Intent record.
