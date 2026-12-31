OUTSIDE use: additions to the findings of the unread name and of the task's line (the tickets in work that stand nearest, and the prototype as it stands)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This request holds what I added to two findings behind their first filing, in a request of its own so that no part of it is lost. Build, instrument, branch and records are those of the two requests.

### To `OUTSIDE-use-opencode-unread-name.md`

**Added 01:02 UTC: the ticket in work that stands nearest.** The open branch `eid/eid-1/2419-one-name-across-routes` (ticket #2419, which I read by its commit subjects and its change to `named-person.ts` behind my runs) adds a second line to OpenCode's status where the session's route and its memory commands go by two names: "The memory commands of this session read ...; restart the OpenCode server so that the session has one name." My cells are another case: both of the session's routes go by no name (the status says `Name: none`, the list says "1 memory" with no "This session reads as"), and it is the user file that names alice. That branch compares two routes; nothing in it or at the tip compares the route with the file. So what these runs add is the comparison with the file as it stands, and the two cases in which the statement is not met for it (`asa` and `nas` with their count).

### To `OUTSIDE-use-task-says-record-gone.md`

**Added 01:02 UTC: the ticket in work that stands nearest.** The open branch `eid/eid-1/2426-candidate-resumed-pair` (ticket #2426) adds four lines to `docs/portable-contract.md` on a host whose task stops and starts again: "Started again, the task binds anew and sends a Read of each pair ahead of using the record, and follows `changed` as above. Behind `missing`, or behind `content` with the label `outdated`, it finds again and takes a result that carries no label." The sentence says "binds anew" and not "binds as it was bound": a host that is written from it and binds its second start without the person's name does what this finding shows, and takes `missing` for a record that stands. What these runs add to that candidate is one clause (the second binding names the store, the project and the principal of the first) and the example's check of the one of the three that it can keep.

**Added 01:19 UTC: the prototype as it stands, which replaces what I wrote of it above.** The first form (commit 905aec62fa) refused every second start under another principal than the first. The walk showed its cost in the `naa` cells of the runs 7, 9 and 10 behind `mark_stale`: a task that was begun with no name and started again as alice, which the tip serves with the correction (a pair saved under no name is the project's, and every name reads it), ended there with the refusal, 9 of 9 cell runs. The second commit (4a6cec56ec, the head of `eid-outside/eid-1/outside-h386-usability`) narrows the check to the harmful direction: a second start is refused only where the first named a principal and the second names another or none. Its line:

    resumed_task: the task was begun under a principal that this start does not name

- `~/research/outside/h386/resumed-task-checks-its-name.patch` is now both commits as one patch against the tip, 129 lines, in two files: the example and `crates/daemon/tests/portable_build/resumed.rs`.
- The tree's test that starts one state file under no name and then under alice stands as the tip has it; I had changed it for the first form and took the change back.
- `cargo +1.98 test -p daemon --test portable_build --locked resumed`: 5 passed. `cargo +1.98 test -p daemon --test portable_gateway --locked resumed`: 2 passed. Clippy on the example and `cargo fmt --check`: clean.
- The two tests that fail on the tip's example are the same two, at the same rows; in their `right:` the phrase is the new one.
- In the walk (run 11, three cells): `aaa` begun as alice and started again with no name ends with the line above; `nna` begun with no name and started again as alice prints the correction, told `changed`, as at the tip; `naa` behind `mark_stale`, begun with no name and started again as alice, prints the correction, told `content`, which is the one road by which the README's cure reaches a host.
- What the check still refuses though the tip serves it: a task begun as alice whose saved pair is a record of the project, started again with no name (`nna`, `p` then `n`: at the tip the correction, told `changed`). The state does not say whose the record is. A check by the record's scope, which version 2 names in `provenance.scope`, would let that start through; I did not build it.
