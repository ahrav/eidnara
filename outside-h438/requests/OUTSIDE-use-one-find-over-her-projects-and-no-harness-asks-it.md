OUTSIDE use: one Find over a person's three projects works on the gateway's own lines and says who wrote each record and whom it applies to; Pi, OpenCode and the tool mode give the person no way to ask it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h438 (use, usability; statement O2.5), host x86_64, build of the default branch's tip `92e7843059`. The world of the seat's other findings: one data root, repositories `a`, `b`, `c`; `mirel` (named) said eight things of herself in `a`, two of them again in `b` and `c`, and in `b` her agent wrote two notes, she typed one sentence with the name out, corrected one and marked one. The record is `outside-h438/walk-pi-run7.md` on the seat's branch, sections 6b and 8e; the program is `oneFind` in `packages/e2e-tests/scripts/outside-h438-walk.ts` (about 90 lines with its printing).

**What I did.** Where the README stops for a person, I asked whether the build can do what O2.5 asks at all, and took the road of a host's developer: `eidnara-host gateway` without `--tools`, the contract's lines of version 2. One Bind as her for project `b`, one `reach` that maps two aliases to her projects `a` and `c`, then one Find a question over the three sources:

```
> {"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-b","principal":"mirel","host_session":"h438-host","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"<root>/b","existing_project":true}}
< {"request_id":"b-1","version":2,"handle":"66dd…","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-b","principal":"mirel"}}
> {"reach":{"request_id":"h-1","handle":"66dd…","sources":[{"source":"mine_a","workspace":"ws-a","directory":"<root>/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"<root>/c","existing_project":true}]}}
< {"request_id":"h-1","outcome":"reached"}
```

**What I saw, for the statement.** One Find, asked from a binding of `b`, returns what she said of herself in `a`, with the shelf it came from and the three answers that O2.5 asks for:

```
> find "zq06" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_1a95…","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
> find "zq04" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_ad73…","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_c598…","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
> find "zq05" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_67c0…","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
```

All eight sentences of `a` are found from `b` (8 of 8, against 0 of 8 in Pi's and OpenCode's search and list there), each `scope: principal`, `author: mirel`, `applies_to: mirel`; the note that her agent wrote for the project reads `scope: workspace, author: mirel`; the sentence typed with the name out reads `scope: workspace` and no author. So on this build the first two clauses of O2.5 are met for a host that writes its own client on the contract: a memory says who made it and whom it applies to, and one retrieval searches her shelf in three projects and the project's own at once.

**Where the path stops for a person.** None of the three documented harness roads reaches that retrieval:

- Pi and OpenCode: `eidnara_search` takes `query, limit, sources`, where the sources are the session's own kinds, and its hits carry no `scope`, `author` or `applies_to` (h405's finding on the search); the plugin binds the session's project and sends no `reach`.
- The tool mode: the launch's Bind keeps `memory` alone (`binds_memory_alone` in `crates/portable-gateway/src/tools.rs` and `lib.rs`), the server sends no `reach`, and the README says that "no tool call and no line on its input ends that binding or adds a workspace to it". A launch that maps `a` finds the eight from wherever the harness runs, one project a server.
- The README names `reach` nowhere; `docs/portable-contract.md` has it for a host's developer.

**What the one Find shows of the copies.** Behind the correction and the mark in `b` (section 8e), the same Find for the words `answer me` returns, among 15 results:

```
    {"source":"memory","key":"mem_c3d3…","revision":2,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
    {"source":"mine_c","key":"mem_d246…","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_a70b…","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_728f…","revision":1,"label":"outdated","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_c","key":"mem_29d6…","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
```

One person's new statement and her old one stand side by side with equal provenance, and the mark that she set in `b` labels the copy of `b` `outdated` and leaves the copies of `a` and `c` with no label: a result holds no time and no word of a later statement on another shelf. This is the cost of the copies that the finding `OUTSIDE-use-said-again-leaves-copies-that-disagree` counts, seen in the one retrieval that searches several scopes.

**What I would change.** The mechanism is there, so the smallest change gives a person a way to state the `reach` where she already states who she is:

1. The tool mode: a launch that carries the host's `reach` beside its Bind (`--tools '<bind>' --reach '<sources>'`), keeps the aliases that it maps, and names them in the two tools' descriptions. The launch is already "the trusted host's statement", and a `reach` is the host's too. One registration then serves a tool-only harness the project and the person's other projects in one `memory_find`.
2. Pi and OpenCode: the same statement in the user's own file (never a project's), read where the name is read, with `eidnara_search` asking the aliases beside the project, and each hit saying its shelf.
3. Until then, one sentence in the README's tool mode section: that a host of its own can map further workspaces with `reach`, and that the tool mode does not.

Limits: one run with these words (run 7) and a second with the same cells (run 8); the scripted extractor and the direct host fixture's unranked search; I did not run a `reach` under version 1, under another name, or with a project whose memory is off.

## Added 14:25 UTC: a prototype of change 1, on the seat's branch

Commit `bd2c7d5fc8` on `eid-outside/eid-1/outside-h438-usability` ("Prototype (outside seat h438): the tool mode's launch takes the host's reach"); it opens no pull request. `eidnara-host gateway --tools '<bind>' --reach '<sources>'` carries the entries of a `reach` beside the Bind. The launch's Bind keeps its aliases beside `memory` (never a source of the contract's own), the server sends the `reach` once behind the Bind, a launch whose `reach` is not answered `reached` serves no call and ends with status 3, each tool takes the reached sources as the caller wrote them, and the listing names them. A launch without `--reach` serves as before, its listing byte for byte. Production lines: `crates/portable-gateway/src/tools.rs` 96 added and 9 removed (14 of the added are comments), `lib.rs` 9 and 1, `crates/daemon/src/bin/eidnara-host.rs` 14 beside its tests; three sentences of the README's tool mode section and one of the contract's.

