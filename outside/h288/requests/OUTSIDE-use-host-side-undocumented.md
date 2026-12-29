OUTSIDE use: the host's part of the story is in no document: the reference client reaches no project of Pi's or OpenCode's, and nothing says how a task that was killed goes on

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h288 (use, usability), host x86_64, 29 December 2026, the default branch's tip 64398ec5b and the release `eidnara-2026.12.28.4`, each installed by the README's Install block. Records: `~/research/outside/out/`, `~/research/outside/rig/host_task.rs`; branch `eid-outside/eid-1/outside-h288-usability`, `outside/h288/`.

**What I saw.** A decision typed in Pi was stored (`/eidnara-memory-mark list`: `1 memory of .../w/hand2/repo ... mem_b94bb30c3338f0f38c1104877bc613b5  block: User stated: We deploy from the release branch only.`). Then I did what the README's section "The contract release's pinned build" says to do "to see Bind, Find and Read answer", with the installed product's own gateway and data root, as that section's bullet "Data root" directs for a root whose plugins run the product:

```
XDG_DATA_HOME=<data root> src/target/debug/examples/reference_client ws-1 deploy <install>/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway
{"request_id":"c1","version":1,"handle":"3792...","capabilities":[...],"scope":{"workspace":"ws-1","principal":"reference-client"}}
{"request_id":"c2","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
reference_client: the Find named no result
exit 1
```

The same with the checkout's path as the workspace (a person's first guess): `"scope":{"workspace":"/data/tsw/tmp/h288.RugW/w/hand2/repo",...}`, `"results":[]`, `reference_client: the Find named no result`, exit 1. `complete` with no result is a true answer: the client binds a workspace of its own and no project.

**Where it stands.**
1. `crates/portable-conformance/examples/reference_client.rs`, `round_trip`: `directory: None, existing_project: false`, and the program takes no argument for either. So the published client cannot retrieve one memory that Pi or OpenCode recorded, in a checkout or in a plain folder.
2. README, the paragraph on `reference_client: the Find named no result` (behind the `reference_client ws-1 harbor` block): it sends the reader to the `outcome`, to `memory.enabled`, to `config warning`, to the query's word and to `scope.workspace`. It does not say that the client maps no project, which is the cause for every person who came from Pi or OpenCode. The two members that do reach the project stand in `docs/portable-contract.md`, Bind's request, and in the README's tool mode section ("`"directory":"<project root>","existing_project":true` reads the memory that Pi and OpenCode keep for this checkout").
3. No document says how a host's task that was killed goes on. `grep -n -i 'resum' docs/portable-contract.md` prints nothing. A developer has to join three places: Keys and revisions ("a key and revision pair outlives a restart of the host, the gateway and the daemon within one store"), the client rule "It answers no Read from content it holds", and the caller's action for `changed`. For `missing` the action is "Drop the key stored for that source" and no way on; my program finds again with its query, which is my guess.
4. The reference client reads `ReadOutcome::Content { .. }` and never looks at `provenance.label`, so a program copied from it prints a record that the store holds as stale (`outdated`) as it prints a current one. The caller's action for the word stands in the contract's table alone.

**What it cost.** Steps at which I had to guess, of the 9 steps of a telling: 3 on the host's side (how the task reaches the project; what a resumed task sends; what follows `missing`). The program that does it right is 190 lines against the reference client's 141 (`rig/host_task.rs`): the Bind's two members, a state file with `source`, `key`, `revision`, and on a start with that file a Read of the saved pair with the reference client's own three follows. With it the story's last act held in 61 of 61 tellings in which the first sentence was read for memory: `RESULT: User stated: No: we deploy from the main branch only. [the Read of the saved pair answered changed, followed 1 time(s); the task had read: User stated: We deploy from the release branch only.]`.

**What I would change.** One sentence in the README behind the `reference_client ws-1 harbor` block: "The reference client binds the workspace alone and maps no project, so it finds nothing that Pi or OpenCode keep for a checkout; a client of your own reaches that memory by Bind's `directory` and `existing_project`, as [Bind's request](docs/portable-contract.md#binds-request) gives them." One paragraph in the contract's Client rules for a host that stops and starts again: keep `source`, `key` and `revision`, send a Read of the pair on the new binding, follow `changed`, and behind `missing` find again. And the reference client could take the directory as an optional argument and say a label's word on standard error. The sentence stands as `outside/h288/readme-sentence.patch` on my branch.

**Limits.** One developer's reading (mine) of the documents at 64398ec5b; the program was run against the release's and the tip's gateways with version 1 alone.

**Added 22:36 UTC: the same road for a person who named herself (cell `hand16`, the tip).** With `"principal": "alice"` in the user's file, which the README's Configuration section offers "to keep the statements captured from your sessions apart", the story held in both harnesses (the list showed the decision and then the correction, and nothing in the list's line says that the memory is kept under a name; the block's line carries `(for this user alone)`). The host's task, mapped to the project, got four answers by what it offered:

| Bind's `versions` | Bind's `principal` | Find for `deploy` | Read of the saved pair behind the correction |
| --- | --- | --- | --- |
| `[1]`, as the reference client | `host-task` | `"results":[]`, `"outcome":"complete"` | `{"outcome":"missing"}` |
| `[1]` | `alice` | `"results":[]`, `complete` | `missing` |
| `[1,2]` | `host-task` | `"results":[]`, `complete` | `missing` |
| `[1,2]` | `alice` | `{"source":"memory","key":"mem_889f...","revision":1,"provenance":{"scope":"principal","author":"alice","applies_to":"alice"}}` | `changed`, then `RESULT: User stated: No: we deploy from the main branch only. [...]` |

The README says this of the tool mode's launch ("Under version 1 ... no Find reaches a rule that was captured under a `principal` of your configuration ... write that name as its `principal` ... and `"versions":[1,2]`"), and the contract's answers are the ones it promises. But the reference client offers version 1 alone under the fixed name `reference-client`, so for such a person it can reach no rule even with a directory, and the paragraph on `the Find named no result` names neither the version nor the name among its causes. The sentence I would add to that paragraph: "and where your configuration names a `principal`, a client reads the rules kept under it only with that name as Bind's `principal` and with version 2 among its `versions`". `rig/host_task.rs` takes both from the environment (`HOST_TASK_PRINCIPAL`, `HOST_TASK_VERSIONS`) since this telling.
