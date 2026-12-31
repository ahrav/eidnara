OUTSIDE use: a client's program in a gateway's place fails four of version 2's files on a real build when it serves on behind its gateway's end, as the tree's example does and the contract's client rule says

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841`, branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** As a host team whose client is a program, I wrote that program in TypeScript under Bun from three published texts alone (the README's paragraph "A client that is a program, in any language, runs through `ThroughProgram`", `docs/portable-contract.md`, the page of `ThroughProgram`): `outside/h414/second/filter.ts` on the branch. Then I stood it in a gateway's place on a real build of the tip, as the README's sentence at lines 1349 to 1356 has it ("The same program stands in a gateway's place behind a launcher of your own, which `BuildProvider::new` takes in a `Launch`"), and ran version 2's directory, which the README says the program road carries since #2574 ("In the crates of the default branch it carries version 2's cases too, within the limits that its page lists").

**What I saw.** The build is `target/debug/eidnara-host` of `48b3349841` (`--version`: `sha256: 8b58f607…4ee3`), started as the daemon crate's own lane starts it (development payload, test seeder for `gateway --seed`).

```
$ outside/h414/second/cell.sh version-2 tip-place interface <records>
passed=false cases=83 pass=37 fail=4 not_served=42 listed_but_not_served=0 contract_version=1 bound_versions={1, 2} …
```

The same build at the interface and through `ThroughProgram` with the same program: `pass=41 fail=0 not_served=42`. Three whole runs in the gateway's place gave 37 and 4 each time, and three runs of the four files alone gave `pass=0 fail=4` each time (33 s a run against 3 s at the interface). The four, with the words of the report:

| file | step | reason |
| --- | --- | --- |
| `coverage-of-each-source.json` | 13 | `the provider failed: the gateway's output ended before it answered` |
| `end-of-a-binding.json` | 24 | `a source is reported denied exactly where the binding does not allow Find on it` |
| `end-of-an-alias.json` | 37 | `a source is reported denied exactly where the binding does not allow Find on it` |
| `reach-refused-sets-nothing.json` | 23 | `the provider failed: the gateway's output ended before it answered` |

Each of the four holds a step `{"store":"unavailable"}`, behind which the real gateway ends with its daemon. My program's own record of one run of the four (`records/walk/four.tip-place.1.filter.log`, 68 lines) shows what it then did: 2 Finds and 1 Read answered by the client's own `unavailable` behind the end of the gateway's output, and 2 `reach` lines with no answer, behind which the program ended. That is the contract's client rule, `docs/portable-contract.md` line 1315: "When the gateway's output has ended and no such line answers them, it answers every pending Find and Read `unavailable`, and every later one too; a pending Bind, `reach` or `end` returns the client's own outcome that the gateway gave no answer". It is also what the one example that the page names says of itself, `crates/portable-conformance/examples/client_filter.rs` lines 13 to 18: "so the filter keeps serving behind a gateway that ended for a lost daemon".

The case files expect something else there: `denied` for the sources that the ended binding did not reach, and a `reach` answered `denied`. At the interface those answers come from the build provider and not from the build: `crates/portable-conformance/src/build_provider.rs` line 131, "Behind a gateway that ended with its daemon the provider answers in its place". It can do that only once it sees its gateway end. A program that serves on in the gateway's place hides that end from it.

**The second reading passes.** With one change, the program ends where its gateway's output has ended, with that gateway's status, and answers nothing behind it (`H414_END_WITH_GATEWAY=1`, 5 lines of `filter.ts`):

```
$ H414_END_WITH_GATEWAY=1 outside/h414/second/cell.sh version-2 tip-place interface <records>
passed=true cases=83 pass=41 fail=0 not_served=42 …
```

1 whole run and 2 runs of the four files (`pass=4 fail=0`, 3 s each). Under that reading the release's directory passes in the gateway's place as before (42 and 9 on the tip, 39 and 12 on the pinned build of release 1 behind the README's launcher), and both directories pass through `ThroughProgram` on the scripted provider, plain and with every variation, and on the tip.

**Where the documents stop.** The README says of the gateway's place: "There the program ends as a gateway ends, with 0 at the end of its input and 1 behind a lost daemon" (line 1354; the page's last bullet and `lib.rs` line 94 say the same). That sentence can be read as the status at the end of the input, which is how the example reads it ("The filter keeps serving there, and at that gateway's close it exits with 1", `crates/daemon/tests/portable_build.rs` lines 3889 and 3890), or as the moment of the end. Only the second passes version 2's four files. The page's limits name three of the four files, but under the other road: its fourth bullet is about `ThroughProgram` between the suite and a provider, where my program passed them (4 runs), and its bullet on the gateway's place names no file. No lane of the tree runs version 2 in a gateway's place: `the_release_cases_give_the_same_results_through_a_client_that_is_a_program_in_a_gateway_s_place` (line 3893) runs the release's directory with `client_filter`, and `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build` (line 3963) runs `ThroughProgram` with `env` in the client's place and leaves three of these four files out.

**For the statement O4.4.** A host whose client stands in a gateway's place gets a red joint result on four of the 41 files of version 2 that the real build serves, with no fault of the build, the contract or the client's rules, and the two reasons name neither the program nor the end of its gateway. None of the 11 shared-case files is among the four.

**What I would change.** One sentence in the README's paragraph and in the page's last bullet: in a gateway's place the program ends when its gateway's output ends, with that gateway's status, and writes no answer of its own behind it, since the build provider answers in an ended gateway's place; a program that serves on by the client rule fails `coverage-of-each-source`, `end-of-a-binding`, `end-of-an-alias` and `reach-refused-sets-nothing`. Or the other way round: let the four files, or the build provider behind a gateway that answers `unavailable` to every source, take the client rule's answers. And a lane that runs version 2's directory with a client in a gateway's place, which would have shown it; `filter.ts` or a version 2 form of `client_filter` could serve.

**Records.** `outside/h414/records/walk/` on the branch: `version-2.tip-place.interface.json`, `.2.json`, `.3.json` (37 and 4), `four.tip-place.{1,2,3}.json` with `.filter.log`, `four.tip-place.ends-with-gateway.{1,2}.json`, `version-2.tip-place-ends.interface.json` (41 and 0), each with its launcher's text. The runs of record are under `records/run-1` and `records/run-2`, cells `version-2.tip-place.client` and `version-2.tip-place.client-ends`.

**Added at 07:27 UTC.** The counts since this was filed, each whole run of version 2's directory in a gateway's place: with the program that serves on, 37 passed and 4 failed in 8 runs of 8 (6 on the debug build of the tip, 2 on a release build with the production payload of the README's Install, `records/package-run-1` and `-2`); with the program that ends with its gateway, 41 and 0 in 6 of 6 (4 and 2). The same four files, steps and reasons each time. The words that I would change stand as a prototype on the branch, `c74ed9fd69` (the README's paragraph and the page's last bullet, no code; `OUTSIDE-use-prototype`).
