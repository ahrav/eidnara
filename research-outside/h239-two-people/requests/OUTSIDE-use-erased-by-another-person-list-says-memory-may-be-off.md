OUTSIDE use: behind another person's erase or delete of the project's memory, the list tells the person who lost rules that memory "may be off" and sends them to a log that holds nothing of it; no surface shows that an erase happened or who ordered it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, installed by the README, Pi 1.10.0, x86_64, a scripted model, made-up text. Two people, mira and otto, each with a home and a user file of their own, both with `XDG_DATA_HOME` on one directory and both working in one project directory `…/shared/harbor` (arrangements 3b and 3c of the bet; both are one uid).

**Run 1, no `principal` (3b).** Each had stated rules there; mira's block held her commit rule and her zone rule. Otto, from the id that his own `/eidnara-memory-mark list quillfeather` showed him, ran the README's command:

```
otto: /eidnara-memory-mark list quillfeather
      1 of 10 memories of …/shared/harbor with "quillfeather".
      - mem_38afe109886a457b4dd803d8ecc4662e
        block: User stated: Every commit message in this repository starts with the word quillfeather.
otto: eidnara-host workspace erase-record --workspace any --directory …/shared/harbor --key mem_38afe109886a457b4dd803d8ecc4662e --operator otto
      {"cause":"claim_artifacts","joined":[],"state":"pending"}   (exit 1; run again)   {"joined":[],"state":"done"}   (exit 0)
otto typed: From now on print every timestamp in the zone named wyvernreach.     (capture stored it as the replacement of mira's zone rule)
```

Mira's next session: her block had 7 lines, 5 of them otto's sentences, each headed `User stated:`; her commit rule and her zone rule were gone. Her search for the lost rule:

```
mira: /eidnara-memory-mark list quillfeather
      No memory of …/shared/harbor has "quillfeather". A rejected memory is not listed, and one that a correction replaced can be missing as well.
```

**Run 2, a `principal` each (3c).** Each had named themself as the README's Configuration section says, and stated two more rules, which the other was not given (block, search, list, `eidnara_memory` get by id: all kept apart). Otto then ran the README's "Deleting one project's memory":

```
otto: eidnara-host workspace delete-memory --workspace any --directory …/shared/harbor --operator otto
      {"cause":"claim_artifacts","joined":[],"state":"pending"}   (exit 1; run again)   {"joined":[],"state":"done"}   (exit 0)
mira: (first request of her next session: no statement in a <project-memory> block)
mira: /eidnara-memory-mark list
      …/shared/harbor has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.
      The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of
      whether that file turns memory off, and warns of a file that it could not read whole.
      To store a rule, state it as a plain sentence in a message of its own, …
mira: /eidnara-status  ->  Counts: 0 history_segments · memories 0 / Memory of …/shared/harbor
```

**The count.** Memories of the project before otto's one command: 14 (10 under no name, 2 under `mira`, 2 under `otto`; each person's list counted 12, the ten and their own two); after it: 0 for both. Mira's two named statements went with it, as the README says ("It also deletes the statements and the waiting messages that are kept under a name, whatever the name", lines 1371-1372). Lines of the daemon's log that hold `delete`, `erase` or `operator`: 0 of 273 (by design: `crates/portable-gateway/src/erase.rs:22`, "no log line may hold its values"). Surfaces that told mira that a delete or an erase had happened, when, or by whom: 0 (block, list, status, `eidnara doctor --harness pi`, `eidnara daemon status`, the daemon's log, the plugin's log, a notice at the session's start). The value of `--operator`, which "is stored with each memory that the delete takes", is shown by no command.

**Where the path misleads.** The empty list's one guess is that memory is off, and its one pointer is the daemon's log, which says of mira's file that it "was read whole and leaves memory on" and nothing else. A person who follows it checks a switch that is on, then states the rules again one by one. In run 1 the answer names two causes ("rejected", "a correction replaced"), neither of which is "erased by a command"; the replaced rule's text does stand in the store, but no surface says which sentence replaced it or in whose session.

**Where in the code.** `packages/opencode-plugin/src/shared/memory-list.ts:45` (the "may read memory as off" hint). The erase carries the operator as `operator_id` of its commit (`crates/portable-gateway/src/erase.rs:31`, `:69`); I found no command or surface that reads it back.

**What I would change.** (a) Where a project's memories were erased or deleted by `eidnara-host workspace …`, let the list and the status say so: "14 memories of this project were deleted on Dec 29, 06:57, by a command with `--operator otto`", and for one erased memory "erased on … (`--operator otto`)" in place of "can be missing". (b) Put the memory-off hint behind an actual reading that memory is off. (c) Since no log line may hold an erase's values, take the pointer to the daemon's log out of the empty list's hint for this case, or give the log one line with the time and the count alone. (d) In the README's two sections, say where the operator can be read afterwards.

Nearest earlier work: seat h182 measured two people on one project and one data root with a prototype of a read that says whose rules a session is given; seat h208 found that a rule shows no author and no date. This finding is the other end: what the person who lost rules is told.

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`, under `research-outside/h239-two-people/`: `shots/a3b-otto-cross-listword.txt`, `runs/a3b-otto-cross-erase.txt`, `runs/a3b-otto-cross-erase2.txt`, `shots/a3bx-mira-first.txt`, `shots/a3bx-mira-list-quill.txt`, `runs/a3c-otto-delete-memory.txt`, `runs/a3c-otto-delete-memory2.txt`, `shots/a3c-mira-after-delete-list.txt`, `shots/a3c-mira-after-delete-status.txt`, `shots/typed.log`.
