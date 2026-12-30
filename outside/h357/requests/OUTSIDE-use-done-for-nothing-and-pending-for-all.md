OUTSIDE use: an archive, a restore and a delete read as done where nothing was changed (17 of 17 slips), a delete that took every memory reads `pending` and exit 1 (10 of 10), and one such archive later refuses the creation of that workspace

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73 (release build, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`), installed by the README's steps with search not set up (`eidnara-host search status`: `"admission":{"reason":"no_manifest","state":"refused"}`). Data root `a`: workspaces `alpha` 5 memories, `beta` 4, `alpha-2` 3, `Alpha` 2; projects `$P/alpha` 6, `$P/beta` 7, `$P/plain` 8. Before and behind each line `workspace show` of every workspace was read. Records: `~/research/outside/slips.log` (the record's name stands before each line below) and `outside/h357/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`.

Seat h342 filed two parts of this: an archive says "archived" for an id that holds nothing (one form), and every delete of a workspace that holds memories answers `pending` first. What this finding adds: the count over every slip I could make, the restore, the two answers side by side as a script reads them, the trace that an empty archive leaves, and the erase as the act of the same family that does tell.

**1. Reads as done, changed nothing: 17 of 17.** Each line below printed its act's line of success and exit status 0, and no workspace of any root moved.

| Act | Slip (record) | What the line named |
|---|---|---|
| archive | A02 two letters swapped | `--workspace alhpa` |
| archive | A03 a space pasted behind the id | `--workspace "alpha "` |
| archive | D02 the folder above the project | `--directory $P` |
| archive | D10 an old checkout beside it | `--directory $P/alpha-old` |
| archive | D12 | `--directory /` |
| archive | E03 a variable not set | `--workspace "team-$TEAM"` |
| archive | E04 a variable not set | `--directory "$P/$NAME"` |
| archive | F02 a second operator, 2 s later | `--workspace alpha --operator op-2` (prints the first archive's time; `show` keeps `"operator":"op-1"`) |
| delete | A04 two letters swapped | `--workspace alhpa` |
| delete | D02b the folder above | `--directory $P` |
| delete | E04b a variable not set | `--directory "$P/$NAME"` |
| delete | K04, K05 a mistyped id in a script | `--workspace alhpa-2`, `--workspace Alhpa` |
| restore | C03 the neighbour's directory | `--workspace alpha --directory $P/beta` (never archived) |
| restore | F01 the neighbour's id | `--workspace beta` (never archived; `alpha`, which was meant, stays archived) |
| restore | F03 the line taken twice | the second run |
| restore | K06 the shell of another root | a folder of which that root holds nothing |

The words: `{"state":"archived","at":"..."}` with "the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it"; `{"joined":[],"state":"done"}` with "the delete is applied; ..."; `{"state":"open"}` with "the workspace is open again; the memory that it holds is served as before the archive". In the four restores no archive stood, so "again" and "as before the archive" say what the run did not do; in F01 the operator reads that the workspace is open again while the one they archived is still served as off:

```
F01 $ host workspace restore --workspace beta --operator op-1
    {"state":"open"}
    eidnara-host workspace: the workspace is open again; the memory that it holds is served as before the archive
    exit 0
    $ host workspace show --workspace alpha
    {"memories":5,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T18:01:36Z"}
```

**2. Took everything, reads as not done: 10 of 10.** Every first run of `delete-memory` on a workspace that held memories (records 06, B02, C02, E05, F04, G03, G11, K02, K03, K05) printed `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and exit status 1, with `show` at 0 right behind it; a second run 1 s later was `pending` again (07), one 3 s later was `done` (K03). Side by side, as a script reads the two answers (K05):

```
$ host workspace delete-memory --workspace Alpha --operator op-1 >/dev/null 2>&1 && echo "right id: the script goes on" || echo "right id: the script stops (exit $?)"
right id: the script stops (exit 1)                      moved: a:Alpha 2 -> 0
$ host workspace delete-memory --workspace Alhpa --operator op-1 >/dev/null 2>&1 && echo "mistyped id: the script goes on" || echo "mistyped id: the script stops (exit $?)"
mistyped id: the script goes on                          moved: nothing
```

and the loop that the README's "run the same command again" leads to (K03, K04): typed right it prints `pending`, then `done` (1 run before `done`); with two letters swapped it prints `done` at once (0 runs). On this installation exit 0 at the first run means that nothing was deleted.

**3. An empty archive stands, and later refuses the creation.** The slip A02 (18:00:17) left an archive on the id `alhpa`, under which nothing was ever stored. Four minutes later the first write under that id:

```
H02 $ host gateway --seed '{"workspace":"alhpa","existing_project":false,"write":{"put":{"name":"h02","memory":{...}}}}'
    eidnara-host gateway: seeding rejected (invalid: admission_policy); nothing was written          exit 1
    $ host workspace show --workspace alhpa
    {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T18:00:17Z"}
```

The contract's Deployment section says "The memory of an unmapped workspace is created by the first write under its id"; here the first write is refused because of a line that named a workspace which did not exist, and the refusal's word names no archive (the seeding section reads `admission_policy` as an author's refusal; the archive paragraph names it about 265 lines further down). For O2.6: one workspace's creation is stopped by an act that was meant for another.

**4. The erase tells.** Of the same family, `erase-record` refused 6 of 6 slips that reached for another workspace's memory (I02 the neighbour's id, I03 the neighbour's key, I04 a project's key without `--directory`, I05 the neighbour's directory, I06 the shell of another root, I07 one character of the key changed), each with exit 1 and: "no memory of that workspace has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>. For a memory of a project that a harness works in, add --directory with a directory of that project." The key is a second witness there; the three acts on a whole workspace have none.

**Where it stands.** `order_memory` in `crates/daemon/src/bin/eidnara-host.rs` (line 1095 at efdde66b3) chooses its line by the act alone; `MemoryAct::settled` in `crates/portable-gateway/src/delete.rs` (line 65) takes `(Self::Restore, Some(None))` and `(Self::Archive, Some(Some(..)))` as done whatever stood before; README lines 1358 to 1364 and 1566 to 1591; `docs/portable-contract.md` lines 2041 to 2050.

**What I would change.** The order reads what the workspace holds and its state on the route that it has open, before it commits, and its line carries both: `"memories_before"` and `"was"`. Where nothing is stored, or the state stood already, the line on standard error says so in place of the line of success ("no memory is stored under this id or folder", "the workspace was open already; nothing was changed", "the workspace was archived already; nothing was changed"). The prototype on the seat's branch does that for an archive and a restore, with the exit statuses as they are, and gives a delete the count alone, since the run that follows a `pending` finds zero as a mistyped id does (commit 78e8f260f; `OUTSIDE-use-prototype-the-line-names-what-it-took.md`, records RA02, RA04, RF01, RF02, RK03). Whether an archive of an id under which nothing is stored should be refused, so that it cannot stand in the way of a later creation, is the lead's to weigh: the README states today that such an id "is archived as well".

**Limits.** One host, one build, one run of each line; search not set up, which is why every delete waits (seat h342 measured 5 to 35 s); stores of at most 12 memories; no harness session open and no principal.

**At the head of ticket #2252's branch** (`eid/eid-1/2252-first-call-done`, ce7f9ab1a3002fbf2cb4c66805ec8f69e474767a, built and started under root `a` at 18:56 UTC; `~/research/outside/replay-2252.log` and `outside/h357/out/replay-2252.log`, records Q01 to Q04). Part 2 is in work there: 3 of 3 first runs of a delete on a workspace that held memories (3, 2 and 8 of them) printed `{"joined":[],"state":"done"}` and exit status 0, and the script of K05 "goes on" behind the right id. Part 1 stands there and weighs more: the delete that took 3 memories (Q01) and the delete of a mistyped id that took nothing (Q04) print the same two lines and the same status, byte for byte, so on that branch no answer of a delete tells the two apart. I read that branch's diff of `crates/portable-gateway/src/delete.rs` with git, built its head, and ran these four lines; I read no page of its pull request and reviewed nothing of it. No open branch under `eid/eid-1/` changes `order_memory`, its four lines or the parsing of `workspace` in `crates/daemon/src/bin/eidnara-host.rs` (read with `git diff` against each branch's merge base between 18:50 and 18:54 UTC).

**The second pass.** Every record of this finding was typed a second time on fresh data roots of a second build of the same commit (`~/research/outside/slips-2.log`, `outside/h357/out/slips-2.log`): the same exit status, the same lines but for the times, and the same workspaces moved.
In the second pass the loop of K03 saw 2 runs answer `pending` before `done` where the first saw 1, and the 10 first runs of a delete on a workspace that held memories answered `pending` again, so 20 of 20 over both passes.
