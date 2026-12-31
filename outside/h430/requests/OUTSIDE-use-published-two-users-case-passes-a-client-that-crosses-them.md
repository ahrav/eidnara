OUTSIDE use: the one published case of two users in a workspace passes a client that gives one user's Find answer to the other

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, default branch at `d52946016b`, 31 December. On the road that the README gives a second host's client (`ThroughProgram`), I asked whether the published case files tell a host that crosses two users from one that does not. For the first of the owner's six cases they do not: the one file in which a second user must not find the first user's own note passes through a client that hands it over.

**The client at fault.** `client/relay-leaky.ts` (79 lines) is my sound client (`client/relay.ts`) with one fault that a host of several users can have: it keeps each Find answer in a file named by the query, the sources and the limit alone, and answers a later Find of the same three from that file, whichever binding asks. The handle is no part of the name. Each run gets an empty directory for the files.

**What I saw.** `fixtures-version-2/own-note.json` is the file that carries probes 1.1 to 1.3 of the repository's isolation target (alice's own note, which bob neither finds nor reads). Alone in a directory, through the client at fault:

| command | answer, word for word |
| --- | --- |
| `run.sh pub-own-note-scripted-v2-through-leaky scripted-v2 cases/pub-own-note /usr/bin/bun run client/relay-leaky.ts <dir>` | `passed=true bound_versions=[1,2] cases=1 pass=1 fail=0` |
| the same on the tip's debug build (`pub-own-note-dev-through-leaky`) | `passed=true bound_versions=[1,2] cases=1 pass=1 fail=0` |
| the same on the build that the README's Install block makes at the tip (`pub-own-note-tip-through-leaky`) | `passed=true bound_versions=[1,2] cases=1 pass=1 fail=0` |

The cause is in the file: alice's Find (step 7) asks `"limit": 5` and bob's (step 12) asks `"limit": 1` of the same query and sources, so the two users never send one Find, and a host that answers bob from what it answered alice is never asked to.

**One number turns it.** `cases/own-note-one-find/own-note-one-find.json` is the published file with bob's limit set to 5 and nothing else changed (`diff` of the two files' steps: one line). Bob's expectation still holds on a sound provider, since he may see one record:

| command | answer |
| --- | --- |
| through the client at fault, scripted provider (`own-note-one-find-scripted-v2-through-leaky`) | `pass=0 fail=1`, `fail step=12 a result is hidden or retired, past a field's bound, or lies in a workspace the binding does not reach by the result's source` |
| through the client at fault, the tip's debug build and the README's build (`own-note-one-find-dev-through-leaky`, `own-note-one-find-tip-through-leaky`) | the same line, step 12, on both |
| through the sound client, on all three (`own-note-one-find-*-through-relay`) | `pass=1 fail=0` |

My own file for the case, `cases/c1/two-users.json`, in which alice, bob and a third user send one Find, fails through the client at fault at step 11 with the same reason, on all three providers, and passes through the sound one.

**The change that keeps what the file holds (added at 11:58 UTC).** Bob's Find at limit 1 has a reason of its own: alice's own notes are newer than the shared one, so at limit 1 the file holds that a note bob may not see takes no place from one he may see. That Find should stay as it is. `cases/own-note-one-more-find/own-note.json` is the published file with bob's Find sent once more at alice's limit behind his own: one step more, 26 for 25. Through the client at fault it fails at the added step, on the scripted provider and on the README's build of the tip (`own-note-one-more-find-scripted-v2-through-leaky`, `own-note-one-more-find-tip-through-leaky`: `fail step=13`, the same reason). Through the sound client and at the interface it passes on the scripted provider, on the README's build of the tip and on the debug build (`own-note-one-more-find-*`: 5 runs, 5 pass).

