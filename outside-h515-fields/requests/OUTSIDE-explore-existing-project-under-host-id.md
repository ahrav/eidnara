OUTSIDE explore: an existing project reached under a workspace id of the host's own, by one act and with every key kept; the host's id then outlives a rename of the folder with no act, and does not read the project's own switch

## What I need

Nothing. This is an outside seat's finding for the lead, on the lead's ground of 06:59 UTC ("the host's own workspace id is the road for a folder that moves").

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027, 07:54 to 08:03 UTC. The prototype's fourth commit, `c1314c0698` on `eid-outside/eid-1/outside-h515-fields` (pushed; no pull request), debug build, on the data root of the rows P with its copy base put back: the project `alpha` with ten seeded memories at `$S/p/alpha`, the neighbour `beta` with three. The lines stand whole in `~/research/outside/records/runs.log` under the headings `H0` to `H7`, and on the branch in `outside-h515-fields/runs.log`.

**Where the ground stands today.** The row U1 of `OUTSIDE-explore-table-3` shows the ground on the tip: a workspace of the host's own id that no statement maps keeps 10 of 10 across a rename of the host's folder. But that is a workspace that was the host's own from its first write. For a project that exists (one that Pi or OpenCode works in), the tip has no way onto that road: a mapped Bind reaches it by its path alone, and the contract says "A host names a project of its own by the workspace id alone, without the statement". Ticket #2669's branch has a way, the import under the id, which gives each memory a new key and leaves a second copy until the old place is deleted (row Q1-J: 5 of 5 texts, the five kept pairs `missing`).

**The idea.** The catalog of `OUTSIDE-explore-rename-is-one-commit` names a root for a project's identity. An unmapped workspace has a root too, the reserved one that the gateway derives from the workspace id. So the same act can name it: `eidnara-host workspace link --workspace <id> --from <the project's folder> --operator <id>`, with no `--to`. It is one commit of the daemon's own, as before; nothing else in the daemon changes, since a route's bind already reads the names. The fourth commit makes the folder optional for a link (28 lines added, 13 taken out, in the host's command and the gateway's sender) and adds one refusal that a run had asked for (10 lines in the daemon).

**What I saw.** `answers` sends one gateway a Bind, a Find of "rule" and a Read of each of the ten kept pairs; `cmp` compares the answers behind the Bind's own byte for byte with the mapped Bind's at T0 (4,062 bytes).

| Row | What was done | What was seen |
| --- | --- | --- |
| H0 | a Bind of the host's id `ws-host` with no statement, before any act | bound; `complete`, 0; 10 `missing` |
| H1 | `host workspace link --workspace ws-host --from $S/p/alpha --operator op1` | `{"state":"named","memories":10,"retired":false}`; the host's id: Find 10, 10 `content`, equal to T0 by `cmp`; under version 1 alone: Find 10, 10 `content`; the mapped Bind at the folder: equal to T0 |
| H2 | controls | another id of the host's (`ws-other`): 0; the neighbour: equal to its T0 (1,266 bytes); a link whose `--from` never held a project: "rename refused: no memory is kept under the other path as it was given; nothing was named" (exit 1) |
| H3 | `mv $S/p/alpha $S/p/alpha-h`, no act | the host's id: equal to T0; a mapped Bind at the new folder: `complete`, 0 |
| H4 | the operator's `workspace rename` for the folder | the mapped Bind at the new folder: equal to T0; the host's id: equal to T0 |
| H5 | one `write` (a `put`) through the host's binding | `{"outcome":"written","key":"mem_c62cb870...","revision":1}`; a Read of that pair through a mapped Bind at the folder and through the host's id: `content` both, equal by `cmp` (1,857 bytes); `workspace show` reads 11 for both |
| H7 | a memory kept for alice alone, seeded at the folder; read as alice and as bob through both | alice: `content`, scope `principal`, through both (equal, 2,044 bytes); bob: `missing` through both (equal, 1,618 bytes) |
| H6 | `.eidnara/eidnara.jsonc` in the folder sets `{"memory":{"enabled":false}}` | the mapped Bind: `complete`, 0, 10 `missing`; **the host's id: Find 11, 10 `content`** |

**Beside the other roads.** For a project that exists and a host that wants it under an id of its own: the tip has no road; #2669's import stores the texts under new keys (0 of 5 kept pairs, Q1-J) and copies 4N+4 rows; this act keeps 10 of 10 pairs, writes 4 rows, leaves one memory under two names, and the host needs no act when the folder moves (H3), where the integrations' folder needs the rename (H4).

**What it gets wrong or leaves.**
1. H6: the project's own switch does not reach the host's id. The route of an unmapped workspace has no folder, so the daemon reads the user's file alone for it; a project whose file turns memory off is still served to the id that was named for it. The README's sentence for two mappers, "what it turns off is off for both", does not hold here. A ticket would have the name carry the project's folder, or refuse to serve a named id while a folder of the identity says no.
2. The refusal of a link says "rename refused", since both acts share their words.
3. The faults of the rename act stand here as they stand there: a name seeded again under the other name is a second record (the writers' ids hold the root), a route that is bound when the act lands keeps what it was bound to (the act is refused while one is bound at the id), the wire document does not state the operation, and `eidnara projects` does not know of it.
4. Whose word the act is: the operator's, as `archive`, `export` and `delete-memory` are. No request of the contract names an id for a project, and I would not add one: a host that could would choose its own authority.
5. Not run: a Pi or an OpenCode session beside a host's named id; a `reach` that maps an alias to a named id; an `end`; the act under load.

**Checks on `c1314c0698`** (debug profile; once each; the summary lines in `outside-h515-fields/suites.log`). `cargo fmt --all -- --check` clean. CI's Clippy line and CI's Docs line under `-D warnings`: exit 0, no warning. `cargo nextest run --locked --profile ci -p daemon --lib` with ten of the daemon's test targets (`portable_gateway`, `workspace_lifecycle`, `portable_isolation` and the seven of `OUTSIDE-explore-answer-3-suites`): 6,288 run, 6,283 passed, 5 failed, 18 skipped; the five are the same five of `show::` that hold the answer of `kernel.project.show` to its exact members. The same profile over the gateway's and the conformance crate: 409 run, 409 passed. The two forbid scripts: exit 0. The prototype now stands at 479 code lines in 11 files and 7 unit tests; for the unit test over every short sequence of acts I planted the two wrong readers that its commit names (the old name left on the project; a retired name that reaches one identity at each retirement), and each failed it and one hand-worked test (`~/research/outside/records/mutants/`).

**For O2.1.** "A trusted host supplies a stable workspace, principal and session, and a project that exists keeps its identity and its memories": on this prototype both halves hold for one project at once. The host's id is stable by itself, and the project keeps its ten keys under it and under its folder's path, through a rename of the folder. The case in which the statement is not met on it is H6 read the other way: a person's no for the project is not the host's.

**Limits.** One run a row; one host; debug build; seeded memories. The four rows written by the act were not counted again here (the act is the one of the row `ROWS`).
