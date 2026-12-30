OUTSIDE explore: the isolation set played by people, the three lists: rows no person reaches, rows that are green while a person saw another's words, name, count or timing, and rows that are green by the client's care

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h339 (explore, fields), the bet "the isolation set, played by people" (O2.7). Build `origin/main` at `37c95f5311c6b981de2136675ba90a37e7e700b0`, installed by the README's Install block on this host (x86_64); the table stands in `OUTSIDE-explore-isolation-table-1` to `-5`. The lists below name rows of that table; the records are `outside/h339/out/saw-s3.jsonl` and `saw-c2.jsonl` and the probes' logs beside them, on the branch `eid-outside/eid-1/outside-h339-fields`. No pass mark is set.

**List 1. Rows that no person reaches as stated, with what would have to ship.**

| Row | Why not | What would have to ship |
|---|---|---|
| 2.3, 5.10, 5.11 | no tool and no launch sends `reach`, and no line of a person's ends an alias. A launch that lists an alias in `sources` is bound, and a `memory_find` over it answers `{"outcome":"denied","source":"teamy"}` | a launch member that maps an alias, or a tool that sends `reach` (and one that ends it). Until then a member of two teams registers two servers and holds two of the daemon's sixteen connections |
| 5.1 | no tool and no line of a person's ends a binding: a call of any other tool answers `{"code":-32602,"message":"Unknown tool"}`. The registration is removed, the harness closes the server's input, it exits 0, and no later call is answered `denied`, since nothing is left to answer | nothing, where removal is the way that the README gives; a tool `end` if the row's `ended` and `denied` are wanted for a person |
| 5.4 | no person holds a handle: the server keeps it, and no tool takes one | nothing |
| 5.6 | a workspace that maps no project has no directory in which a person could start Pi or OpenCode | nothing; 5.5's second registration reaches what the row shows |
| 5.9 | the launch's answer lists `{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}`, and `memory_find` takes `query`, `sources` and `limit` alone: with a candidate it answers `{"refusal":"malformed_request"}`, and `host_records` in `sources` answers `denied` | an argument of `memory_find` for candidates, or a second tool; or the tool mode's listing says that this capability is a host's alone |
| 1.6 | no tool sends a second Bind, so `already_bound` is met by nobody | nothing: two registrations give what the row requires |
| 6.19 | the plugin sends `state_sync` by itself | nothing |
| 6.13 | not played: the first's session needs a summary | - |

Reached in part: 1.7 (a seeding statement has no host session to change), 5.3 (a person has no handle and no daemon session id to search for), 6.4 (the memory tool's create takes no object id: a create that names acme's id is `applied` under a new one), 6.8 (no surface shows the scope), 6.12 (a person chooses no profile; OpenCode lets nobody choose a session's id, Pi does with `--session-id`).

**List 2. Green rows in which a person saw another's words, name, count or timing.**

- Words. 1.8 and 1.12 in OpenCode: bob's session list holds alice's session, its messages hold her rule, and when he opens it his own model is sent her words; in the place of 6.11 and 6.12 gus, from globex's checkout, opens acme's session in the same way (`OUTSIDE-explore-opencode-one-session-list`). 2.5 in Pi: yara, of team y, is given team x's rule in her first request. 6.6 in Pi: gus, of globex, is given acme's rule as `User stated:` (`OUTSIDE-explore-green-by-the-workspace-id`). 1.11 and 1.13 in Pi: bob opened alice's session file himself, and Pi answers out of it; under his own data root his daemon reads her rule from it (1 capture request, 2 files).
- Name. In OpenCode `/eidnara-status` of bob's session names the user file of whoever started the daemon, by its path under that person's home, and says: "configuration root mismatch: the daemon reads `<the other's file>` and this plugin reads `<his own>`; run `eidnara daemon restart`" (`out/probe-status.log`). The README says that the status names both files. Followed, the advice puts the shared daemon under bob's file and keys. Pi's status names bob's own file alone.
- Count. The agent's memory tool answers a receipt that counts the whole store: in `probe36.ts` gil's two creates answered `"commitSeq":3` and `"commitSeq":13` with three writes of another workspace between them; in 6.4 ada's create and gus's answered 291 and 297 one after the other, 246 and 253 with everybody at work. The README says so ("A receipt number and `knownAsOf` count the commits of the whole store, everybody's among them"); row 3.6 holds the Find's answer equal "member for member" and no row looks at the receipt. Two counts are by name and showed nothing of another person: `Memories:` in the status (bob 0 while alice held 1), and the waiting messages (`probe110.ts`: alice 6, bob none before he typed and 2 behind his own message).
- Timing. 2.4: one person's sixteen registrations of the tool mode fill the daemon. While they ran, four other people's launches ended with `daemon_busy` and exit 3 (alice's of `acme`, gil's of `globex`, alice's of `team-x`, ada's of `main`), and zoe's Pi was told: "Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). Close another terminal, wait half a minute, and send your next message here." The row says as much of a daemon ("As many members as the daemon admits connections still fill it"); for people it means that one person turns Eidnara off for everybody under the data root. Outside 2.4, with all six cases' people at work at once (56 sessions of Pi and OpenCode and the launches of the tool mode in 121 s), no launch and no session was refused.

**List 3. Rows that are green only because the client is more careful than a harness.**

- It names a workspace id: 2.5, 4.6, 6.5, 6.6, 6.7. A harness has the checkout's path.
- It sends no history: 1.11, 1.13. A session file carries the first person's words to whoever opens it.
- It sends the daemon's call alone, and reads at once: 1.12. OpenCode also deletes its own session, and 40 s later Eidnara's rows of it are gone (24 rows in 14 tables, then 6 in 5).
- It reads the answer of the call: 6.16. The agent's `todowrite` in a session that the daemon refuses answers the agent its list all the same, and no word tells that the daemon took nothing.
- It starts each case on an empty site. The people played all 81 rows on one data root, with the cases' shared names (`acme` in cases 1 and 3, `team-x` and `team-y` in 2 and 5, `acme/alice` in 1 and 4): no row's outcome moved for that.

**Limits.** As the table's first part says: one host, one build, each playing once (the two earlier playings agree), a scripted model, `grep` and `LIKE` for the searches. In `probe36.ts` the receipt moved by 10 across the other workspace's three seeding statements and gil's own second create; what else committed between them was not counted apart.