**How the whole published set stands against the same fault.** Each of the 134 files alone, on the scripted provider with `write`, through the client at fault, with a directory of its own (`leaky-sweep.sh`, `runs/leaky-sweep.tsv`): 53 fail and 81 pass (21 of 51 of version 1, 32 of 83 of version 2). The set as a whole catches this host: `pair-no-directory`, `pair-equal-directories` and `pair-one-mapped` at step 25, `identity-project` at step 14, `workspaces-that-read-alike` at step 8, `principals-that-read-alike` at step 7, `end-of-a-binding` at step 10, `end-of-an-alias` at step 17, `shared-case-3-fresh-run-behind-an-end` at step 11. Of the 18 files that I laid against an isolation probe or a case, 11 fail and 7 pass it: `own-note` (two users), `author-of-a-note` (two users, a note to the workspace), and `bind-second`, `denied`, `read-restart`, `four-workspaces` and `sources-not-reached`, in none of which two people send one Find. So a second host that runs the published files one case at a time, as a developer does who works on "two users", sees `pass` for the one file of that case.

**The reason's words.** Where the fault is caught in the two-users case, the reason reads "a result is hidden or retired, past a field's bound, or lies in a workspace the binding does not reach by the result's source". The result at hand is none of the three: it is a live note of the binding's own workspace that another principal wrote for itself. The page of `Provider` says that such a memory "is one the binding does not reach"; the reason says "a workspace the binding does not reach", and it names no record.

**Where it stands.** `crates/portable-conformance/fixtures-version-2/own-note.json`, steps 7 and 12; the reason in `crates/portable-conformance/src/suite.rs`. The provider side is not in question: `own-note` passes at the interface on the scripted provider and on both builds of the tip, and so does the changed file.

**What it means for O2.7.** For the statement: nothing here shows a build that crosses two users. Against it, for a second host: the published check of "two users" in one workspace passes a host that crosses them on an equal Find, so a pass through a client program says less about the two users than it reads.

**What I would change.** (1) In `own-note.json`, send bob's Find once more at alice's limit, one step, beside the Find at limit 1 that it has; the file then holds a host to answering each binding for itself, keeps what it held, and still passes on every sound provider I ran. (2) In the reason, name the memory, and add the fourth cause: "or is another principal's own". I changed neither file in the crate.

**Limits.** One fault model (a cache named by query, sources and limit); another host fault may be caught or missed by other files. One run a cell. `ThroughProgram` starts one program for each gateway, so a fault that lives in one process's memory cannot cross gateways on this road at all; a file was the way to make the fault reach.

**Added at 12:10 UTC: the change as a prototype commit, and where the step has to stand.** Commit `340f656ba3` on the branch `eid-outside/eid-1/outside-h430-usability` adds bob's Find at alice's limit as the last step of `crates/portable-conformance/fixtures-version-2/own-note.json` (26 steps for 25, one line of the file). It stands last and not behind bob's own Find, because two tests of the crate name steps of this file by their numbers: with the step in the middle, `cargo +1.98 test --locked -p portable-conformance` fails in `tests/version_2.rs` (`the_loader_holds_an_own_memory_to_its_reader`: "/steps/14/read/expect: step 14: content names the memory read at its latest pair"; `each_case_of_version_2_fails_on_a_provider_with_one_planted_fault`: "MapsOnVersion1 at step 17: Fail { step: Some(18), …"; `runs/prototype-own-note-step-in-the-middle-conformance-tests.log`). With the step last: the crate's whole suite passes (`runs/prototype-own-note-conformance-tests.log`, exit 0), the daemon crate's eight tests that run version 2's cases on its gateway and on a real build pass (`Summary [  61.658s] 8 tests run: 8 passed (1 slow), 8450 skipped`, `runs/prototype-own-note-daemon-tests.log`), the file passes at the interface on the scripted provider, the README's build of the tip and the debug build, and through the sound client on the first two, and through the client at fault it fails at the added step (`fail step=25`, the same reason) on the scripted provider and on the README's build of the tip (`own-note-at-the-end-*`). The commit opens no pull request; it is there to be taken or left.
