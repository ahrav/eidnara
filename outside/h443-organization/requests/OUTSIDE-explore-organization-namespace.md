OUTSIDE explore: an organization on the launch, as a kernel's namespace: one Bind sent byte for byte by two organizations of one data root reaches two memories (prototype; the lines of probes 6.1 to 6.3 turn, 80 of 80 generated answers beside a twin equal the answers alone, and no daemon is added)

Seat h443 (outside-explore-fields), host x86_64, for the source's statement O2.3. Default branch read at
`0ca1ba89e843eaf375752d5d9e30bfd69906c79c`. Prototype: branch `eid-outside/eid-1/outside-h443-fields`, five commits
(`e304aadf5f`, `ad50851976`, `2447a623ae`, `c68c6ee09c`, `2c1152dd5b`; 10 files, +712 -21 lines, about 130 of them production code,
the rest tests). No pull request. This text replaces the one filed at 14:45 UTC, which described the first two commits.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

### What the tip answers, and which sentence makes it the required answer

Inside one data root the product knows no organization. `docs/portable-contract.md`, Deployment: "within one data root
the contract keeps workspaces apart and knows no organization, so a host that serves two organizations gives each a data
root of its own, served by a daemon that runs as a user of that organization alone", and "Within one data root, two
hosts that bind one workspace id with no statement, or whose statements map one existing project, reach one memory,
whichever organization each acts for". README: "So the names that two organizations choose must differ there."
So O2.3 ("two organizations use identical resource names, project paths and session identifiers without interference")
is met by a deployment rule alone: a data root, a daemon and an operating-system user for each organization.

The tree's own probes hold it. Run at the tip on the test binary built before any change of mine
(`cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --no-run`, then the
binary with `--exact case6::case6_identical_names --nocapture`; `test result: ok. 1 passed`), the table's rows read,
word for word:

- 6.1: "one data root: globex's host sends acme's Bind byte for byte (`main`, `admin`, `s-1`) while acme's gateway runs, and looks for a launch note | both bound, under two handles, and globex finds acme's note"
- 6.2: "one data root: globex writes its own note under the name `launch`, as acme did, through the gateway's seeding function | rejected with `invalid: operation_key_reused`, nothing written"
- 6.3: "one data root: globex writes a note equal to acme's in name, text and writer | answered with acme's key and revision, nothing written: the two writes are one record"

Each is `same` by the sentence above (`cited.rs`, `ONE_MEMORY`), and the registry `findings.tsv` holds no row.

The same by hand on a real daemon, with the README's own lines (section "The contract release's pinned build": "To see
Bind, Find and Read answer, write one test memory and run the reference client"), taken by two organizations A and B on
one data root: `~/research/outside/h443/byhand/byhand.sh tip <eidnara-host of the tip, debug profile> - -`, output
`byhand/tip.log`:

```
## A seeds the note first
{"object_id":"mem_0f636002085af83afb14462a82143fda","revision":1}
## B seeds the note first, with its own text
eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
exit=1
## B runs the reference client: ws-1 harbor
{"request_id":"c2","results":[{"source":"memory","key":"mem_0f636002085af83afb14462a82143fda","revision":1,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
{"request_id":"c3","outcome":"content","revision":1,"content":{"category":"FACT","summary":"acme: the harbor opens at six","rationale":""},"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace"}}
```

B is refused its own write because of A's name, and B's client is handed A's text.

### The idea from other fields

A kernel does not ask two tenants to choose different names. It resolves every name inside the namespace of the process
that utters it (a mount, a PID or a network namespace), and the namespace is a property of the process that its
launcher set, never an argument of a call. A database does the same with a schema for each tenant inside one instance
(`search_path`), where the alternative is an instance each. The product has the instance each and has no namespace.

The gateway is the one place where a host's names become the daemon's names, and it already derives them by
domain-separated digests (`crates/portable-gateway/src/identity.rs`). So the namespace costs one more input of two
digests. A prefix that the host puts into its workspace id is not this idea: a host that prefixes has chosen different
names, which is the README's rule of today; here the host's lines stay byte for byte and the launch says whose they are.
The open specification #1622 took the other road on purpose (its KTD7: "Organizations are separated by data root (F1,
F2). Under one root, names are kept apart by derivation and no boundary is claimed"). The prototype stays inside that
sentence: it claims no boundary, and adds one input to the derivation.

