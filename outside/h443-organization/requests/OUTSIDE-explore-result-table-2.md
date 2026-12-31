OUTSIDE explore: result table of seat h443, part 2 of 2 (the cost, the limits, the decisions, what remains)

Seat h443 (outside-explore-fields), for the source's statement O2.3. Part 1 is `OUTSIDE-explore-result-table-1`.

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

### What I measured (rows C: the release build of the tip under its production payload, three repetitions unless said), and five more runs on the prototype (rows P11 to P15)

| # | what I did | what I saw | count or bytes |
| --- | --- | --- | --- |
| C1 | `cost.sh each K` and `cost.sh one K` for K = 1, 2, 4, 8: K organizations with equal names as the documents prescribe (K data roots, K daemons) against one daemon with a launch for each organization; every organization writes one note, holds one bound gateway and sends one Find | every Find named its own one note in every row; a daemon each: 139,285 kB of daemon Pss for one organization, 1,059,863 kB for eight; one daemon: 139,741 kB for one, 140,997 kB for eight | each further organization: 131,511 kB, 706,988,100 bytes of disk, 2.5 s of start, 10 threads, 32 descriptors with a daemon each; 1 thread, 14 descriptors, 32 kB of resident shared memory, 209,531 bytes on one daemon. Spread of one build against itself: Pss of one daemon 132,833 to 143,324 kB |
| C2 | `cost.sh one 16` and `cost.sh one 20`, once each | sixteen organizations bound at once; of twenty, sixteen bound and four answered `daemon_busy` after about a second each | 16 of 16; 16 of 20, 4 `daemon_busy`; the contract: "Sixteen connections for the daemon's clients" |
| C3 | `neighbor.sh` and `neighbor-control.sh`: organization A's 50 Finds that match and 50 that do not, by the gateway's own `duration_us`, while a neighbour writes 2,000 and 10,000 notes that hold A's word, on A's daemon and on a daemon of its own | matching Find, middle of 50, three repetitions, in microseconds: no neighbour 535, 550, 476; neighbour of 10,000 on A's daemon 664, 628, 632; neighbour of 10,000 on its own daemon 475, 503, 505 | +0.10 ms at 2,000 and +0.11 to +0.14 ms at 10,000 on one daemon; no rise with a daemon each; the same rise where the neighbour's notes do not hold A's word (`neighbor-other-word.sh`: 519, 525, 537 with none; 629, 661, 647 at 10,000); 540 of 540 matching Finds on A's daemon named A's note alone in each of the three runs |
| C7 | `neighbor-during.sh same` and `own`, three repetitions each: A sends one matching Find every 50 ms while the neighbour writes 10,000 notes (eight writers, about 70 s), on A's daemon and on a daemon of the neighbour's own on the same host | on A's daemon the middle of A's Finds reads 1,494, 1,522, 1,513 microseconds and 95 of 100 read 2,469, 2,481, 2,420; with a daemon each 999, 1,004, 986 and 1,182, 1,253, 1,200; every answer `complete`, `current`, A's one note | 4,207 of 4,207 and 4,128 of 4,128 answers unchanged; +0.5 ms at the middle and twice the time at 95 of 100 on one daemon |
| C4 | The trace of one idle daemon, read every 2 s for 70 s | Pss 164,796 kB to 14 s, 137,396 kB at 16 s, 144,396 kB at 70 s; threads 10, then 8 or 9 | the reason the table reads memory at 40 s |
| P11 | More of the operator's road on the prototype, two organizations with equal names on one data root and one daemon (debug profile): `byhand-operator2.sh <prototype binary>` | the one erases by the other's key: `eidnara-host workspace: no memory of that workspace has that key where this command reaches; nothing was written`, and the other's client still reads `"summary":"the quagga harbor opens at nine"`; the one archives `ws-1`: `{"state":"archived","at":"2026-12-31T15:38:28Z"}`, its own client `reference_client: the Find named no result`, the other's `workspace show` `{"memories":1,"kept_for_one_person":0,"state":"open"}` and its client its own text; the one exports: `{"records":1,"revisions":1,"retired":0,...,"state":"written"}`; the other's export: `archive the workspace first; nothing was written`; the one restores and reads its text again | the export's 3 lines hold the one's text once, the other's text 0 times and the other's key 0 times; 0 of 5 acts of the one changed an answer of the other |
| P12 | The conformance cases under a launch for an organization: one line added to the launch of the daemon crate's real-build provider, `("EIDNARA_ORGANIZATION".into(), "acme".into())` in `Build::launch` of `portable_build.rs` (a trial, not committed), then `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_build --no-fail-fast` | `Summary [ 241.288s] 58 tests run: 54 passed (2 slow), 4 failed, 0 skipped`; passed among others `every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve`, `every_case_of_version_2_that_a_real_build_serves_passes_on_it`, `every_reach_case_passes_on_a_real_build`, `generated_sequences_answer_alike_on_the_scripted_provider_and_a_real_build`; the 4 that failed each start a reader of their own outside the provider's launch, which names no organization: `{"request_id":"f-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` where the seeded memory was expected | the 51 case files answer under an organization as under none; 4 of 4 failures are readers that name no organization |
| P13 | The daemon crate's targets that drive the gateway, at the prototype's head `2c1152dd5b`: `--test portable_gateway --test workspace_lifecycle --test portable_release_root --test portable_gateway_runtime_paths --test portable_gateway_other_build --test portable_build --test portable_isolation`, and the crates `portable-gateway`, `portable-conformance`, `portable-contract` | `Summary [ 372.097s] 681 tests run: 681 passed (4 slow), 1 skipped`; `Summary [  24.990s] 680 tests run: 680 passed, 0 skipped` | 0 failures in 1,361 tests |
| P14 | Equal names and equal text: two organizations of one data root and one real daemon (debug profile) write the text "the harbor opens at six" under `ws-1` and `first`, each reads it once, and the second runs `workspace delete-memory`; beside it the same with two texts: `byhand-equal-text.sh <prototype binary>` | in both cases the delete first answers `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and at its eleventh try `{"joined":[],"state":"done"}`; behind it the first's `workspace show` reads `{"memories":1,"kept_for_one_person":0,"state":"open"}` and its client its text, the second's `{"memories":0,...}` and `reference_client: the Find named no result` | the delete's answers and its 11 tries are the same with equal text as with another text; 1 run each |
| P15 | The gateway's log under a launch for an organization and under none: `byhand.sh proto-orgs-log <prototype binary> acme -` | `{"event":"answered","request_id":"c1","outcome":"bound","duration_us":7902,"wait_us":703,"data_root":"/data/tsw/tmp/h443.hxwF8f/bh/proto-orgs-log/data","organization":"acme"}`; for the launch that names none the same line with no member `organization` | 1 line of each gateway's log names the organization, the bound Bind's |
| C6 | A first start against a second, and a generation placed ahead of the start (`cost/generation-trial.txt`): three fresh data roots with the generation directory of a started root placed under `eidnara/lifecycle/generations/` as hard links, as a reflink copy and as a plain copy, then `start`; then six starts of a root that was started before | each first start `exit=0`, 2,530 to 2,560 ms, `disk used grew by 707170304 bytes` (707,190,784 for the other two), and the model file a new inode with 1 link: the start replaced what was placed; second starts 345 to 349 ms | 3 of 3 placed generations replaced by a copy; 6 second starts within 4 ms; about 2.2 s of the 2.5 s of a first start go with the copy |
| C5 | Where the bytes of a data root stand, on a root of `cost.sh each 8` | `1 links, inode 629423883, 596392315 bytes: /r1/eidnara/lifecycle/generations/c9a9134c.../payload/model/gte-modernbert-base-f32/model.onnx`; `1 links, inode 612513774, 80645304 bytes: .../payload/bin/eidnara-host` | 674 MiB of each data root are a copy of the payload, a file of its own for each root |

The whole table by count of organizations, with the spread, stands in `OUTSIDE-explore-daemon-each-cost`.

### What a pass leaves unestablished

- The contract's whole rule names an operating-system user for each organization. This seat has one login; neither
  the cost of a user each nor the reach of one user into another's data root was run.
- The prototype parts names, not authority: whoever may launch a gateway as the daemon's user may launch it for any
  organization, as that user may name any data root today. No run tried to cross that line, since the documents
  already give it up ("every process that runs as the daemon's user can read the daemon's key").
- No plugin ran. Pi's and OpenCode's routes are not launched by a gateway and are untouched by the prototype; the
  rows of T4 are the tip's own.
- `write` and `capture` through the gateway are denied at the tip, so what they would key by the session was not
  run; the session's digest under an organization is held by a unit test alone (P6, plant P2).
- The generated lives are 8 seeds of 10 steps through the seeding function, Bind, Find and Read; they compare
  answers, not times. Times are C3 alone: one size of store, one query word, one host.
- The cost rows are idle daemons with one note each, started by the README's walk of the contract's build, with no
  embedding lane loaded; sixteen and twenty organizations were run once.
- Of the daemon crate's 154 test targets, seven were run on the prototype (row P13), those that drive the gateway; the others were not run. A run of all of them was begun and ended by me at 105 GB of free disk, since each test binary takes about 1 GB; the tree was cleaned back to 235 GB free.

### Decisions I took, each with its reason

1. Base. The checkout stood detached at `ec3143933c`, 8,475 commits behind the default branch. I took the default
   branch's tip `0ca1ba89e8` as the place my branch is cut from, since the goal names the head of the base branch as
   the system.
2. Host. `uname -m` says x86_64; the session's text says aarch64. Every figure is of x86_64.
3. Where the organization is said. An environment variable of the launch, not a member of Bind: a request line can
   come from a tool caller, a launch cannot ("A host sets the directory and the statement from its own trusted
   configuration, never from a tool caller's input"), and no request shape of release 1 or of version 2 changes.
4. A launch that names no organization keeps today's digests. The other choice, a new digest for everyone, would
   move every stored workspace; this one changes nothing for a host that sets nothing.
5. A mapped project stays one memory under every organization. Refusing a mapped Bind under an organization would
   close the gap by taking the statement away from such hosts; I left the tip's answer and held it in a test (P9).
6. A value that is set and names no organization ends the launch with status 3. Going on would put that host into the
   memory of the launches that name none.
7. The session's digest takes the organization though no answer at the tip shows it, because the contract keys
   `capture`'s parts and a `write`'s receipt by "the same workspace, principal and host session".
8. Cost is read on the tip's release build under its production payload, at 40 s of a daemon's age, by Pss.

### Further avenues, one line each (none taken)

- A marker in the data root's managed directory, as the seeding marker is one, under which a launch that names no
  organization serves nothing: the default namespace then cannot be reached by an oversight (P4 shows that it is
  reached with no word today, as a launch without `XDG_DATA_HOME` reaches the default root).
- The organization as a member of the daemon's route identity, beside the principal: a plugin's route and a mapped
  project could then be parted too (T4, P9), and the daemon could bound connections by organization, as a kernel
  pairs its namespaces with control groups (C2: one organization can hold all sixteen). The place for it is the route's
  admission, once: `session_id` stands 2,443 times in 88 files of `crates/daemon/src` and `project_root` 454 times in
  50 (`rg -c`), where the gateway holds both names in two digests.
- One store of generations beside the data roots, or a link in place of the copy: 706,988,095 bytes and about 2.2 s
  for each further data root of one build today (C5, C6). An operator cannot get it by hand: a generation placed
  ahead of the start, as hard links, as a reflink copy or as a plain copy, is replaced by a copy (C6).
- The neighbour's volume in an organization's answer times (C3), between two workspaces as well: it does not come
  from the neighbour's rows that hold the query word; where in the one store the 0.1 ms
  comes from was not looked for.

### One bound that I crossed by error

At 16:44 UTC one shell line of mine ended in `python3 --version >/dev/null 2>&1; true`, typed by mistake behind a
read of a request file. It started the system's Python interpreter once to print its version, with its output
discarded, against the lead's bound ("start no Python interpreter, also not to print its version"). Nothing was
written in Python, and no figure, file or step of this seat used it. I name it so that the record is whole.
