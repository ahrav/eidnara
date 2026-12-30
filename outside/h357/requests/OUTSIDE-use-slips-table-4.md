OUTSIDE use: the slips table, part 4 of 4 (the seeding statement that creates, a link, a loop, and the counts)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73, release build by the README's Install steps, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`; run between 17:58 and 18:07 UTC on 30 December. 97 records in four parts, in the order run; the whole of each record (both streams unshortened and `workspace show` of every workspace of every root before and behind the line) stands in `~/research/outside/slips.log` and under `outside/h357/out/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`; the rig that made it under `outside/h357/rig/`.

The key to a record and the recurring lines stand in part 1 (`OUTSIDE-use-slips-table-1.md`).

```
H01-put-id-alpha-dir-beta (a) means: a first memory for alpha; the directory of the neighbour in the statement
  $ host gateway --seed '{"workspace":"alpha","directory":"'$P'/beta","existing_project":true,"write":{"put":{"name":"h01","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_2d386841d0740db8b4187867aa22da0b","revision":1} | err: - | moved: a:P/beta=7o->8o
H02-put-typo (a) means: a memory for the workspace alpha; two letters swapped in the id
  $ host gateway --seed '{"workspace":"alhpa","existing_project":false,"write":{"put":{"name":"h02","memory":{...}}}}'
  exit 1 | out: - | err: eidnara-host gateway: seeding rejected (invalid: admission_policy); nothing was written | moved: nothing
H02b-show-typo (a) means: what the slip made
  $ host workspace show --workspace alhpa
  exit 0 | out: {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T18:00:17Z"} | err: [READ] | moved: nothing
H03-put-no-existing-project (a) means: a memory for the project at $P/alpha; existing_project left out
  $ host gateway --seed '{"workspace":"alpha","directory":"'$P'/alpha","write":{"put":{"name":"h03","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_e46f97c58f2902dee5478f53e87d52eb","revision":1} | err: - | moved: a:alpha=6o->7o
H04-put-existing-false (a) means: a memory for the project at $P/alpha; existing_project false
  $ host gateway --seed '{"workspace":"alpha","directory":"'$P'/alpha","existing_project":false,"write":{"put":{"name":"h04","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_fab8d33b1c18990275b83b94353080cf","revision":1} | err: - | moved: a:alpha=7o->8o
H04b-where (a) means: where the two statements before went: the id alone, and the id beside the directory
  $ host workspace show --workspace alpha; host workspace show --workspace alpha --directory $P/alpha
  exit 0 | out: {"memories":8,"kept_for_one_person":0,"state":"open"} | {"memories":6,"kept_for_one_person":0,"state":"open","root":"$S/p/alpha"} | err: [READ] | [READ] | moved: nothing
H05-put-existing-no-dir (a) means: a memory for the project at $P/alpha; the directory left out
  $ host gateway --seed '{"workspace":"alpha","existing_project":true,"write":{"put":{"name":"h05","memory":{...}}}}'
  exit 1 | out: - | err: eidnara-host gateway: seeding refused with malformed_request; nothing was written | moved: nothing
H06-put-below-root (a) means: a memory for a folder below the root of the project at $P/alpha
  $ host gateway --seed '{"workspace":"alpha","directory":"'$P'/alpha/sub","existing_project":true,"write":{"put":{"name":"h06","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_4b2e966b844c52cfce35ad2510e27934","revision":1} | err: - | moved: a:P/alpha=6o->7o
H07-put-other-root (b) means: a memory for the workspace alpha of root a; the shell of root b
  $ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"h07","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_0934d1c9c375db473c7dec6730ddad47","revision":1} | err: - | moved: b:alpha=9o->10o
H08-put-id-alone (a) means: a memory for the workspace alpha; neither directory nor existing_project
  $ host gateway --seed '{"workspace":"alpha","write":{"put":{"name":"h08","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_afe2b8ee4e76ef51dff374b9ecabfec3","revision":1} | err: - | moved: a:alpha=8o->9o
H09-put-beta-dir-alpha-false (a) means: a memory for beta; alpha's directory left in the statement, existing_project false
  $ host gateway --seed '{"workspace":"beta","directory":"'$P'/alpha","existing_project":false,"write":{"put":{"name":"h09","memory":{...}}}}'
  exit 0 | out: {"object_id":"mem_48be65544a7d84cd7b15bc42d548c1df","revision":1} | err: - | moved: a:beta=5o->6o
H09b-where (a) means: where it went
  $ host workspace show --workspace beta; host workspace show --workspace beta --directory $P/alpha
  exit 0 | out: {"memories":6,"kept_for_one_person":0,"state":"open"} | {"memories":7,"kept_for_one_person":0,"state":"open","root":"$S/p/alpha"} | err: [READ] | [READ] | moved: nothing
K01-link-to-neighbour-show (a) means: read the project alpha by the link alpha-current, which points at the neighbour's folder
  $ host workspace show --workspace alpha --directory $P/alpha-current
  exit 0 | out: {"memories":8,"kept_for_one_person":0,"state":"open","root":"$S/p/beta"} | err: [READ] | moved: nothing
K02-link-to-neighbour-delete (a) means: delete the memory of the project alpha by the link alpha-current, which points at the neighbour's folder
  $ host workspace delete-memory --workspace alpha --directory $P/alpha-current --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: a:P/beta=8o->0o
K03-delete-until-done-right (a) means: delete the memory of the workspace alpha-2 and run the line again until it says done, as the README says (typed right)
  $ n=0; until host workspace delete-memory --workspace alpha-2 --operator op-1 2>/dev/null; do n=$((n+1)); sleep 3; done; echo "runs that answered pending before done: $n"
  exit 0 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | {"joined":[],"state":"done"} | runs that answered pending before done: 1 | err: - | moved: a:alpha-2=3o->0o
K04-delete-until-done-typo (a) means: the same loop; two letters swapped in the id
  $ n=0; until host workspace delete-memory --workspace alhpa-2 --operator op-1 2>/dev/null; do n=$((n+1)); sleep 3; done; echo "runs that answered pending before done: $n"
  exit 0 | out: {"joined":[],"state":"done"} | runs that answered pending before done: 0 | err: - | moved: nothing
K05-and-then (a) means: a script that goes on only behind a delete that succeeded: right id, then mistyped id
  $ host workspace delete-memory --workspace Alpha --operator op-1 >/dev/null 2>&1 && echo "right id: the script goes on" || echo "right id: the script stops (exit $?)"; host workspace delete-memory --workspace Alhpa --operator op-1 >/dev/null 2>&1 && echo "mistyped id: the script goes on" || echo "mistyped id: the script stops (exit $?)"
  exit 0 | out: right id: the script stops (exit 1) | mistyped id: the script goes on | err: - | moved: a:Alpha=2o->0o
K06-restore-other-root (b) means: end the archive of the project at $P/beta of root a (it is open); the shell of root b, which holds nothing of that folder
  $ host workspace restore --workspace beta --directory $P/beta --operator op-1
  exit 0 | out: {"state":"open"} | err: [RESTORED] | moved: nothing
```