### The prototype

- The launch carries the organization, as it carries the data root: the environment variable `EIDNARA_ORGANIZATION`
  (`portable_gateway::ORGANIZATION_VARIABLE`), read in one place, `GatewayConfig::launched`, from which
  `eidnara-host gateway`, its `--tools` and `--seed` modes, the six `workspace` commands and the tests' seeder take
  their configuration; `GatewayConfig::with_organization` for the library. No request names it, so a tool caller cannot.
- `organization_root(organization, workspace)`: `/proc/eidnara-workspace/./` and SHA-256 of
  `eidnara.portable.organization.workspace.v1`, then the organization and the workspace id, each behind its length as
  eight big-endian bytes. `organization_session(...)`: `gw-` and SHA-256 of
  `eidnara.portable.organization.session.v1`, then the organization, the workspace id, the principal and the host
  session, each behind its length. The two tags part from today's tags in their eighteenth byte, so no digest of a
  launch for an organization has the input of a digest of a launch for none.
- A launch that names no organization keeps both digests byte for byte: the by-hand run of the prototype's build with
  no organization prints the tip's object id `mem_0f636002085af83afb14462a82143fda`, the tip's refusal and the tip's
  text (`byhand/proto-none.log`).
- A value that is set and names no organization (empty, over 256 bytes, a NUL, no UTF-8) ends the launch with status 3
  and the line `eidnara-host: EIDNARA_ORGANIZATION is set and names no organization, so nothing is served` (7 of 7
  launches tried, of `gateway`, `gateway --seed` and `workspace show`): a gateway that went on would reach the memory
  of the launches that name none.
- The gateway's log names the organization where it names the data root, on the line of a bound Bind and of a tool
  launch and on no other: `{"event":"answered","request_id":"c1","outcome":"bound","duration_us":7902,"wait_us":703,
  "data_root":"/data/tsw/tmp/h443.hxwF8f/bh/proto-orgs-log/data","organization":"acme"}`, and for a launch that names
  none the same line without the member (`byhand/proto-orgs-log.log`). So an operator reads an omitted variable there,
  as the README has it read `data_root`.
- No change of what the daemon serves, of a store, of the wire or of a request line (in the daemon's crate the
  launcher's gateway modes and the tests' seeder alone take the new configuration). The store never holds an organization's name:
  `grep -rlaF` under the data root, running and stopped, finds each of two organizations' names in 0 files, and the
  control text in 2 (`byhand/operator.log`).

### What the prototype answers: the same lines, tip against prototype

By hand on a real daemon (debug profile, development payload), one data root, one daemon, the README's lines sent by
both organizations: `byhand.sh proto-orgs <eidnara-host of the prototype> acme globex`, output `byhand/proto-orgs.log`:

```
## A seeds the note first
{"object_id":"mem_da0722c5ce8f7dc9484fd5b35806d4f3","revision":1}
## B seeds the note first, with its own text
{"object_id":"mem_587e01e9cfddc8e92dabb06df4c31bce","revision":1}
exit=0
## B runs the reference client: ws-1 harbor
{"request_id":"c2","results":[{"source":"memory","key":"mem_587e01e9cfddc8e92dabb06df4c31bce","revision":1,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
{"request_id":"c3","outcome":"content","revision":1,"content":{"category":"FACT","summary":"globex: the harbor opens at nine","rationale":""},"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace"}}
```

