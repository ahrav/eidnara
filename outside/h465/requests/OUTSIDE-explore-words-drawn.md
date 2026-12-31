OUTSIDE explore: the case files draw 38 of the contract's 64 answer words from both runners, 8 of the 11 shared case files run on both, and where both run a file they answer alike

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h465 (explore, fields), host x86_64 (`uname -m`), 96 cores, default branch at `77cc66a206`, branch `eid-outside/eid-1/outside-h465-fields` at `4f847f4a94`. The statement is O4.4: the shared acceptance cases stand as fixtures that a scripted provider and the real build both run.

**The idea, from chip verification.** A chip is verified against a reference model: one stimulus drives the model and the device, a scoreboard compares their outputs, and functional coverage counts which values of the specification the stimulus drew (bins over the specification's vocabulary, beside code coverage, which h69 took). Here the scripted provider is the model, a real build the device, the case files the stimulus, and a bin is a word that an answer can carry. No test or document of the repository counts which words the case files draw from both.

**What I did.** One wrapper at the suite's `Provider` interface (`Recorder`, `crates/daemon/tests/portable_build/outside_h465.rs`) hands every call on and keeps two things: the bins that each answer hits (operation, version of the binding, place, word), and each answer whole with a name in the place of what the contract leaves to a provider (handle `H1`, key `K1`, revision `r1`, work id `W1`), without its request id and without what a Bind lists. `run` went over the 51 files of `crates/portable-conformance/fixtures` and the 83 of `fixtures-version-2` on the scripted provider (`ScriptedProvider::new()` for the first directory, `optional_operations().with_write()` for the second), on a debug build of the tip (`Build::new().provider()`, as the standing tests of `crates/daemon/tests/portable_build.rs` make it) and on the pinned build of release 1 (`BuildProvider::from_release`, first directory alone).

```
cd /data/tsw/checkout    # the branch, 4f847f4a94
PATH=/opt/node/line-24/bin:$PATH H465_OUT=$OUT TMPDIR=$SCRATCH cargo test --locked -p daemon --test portable_build outside_h465_the_words
cd $OUT
awk -f /data/tsw/checkout/outside/h465/simple.awk scripted.v1.tsv scripted.v2.tsv tip.v1.tsv tip.v2.tsv pinned.v1.tsv > simple.tsv
awk -f /data/tsw/checkout/outside/h465/words.awk /data/tsw/checkout/outside/h465/defined.tsv simple.tsv > words.tsv
awk -f /data/tsw/checkout/outside/h465/answers.awk scripted-both.v1.answers.tsv scripted.v2.answers.tsv other=1 tip.v1.answers.tsv tip.v2.answers.tsv
awk -f /data/tsw/checkout/outside/h465/answers.awk scripted.v1.answers.tsv other=1 pinned.v1.answers.tsv
```

What cargo printed: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 47.99s`. The records stand in `outside/h465/records/` of the branch.

**The runs.** Each report passed (`"passed":true`), with no failed case.

| runner | directory | files | pass | not served | the report's `build` | `contract_version`, `bound_versions` |
| --- | --- | --- | --- | --- | --- | --- |
| scripted provider | fixtures | 51 | 51 | 0 | `scripted-provider-0.1.0` | 1, [1] |
| scripted provider | fixtures-version-2 | 83 | 83 | 0 | `scripted-provider-0.1.0` | 1, [1,2] |
| tip's build | fixtures | 51 | 42 | 9 | `d8ffc648…6098` | 1, [1] |
| tip's build | fixtures-version-2 | 83 | 41 | 42 | `d8ffc648…6098` | 1, [1,2] |
| pinned build | fixtures | 51 | 39 | 12 | `560a3d1a…5b13` | 1, [1] |

So 83 of the 134 case files run on both the scripted provider and the tip's build, and 51 on the scripted provider alone.

**The shared case files.** Eleven files are named `shared-case-*` (six in `fixtures`, five in `fixtures-version-2`). Eight pass on both runners. Three run on the scripted provider alone, `not_served` on the tip's build: `shared-case-2-delayed-search.json` (lacks Find on `derived`), `shared-case-3-fresh-run-behind-a-hide.json` (lacks Find on `cautioned`; ticket #2512 is open for it) and `shared-case-2-second-harness-write.json` (lacks `write`; #2079). On the pinned build four of the six of `fixtures` pass, and the same two are not served.

**The words.** `outside/h465/defined.tsv` lists 64 words that an answer can carry, by operation and kind, read off `crates/portable-contract/src/answer.rs`: the refusal words that each operation's encoder lets through (`of_bind`, `of_reach`, `of_write`, `of_request`), and each variant that is encoded of `Coverage`, `Gap`, `Freshness`, `Label`, `Scope`, `Retention`, `UnsupportedReason`, `ReadOutcome`, `ReachOutcome`, `EndOutcome`, `WriteOutcome` and `CaptureOutcome`, with `bound`. The open sets (a capability's operations by source, a record's source kind) are not in the 64; `outside/h465/records/crosses.tsv` has them, 218 bins in all, the cases' statements and store states among them.

- 56 words are drawn from the scripted provider by at least one file.
- 38 are drawn from the tip's build, each in at least one file that passes on both runners and draws the word from both (the last column below).
- 22 are drawn from the pinned build.
- 18 are drawn from the scripted provider alone.
- 8 are drawn from no runner by any file.

Of the 218 bins of the cross table, the tip's build is drawn 142, each of them jointly, and no bin by the tip's build alone.

The 18 words that the scripted provider alone is drawn, by what keeps them from a real build:

- `write` (6): the refusals `malformed_request` and `write_id_reused`, the outcomes `written`, `changed`, `missing`, `unavailable`. The tip's gateway lists no `write`; ticket #2079 is open. Its `denied` is drawn jointly, in 8 files.
- `capture` (5) and Bind's `needs_inference` (1): `accepted`, `idle`, `work`, `taken`, `expired`. The gateway lists no `capture`; #2167 is open. `denied` and `malformed_request` are drawn jointly.
- Bind's retention word `reference` (1): no build lists `host_references`; #2443 is open.
- The labels `outdated` and `disputed`, in Find and in Read (4): the real build's provider can state no caution; #2512 is open.
- Find's `stale` (1): `docs/portable-contract.md:762` says "Release 1 defines `stale` and no build of it reaches it", and line 1644 "`stale` defined and never reached, since it answers from the records themselves". No ticket that I found brings a lagging source to a real build.

The 8 words that no file draws from any runner, each with what I found in its place:

- Bind's and `reach`'s `reserved_path_present` (2): the contract's row is "the workspace is unmapped, and anything stands at `/proc/eidnara-workspace`", a state of the machine that no statement of a case makes.
- Bind's and `reach`'s `daemon_busy` (2): every connection of the daemon in use; the loader refuses a fifth gateway bound at once. `the_pinned_build_binds_and_refuses_as_the_contract_says` draws it from the pinned build by the provider's calls, outside the case files.
- Find's gaps `deadline` and `read_interrupted` (2): `crates/portable-conformance/src/scripted.rs:15` says of the scripted provider "It holds no request to a deadline", and no statement interrupts a read. The gateway's own tests over a fixture daemon hold both (`crates/daemon/tests/portable_gateway/scripted.rs` names `read_interrupted` 72 times and `"deadline"` 18 times, by `rg -c`). By `rg` over `crates/daemon/tests/*.rs`, `crates/daemon/tests/portable_build/` and `packages/e2e-tests` I found no test that expects either word from a process of `eidnara-host gateway`: `crates/daemon/tests/lifecycle_cli.rs:6549` reads a `deadline` gap as a late answer and asks again, and `portable_build.rs:1545` prints both from a stand-in script. That is a search and no run, so a test that I did not read may hold one.
- `write`'s `record_protected` (1): `crates/portable-conformance/src/case.rs:518` says "no case file of this crate asks that a `write` correct or retire one whose put names the writer `user`".
- `capture`'s `unavailable` (1): no file sends a `capture` at a lost store, and no sentence that I found says why. Beside it the cross table shows `write` answered `unavailable` in one file alone, `reference-stale.json`, for `host_references`: no file sends a `write` of `memory` at a lost store. Both are statements that a case file can make today (a further request holds the two files).

The table: for each word the count of case files that pass in the run and drew the word there; `joint` counts the files that pass on the scripted provider and on the tip's build and drew it from both.

```
operation kind word | scripted v1 | scripted v2 | tip v1 | tip v2 | pinned v1 | joint
bind refusal unsupported_version | 2 | 0 | 2 | 0 | 2 | 2
bind refusal malformed_request | 1 | 1 | 1 | 1 | 1 | 2
bind refusal directory_unresolved | 2 | 0 | 2 | 0 | 2 | 2
bind refusal reserved_path_present | 0 | 0 | 0 | 0 | 0 | 0
bind refusal daemon_unreachable | 3 | 1 | 3 | 1 | 3 | 4
bind refusal already_bound | 2 | 2 | 2 | 2 | 2 | 4
bind refusal daemon_busy | 0 | 0 | 0 | 0 | 0 | 0
bind outcome bound | 50 | 83 | 41 | 41 | 38 | 82
bind retention reference | 0 | 78 | 0 | 0 | 0 | 0
bind retention transient | 0 | 78 | 0 | 37 | 0 | 37
bind retention durable | 0 | 78 | 0 | 37 | 0 | 37
bind unsupported_reason needs_inference | 0 | 2 | 0 | 0 | 0 | 0
find refusal malformed_request | 2 | 5 | 2 | 5 | 2 | 7
find outcome complete | 47 | 79 | 38 | 39 | 35 | 77
find outcome partial | 3 | 3 | 1 | 2 | 1 | 3
find outcome denied | 3 | 16 | 3 | 13 | 3 | 16
find outcome unavailable | 5 | 4 | 5 | 3 | 5 | 8
find gap scan_bound | 3 | 3 | 1 | 2 | 1 | 3
find gap deadline | 0 | 0 | 0 | 0 | 0 | 0
find gap read_interrupted | 0 | 0 | 0 | 0 | 0 | 0
find freshness current | 48 | 74 | 39 | 39 | 36 | 78
find freshness stale | 5 | 10 | 0 | 0 | 0 | 0
find label inferred | 42 | 69 | 33 | 37 | 32 | 70
find label outdated | 1 | 0 | 0 | 0 | 0 | 0
find label disputed | 1 | 0 | 0 | 0 | 0 | 0
find scope workspace | 0 | 62 | 0 | 31 | 0 | 31
find scope principal | 0 | 6 | 0 | 4 | 0 | 4
read refusal malformed_request | 2 | 4 | 2 | 4 | 2 | 6
read outcome content | 30 | 56 | 26 | 28 | 26 | 54
read outcome changed | 6 | 12 | 5 | 4 | 5 | 9
read outcome missing | 12 | 19 | 10 | 10 | 10 | 20
read outcome denied | 6 | 12 | 6 | 11 | 5 | 17
read outcome unavailable | 4 | 1 | 4 | 1 | 4 | 5
read label inferred | 30 | 56 | 26 | 28 | 26 | 54
read label outdated | 1 | 0 | 0 | 0 | 0 | 0
read label disputed | 1 | 0 | 0 | 0 | 0 | 0
read scope workspace | 30 | 54 | 26 | 26 | 26 | 52
read scope principal | 0 | 4 | 0 | 2 | 0 | 2
reach refusal malformed_request | 0 | 2 | 0 | 2 | 0 | 2
reach refusal directory_unresolved | 0 | 1 | 0 | 1 | 0 | 1
reach refusal reserved_path_present | 0 | 0 | 0 | 0 | 0 | 0
reach refusal daemon_unreachable | 0 | 1 | 0 | 1 | 0 | 1
reach refusal daemon_busy | 0 | 0 | 0 | 0 | 0 | 0
reach outcome reached | 0 | 23 | 0 | 21 | 0 | 21
reach outcome denied | 0 | 10 | 0 | 10 | 0 | 10
end refusal malformed_request | 0 | 1 | 0 | 1 | 0 | 1
end outcome ended | 0 | 6 | 0 | 5 | 0 | 5
end outcome denied | 0 | 3 | 0 | 3 | 0 | 3
write refusal malformed_request | 0 | 1 | 0 | 0 | 0 | 0
write refusal write_id_reused | 0 | 3 | 0 | 0 | 0 | 0
write refusal record_protected | 0 | 0 | 0 | 0 | 0 | 0
write outcome written | 0 | 25 | 0 | 0 | 0 | 0
write outcome changed | 0 | 9 | 0 | 0 | 0 | 0
write outcome missing | 0 | 7 | 0 | 0 | 0 | 0
write outcome denied | 0 | 11 | 0 | 8 | 0 | 8
write outcome unavailable | 0 | 1 | 0 | 0 | 0 | 0
capture refusal malformed_request | 0 | 2 | 0 | 1 | 0 | 1
capture outcome accepted | 0 | 7 | 0 | 0 | 0 | 0
capture outcome idle | 0 | 3 | 0 | 0 | 0 | 0
capture outcome work | 0 | 6 | 0 | 0 | 0 | 0
capture outcome taken | 0 | 6 | 0 | 0 | 0 | 0
capture outcome expired | 0 | 1 | 0 | 0 | 0 | 0
capture outcome denied | 0 | 7 | 0 | 5 | 0 | 5
capture outcome unavailable | 0 | 0 | 0 | 0 | 0 | 0
```
Where both runners pass a file, they answer it alike (the scoreboard). `answers.awk` lays the kept answers of two runs side by side for each file that passes on both, in their order. Against the tip's build the model is the scripted provider that binds both versions (`ScriptedProvider::both_versions()` for `fixtures`), since a refused Bind lists the versions served. What it printed, word for word:

```
files that pass on both: 83	files that part: 0	answers alike: 1458	files not joint: 51
files that pass on both: 39	files that part: 0	answers alike: 656	files not joint: 12
```

The first line is the tip's build, the second the pinned build against `ScriptedProvider::new()`. The 1,458 lines of the tip are 972 answers of the contract (194 Bind, 325 Find, 287 Read, 59 `reach`, 24 `end`, 65 `write`, 18 `capture`), 468 setup statements with the names of their pairs, and 18 store states; the 656 of the pinned build are 387 answers, 260 statements and 9 store states. With `ScriptedProvider::new()` as the model of the tip's build two files part, both at a refused Bind: `{"refusal":"unsupported_version","versions":[1]}` against `"versions":[1,2]` in `bind-unknown-version.json` and `unavailable.json`, which is the difference between the two builds that the models stand for and no fault.

The standing test `the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build` (`crates/daemon/tests/portable_build/shared_cases.rs`) holds seven files this way, through the runner of the generated lane. I ran that runner over every file (`outside_h465_every_case_file_that_the_lane_takes_answer_by_answer_on_both_runners`, 16.49 s): it takes 53 of the 134, of which 52 answer alike and one, `read-out-of-bounds.json`, is refused by the lane's own mask ("a text field over its bound"). The other 81 it cannot carry: 33 hold a `write`, 17 a `reach`, 13 a `capture`, 5 a source put behind, 3 an `end`, 3 a hide, 2 a Bind with an undefined member, and one each a Find with an undefined member, a deadline out of range, a caution, an erase and a delete (`outside/h465/records/answer-by-answer.tsv`). So of the 83 files that both runners pass, the standing test holds 7 to each other, the lane's runner could hold 52, and 31 it cannot carry, among them every file that sends a `reach` or an `end`, which the tip's build serves. The recorder's comparison covers all 83.

Spread. A second run of the five runs gave the same bytes for every sample file and every report (`cmp` of each pair; `sha256sum` opens `4cdb28d647ea5a7e` for `tip.v1.tsv`, `ea0dbc8f3e50839b` for `tip.v2.tsv`, `01a979a59aa7f7b4` for `pinned.v1.tsv`, `09c7281493fa7ac8` and `e4d65a5992181272` for the scripted provider's two). These are counts, not times: the spread of the same build against itself is zero in two runs.

For the statement O4.4: on this host 83 case files, 8 of the 11 shared case files among them, run on the scripted provider and on a real build of the tip, and the two answer every one of their 972 calls alike once handles, keys and revisions are named; the pinned build does the same over its 39 files. Against it: 51 of the 134 files, 3 of the 11 shared case files and 26 of the 64 answer words run on the scripted provider alone or on neither, and a joint result does not say so in the contract's words: it lists the cases not served by name and capability, and names no word that the run drew. Two of this table's five reports carry the same three names of O4.4 (`host_revision` "outside-h465", `build` `d8ffc648…`, `contract_version` 1) and stand for 36 and for 22 of the 64 words (the tip's build under `fixtures-version-2` and under `fixtures`); `bound_versions` and the case list tell them apart, and ticket #2467 will add the case set's digest.

What I would change, each as the smallest step that I can name (the prototype of the first two is in a further request):

1. A standing ledger of the words: one test that runs the two directories on both runners behind the recorder and holds the list of words that are not drawn jointly, each with its reason, so that a word which a landed ticket brings to the real build has to leave the list, and a word added to the contract has to enter the list or be drawn. Today 26 entries; the tickets #2079, #2167, #2443 and #2512 take 17 of them off.
2. The comparison answer by answer over every file that both runners pass, in the place of the seven that the lane's runner carries: it costs no further run where it wraps the two standing runs of the directories on a real build.
3. Two case files for `capture` and for a `write` of `memory` at a lost store, ahead of #2079 and #2167, so that the first build that serves either is held to `unavailable` there.

What a pass leaves unestablished: one host, a debug build of the tip, two runs; the files in the loader's order alone (h427 took other orders); the words as the contract crate decodes them at the provider's interface, not the bytes of a line; a word that is drawn says nothing of every road to it (the crosses of `crosses.tsv` say more, and each still stands for one or a few files); the 64 are my reading of `answer.rs` and stand in `defined.tsv` to be checked; and the search for tests outside the case files was a search, not a run.
