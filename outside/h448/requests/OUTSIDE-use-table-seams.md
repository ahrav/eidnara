OUTSIDE use: table of seams (part 3 of the bet): what the tree's lanes say when a person adds one shared case file

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64 by `uname -m`, default branch at `0c8b9e4804`, debug build, 31 December between 15:33 and 16:21 UTC. Each row is one arrangement of the checkout's two case directories with nothing else changed, and one run of four lanes side by side (`outside/h448/arrangements.sh` and `seams.sh` on the branch `eid-outside/eid-1/outside-h448-ergonomics`; logs under `outside/h448/records/seams/<row>/`):

- L1 `cargo test --locked -p portable-conformance --no-fail-fast` (16 targets, 350 tests at the tip)
- L2 `cargo test --locked -p daemon --test portable_build` (58 tests, a real build of the checkout)
- L3 `cargo test --locked -p daemon --test portable_gateway` (377 tests, the gateway library)
- L4 `bun test scripts/fault-cases.test.ts` (44 tests, the holder of `crates/eval-core/fault-cases.tsv`)

The same build against itself first: each lane alone and the four side by side are green both times (L1 350, L2 58, L3 377; 1 min 54 s side by side on 96 cores). L4 failed in my first baseline for want of `bun install` in the scratch copy (`Cannot find package 'typescript'`) and passed 44 of 44 behind it.

```
row  the arrangement                                                    failed tests: L1 (targets)  L2  L3  L4
0    nothing changed                                                    0                           0   0   0
1    one new well-formed shared case in fixtures/                       4 (3)                       4   0   0
2    the same case with "versions": [2] in fixtures-version-2/          3 (2)                       2   1   0
3    row 1's file with the capability line of the file it was copied    8 (5)                       5   1   0
     from (derived, find): the real build does not serve it
4    row 1's file with the capability's source misspelled (memroy):     17 (7)                      5   1   0
     neither runner serves it
5    row 1's file named shared_case-2-corrected-twice.json              4 (3)                       3   0   0
6    an editor's swap file beside a case that is open in vim            29 (10)                     6   1   0
     (fixtures/.shared-case-2-outside-a-repository.json.swp)
7    row 1's file with "versions": [3] in its first Bind                18 (7)                      5   1   0
8    the prototype of my branch, nothing else changed                   0                           0   0   0
9    one more Find at the end of an existing shared case                3 (2)                       2   0   0
     (fixtures/shared-case-2-outside-a-repository.json)
```

**Row 1, the words.** Eight tests fail. One names what to do: `portable_build/shared_cases.rs:102`, `left` and `right` are the lists of file names, and the new file's name is the one that differs. Seven give numbers and their own line:

```
behind_the_end.rs:219        left: (1, 51)             right: (1, 50)
through_client.rs:67         left: (111, 239, 154)     right: (109, 236, 151)
through_program.rs:142       left: (484, 20, 0)        right: (476, 20, 0)      "the filter's lines"
through_program.rs:215       fails under one variation alone: … "the filter's lines [484, 20, 0]" (eleven times)
portable_build.rs:3733       left: 52                  right: 51
portable_build.rs:3531       left: (405, 6, 14)        right: (397, 6, 14)
portable_build.rs:3913       left: (402, 20, 3)        right: (394, 20, 3)      "the filter's lines"
```

**Row 1, the walk to green.** I made the edit that each red test asks for and ran again, as a person does. Each test stops at its first failed assertion, so the pins behind it show one round later:

```
round 1  8 red   the seven lines above and the list (through_program.rs:202 holds the same triple a second time)
round 2  4 red   through_client.rs:68 (476, 6, 14, 0) -> (484, …); through_program.rs:143 and :202, 496 -> 504; portable_build.rs:3914, 417 -> 425
round 3  1 red   through_client.rs:72, 482 -> 490   "the client's calls"
round 4  1 red   through_client.rs:73, 490 -> 498   "the provider's Bind, Find and Read calls"
round 5  1 red   through_client.rs:74, 8 -> 9       "the restarts the provider took"
round 6  green   L1 350, L2 58, L3 377, L4 44
```

Sixteen numbers on 13 lines and one list entry, in 5 files, over five red rounds; the first three rounds are a whole run of the lanes (about 2 minutes each here), the last two one target (12 s). The right value of every number is the `left` of the failure, so the author pastes what the code under test printed. The comments above those assertions say that the numbers were "worked by hand from the case files" (`through_client.rs:27`, `through_program.rs:105`, `portable_build.rs:3883`) and state them in prose with their sums; with the pins pasted, 12 comment lines in three files still state the old numbers (`grep -n -E '^\s*//.*\b(496|476|397|394|417|109|236|151|482|490|51)\b'` over the five files), and nothing holds a comment to its assertion. The patch of the pins is `records/seams/1g-green-with-every-pin/pins.patch`.

