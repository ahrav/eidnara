OUTSIDE use: result table, part 3 of 3: every launch of the installed product against the variable, and the six cases as a person meets them under a data root each

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h417 (use, usability; O2.7). The build, the host and the login are those of part 1 (`OUTSIDE-use-result-table-1`): the default branch at `0674f79024`, installed by the README's Install block, one login, every launch under `env -i` with the variables on its line.

### Table C. A launch line and the variable: which root acted, and whether the output names it

"names the root": the output of the launch holds the path of the data root it acted on. Roots: `$S/a`, `$S/b`, and the default `$HOME/.local/share` (`$S/home/.local/share`).

| launch | with `XDG_DATA_HOME=<root>` | the variable left out | written, empty or relative | names the root |
|---|---|---|---|---|
| `eidnara daemon start` | starts that root's daemon | starts the default root's | starts the default root's | no (358 bytes, equal for `$S/b` and for none) |
| `eidnara daemon stop` | stops that root's | stops the default root's | stops the default root's | no (197 bytes, equal) |
| `eidnara daemon restart` | restarts that root's | not run | not run | no |
| `eidnara daemon status` | that root's | the default root's | the default root's | yes, `Data root: <path>`; its `--json` has no member for it |
| `eidnara daemon doctor` | reads that root's | not run | not run | no |
| `eidnara-host status` | that root's | the default root's | `unavailable`, `no_data_dir`, and the value on standard error | yes, `"data_root":"<path>"` |
| `eidnara-host stop` | not run | the default root's (`already_stopped`) | not run | no |
| `eidnara-host gateway`, a Bind | bound under that root | `daemon_unreachable` where no daemon runs there; bound, "with no refusal", where one does | `daemon_unreachable`, with a plain line that names the value | on a bound Bind yes (`data_root`); on a refused one no |
| `eidnara-host gateway --tools` | bound | status 3, `daemon_unreachable` | not run | yes, also on the refused launch |
| `eidnara-host gateway --seed` | writes under that root: `{"object_id":…,"revision":1}` | refused where no daemon runs: "…this data root holds no `$HOME/.local/share/eidnara/run/connection.json`"; writes where one runs and the marker stands | not run | on success no; on that refusal yes |
| `eidnara-host workspace show`, `archive`, `restore`, `export`, `delete-memory` | acts under that root | acts under the default root | "no data directory; nothing was written" | yes, `…; data root: <path>` on standard error, behind the act |
| `eidnara doctor` (no harness on `PATH`) | "No supported harness was detected on PATH (opencode, pi)… `eidnara daemon status` says whether the daemon runs" | the same | not run | no |
| `eidnara review status` | counters "over the whole data home" | - | not run | no |
| a Pi session (`pi`) | served by that root, unless the user file sets `host.connection_file` | served by the default root, 1 of 1 typed rule stored there | served by the default root, 2 of 2 values, and 2 of 2 typed rules stored there | no: 0 of 21, 17 and 25 lines of `/eidnara-status`, 0 notices, 0 of 628 lines of the plugin's log |
| an OpenCode session (`opencode serve`) | served by that root | not run | not run | no: 0 of 36 lines of `/eidnara-status`; it names the user file of the daemon and of the plugin |

Spellings of one root, `$S/a`, on a gateway's line and on `eidnara daemon status`: a trailing `/` and a `/./` inside are served and printed as spelled (`"data_root":"$S/a/"`, `"data_root":"$S/./a"`); a link is followed and the directory behind it is printed (`$S/links/acme` and `$S/links/globex`, both links to `$S/a`, each read `"data_root":"$S/a"`); a `..` is refused by both with the value named ("holds a `..` component: name the directory without it"; `unavailable (data_dir_insecure)`).

**The sum of table C.** Of 15 kinds of launch, 4 name the root on every plain answer (`eidnara daemon status`, `eidnara-host status`, the tool mode, the `workspace` commands), 2 on some (a bound Bind and not a refused one; a refused seeding and not a done one), and 9 never, among them the three that start and stop an organization's daemon and both harnesses. Findings: `OUTSIDE-use-daemon-commands-name-no-root`, `OUTSIDE-use-variable-written-empty-goes-by-the-default-root`.

