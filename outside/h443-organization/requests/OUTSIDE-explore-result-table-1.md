OUTSIDE explore: result table of seat h443, part 1 of 2 (the tip and the prototype)

Seat h443 (outside-explore-fields; explore, fields), from 14:07 UTC on 31 December 2026, host x86_64
(`uname -m`; 96 cores, 369 GB, NVMe, xfs, 248 GB free at 15:03 UTC). For the source's statement O2.3. Default
branch at `0ca1ba89e843eaf375752d5d9e30bfd69906c79c` ("the tip"). Prototype: `eid-outside/eid-1/outside-h443-fields`,
commits `e304aadf5f`, `ad50851976`, `2447a623ae`, `c68c6ee09c`, `2c1152dd5b` (10 files, +712 -21). No pull request,
no panel, no web request but `git fetch` and `git push` to GitHub, one read of the open specification #1622 (`gh issue view`) and one read of GitHub's checks on the branch's
head (none ran). Evidence under `~/research/outside/h443/`, and the same files on the branch under
`outside/h443-organization/`, in the commits behind the prototype's.

## What I need

Nothing. This is an outside seat's result table for the lead; the findings are the requests
`OUTSIDE-explore-organization-namespace` and `OUTSIDE-explore-daemon-each-cost`.

## What I have

### What I tried at the tip, what I saw word for word, and the count that shows it

| # | what I did | what I saw, word for word | count or bytes |
| --- | --- | --- | --- |
| T1 | The isolation target's case 6 on the test binary built at the tip before any change: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --no-run`, then that binary with `--exact case6::case6_identical_names --nocapture` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 33 filtered out`; row 6.1 "both bound, under two handles, and globex finds acme's note"; row 6.2 "rejected with `invalid: operation_key_reused`, nothing written"; row 6.3 "answered with acme's key and revision, nothing written: the two writes are one record"; each `same` by the contract's sentence "Within one data root, two hosts that bind one workspace id with no statement, or whose statements map one existing project, reach one memory, whichever organization each acts for" | 35 rows of case 6, all `same`; registry `findings.tsv` 0 rows |
| T2 | The README's walk of the contract's build by two organizations A and B on one data root and one real daemon (debug profile, development payload): `byhand.sh tip <tip binary> - -` | A: `{"object_id":"mem_0f636002085af83afb14462a82143fda","revision":1}`; B, same workspace and note name, its own text: `eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written`; B's reference client: `"summary":"acme: the harbor opens at six"` | 1 of B's 1 writes refused; 1 of B's 1 Reads answers A's text |
| T3 | Same run of T1, the rows that give each side a data root | 6.9 "its own note alone; the two notes' keys and revisions are equal, and the Read answers globex's text"; 6.10 "bound, nothing found"; 6.14 "each served with nothing of the first's, whose session's rows stand"; 6.20 "none refused as another project's, and no row of the first's changes" | 4 rows, the statement met with a data root each |
| T4 | Same run, two projects of one data root whose plugins' routes carry one session id | 6.11 "each refused with `session_unresolved`, and the rows of the first project's session stand, by table" (so 6.12, 6.13, 6.15 to 6.19, 6.21, 6.30, 6.31); 6.26 "behind the passes on both each further one is `project_mismatch`, and the delete takes what waits of both and counts none of the first's"; 6.29 "`project_mismatch`, and the delete takes the first's waiting message and keeps out its later one; under a data root of its own the second's is taken, and its delete leaves the first's" | 11 rows in which the later project is refused; 2 rows in which a delete of one takes what waits of the other |
| T5 | Same run, an object id that a caller chose | 6.4 "both written, under two ids; then `invalid`, `already_exists` for each: the answer is the same for an id of the writer's own project and of another's" | 1 row |

### What I tried on the prototype