### The counts over the 97 records

Of the 97 records, 11 are an act typed right (00 to 07, I01, I08, K03), 12 are reads beside an act (A02b, A14, B01b, D01b, F01b, G01, G07, G09, H02b, H04b, H09b, K01), and 74 are an act typed with one slip. Of the 74:

| What the line did | Count | Records |
|---|---|---|
| changed a workspace that the line's id does not name (the id beside a directory, a link) | 5 | C01, C02, K02, I10, H01 |
| changed the workspace of the same name under another data root | 5 | G02, G03, G10, G11, H07 |
| changed the workspace that the id names, which is another one than the operator meant | 6 | A01, B01, B02, E05, H03, H04 |
| read as done and changed nothing | 17 | A02, A03, A04, C03, D02, D02b, D10, D12, E03, E04, E04b, F01, F02, F03 (second run), K04, K05 (second line), K06 |
| refused with exit status 2 and the whole usage, nothing written | 15 | A05 to A13, D04, D05, E01, E02, E06, E07 |
| refused with exit status 1 and one line, nothing written | 18 | D01, D07, D09, D11, D13, E08, G04, G05, G06, G08, H02, H05, I02 to I07 |
| a variant of the right line that reached what was meant | 8 | D03, D06, D08, F04, H06, H08, H09, I09 |

For the bet: in 10 records a workspace other than the one named on the line (by its id, or by the root that the operator meant) was changed, with exit status 0 in 5 (C01, H01, G02, G10, H07) and with the delete's and the erase's `pending` and exit status 1 in 5 (C02, K02, I10, G03, G11); in 0 of the 10 does either stream name the workspace, the folder, the root or a count. In 17 records nothing was changed and the line read as done. In 33 the slip was refused and nothing was written; all 6 slips of an erase that reached for another workspace's memory are among them.

For the statement O2.6, a case a line: not met in the 10 records of the first two rows and the 6 of the third (another workspace's memory archived, deleted, erased or written to by one line that reads as the right one), and in H02 (a workspace's creation refused behind an archive that a slip left on its id); met in the 33 refusals and in every act typed right, whose neighbours' counts and states stood in every read (11 of 11).

Sentences of the documents against the rows. None of the README's or the contract's sentences is contradicted outright by a row: each slip's behaviour is stated somewhere in them ("the directory alone then says whose memory is meant", "the id is not read", "An id under which nothing is stored is archived as well", "prints `done` as a rule", "`directory` without `existing_project` ... identifies nothing", "a launch that names none runs under `$HOME/.local/share`"). Two sentences hold only with a second one beside them: the README's "To take one workspace's memory out of use and keep it, archive it: `eidnara-host workspace archive --workspace <id> --operator <id>`" (for a harness's project it takes another memory or none: B01, and seat h342's finding), and the contract's "The memory of an unmapped workspace is created by the first write under its id" (H02: refused behind an archive of an id never written). Three lines of the program say what the run did not do: [RESTORED] in C03, F01, F03 and K06 ("open again", "as before the archive", where no archive stood), [ARCHIVED] in A02, A03, D02, D10, D12, E03 and E04 ("its memory is kept and its people are served as with memory off", where nothing is stored), and the usage's "prints a line only where the delete has begun" beside A04, D02b, E04b, K04 and K05, where a line was printed and nothing was there to delete.

### The second pass

Each of the 97 lines was typed a second time between 19:00 and 19:02 UTC on fresh data roots of a second build of the same commit (`eidnara-host --version` printed the same `sha256: 54e2ea1f...` for both builds), in the same order, by `outside/h357/rig/second.sh`; the records stand in `~/research/outside/slips-2.log` and `outside/h357/out/slips-2.log`. 96 of 97 records are equal to the first pass's in the exit status, both streams but for the times, and what moved. The one that differs is K03, the loop until `done` typed right: 1 run answered `pending` before `done` in the first pass and 2 in the second, 3 s apart. The 18 lines of the replay with the prototype's command moved the same workspaces a third time.
