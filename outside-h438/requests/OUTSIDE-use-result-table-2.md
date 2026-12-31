OUTSIDE use: result table, part 2 (the README's sentences, the statement, the prototype, the limits)

## What I need

Nothing. This is an outside seat's result table for the lead; the result note `OUTSIDE-use-result` names it.

## What I have

Seat h438 (use, usability; statement O2.5). Part 1 (`OUTSIDE-use-result-table-1`) holds the world, the acts and the cells.

**The README's sentences that a run tried: 15, of which 15 agree with the run and 0 are contradicted.**

| # | sentence (README at `92e7843059`) | the run |
|---|---|---|
| 1 | "A preference stated in one project, such as "no red or green in charts", reaches the block of that project's sessions only." | agrees: 0 of 16 block cells in `b` and `c` |
| 2 | "Under a name that you set, they are kept for that name within the project" | agrees |
| 3 | "Memory is kept under your login on this machine for this checkout" | agrees |
| 4 | "Eidnara saves captured statements under that name and delivers them only to sessions of the same project that name the same principal." | agrees: 0 marks of hers at tovik and at the unnamed session but those she handed over |
| 5 | "What the agent creates with `eidnara_memory` in a session that names you is kept for you alone, unless its call says that it is for the project; [...] the tool's answer says which." | agrees: "Kept for mirel alone: [...]", "Kept for the project and stored for search: [...]" |
| 6 | "In the memory block the line of a statement that is kept for you says `(for this user alone)` behind its id or its number." | agrees |
| 7 | "in a session that names a person, the list says of each memory `yours` or `the project's`" | agrees |
| 8 | "To share one rule with another named person, state it in a new session with the name taken out, or have the agent write it with `eidnara_memory` for the project, which keeps it for search alone" | agrees: `zq05` in tovik's block, `zq04` in his list and search and not in his block |
| 9 | "Under version 1, as in the launches above, no Find reaches a rule that was captured under a `principal` of your configuration." | agrees: 0 of 8 |
| 10 | "take the launch that maps the project in which the rules were captured, and write that name as its `principal` [...] and `"versions":[1,2]`. In a build from this checkout's source it then reads the rules kept under your name in that project and the project's own." | agrees: 8 of 8 in `a`; in `b` hers and the project's |
| 11 | "`/eidnara-memory-mark drop-waiting all` drops what waits in all projects of the harness you type it in, under the `principal` that you have set" | agrees: her 4 in four projects dropped, the unnamed session's 1 left, four runs |
| 12 | "`eidnara projects` shows up to 256 projects of your data root, with their stored memory counts and what waits in each [...] Of what waits, the count holds what waits under every name and under none" | agrees; the memory count holds every name's as well (at the end `b`: 8, where her list says "6 memories of" and tovik's "5 memories of"), which the sentence on that count does not say |
| 13 | "A Pi session whose project root [...] is the home directory has a project only when the user configuration sets `"allow_home_project": true`" | agrees |
| 14 | "It binds once, from its launch, and no tool call and no line on its input ends that binding or adds a workspace to it" | agrees at the tip |
| 15 | "`/eidnara-status` says which name its captures go by" | agrees: `Name: mirel (from <file>, read at <time>)`, `Name: none` |

What the sentences leave unsaid, each in a finding: where a rule about yourself for every project belongs (0 sentences name a rule file of the user); that "for you alone" ends at the project; that a home directory with `allow_home_project` is one more project; that a host of its own can map further workspaces with `reach`.

**Cases in which the statement was not met.**

1. One retrieval does not search a person's own shelf beside the project's once she is in her second project: 0 of 48 cells in Pi, the same in OpenCode; a `get` by id answers as for an id never written (`OUTSIDE-use-preference-stops-at-the-project`).
2. "Whom it applies to" has two answers for one person: behind one correction and one mark, 4 of 6 block cells give her the old rule, and the one Find over her three projects returns the old and the new value with equal provenance, the mark's label on one copy of three (`OUTSIDE-use-said-again-leaves-copies-that-disagree`, `OUTSIDE-use-one-find-over-her-projects-and-no-harness-asks-it`).
3. A sentence about one person stands in another person's block with no author and no word: `User stated: Never use emoji when you write to me zq05.` in tovik's and the unnamed session's block (6 cells with list and search), by the README's road for sharing a rule; she chose it, they are told nothing. The Find's provenance for it is `{"scope":"workspace"}`, with no author, since no name was set when it was typed (`OUTSIDE-use-own-rule-file-is-the-one-road-and-unnamed`).
4. A surface answers "whom it applies to" with "you" where the store's answer is "you, in this project": the tool's description and note, the block's mark, the guidance, the README, and the home notice by what it leaves out (`OUTSIDE-use-kept-for-you-alone-says-not-where`).