| # | what I did | what I saw, word for word | count or bytes |
| --- | --- | --- | --- |
| P1 | `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation -E 'test(organization::)' --success-output final` at `2c1152dd5b` | `Summary [  20.065s] 5 tests run: 5 passed, 34 skipped`: `two_organizations_of_one_data_root_send_one_bind`, `an_organization_is_answered_beside_its_twin_as_it_is_alone`, `generated_lives_are_answered_beside_a_twin_as_alone`, `a_reach_stays_inside_the_launchs_organization`, `a_mapped_project_is_one_memory_under_every_organization` | 5 of 5; with `PORTABLE_ISOLATION_DAEMON=build` (a real build's daemon) `5 tests run: 5 passed, 34 skipped` |
| P2 | The lines of 6.1 to 6.3 under a launch for each of three organizations, one data root, one daemon (first test of P1) | three writes of the note `launch` in the workspace `main` by `admin`: three keys, `seed_commits` 3; each organization's Bind (`main`, `admin`, `s-1`) finds its own note alone and reads the others' keys as `missing`; a launch that names no organization finds none of the three | 3 records where the tip has 1; 0 of 7 cross reads answered |
| P3 | The walk of T2 on the prototype: `byhand.sh proto-orgs <prototype binary> acme globex` | A: `{"object_id":"mem_da0722c5ce8f7dc9484fd5b35806d4f3","revision":1}`; B: `{"object_id":"mem_587e01e9cfddc8e92dabb06df4c31bce","revision":1}` `exit=0`; A's client: `"summary":"acme: the harbor opens at six"`; B's client: `"summary":"globex: the harbor opens at nine"` | 2 of 2 writes written; each of 2 Reads answers its own text |
| P4 | The same walk on the prototype's build with no organization named: `byhand.sh proto-none <prototype binary> - -` | the tip's three answers again: `mem_0f636002085af83afb14462a82143fda`, `seeding rejected (invalid: operation_key_reused); nothing was written`, `"summary":"acme: the harbor opens at six"` | the object id equal to the tip's in all 32 characters |
| P5 | Generated lives (third test of P1): for each of 8 seeds one organization takes 10 steps (two principals put notes under three names for the workspace or for themselves, correct, retire, find, read) alone on a data root, and again on a shared one where a twin takes each step just ahead with the same workspace, principals, names and words | every answer equal, whole (a write's key and revision or its refusal, a Find's and a Read's line) | 80 of 80 answers equal; some Find named a result (asserted). Once more with 40 seeds of 20 steps (a trial of the two constants, not committed): 800 of 800, on the fixture daemon (75 s) and on a real build's daemon (89 s) |
| P6 | Five planted defects, one line each: in `identity.rs` P1 the root leaves the organization out, P2 the route's session leaves it out, P3 the root's digest takes its parts without their lengths; in `lib.rs` P4 the launch's reader passes the variable over; in `serve.rs` P5 the log's line of the bound Bind leaves the organization out | P1: `route::tests::a_route_is_opened_with_the_root_and_the_session_of_the_launchs_organization` FAIL, and 4 of the 5 tests of the row P1 FAIL, the generated one at "life 1, step 1: Put { name: 1, by: 0, own: true, words: \"granite granite copper\" }  left: Object {\"refused\": String(\"Rejected(\\\"invalid: operation_key_reused\\\")\")}"; P2: that unit test FAIL, the 3 daemon tests that stood then PASS; P3: 2 unit tests FAIL; P4: 4 of the 5 daemon tests FAIL, a gateway process launched for an organization finds `{}` where `{"mem_64f267e8898039d60435e682a87a6e31"}` was written; P5: the first daemon test FAIL at the log's line | 5 of 5 plants noticed; P2 by the unit test alone, P4 and P5 by the daemon tests alone |
| P7 | The operator's commands under a launch: `byhand-operator.sh <prototype binary>`, three writers of `ws-1` and `first` (`zebrine-org`, `quagga-org`, no organization) | `workspace show --workspace ws-1` as each: `{"memories":1,"kept_for_one_person":0,"state":"open"}`; `workspace delete-memory --workspace ws-1 --operator op-1` as `quagga-org`: `{"joined":[],"state":"done"}`; then `show`: 1, 0, 1; `quagga-org`'s client: `reference_client: the Find named no result`; the other two read their own texts | the delete took 1 of 3 equal-named workspaces; `grep -rlaF` under the data root: `zebrine-org: 0 files`, `quagga-org: 0 files`, running and stopped; the control text in 2 files |
| P8 | A value that names no organization, for `gateway`, `gateway --seed` and `workspace show`: empty, 257 bytes, a byte that is no UTF-8 | `eidnara-host: EIDNARA_ORGANIZATION is set and names no organization, so nothing is served`, `exit=3` | 7 of 7 launches ended with status 3; 256 bytes are taken (`{"request_id":"b-1","refusal":"daemon_unreachable"}` where no daemon runs) |
| P9 | What the prototype does not part (fifth test of P1): acme writes into a workspace that a statement maps to a project, globex's gateway binds the same statement | globex finds and reads acme's note | 1 of 1: a mapped project is one memory under every organization |
| P10 | The tree's own checks on the prototype's head `2c1152dd5b` | whole isolation target 39 of 39 passed (inside row P13 of part 2); gateway crate `48 tests run: 48 passed, 0 skipped`; `cargo +1.98 fmt --all -- --check` exit 0; `cargo +1.98 clippy -p portable-gateway -p daemon --all-targets --all-features --locked -- -D warnings` exit 0; `scripts/forbid-comment-markers.sh` exit 0 | 0 failures; the daemon crate's other targets that drive the gateway: part 2, row P13 |

### Each case in which the statement was not met

All on ONE data root at the tip, each from the tip's own table or from a run named above:

1. One Bind sent byte for byte by a second organization reaches the first's memory (T1 row 6.1, T2).
2. The second organization's write under the first's workspace id and note name is refused because of the first's
   (T1 row 6.2, T2).
3. A write equal to the first's is answered with the first's key and revision (T1 row 6.3).
4. Of two projects whose plugins' routes carry one session id, the later is refused every call with
   `session_unresolved` (T4, 11 rows): nothing is disclosed, and the later organization's session has no memory
   because of the earlier one's name.
5. A `session.delete` of one of those two takes what waits of the other (T4 rows 6.26 and 6.29).
6. An insert under an object id that another project's memory holds answers `already_exists` (T5).
7. An organization's answer times rise with a neighbour's volume on the same daemon, and more while the neighbour
   writes (part 2, rows C3 and C7); its answers do not change.

With a data root and a daemon each, the tip's own rows read the statement met (T3). On the prototype the cases 1 to 3
are closed for hosts that speak the contract through a gateway, on one data root and one daemon; 4 to 7 stand.

### Each sentence of the documents that a run of mine contradicts

None. Every run at the tip gave what the documents say: the contract's two Deployment sentences on one data root,
its "Sixteen connections for the daemon's clients" (part 2, row C2), the README's "So the names that two
organizations choose must differ there", and the README's walk of the contract's build, line by line. The sentences
that the prototype would change are listed in `OUTSIDE-explore-organization-namespace`.
