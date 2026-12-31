OUTSIDE use: "memories stored" leaves out a memory that the agent archived, whose text stays stored: a project reads 0 over stored text

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. Real Pi 1.10.0 in RPC mode with the suite's mock provider in the model's place, the fixture daemon on a data root of the seat's own; `eidnara projects` is `packages/cli/dist/index.js` run from a shell of its own with that data home.

**What I saw.** The agent's `archive` (an explicit correction of the memory tool) lowers the operator's count by one, and the person's `explicit_reject`, `quarantine` and `contradict` leave it. All four hide the memory from every list and search, and all four leave its text in the store. The line of `eidnara projects` is named "memories stored", the README says "The count is of the memories stored, also those that you rejected", and the wire document says "`memories` is what is stored ... and a client prints it as the stored count". A project whose only memory was archived reads `memories stored: 0` while the store's file holds the text.

**The run (project `gamma`, records `phase-g-pi.txt` and `phase-g-erase.txt`).**

```
## G01 create G1, a note with a made-up word
  call: {"action":"create","content":"The quokkaberry cluster is reached through bastion-7.","category":"CONFIG_VALUES"} toolCallId=toolu_g01
  answer: {"action":"create","outcome":"applied","commitSeq":22,...,"objectId":"mem_7fd7b56539333e6ff9953abb39bbebdd",...}
  eidnara projects: .../proj/gamma  directory: here  memories stored: 1  waiting: none
## G02 the agent archives G1
  call: {"action":"archive","objectId":"mem_7fd7b56539333e6ff9953abb39bbebdd","reason":"wrong"} toolCallId=toolu_g02
  answer: {"action":"archive","outcome":"applied","commitSeq":23,"knownAsOf":23,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_7fd7b56539333e6ff9953abb39bbebdd"]}
  eidnara projects: .../proj/gamma  directory: here  memories stored: 0  waiting: none
  workspace show: {"memories":0,"kept_for_one_person":0,"state":"open","root":".../proj/gamma"}
## G03 the list
  answer: ## Eidnara Memory | .../proj/gamma has no memory to list. ...
## G05 where the made-up word stands under the data root
  2 lines with the word in d2/eidnara/context/kernel/kernel.sqlite-wal
## G07 the operator erases the archived G1 by the id that the agent's call was given
  {"joined":[],"state":"done"}
  files with the word behind the erase: 0
```

The count before and behind the erase of the archived memory is the same, so the command cannot tell a project with an archived, unerased text from one with none.

The same project in the walk of all acts (project `beta`, records `phase-c-pi.txt`, `phase-d-pi.txt`), the number of `eidnara projects` before and behind each act:

| Act | Before | Behind |
| --- | --- | --- |
| C11 the agent's `archive` of M4 | 3 | 2 |
| D05 the person's `explicit_reject` of M5 (`--yes`) | 6 | 6 |
| D07 the person's `quarantine` of M6 | 6 | 6 |
| D08 the person's `contradict` of M7 | 6 | 6 |
| D03 the person's `mark_stale` of M2 | 6 | 6 |

Behind D08 the harness's list says "3 memories of .../proj/beta" and `eidnara projects` says `memories stored: 6`.

**The sentences that the run contradicts.**

- README lines 870 to 871: "The count is of the memories stored, also those that you rejected." An archived memory is stored (README lines 189 to 190: "the text stays stored until you erase it"; the tool's own answer above) and is not counted.
- `docs/host-wire-protocol.md` Section 7.24: "`memories` is what is stored: it is neither the number of rows that the project's list shows on a route nor the number that a block can read, and a client prints it as the stored count."
- README lines 1779 to 1780 on `workspace show`, which prints the same number: "an id under which nothing is stored reads zero there". The run shows the converse failing: zero is read where a text is stored.

**Where it stands.** `crates/daemon/src/projects.rs`, `read_stores`: `project.memories = count.live` of `count_project_decisions`; the CLI prints it as `memories stored: ${memories}` in `packages/cli/src/commands/projects.ts` (`projectLines`).

**Why it matters for the operator.** The README sends a person to this command before a change of key ("look with `eidnara projects`") and the erase section says that the list shows no archived memory and that its text stays until an erase. The one shell command that counts per project is then the place a person looks to learn whether a project still holds something to erase, and it says 0. For O5.1 the two kinds of correction read differently in the operator's number with no word of it: the agent's correction looks like a removal, the person's looks like nothing happened.

**What I would change.** Either count what the name says, with the split a person needs, as `memories stored: 2 (1 archived, text kept until erased)` and a member `archived` in the JSON; or keep the number and change the three sentences and the label to what it is, "live memories", and add to the README's sentence: "It leaves out a memory that the agent archived, whose text stays stored until you erase it." The first needs one more count in `count_project_decisions`; the second is words alone.
