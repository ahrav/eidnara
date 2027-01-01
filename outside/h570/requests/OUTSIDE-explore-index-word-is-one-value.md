OUTSIDE explore: the index's report reads `complete`, `stale` in 86,175 of 86,175 Finds over seven states of the index, and in three of them the host's own list says level while the store lacks its references

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h570 (explore, fields), for the source's statement O3.4, clauses "freshness is reported for each source" and "a current local index claims no complete coverage of a remote system". This is the measurement of the tip; the idea and the prototype are the findings `OUTSIDE-explore-position-kept-in-the-store` and `OUTSIDE-explore-current-where-the-mark-stands`.

**The build and the rig.** Default branch at `604c2afce4`, x86_64 (`uname -m`), `cargo build --release -p daemon --bin eidnara-host --locked`, the payload by `bun run payload:release` with the eight locked inputs taken from the release `eidnara-2026.12.29` on GitHub (the tarball against `SHA256SUMS`, 8 of 8 inputs against the lock; not by `bun run inputs:fetch`). One daemon under a data root and a configuration directory of the seat's own. The records are seat h525's corpus from this repository: 162 memories (the entries of `docs/DECISIONS.md` and of "Done" in `docs/ROADMAP.md`) written by the seeding mode, a remote of 1,180 merged pull requests with a state at any instant (a record exists from its first commit, is `open` until its merge; a reference's fields are its title and its state), and 1,915 questions. At the questions' instant (2027-01-01T00:00Z) the remote holds 1,161 records; a day before 1,119 (42 came to be and 50 that stood were merged since); a week before 698. Every Find went through `eidnara-host gateway` on a version 2 binding: `{"find":{"request_id":…,"handle":…,"query":<the question>,"sources":["memory","host_references"],"limit":10 or 32,"deadline_ms":5000}}` (`bun drive.ts`, road `plain`), so 3,830 Finds a state. The level index's answer to the same question at the same limit is what each state is held against, record by record by key (a new revision alone asks for no new `refer`, so a key at an earlier revision counts as the same record).

**The seven states, and how each was made** (`phase-a.sh`, `phase-b1.sh`, `phase-b5.sh`, `phase-b7.sh`; their logs under `logs/`):

1. *level*: every record of the questions' instant handed in (`bun handin.ts … h570-level 2027-01-01T00:00:00Z`: 1,161 `refer`s).
2. *a day behind*: the records of a day before handed in, nothing since.
3. *a week behind*: the same for a week before.
4. *a hand-in cut short*: the day-old index, then the 92 `refer`s that bring it level, with the gateway's process ended (`kill -9`) behind the 46th.
5. *the store put back from a copy*: the index brought level by those 92 `refer`s, each answered `written`; then `eidnara-host stop`, the data root replaced by the operator's copy of a day before (`cp -a`, taken with the daemon stopped), `eidnara-host start`. The host's own list of the keys it handed in says level.
6. *an index the store never held*: in the same restored store, the principal whose whole index was handed in after the copy was taken. Its host's list says level, 1,161 keys.
7. *the workspace's memory deleted*: a second workspace with the same memories and a level index, then `eidnara-host workspace delete-memory --workspace ws-h570-del --operator op-h570` (printed `{"joined":[],"state":"done"}`), which by the README "takes the references that a host handed in for the workspace too". The host's list says level.

**What the answers said and what they held** (road `plain`, the tip's gateway):

| state | the host's own list says | Finds | the index's report | answers with the level index's records | answers that lack a record the level index gives | answers that hold a record it does not give |
| --- | --- | --- | --- | --- | --- | --- |
| level | level | 3,830 | `complete`, `stale`: 3,830 | 3,830 | 0 | 0 |
| a day behind | a day behind | 3,830 | `complete`, `stale`: 3,830 | 3,323 | 419 | 191 |
| a week behind | a week behind | 3,830 | `complete`, `stale`: 3,830 | 1,897 | 1,925 | 351 |
| a hand-in cut short | a day behind (the batch unsettled) | 3,830 | `complete`, `stale`: 3,830 | 3,440 | 350 | 102 |
| the store put back from a copy | **level** | 3,830 | `complete`, `stale`: 3,830 | 3,323 | 419 | 191 |
| an index the store never held | **level** | 3,830 | `complete`, `stale`: 3,830 | 776 | 3,054 | 0 |
| the workspace's memory deleted | **level** | 3,830 | `complete`, `stale`: 3,830 | 776 | 3,054 | 0 |

3,054 of the 3,830 level answers hold a reference at all, so in the last two states every answer that could lack one does. Over every Find that the tip's gateway answered in these runs, the three roads of the driver together (the plain Find, the same Find with one candidate, and a Find for one word), the report of `host_references` is `complete`, `stale` in 86,175 of 86,175 (`bun words.ts` over the nine runs of the tip: `in sum, 86175 Finds: {"complete, stale":86175}`).

**One question word for word** (`bun example.ts plain 10 level-tip restored-tip absent-tip day-tip week-tip cut-tip`; the question `w1-5` is `access`, limit 10; `m:` a memory, `r:` a reference, key@revision):

```
level-tip:    {"res":["m:mem_67a6…@1","m:mem_3401…@1","r:pr/1132@6","r:pr/2282@21","r:pr/2640@8"],"cov":["memory:complete::current","host_references:complete::stale"]}
restored-tip: {"res":["m:mem_67a6…@1","m:mem_3401…@1","r:pr/1132@6","r:pr/2282@21"],"cov":["memory:complete::current","host_references:complete::stale"]}
absent-tip:   {"res":["m:mem_67a6…@1","m:mem_3401…@1"],"cov":["memory:complete::current","host_references:complete::stale"]}
week-tip:     {"res":["m:mem_67a6…@1","m:mem_3401…@1","r:pr/1132@6"],"cov":["memory:complete::current","host_references:complete::stale"]}
deleted-tip:  {"res":[],"cov":["memory:complete::current","host_references:complete::stale"]}
```

(The last is the second workspace, whose memories the delete took as well; the memory keys are cut here, the run files hold them whole.)

**What the contract's road did in the three states where the list says level.** The contract: "While the store stands as the host left it, the host keeps them level from its own list of the keys it handed in and from its own access to the records" (`docs/portable-contract.md`, line 737 at the tip). A host that does so computes its batch from its list: `bun handin.ts … --from-ledger --no-mark` printed, behind the restore and behind the delete alike, `0 records the index lacked, 0 whose title or state had changed, 1161 left as they stood; 0 writes`, and the answers behind it are the row above again (`restored-list`, `deleted-list`: 419 and 3,054 answers still lack a record). Nothing that the host receives differs from the level state: the Bind succeeds, each Find answers, the word is the word of the level index. The contract says so for the restore ("no answer tells a host of the restore", line 1291) and names the delete as the other way a reference ends ("unless the host retires it or an operator deletes the workspace's memory", line 696); it does not say how a host learns of either.

**Where it stands.** `crates/portable-gateway/src/find.rs`, `Referred::coverage`, line 735 at the tip: `let freshness = Freshness::Stale;`. The contract, lines 735 to 737: "A `reference` source reports `stale` wherever a term was searched: the provider is not told what the host's records are. No request of this contract lists all the references that stand, and no answer says whether they agree with the host's records."

**What it does to the statement.** "Freshness is reported for each source": for the local index of a remote the report is one word that never varies, so it says of a level index what it says of one that lost every record; seat h525 counted the same word 367,680 times and seat h431 found the one value for the live source. "A current local index": no answer can name that state, so the clause about what a current index claims is met by there being none. No sentence of the documents is contradicted: the documents state the one word. What a reader of the answer, and the host itself, cannot get from any answer is whether the index is the one the host left.

**What I would change, smallest first.** (1) Words: where the contract says "While the store stands as the host left it", say that no answer tells the host whether it does, and name the two documented acts that end it (the restore and `workspace delete-memory`). (2) The host's rule of the second finding, which needs no change of the product. (3) The prototype of the third finding, for a version that no release has published yet.

**Limits.** One repository's records under a modelled tracker; questions drawn from the records, no person's; limits 10 and 32; each state run once (the runs are deterministic: the tip's gateway and the prototype's build without its variable gave equal answers in 15,320 of 15,320 Finds). No harness and no model ran. Records: `~/research/outside/runs/*.jsonl`, `logs/`, and under `outside/h570/` on the branch `eid-outside/eid-1/outside-h570-fields`.
