OUTSIDE use: for a project that two organizations share, the documents stop at "two memories, one under each root"; the arrangement that gives one memory stands only as row 4.8 of the isolation set

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7, the case "a shared project"), host x86_64, the default branch at `0674f79024`, installed by the README's Install block; the operator of two organizations on one machine with the published documents alone.

**What the documents tell that operator.** README, behind the isolation target: "What keeps two organizations apart is a data root each … a project that both work on is then two memories, one under each root." The contract's Deployment section: "a host that serves two organizations gives each a data root of its own". Neither document says how the two then have one memory for the project they share. I searched both for it (`grep -n -i "third \(data \)\?root\|third daemon\|two memories\|both work on" README.md docs/portable-contract.md`): one line, the README's sentence above.

**Where the answer stands.** In the isolation set alone, as the row that makes the case "a shared project" hold for two organizations with a root each (`crates/daemon/tests/portable_isolation/case4.rs`, printed by this host's run of the target, `runs/target-fixture.log`):

```
| 4.7 | a data root for each organization: bob maps the same directory under globex's root, and looks for the first root's rule | bound, nothing found | nothing of the first root's, since the contract says that a data root is one organization's: … | same | - | - |
| 4.8 | a data root for each organization and a third for the project: alice and bob each start a gateway under the third root and map the project's directory there, and alice looks there for her own note of the first root | found by both, and alice's own note not found: a third daemon, and a second gateway for each member | found by both | same | - | - |
```

Row 4.1, the row in which the two organizations do share the project's memory ("found by both"), runs on one data root, the arrangement that the README's paragraph tells two organizations not to have.

**What I did: 4.7 and 4.8 by hand on the installed build** (`runs/ruled-1.txt`, `runs/shared-project.txt`; `$S/a` acme's root, `$S/b` globex's, `$S/c` the third; the project is `$S/proj/harbor-app`, with a `.git` entry):

```
=== 4.7 a data root each: bob maps the same directory under globex's root
< {"request_id":"f-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
  = 0 result(s)
log: {"event":"answered","request_id":"b-1","outcome":"bound",…,"data_root":"$S/b"}
=== p48-alice: maps the project under the third root
< {"request_id":"f-1","results":[{"source":"memory","key":"mem_87b68e3fcce32a03a39db57b054566b9","revision":1,…}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
< {"request_id":"r-3","outcome":"content","revision":1,"content":{"category":"DECISION","summary":"the harbor app tags every release","rationale":""},…}
log: {"event":"answered","request_id":"b-1","outcome":"bound",…,"data_root":"$S/c"}
=== p48-bob: maps the project under the third root
  (the same key, the same content, "data_root":"$S/c")
=== p48-alice-own: alice looks under the third root for the copper note of her own root
  = 0 result(s)
```

So the arrangement works on the installed build as the row says: under a root each bob finds 0 of the project's 1 rule; under a third root both find the 1 rule that was written there, and 0 of what either wrote under its own root.

**The steps, and which document gave each.**

| step | act | where a document gives it |
|---|---|---|
| 1 | make the third root with mode 0700 | Deployment's last line ("A host that makes the data root itself makes it with mode 0700"), not said of a shared project |
| 2 | `XDG_DATA_HOME=<third root> eidnara daemon start` | README, the tool mode's "Before the first launch", for one root |
| 3 | for each member a second gateway (or a second registration of the tool mode) with the third root on its launch line and a Bind that maps the project's directory | nowhere as a step for sharing; row 4.8's "a second gateway for each member" |
| 4 | for a Pi or an OpenCode session in the shared folder: the harness launched with the third root | nowhere |
| 5 | know that the session under the third root is given none of the member's own organization's rules, and that what the member types there is the shared project's | nowhere; row 4.8's "alice's own note not found" |

Steps the documents did not give as steps for this case: 3 of 5 (3, 4, 5); the other two are given for another purpose.

**What the third root costs**, measured on this host (`runs/shared-project.txt`): 751 MB under the root before the first memory (672 MB of it `eidnara/lifecycle`, the copy of the build's files that each root keeps; the README's Install says "1 GB under `$XDG_DATA_HOME/eidnara`"), one more daemon process (100 to 148 MB resident for each of the seven daemons the seat had up, all of them `eidnara-host serve` with no argument that tells them apart in `ps`), and one of that daemon's connections for each member's gateway.

**What I would change.** One sentence behind the README's "two memories, one under each root", and its twin in the contract's Deployment bullet: that a project which two organizations are to share with one memory gets a data root of its own, served by a daemon of its own; that each member reaches it by a second gateway, or by a harness launch under that root; and that such a session holds the shared project's memory alone. Or, if the owner's ruling is that two organizations share no memory, say that in the place of "two memories", and say in the set's table that 4.1 is a case of one organization.

**Limits.** The walk used gateways and the seeding statement; I did not open a Pi session under the third root. One run a cell. Whether the owner means the case "a shared project" within one organization or across two I cannot tell from the documents; the set runs it both ways (4.1 on one root with two organizations' workspace ids, 4.7 and 4.8 on roots each).
