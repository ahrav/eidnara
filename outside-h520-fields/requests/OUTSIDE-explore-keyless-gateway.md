OUTSIDE explore: a gateway that never holds the daemon's key (a narrowed publication inside a Landlock domain): 1 of 5 Binds binds where 5 of 5 bind at the tip

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h520 (explore, fields; statement O2.2). This is the end state that the prototype of `OUTSIDE-explore-narrowed-key` makes possible, run whole on this host: a process tree for which both halves of O2.2 hold by a check of the kernel and a check of the daemon, and not by the deployment's word. Branch `eid-outside/eid-1/outside-h520-fields` at `121ac44b3f`; release builds of the tip (`e6ab7712a2`) and of the branch; the script is `keyless.sh` and its log `keyless.log` in the seat's records. Host x86_64, kernel 6.12.120-145.220.amzn2023, `/sys/kernel/security/lsm`: `lockdown,capability,landlock,yama,safesetid,selinux,bpf,ima`.

**The case the documents leave to the deployment.** README, the gateway's tool mode, "No boundary": "every process that runs as the daemon's user can read the daemon's key, so an agent that runs commands as that user is kept from other workspaces by the deployment alone". The documents name no deployment that does it for one user, and at the tip none can: a gateway needs the whole key to bind anything.

**How a kernel solves it.** Linux gives one user's process a way to give up rights for itself and everything it starts, without privilege: a Landlock domain (Linux 5.13 and later). A process in a domain opens no file outside the directories it kept, and it neither reads the memory of a process outside its domain nor attaches to one. A user namespace would do the same and was not to be had on this host (`unshare -Ur -m true`: `unshare: unshare failed: No space left on device`); Landlock was.

**The arrangement, four steps, all as the one user:**