| line that both organizations send, on one data root and one daemon | tip `0ca1ba89e8` | prototype, a launch for each organization |
| --- | --- | --- |
| the second's Bind, byte for byte the first's, then a Find (6.1) | finds the first's note | finds its own note alone; the first's key reads `missing` |
| the second's write under the first's name with its own text (6.2) | `invalid: operation_key_reused`, nothing written | written, a key of its own |
| a write equal to the first's in name, text and writer (6.3) | answered with the first's key and revision, nothing written | written, a key of its own (three organizations, three records, `seed_commits` 3) |
| a launch that names no organization sends the same Bind | (the one memory) | reaches none of the three organizations' notes |
| inside one organization, a second text under a used name | `operation_key_reused` | `operation_key_reused`, as before |
| a `reach` that maps an alias to the workspace id `side`, which both organizations wrote under one note name | (one workspace `side`) | finds its own organization's note there and no other |
| 80 generated answers: 8 seeds of 10 steps (two principals put notes under three names for the workspace or for themselves, correct, retire, find, read), taken alone on a data root and again on a shared one where a twin takes each step just ahead with the same workspace, principals, names and words | not comparable: the two are one memory, and the first write behind the twin's is refused | 80 of 80 equal, whole answer by whole answer; 800 of 800 in a trial of 40 seeds of 20 steps, on the fixture daemon and on a real build's (`generated-800/`) |
| the operator's commands under a launch: `workspace show`, `delete-memory`, `erase-record` by the other's key, `archive`, `export`, `restore` | (one workspace) | each acts on its launch's organization alone: behind the one's delete the counts read 1, 0, 1 for the three writers; `erase-record` by the other's key answers `no memory of that workspace has that key where this command reaches; nothing was written`; the export of the one holds the other's text 0 times (`byhand/operator.log`, `byhand/operator2.log`) |

The tests that hold the right column, `crates/daemon/tests/portable_isolation/organization.rs`, in the isolation
target, so the tree's own command runs them:

```
cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation -E 'test(organization::)' --success-output final
        PASS [  11.818s] (1/5) daemon::portable_isolation organization::a_reach_stays_inside_the_launchs_organization
        PASS [  11.973s] (2/5) daemon::portable_isolation organization::a_mapped_project_is_one_memory_under_every_organization
        PASS [  11.977s] (3/5) daemon::portable_isolation organization::two_organizations_of_one_data_root_send_one_bind
        PASS [  12.315s] (4/5) daemon::portable_isolation organization::an_organization_is_answered_beside_its_twin_as_it_is_alone
        PASS [  20.058s] (5/5) daemon::portable_isolation organization::generated_lives_are_answered_beside_a_twin_as_alone
     Summary [  20.059s] 5 tests run: 5 passed, 34 skipped
```

The same five on a real build's daemon (`PORTABLE_ISOLATION_DAEMON=build`): `5 tests run: 5 passed, 34 skipped`.

### What stays as it was for a host that names no organization, and for one that names one

- At the head `2c1152dd5b`, the daemon crate's targets that drive the gateway (`portable_gateway`,
  `workspace_lifecycle`, `portable_build`, `portable_isolation`, `portable_release_root`,
  `portable_gateway_runtime_paths`, `portable_gateway_other_build`): `Summary [ 372.097s] 681 tests run: 681 passed
  (4 slow), 1 skipped`. The crates `portable-gateway`, `portable-conformance`, `portable-contract`: `680 tests run:
  680 passed, 0 skipped`. `cargo +1.98 fmt --all -- --check` exit 0; `cargo +1.98 clippy -p portable-gateway -p daemon
  --all-targets --all-features --locked -- -D warnings` exit 0; `scripts/forbid-comment-markers.sh` exit 0.
- The conformance cases under a launch for an organization. With one line added to the launch of the daemon crate's
  real-build provider (`("EIDNARA_ORGANIZATION".into(), "acme".into())` in `Build::launch`, `portable_build.rs`; a
  trial, not committed; the patch and the log stand in `~/research/outside/h443/conformance-under-an-organization/`),
  the target `portable_build` reads `58 tests run: 54 passed (2 slow), 4 failed`. Among the 54:
  `every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve`,
  `every_case_of_version_2_that_a_real_build_serves_passes_on_it`, `every_reach_case_passes_on_a_real_build`,
  `shared_cases::the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build`,
  `generated_sequences_answer_alike_on_the_scripted_provider_and_a_real_build`,
  `the_carried_release_cases_give_the_same_results_through_the_tool_mode_on_a_real_build`. So the 51 case files answer
  under an organization as they answer under none. The 4 that fail each start a reader of their own outside the
  provider's launch (`GatewayProcess::start(&root, &[])` in `host_records.rs` at lines 90 and 198, the reference
  client, the tool server), which names no organization and so finds none of what the provider seeded:
  `{"request_id":"f-1","results":[],...}` where the seeded memory was expected. That is the fourth row of the table
  above, met by the tree's own tests.

### Five planted defects, and what noticed each

Expected digests come from `sha256sum` over the documented bytes, written by `printf`, never from the code.