**For the statement, row 1 at green.** Both runners run the new file and the tree says so: the scripted provider's lanes pass it, the real build's report (`target/tmp/portable-build-report.json`, copied beside the patch) lists 52 cases with the new one `pass`, and the joint lane compares the two runners' answers on it by its file name. That report names `contract_version` 1, `bound_versions` [1], `build` `737453485686d4f49e70fffdb4e33cdea9b2462cd2f781c44282e3f0583353d7` and `host_revision` `daemon-crate-conformance-test`, which is a constant word and no revision (the seat h381's finding, unchanged at this tip).

**Row 2.** Six tests fail. Four are counts (`suite.rs:3179` 80 against 79; `version_2.rs:35` and `portable_gateway/version_2.rs:75`, reached by two tests, 84 against 83). One names the file and asks for more than a number: `version_2.rs:1250`, `cases with no planted fault: {".../fixtures-version-2/shared-case-2-corrected-twice.json"}`, so each case of version 2's directory needs a planted fault of the provider that it fails under; the release's directory asks no such thing of a new case. One is the joint lane's list. One round of edits brings the row to green (350, 58, 377, 44; `records/seams/2b-the-pins-of-round-1/`): the three counts, the list entry, and one row of that test's table, `(Fault::ReadsTheHeadAtAnyRevision, "shared-case-2-corrected-twice", 10)`, under which the new case fails at step 10 (`OUTSIDE-use-new-case-costs-pasted-pins`).

**Rows 3, 4 and 7** are the mistakes that the loader takes and that leave a case which a runner never runs (`OUTSIDE-use-leftover-capability-runs-on-one-runner`). All three go red in the tree, because the lanes pin the unserved cases by name.

**Row 5.** The joint lane (`the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build`) takes the files whose name begins `shared-case-`. Under the name `shared_case-…` it is green and does not compare the file (L2 has 3 red tests where row 1 has 4); each runner's own directory lane still runs it. Nothing ties the words "shared case" in a case's name to its file's name.

**Row 6.** 36 tests fail, and each prints the entry and the rule: `CaseError { file: ".../fixtures/.shared-case-2-outside-a-repository.json.swp", reason: "a case directory holds regular `.json` files alone, and no link" }`. The words are clear. The cost is that no lane runs while a case of the directory is open in vim with its default swap file, or in Emacs, whose lock is a link (rows 37 and 59 of the table of mistakes).

**Row 9.** The other half of the author's work, a change of an existing shared case: one Find more at the end of `shared-case-2-outside-a-repository.json` (`records/seams/9-…/edit.patch`), which both runners pass. Five tests fail, each with a count one higher than its pin: `through_client.rs:67` (109, 237, 151), `through_program.rs:142` (477, 20, 0) and `:215`, `portable_build.rs:3531` (398, 6, 14) and `:3913` (395, 20, 3). It is the head of the same chain of pins as row 1; I did not walk it on.

**What I looked for and did not find.** My bet expected an arrangement in which the tree is green while one runner alone ran the new shared case. None of the rows 1 to 7 is one: where a runner does not run the file (3, 4, 7), lanes go red and one of them names the case. The bet's fourth expectation is not met, and that is a result for the statement.

**The shared cases at the tip** (`records/tip/shared-cases.tsv`, from `load_cases`, the lanes' own providers and the probe on a real build): of the 11 `shared-case-*.json` files the scripted provider passes 11 and the real build of the tip passes 8. Three are `not_served` there and pinned so by name: `shared-case-2-delayed-search.json` (derived, find), `shared-case-3-fresh-run-behind-a-hide.json` (cautioned, find), `shared-case-2-second-harness-write.json` (memory, write). The joint lane compares 7 of the 11. The README says so of `write` for a build of the default branch, and of the two sources for the build of release 1; I name it here as the ground the rows stand on.

**Sentences of the tree that these runs confirm.** `crates/eval-core/fault-cases.tsv` marks four fixtures `scripted+build` ("a conformance fixture that the scripted provider and the real build run") and two `scripted`: on the real build of the tip the four pass and the two are `not_served` (`records/tip/real-build.fixtures.json`). The registry names no shared-case file (`grep -c shared-case` prints 0).

**Limits.** One run a row; one new case of 14 steps; rows 3 to 7 and 9 show round 1 alone. A red test under load was not seen: the baseline side by side was green, and every red test of the rows names a count or a file of the arrangement.