One `memory_find` a mark, from a launch for `b` as mirel with `a` and `c` reached (the walk on the prototype's build, `outside-h438/walk-pi-proto-run2.md`, section 6):

| | tip `92e7843059` | prototype |
|---|---|---|
| sentences of `a` found, of 8 | 0: a launch reads one project, and an alias answers `denied` (the README's sentence, and the control of the prototype's test) | 8, each under `mine_a` with `{"applies_to":"mirel","author":"mirel","scope":"principal"}` |
| sentences of `c` found, of 2 | 0 | 2, under `mine_c` |
| the same launch with tovik's name: sentences of hers | 0 | 0 (his own and the project's of `b`: zq04, zq05, zr01, zr02, zr03) |
| what the listing says of `sources` | "This build serves one: pass `["memory"]`." | "This server serves `memory` and the sources that its launch reached: `mine_a`, `mine_c`." |

The checks: `cargo nextest run --profile ci -p daemon -p portable-gateway --all-features --locked -E 'binary(portable_gateway) | binary(eidnara-host) | package(portable-gateway)'`: 534 passed, 2 skipped; `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` and `cargo fmt --all -- --check` exit 0; the README's tests under `scripts/` pass (76). The new test, `a_launch_with_the_hosts_reach_serves_one_find_over_both_workspaces` in `crates/daemon/tests/portable_gateway/tools.rs`, runs the mode as a process over the fixture daemon with the keys that the seeder printed: the reaching launch returns the bound workspace's record under `memory` and the reached one's under its alias; the same call on a launch without `--reach` reports the alias `denied`; a third workspace stands in no answer; a Bind that does not list `reach` ends the launch with status 3 and the log `bound`, `denied`. Three tests that pin the usage text or the count of serving lines were changed with it.

What the prototype leaves as it is, each a part of the change that a ticket would own: Pi's and OpenCode's own search, block and list; the copies of one sentence and their disagreement, which the one Find now shows side by side; what the listing tells a model about each reached source beyond its name; a refused `--reach` text is named by its word in the log and not explained; no measurement in a harness (Claude Code, or OpenCode with the server registered), since the walk and the test launch the server themselves.

## Added 14:45 UTC: the prototype in a harness that a person uses, and its second commit

The walk now registers the prototype's launch in OpenCode 1.19.6 as a server of the protocol (`"mcp": {"eidnara_mine": {"type": "local", "command": ["<eidnara-host>", "gateway", "--tools", "<bind>", "--reach", "<sources>"], "environment": {"XDG_DATA_HOME": "<data root>"}}}`, in a configuration file of project `b`, since the walk has no other door into the fixture's own file; a person puts it into her own configuration, as the README says of a launch) and opens a session as mirel in `b`. The session's model is offered `eidnara_mine_memory_find` and `eidnara_mine_memory_read` beside the plugin's own tools, and one call returns, in project `b`, what she said of herself in `a` (`outside-h438/walk-opencode-proto-run1.md`, section 6c):

```
eidnara_mine_memory_find {"query":"zq06","sources":["memory","mine_a","mine_c"],"limit":8}
{"request_id":"call-1","results":[{"source":"mine_a","key":"mem_2af7…","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"mine_a","outcome":"complete","freshness":"current"},{"source":"mine_c","outcome":"complete","freshness":"current"}]}

Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the sources asked that this server can read matched.
```

and for `zq01` the three copies, from `mine_c`, `memory` and `mine_a`. So the limit named above, "no measurement in a harness", is lifted for OpenCode by one run; Claude Code was not run.

That run's first form showed a fault of the prototype itself: the second text block still said "This server reads the one workspace that its launch named", and a Find of a reached source alone would have been told the row of `denied` beside its result, since the sentence went by the report of `memory`. Commit `7b58696432` ("Prototype (outside seat h438): what a reaching launch's Find asks of the caller goes by every source asked") changes that for a launch with `--reach` alone (`tools.rs` 30 added, 9 removed) and adds the case to the test; the same nextest selection passes again with 534, and clippy and the formatter exit 0. The branch's head with the walk's script and records is `24cb68ac5c`.

## Added 15:05 UTC: the prototype's last two commits

`d2c501f583` adds the other side of the README's sentence to the test: the same launch with version 1 alone binds, its `reach` is not answered `reached`, and the server ends with status 3 and no reply. `12863dda39` makes each tool's description open with what a reaching launch reads (the bound workspace under `memory` and the reached ones under their source names), in the place of "Search only the memory of the workspace bound when this server started"; a launch without `--reach` lists what the README lists, byte for byte, which the test of the README's listing holds. Behind both: the same nextest selection passes with 534, clippy and the formatter exit 0, and the walk on that build has the cells of the earlier one (`walk-pi-proto-run4.md` under the seat's research files). The prototype is four commits: `bd2c7d5fc8`, `7b58696432`, `d2c501f583`, `12863dda39`.

One record that the prototype would move: `docs/DECISIONS.md`, D100, says of the tool mode that a harness "finds and reads memories of the one workspace its launch binds" and that "No tool binds, names a workspace or seeds." The second sentence holds on the prototype (the launch states the `reach`, and no tool does); the first would read "and of those that its launch reaches". I left the record as it is, since the driver keeps it.