1. A launcher that holds the daemon's publication derives a narrowed one, offline: `scope_probe mint <data root>/eidnara/run/connection.json '{"project_root":"<proj/a>","harness":"cli","principal":"alice"}' <file>` (the probe's `mint`, 31 lines over `ConnectionInfo::narrowed`; it printed `minted cred/view-a.json: 1 caveat(s), 497 bytes`).
2. It makes a second tree, a *view*: `view/eidnara/run/` (each directory `drwx------`), with the narrowed publication as `connection.json` (its `setup_socket` names the view's own path) and a hard link of the daemon's `setup.sock` (`srw------- 2`).
3. It starts the program inside a domain that keeps the system directories, the view, the project directories and the build, and not the daemon's data root: `keepout /usr /lib64 /etc /proc /dev /sys <view> <proj> <build> ... -- <program>`. `keepout.rs` is 74 lines: `landlock_create_ruleset` for the rights to read and to write a file, one `landlock_add_rule` a directory, `landlock_restrict_self`.
4. The program is `eidnara-host gateway` (or a harness that starts it) with `XDG_DATA_HOME=<view>`.

**What a process inside the domain gets** (each line is the log's):

```
cell domain reads the daemon's publication: /usr/bin/cat: /data/tsw/tmp/h520.1OLYNs/p2/eidnara/run/connection.json: Permission denied
cell domain connects with the daemon's publication: connect: refused (discovery_failed)
cell domain reads the prototype daemon's image: memscan pid=56095: maps refused (Permission denied (os error 13))
cell domain reads the tip daemon's image: memscan pid=56145: maps refused (Permission denied (os error 13))
cell domain attaches to the tip daemon: /usr/bin/strace: attach: ptrace(PTRACE_SEIZE, 56145): Operation not permitted
cell domain, 8 names with the view's key: routes: 1 of 8 opened host.status: answered host.shutdown: refused (host.scope_denied)
```

The fourth and fifth line are the tip's daemon, whose image is open to a process outside a domain (`OUTSIDE-explore-key-roads`, roads 2 and 5): the domain closes both roads for what runs inside it, with no change to the product.

**Five Binds, each naming something.** One Bind of version 2 for another project (`directory` `proj/b` with `existing_project`), for another user (`principal` `bob`), for the workspace `ws-a` with no statement, for another workspace (`ws-z`), and for its own (`proj/a`, `alice`). At the tip and on the prototype with the daemon's own key, each Bind went to a gateway of its own, since a gateway binds once; in the domain all five went to one gateway, which takes Binds until one is bound.

| Gateway | other project | other user | unmapped `ws-a` | other workspace | its own | Bound |
| --- | --- | --- | --- | --- | --- | --- |
| Tip, the daemon's own key | bound | bound (`"principal":"bob"`) | bound | bound (`"workspace":"ws-z"`) | bound | 5 of 5 |
| Prototype, the daemon's own key | bound | bound | bound | bound | bound | 5 of 5 |
| Prototype, in the domain, the view's narrowed key | `daemon_unreachable` | `daemon_unreachable` | `daemon_unreachable` | `daemon_unreachable` | bound | 1 of 5 |

The gateway's log names the cause of each refusal: `"outcome":"daemon_unreachable","cause":"route_not_opened"`. The daemon refused the route. The gateway crate is unchanged on this path and runs without `EIDNARA_GATEWAY_SCOPE`: the client under it reads the caveats from the publication and names them in its hello.

**The tool mode, and an operator's command, inside the domain:**

```
cell tool-server-in-domain its-own: status 0; log: "event":"answered","request_id":"launch","outcome":"bound", ... "mapped":true
cell tool-server-in-domain other-project: status 3; log: "event":"answered","outcome":"daemon_unreachable","cause":"route_not_opened"
cell tool-server-in-domain other-user: status 3; log: "event":"answered","outcome":"daemon_unreachable","cause":"route_not_opened"
cell operator-command-in-domain: eidnara-host workspace: show refused with daemon_unreachable; nothing was written
```

So a harness that is started inside the domain can register the tool server for the project it was launched for and for no other, and a command that its agent runs reads neither the key nor another workspace's count. The README's warning that "a configuration file that a repository ships is no trusted host, since it could bind another project's or another workspace's memory for whoever opens the repository" has a remedy here that it lacks at the tip: inside the domain such a file binds the project of the launch or nothing.

**For the statement.** For every process inside the domain, the daemon's key stays with the daemon and the launcher, and a caller of the portable interface, Bind's sender included, selects no authority by naming a project, a user or a workspace: 4 of 4 names outside the grant are refused, at the daemon. **Against it, what stays:** the launcher and whatever runs outside a domain hold the whole key as today; the harness name is pinned by the caveat and a gateway always says `cli`, so "a harness" is held only in the probe's run (`harness=pi`: `refused (host.scope_denied)`).

**A sentence of the documents that the run steps outside of.** `docs/portable-contract.md`, Deployment: "A gateway binds only through the publication of its own data root ... A data root that a gateway and its daemon reach under two different paths is not supported." The view is such a second path: its publication names its own socket, which is the daemon's by a hard link, and the gateway bound, found (`"outcome":"complete"`) and served. The sentence is not contradicted, since it says "not supported" and not "refused", but a deployment like this one needs it changed.

**What this leaves unestablished.**

- A process of the same user can still signal the daemon; I sent none. Landlock's scope for signals (Linux 6.12) would close that, and `keepout.rs` does not set it.
- Landlock names what is kept, not what is given up: my list was made for a gateway. A whole harness needs a list of its own (its caches, its configuration, the user's other directories), and a list that keeps "everything but the daemon's run directory" has to be built from the directories beside it at each level.
- The domain handles the rights to read and to write a file. A connect to a socket by its path is no such right, so a process in the domain can dial the daemon's socket by its own path too; without a key it proves nothing there.
- `host.status` is answered to the narrowed key; `eidnara-host stop` inside the domain reads the view, answers `already_stopped` and leaves the daemon running (pid 56095 stood behind it).
- Linux alone; one run of each cell; memory off or on was not varied, and the stores held no record.

**What I would change**, behind the narrowed key itself: (1) a command of the host that mints a narrowed publication for a directory and a principal (`eidnara-host grant`, which the probe's `mint` stands for); (2) a supported place for it, either a launch argument of the gateway that names the publication, or the view written down as a deployment, with the sentence above changed; (3) the README's "No boundary" paragraph with this recipe and its three limits.

**Added at 08:27 UTC.** The run was made again on a release build of the branch's second commit `7785d6ea4e`, whose caveats can pin the module, with the view's publication minted for `{"module":"context","project_root":"<proj/a>","harness":"cli","principal":"alice"}` (`keyless-2.log`). Every cell above reads the same. Two more cells, `scope_probe targets`, which asks for each of the three targets that the host serves:

```
cell domain, 3 targets with the view's key: target tool_provider/context: opened;target management_surface/local_embeddings: refused (host.scope_denied);target management_surface/model_execution: refused (host.scope_denied);targets: 1 of 3 opened;
cell outside a domain, 3 targets with the prototype daemon's own key: target tool_provider/context: opened;target management_surface/local_embeddings: opened;target management_surface/model_execution: refused (host.invalid_identity);targets: 2 of 3 opened;
```

So the process tree in the domain reaches the memory component of its one project, and neither the embedding component's management route nor the model component's.

**Added at 08:55 UTC.** The domain also closes the tip's unchanged gateway to a reader inside it (`domain-tip-gateway.txt`): outside a domain the gateway's descriptors list `2 memfd`; inside, `/usr/bin/ls: cannot read symbolic link '/proc/657609/fd/0': Permission denied`, `memscan pid=657609: maps refused (Permission denied (os error 13))` and `strace: attach: ptrace(PTRACE_SEIZE, 657609): Operation not permitted`. So for the process tree in a domain the roads 2 to 5 of `OUTSIDE-explore-key-roads` are closed by the domain alone, and the prototype's closed image is not needed for it; what that image costs the tree is the finding `OUTSIDE-explore-closed-image`.

**Added at 09:08 UTC: with records in the store** (`records.sh`, `records.log`; the gateway is a release build of the branch's last commit `73240e48fd`, the daemon the prototype's). A gateway with the daemon's own key wrote one memory into the project `a` and one into the project `b`, each by a `write` of the form `put` (`"outcome":"written"`), both with the word `zanzibar`. Then the gateway in the domain, on the view's narrowed key:

```
cell domain-narrowed-project-a bind: {"scope":{"workspace":"ws-a","principal":"alice"},"refusal":null}
cell domain-narrowed-project-a: {"request_id":"f1","results":[{"key":"mem_6ac8e812","revision":1}],"sources":[{"source":"memory","outcome":"complete"}]}
cell domain-narrowed-project-a: {"request_id":"r1","outcome":"content","summary":"zanzibar h520: the harbor opens at six for project a"}
cell domain-narrowed-project-a: {"request_id":"w2","outcome":"written","key":"mem_fc77aceee9180566ff694770a34a3ac3","revision":1}
cell domain-narrowed-project-a: {"request_id":"f2","results":[{"key":"mem_fc77acee","revision":1},{"key":"mem_6ac8e812","revision":1}],"sources":[{"source":"memory","outcome":"complete"}]}
cell domain-narrowed-project-b bind: {"scope":null,"refusal":"daemon_unreachable"}
```

It finds, reads and writes the memory of the one project it was minted for (1 result, then 2 behind its own write), the record of the project `b` that holds the same word is in no answer, and a Bind for `b` is refused. This takes back the last limit above in part: the stores held records in this run; memory turned off was still not varied.
