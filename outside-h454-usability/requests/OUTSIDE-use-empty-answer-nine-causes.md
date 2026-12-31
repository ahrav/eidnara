OUTSIDE use: "bound, `complete`, no result" has nine causes while the records stand; the README's two lists of what to look at name four and six of them, and the one command that tells them apart is in neither

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h454 (use, usability; O2.1). Build: `eidnara-host` from the default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d` (release profile, program sha256 `a67ec4d5…1991fd`), host x86_64, data root `$S/d` with a configuration home of its own. Records by the README's seeding statement: a workspace `ws-1` (one shared record, one of alice's own and, from case Q1 on, one of bob's own) and two existing projects, the checkouts `$S/p/alpha` and `$S/mv2/beta` (each one shared record and one of alice's own). Every case is one new gateway with one Bind and one Find; the whole lines stand in `~/research/outside/walk.log` under the labels given.

**What I saw.** In nine different states a host that follows the documents gets the same three lines: Bind is bound and returns the `scope` it sent, the Find's report reads `{"source":"memory","outcome":"complete","freshness":"current"}` with `"results":[]`, and a Read of a key the host saved answers `{"outcome":"missing"}`. In all nine the records stand in a store on the machine. Each is as the documents state it; none is a fault of the build.

| # | State (label in the log) | What differs from the Bind that finds the record |
| --- | --- | --- |
| 1 | U4a | `"versions":[1]`: a record kept for one principal is not seen |
| 2 | U6 (4 spellings) | `principal` written `Alice`, `alice `, `alice@example.com`, `ALICE` |
| 3 | U7a, U7b | `workspace` written `WS-1`, `ws-1 ` |
| 4 | U9, U8 | the statement `existing_project` left out, or added to a workspace that had records of its own |
| 5 | P3 (`link/..`), M1a (renamed), V1 (second worktree), V2 (second clone), G3 (`git init` in the folder above a plain folder) | the directory now leads to another project root |
| 6 | C1a, C2a | `{ "memory": { "enabled": false } }` in the daemon's user file, or in the project's own |
| 7 | C3a | the user file cut short and the daemon started since |
| 8 | X1a | `eidnara-host workspace archive` |
| 9 | C9a | the gateway's `XDG_DATA_HOME` names another data root under which a daemon runs |

The tool mode's second text block is worded with care and misleads nobody by itself: "Nothing matched in the memory that this binding may read: no searched word of the query matched the `summary` or `rationale` of an unexpired record that this server can read, or the query holds no word that is searched. This server reads the one workspace that its launch named." (cases TM empty-1 and empty-2). The stop is in what a person does next.

**The documented next step.** The README has two lists for this moment.

- "The gateway's tool mode", under "The memory switch": "Where a search finds nothing in a project that has memory, look in this order. First, whether `"enabled": false` … Then, whether the launch maps the project: its line on standard error holds `"mapped":true`, and its `directory` is the project's root or … lies below it with no other checkout between. … Then, whether a word of the question stands in the record. Last, whether your configuration names a `principal`: a launch of version 1 then finds no rule that was captured under that name". It names states 6, 4, 5 and 1. It does not name 2 (the name written another way under version 2), 7, 8 or 9.
- "The contract release's pinned build", for `reference_client: the Find named no result`: the outcome, the switch in the user's file and the project's, `config warning`, the query's word, "the workspace against `scope.workspace` in the Bind reply", and ahead of it the sentences on a workspace of its own and on a `principal`. It names 6, 7, 3, 4, 1 and 2. It does not name 8 or 9, and 5 cannot be checked from it: `scope.workspace` returns what was sent, also where the statement maps another project (row U8: `"scope":{"workspace":"ws-1",…}` while the binding reads the project `alpha`).

Neither list names the archive (8) or the data root (9). For 9 the sign exists and stands in another paragraph: the gateway's line of a bound Bind holds `"data_root":"$S/r2"`. For a plain gateway nothing in its log says whether the Bind was mapped; the tool mode's launch line holds `"mapped":true`, the plain gateway's bound line holds `event`, `request_id`, `outcome`, the two times and `data_root` (case P2).

**The command that tells them apart.** `eidnara-host workspace show --workspace <id> [--directory <dir>]`, run with the Bind's own values under the gateway's own environment, splits the nine in one step. Word for word:

```
show --workspace ws-1                          {"memories":3,"kept_for_one_person":2,"state":"open"}
show --workspace WS-1                          {"memories":0,"kept_for_one_person":0,"state":"open"}
show --workspace alpha                         {"memories":0,"kept_for_one_person":0,"state":"open"}
show --workspace x --directory $S/p/alpha      {"memories":2,"kept_for_one_person":1,"state":"open","root":"$S/p/alpha"}
show … --directory $S/w/notes (behind G2)      {"memories":0,"kept_for_one_person":0,"state":"open","root":"$S/w"}
show … --directory $S/p/alpha (archived)       {"memories":2,"kept_for_one_person":1,"state":"archived","operator":"op1","at":"2026-12-31T15:44:41Z","root":"$S/p/alpha"}
show … --directory $S/mv2/beta under $S/r2     {"memories":0,"kept_for_one_person":0,"state":"open","root":"$S/mv2/beta"}
   and on standard error each time             eidnara-host workspace: read; nothing was written; data root: <the root that was read>
```

`"memories":0` says that nothing is stored under what the Bind named in this data root, and `root` and `data root` say what it named: states 3, 4, 5 and 9. A count above 0 says that the records stand and are withheld: `"state":"archived"` is 8, `kept_for_one_person` above 0 points at 1 and 2, and what is left is the switch and the unread file, 6 and 7, which the daemon's log names for the user's file ("was read whole and turns memory off", "config warning: … is not valid JSONC") and not for the project's own file (C2a: no line). The command is documented, under "Turning Eidnara off" and "Deleting one project's memory"; neither list sends a person to it.

Counts: 9 states, 1 answer; 4 of 9 named by the tool mode's list, 6 of 9 by the reference client's, 2 of 9 by neither; 1 command separates 7 of the 9 by its own line and leaves 2 to the log.

**For and against O2.1.** The statement holds in all nine as the documents define it: the ids select what they select. What a person cannot do from the answer is see that the project they mean "kept its identity and its memories" and that their Bind names another thing; the documents make them walk two lists that stop short.

**What I would change.** In both lists, put `eidnara-host workspace show` with the Bind's `workspace` and `directory` first, with the two readings above, and add the archive and the `data_root` of the bound line. For the plain gateway, put `mapped` on the bound line as the tool mode's launch line has it (`crates/portable-gateway/src/serve.rs:173-174` sets `data_root` there). No change of the contract.

**Limits.** One run a state; the pinned build of release 1 has no `workspace` command (`eidnara-host workspace show --workspace ws-1` answers `eidnara-host: unknown command` there), so the step helps a build of the source alone; in Pi the list's own step does name the root and the name: `/eidnara-status`, typed in a real Pi session in the plain folder of case PI11, shows `Name: alice (from …/eidnara.jsonc, read at …)` and, under "### Memory Project", `$S2/work` (case PI13 of the log; the Pi runs are described in `OUTSIDE-use-projects-here-yet-unreached`).