### Table D. The six cases of O2.7, as the people of two organizations meet them under the README's remedy

A data root each, named on every launch line; one login, since this host gives one. "met": the other side's marked text came back 0 times and the person could do what the case asks.

| case | what the people did | what they saw | count | met? |
|---|---|---|---|---|
| 1. two users | two people of one login, a root each, the same folder, in Pi: the first types a rule, the second runs `pi --continue` | the second's daemon stores the first's rule; the second's next session is given `mem_ef05…: User stated: We always sign the falcon release with the red key zq417a2.` | 1 of 1 rule, 2 of 2 runs; with `PI_CODING_AGENT_DIR` each as well, 0 of 1 (1 run) | not met with the variable alone; met with the README's further step for two people |
| 2. two overlapping teams | not played in a harness by this seat. Through gateways, 2.5 by hand: a team's id of its own keeps it apart on one root | `"results":[]` | 0 | met for a host that names workspaces; seat h339 played the harness side (the folder is the team) |
| 3. two organizations | the operator starts, stops and reads each daemon; a gateway under each root; the slips of a launch line (variable left out, written empty, a login with `host.connection_file`) | gateways: each its own note under the equal key. `eidnara daemon stop` without the variable stops the default root's daemon and prints the bytes of the stop that was meant. Under `host.connection_file`, globex's Pi session is given acme's rule and stores its own under acme's root | gateways 0 of 1 each way; slips: 1 of 1 each | met through gateways; not met in Pi at two slips that no surface names (findings `connection-file…`, `variable-written-empty…`, `daemon-commands…`) |
| 4. a shared project | bob maps the project under globex's root; then both map it under a third root | 0 results under a root each; the one rule for both under the third root, and none of either's own | 0 of 1; then 1 of 1 for both | met only by the third root, which no document names (finding `shared-project…`) |
| 5. a revoked membership | the host ends bob's gateway three ways; bob, still of the login, binds again | close: 3 of 3 Finds written ahead are answered with the note; `end` ahead: 0 of 3; process ended: 0 lines; the new Bind: bound, the note found | 1 of 1 on the new Bind | not met on one login, as the contract says (the host alone sends Bind; every process of the daemon's user reads its key); the remedy, a login each, was not walked |
| 6. identical names | the same workspace id, principal, host session, note name, project path and, in Pi, session in both organizations | gateways: equal keys, each root its own record. Pi: as case 1, and behind acme's `workspace delete-memory` (`"state":"done"`, `"memories":0` under acme's root) globex's root still reads `"memories":2` and gives acme's rule to its next session | 1 of 1 in Pi, 0 of 1 through gateways, 0 of 1 in OpenCode (`opencode session list` under globex's root is empty) | not met in Pi with the variable alone; met in OpenCode 1.19.6 and through gateways |

**Cases in which the statement was not met for a person who did what the organization paragraph says, on one login:** case 1 and case 6 in Pi (one crossing, the session of the folder), case 3 in Pi at two slips, case 5 by the documents' own account. **Not walked:** each case under a login for each organization, the remedy that the README's sentence ends on; no second login on this host.

**What the walk took**: about an hour from the first act to the last run of record (07:38 to 08:38 UTC), of which the README's Install block took 5 minutes 18 seconds (07:43:53 to 07:49:11) and failed at no step; fifteen data roots that a daemon served, 750 to 958 MB each (751 MB before a harness session, up to 958 MB behind one).

**The records**: `runs/` (every output named in the three parts), `rig/` (the people, after seat h339's rig), `launches/`, `host.ts`, `host-burst.ts` under `outside/h417/` on the branch `eid-outside/eid-1/outside-h417-usability` and under `~/research/outside/h417/` on this host.

**Limits.** One host (x86_64), one build, one login; a scripted model that takes every sentence that begins "We always" for a rule; one run a cell but for the crossing (2 runs and a control) and the failing test (1 run, with its sibling test as the control); OpenCode played once; Claude Code not on this host, so the tool mode was launched by hand and the place where a person reads its launch line inside a harness is not known to this seat.
