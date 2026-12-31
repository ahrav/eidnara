OUTSIDE use: what a host's `host_session` is for stands 900 lines from the field, and on the tip it decides nothing a host can see

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h454 (use, usability; O2.1). Build: `eidnara-host` from the default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d` (release profile, program sha256 `a67ec4d5…1991fd`), data root `$S/d`, host x86_64. A small finding on the documents; one count behind it.

**The path.** A host's developer reads `docs/portable-contract.md`, "Bind's request", to learn what to send as the three ids. For two of them the bullet says what the choice decides: `workspace` "is a stable id the host chooses", with what two Binds of one id reach; `principal` "names who the binding acts for". For the third it says: "`host_session` names the host's own session. The gateway derives its session with the daemon from the workspace, the principal and the host session, so two Binds that differ in any of the three get different sessions." That sentence names no effect of a session. A developer cannot tell from it whether a host that starts again sends the id it sent before or a new one, and the two natural choices (one id for each start of the process; the id of the conversation that the user resumes) are not weighed anywhere near the field.

**Where the rule does stand.** About 900 lines below, in "Capture": "A part handed in again in the same store and under the same workspace, principal and host session with equal `id`, `by` and `text` takes no further effect, from any binding of those three in that store and after a restart of the host", "A provider makes work from the parts that were handed in under the binding's workspace, principal and host session ... It holds no part of another principal or host session", and `result` answers `expired` "where `work_id` names no lease that stands for this workspace, principal and host session". Read together they mean: a host that makes a new `host_session` at each start is handed no work for the parts it offered before the restart, and a part it offers again is "a part of its own". In "A write sent again" the opposite holds: "from any host session". So the session matters for `capture` alone, and there it must outlive a restart. Nothing at the field says so, and the README's launch lines fix one value for every launch (`"host_session":"tools-1"` in both lines of "The gateway's tool mode"; the reference client sends its own), with no word on why.

**What the tip does with it.** "What the default branch's build serves" says "No capture yet". I counted what a session leaves: 40 Binds on the tip, each with a `host_session` never sent before (20 on the workspace `ws-1`, 20 mapped to the project `$S/p/alpha`), each followed by one Find and one Read.

```
tables of store.db and kernel.sqlite: 97; rows that differ behind the 40 Binds: 0
files under the data root (logs and write-ahead files left out): 24 before, 24 after; differing names: 0
grep -c 'gw-' $S/d/.eidnara-coordination/eidnara.log  ->  0
```

Row U5 of the result table: the baseline Bind with `"host_session":"s-2"` in the place of `"s-1"` answers the same scope, the same keys and the same revisions. Row A: two gateways bound at once under one workspace, principal and session both serve. Row A2: two gateways at once under the README's own triple (`ws-1`, `me`, `tools-1`), mapped to two different projects, both serve, each its own project. So on the tip a host's session is sent to the daemon in the route's identity (`crates/portable-gateway/src/route.rs:646-648`, `session`, and `:677`, `"session_id"`) and is kept nowhere: whatever a host sends, nothing follows.

**For and against O2.1.** For: no choice of session takes a workspace's or a project's memory away, 41 of 41 Binds. Against: nothing; the statement asks that a host supplies a stable session, and the tip neither needs nor checks one. The finding is that the document asks for the id and leaves the developer to find the reason for its stability in another section, at the moment when the choice is cheapest to make right.

**What I would change.** One sentence in the bullet of `host_session`: that it decides nothing for Find, Read and `write`, that `capture` knows a part again and hands out its work only under the same workspace, principal and host session, and that a host which goes on with a session behind a restart therefore sends the id it sent before. And half a sentence in the README's tool mode on why its launch keeps one value. No code.

**Limits.** One build, one run of 40 Binds; I read row counts and file names, not the daemon's memory. I did not read the open branches, so a branch that serves `capture` may already hold such a sentence.