**Cases in which it was met.**

- No sentence of hers reached another reader by a road that she did not take on purpose: 0 marks of `zq01` to `zq08` and `zq11` in the block, list and search of tovik (in `b` and `c`) and of the unnamed session, apart from `zq04` and `zq05`; the reading model beside tovik's typed sentence was shown `zq04`, `zr01`, `zr02` and none of her own.
- Under version 2 the gateway's Find says who wrote a record, whom it applies to and its scope, for every result of the walk: `{"scope":"principal","author":"mirel","applies_to":"mirel"}` for what she typed under her name and for her agent's note; `{"scope":"workspace","author":"mirel"}` for the note that her agent wrote for the project.
- One retrieval over several scopes exists: a host's `reach` and one Find, 8 of 8 sentences of `a` from a binding of `b`, each with its source.
- One act of the product spans a person's projects by her name and keeps to it: `drop-waiting all`.

**The prototype**, on the seat's branch (commits `bd2c7d5fc8` and `7b58696432`; the finding `OUTSIDE-use-one-find-over-her-projects-and-no-harness-asks-it` has its lines and its checks): the tool mode's launch takes the host's `reach` (`eidnara-host gateway --tools '<bind>' --reach '<sources>'`), keeps the aliases of its Bind, sends the `reach` once behind the Bind, ends with status 3 where that is not answered `reached`, and names the reached sources in the listing.

| one `memory_find` a mark, from a launch for `b` as mirel | tip `92e7843059` | prototype |
|---|---|---|
| sentences of `a` found (of 8) | 0 (a launch reads one project; by the README's sentence 14 and the control of the prototype's test, an alias answers `denied`) | 8, each under `mine_a` with `{"scope":"principal","author":"mirel","applies_to":"mirel"}` |
| sentences of `c` found (of 2) | 0 | 2, under `mine_c` |
| the same launch with tovik's name: sentences of hers | 0 | 0 (his own and the project's of `b`: zq04, zq05, zr01, zr02, zr03) |
| a launch whose Bind does not list `reach` | (no such option) | serves no call, status 3, log `bound`, `denied` |
| the launch registered in OpenCode 1.19.6 as a server, one call from a session of hers in `b` | (no such launch) | the model is offered `eidnara_mine_memory_find` and `eidnara_mine_memory_read`; `zq06` comes back from `mine_a`, `zq01` from `mine_c`, `memory` and `mine_a` |

Checked on the prototype by one test over the fixture daemon, `a_launch_with_the_hosts_reach_serves_one_find_over_both_workspaces` (ids from the seeder; a control without `--reach`; a third workspace in no answer; a Find of the reached source alone), two unit tests of the command line, the walk's runs on that build in Pi and in OpenCode, 534 tests of the gateway's selection, clippy and the formatter. What it leaves as it is: Pi's and OpenCode's own search, the block and the list; the copies and their disagreement; any road to write a memory for every project.

**Limits of the whole walk.** A scripted model: its extractor quotes each marked sentence of a user's message, names a duplicate where the project's shown memories hold the sentence, and names the corrected memory under `replaces`; what a real model stores of "Address me as Doctor Varn" or tells the user behind the tool's note is not measured. The direct host fixture and its unranked search (the README says that a memory kept under a name is in no ranked result). The plugins loaded from the checkout's build, not an installed release. Pi's notices are read from its RPC events; OpenCode's notices could not be observed, and its rule file was read in the directory that the fixture's `OPENCODE_CONFIG_DIR` names. The home directory in Pi alone. The tool mode launched by the walk and by a test; on the prototype also registered in OpenCode, in one run; Claude Code was not run. The repair was walked twice, in Pi (the runs 3 and 4 on the prototype's build, 13 acts each), with the confirmation given as the line that ends in `--yes`. Cells: Pi runs 1 to 8 at the tip and the runs on the prototype's build, OpenCode runs 2 to 4; each cell that two runs hold is equal in both.