| plant in `identity.rs` (one line each) | unit tests of the gateway crate | module `organization` on a daemon |
| --- | --- | --- |
| P1: the root of an unmapped workspace leaves the organization out | `route::tests::a_route_is_opened_with_the_root_and_the_session_of_the_launchs_organization` FAIL | 4 of 5 FAIL; the generated lives at `life 1, step 1: Put { name: 1, by: 0, own: true, words: "granite granite copper" }`, `left: Object {"refused": String("Rejected(\"invalid: operation_key_reused\")")}`, the tip's answer |
| P2: the session of the route leaves the organization out | the same test FAIL | all PASS (3 of 3 at the time) |
| P3: the root's digest takes the parts without their lengths | that test and `identity::tests::an_organization_has_roots_and_sessions_of_its_own` FAIL | not run |
| P4, in `lib.rs`: the launch's reader passes the variable over | (it reads the process's environment, which no unit test sets) | 4 of 5 FAIL: a gateway process launched for an organization finds `{}` where its note was written, `right: {"mem_64f267e8898039d60435e682a87a6e31"}` |
| P5, in `serve.rs`: the log's line of the bound Bind leaves the organization out | (none reads a real gateway's log) | `two_organizations_of_one_data_root_send_one_bind` FAIL at the log: `{"event":"answered","request_id":"b-1","outcome":"bound","duration_us":8331,"wait_us":909,"data_root":"/data/tsw/tmp/.tmpaes9ra"}` |

P2 is worth a sentence. No answer of a daemon at the tip shows the session of a gateway's route: the gateway denies
every `write` and `capture`, and Bind, Find, Read and the seeding function keep nothing under the session. So the
session's digest is held by the unit test alone, which reads what the open of the route is called with. The session
matters once a build serves `capture` or `write` through the gateway, whose parts and receipts the contract keys by
"the same workspace, principal and host session": two organizations with one Bind would then share them. Records under
`~/research/outside/h443/plants/`.

### What the prototype does not part (each stays as the tip has it)

1. A workspace that a statement maps to an existing project: the daemon knows a project by its path, so two
   organizations that map one directory reach one memory under the prototype too. Held by the test
   `a_mapped_project_is_one_memory_under_every_organization`. On one machine one path is one directory, so the case
   needs two views of the file system (containers, mount namespaces) to arise.
2. A plugin's route: Pi and OpenCode open their routes themselves and no gateway launches them. The tip refuses the
   later of two projects that carry one session id (rows 6.11 to 6.13, 6.15 to 6.19, 6.21, 6.30, 6.31: "each refused
   with `session_unresolved`"): nothing is disclosed, and the later one's session has no memory because of the
   earlier one's name.
3. An object id that a caller chose (row 6.4: "`invalid`, `already_exists` for each").
4. The daemon's sixteen connections, its store and its key: one daemon is one resource and one trust domain. Whoever
   may launch a gateway as the daemon's user may launch it for any organization, as that user may name any data root
   today. The namespace parts names; the operating-system user still parts authority. A run of twenty organizations
   bound sixteen and answered `daemon_busy` to four, and a neighbour's volume shows in an organization's answer
   times by about 0.1 ms (both in `OUTSIDE-explore-daemon-each-cost`).
5. An environment variable is inherited, as `XDG_DATA_HOME` is: a host started from a shell that exports another
   organization's name launches its gateways for that organization unless its launch line sets its own. The log's
   line of the bound Bind shows which organization a gateway serves; nothing refuses the launch.
6. What was written before a host's launch named an organization stays in the memory of the launches that name none:
   under the organization the same workspace id reads as empty, and nothing moves the records over (`byhand/operator.log`:
   of three writers of `ws-1`, two organizations and a launch that names none, each reads its own note alone).

### What I would change

One ticket: "a launch names its organization". The prototype's five commits are its shape. With them go: the
contract's two Deployment sentences quoted above (a data root each stays the rule for two trust domains; a launch for
an organization becomes the rule for two sets of names under one), the sentence on `host_session` ("The gateway
derives its session with the daemon from the workspace, the principal and the host session"), the README's "So the
names that two organizations choose must differ there", and three probes of the isolation target beside 6.1 to 6.3 that
send the same lines under a launch for each organization. The measured cost of what the documents prescribe in its
place, a daemon and a data root for each organization (131 MB, 674 MiB of disk and 2.5 s each on this host), is in
`OUTSIDE-explore-daemon-each-cost`.
