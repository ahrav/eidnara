OUTSIDE use: the states table, part 6 of 6 (the three side logs, the counts, the cases in which O2.6 was not met, the documents' sentences)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h389 (use, ergonomics), x86_64, for the source's statement O2.6, build of the default branch at 74b2e19ffc. Parts 1 to 4 hold the 108 records of the first data root, the 7 of the installed product (T01 to T07, in part 4) and the 6 on a root that release 1's build wrote (B01 to B06, in part 3), part 5 the 35 of the second pass.

### Three side logs, whole

`out/deletes.log`: a delete of `alpha` (6 memories) by how long ago they were written, and beside a neighbour at work.

```
X0 (written a moment before; no gateway bound; neighbour idle), 4 runs:
  first line: exit 1, 4886 / 4915 / 4907 / 4907 ms, {"cause":"claim_artifacts","joined":[],"state":"pending"}
  the same line at once: exit 1, 16 / 17 / 16 / 16 ms, the same answer; some seconds later: exit 0, {"joined":[],"state":"done"}
X0b (15 s behind the last write): exit 0, 3116 ms, {"joined":[],"state":"done"}
X1 (15 s behind the last write; a neighbour writes one memory after another into a third workspace, 1,980 in 28 s):
  run 1: exit 0, 1661 ms, {"joined":[],"state":"done"}; runs 2 to 8, three seconds apart: exit 0, 26 to 31 ms, done
```

`out/windows.log`: the line typed again and again for 4 s, while another operator restarts the daemon one second in.

```
host workspace show --workspace alpha, 271 lines typed:
  221  exit 0 | {"memories":6,"kept_for_one_person":0,"state":"open"} | [READ]
   45  exit 1 | eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
    5  exit 1 | eidnara-host workspace: show refused with store_starting; nothing was written; data root: $S/a
host workspace archive --workspace alpha --operator op-1, 275 lines typed:
  225  exit 0 | {"state":"archived","at":"..."} | [ARCHIVED]
   45  exit 1 | eidnara-host workspace: archive refused with daemon_unreachable; nothing was written; data root: $S/a
    5  exit 1 | eidnara-host workspace: archive outcome unknown (unavailable: store_starting); the archive may have been written, so run the same command again; data root: $S/a
```

`out/causes.log`: one Bind through a gateway of the same build in each state in which a `workspace` line read `daemon_unreachable`, and the `cause` in the gateway's log.

```
connection.json open to group and others (644)  | {"refusal":"daemon_unreachable"} | log: "cause":"discovery_insecure"
connection.json unreadable (000)                | {"refusal":"daemon_unreachable"} | log: "cause":"discovery_failed"
the daemon halted (SIGSTOP)                     | {"refusal":"daemon_unreachable"} | log: "cause":"handshake_timeout"
the daemon ended with no stop (SIGKILL)         | {"refusal":"daemon_unreachable"} | log: "cause":"dial_failed"
the daemon stopped with host stop               | {"refusal":"daemon_unreachable"} | log: "cause":"discovery_failed"
no daemon ever started (root b)                 | {"refusal":"daemon_unreachable"} | log: "cause":"discovery_failed"
```

### The counts, `states.log` (121 records)

| Class | Records | Count |
| --- | --- | --- |
| `for`: did what it says, or refused whole with the state and a step named; neighbour the same | C01 to C08, L01 to L03, M02, O01 to O06, I-arch-0.005, I-arch-0.012, I-again, I-erase-again, P1 to P6, Q1, E09, Z06, U01, U02, R01 to R04, W07, W10, G01 to G04, X03, D05, K09, K14, B01 to B06 | 53 |
| `A`: cannot run until something of another workspace ends or the shared daemon is replaced | K01 to K07, K10, T02 (sixteen connections held by the neighbour); V01 to V06 (a daemon of an earlier build) | 15 |
| `B`: the workspace changed under no words | I-del-1, I-del-0.3, I-del-0.05, I-del-0.01, I-del-status, I-erase-0.3 | 6 |
| `C`: something taken from a neighbour | M01, M01-again (a Bind refused while the line holds the last connection); K13 (the README's cure for `status`' warning ended the daemon under sixteen gateways) | 3 |
| `w`: refused whole and harmless, words name neither the state nor a step | E01 to E07, D01 to D04, N01 to N04, Z01 to Z04, W01, W02, W04, W05 (22 `workspace` lines and one seeding statement: `daemon_unreachable` for six states); X01, X02 (`file_not_written` for two causes) | 25 |
| lines of other commands, read for what they say of the state | K08, K11, K15, Z05 (`status`: one line for a full daemon and for a halted one); T01, T06 (the installed product's `eidnara daemon status`: the same), T03 to T05, T07; D06, W03, W06, V07 (`status`); K12 (`ps`); E08 (`search status`); W08, W09 (`start`); V08 (`--version`) | 19 |

In no record did `show` of the neighbour `beta` read anything but `beta=4o` (102 looks, in the 51 records that have them). Of the 41 refusals that say that nothing was written, none changed `alpha`: where a look in the state would itself have been refused, the look behind the group of lines read `alpha` as before it.

The bet's two expectations: "at least three states in which a line is refused or left half-done with words that name neither the state nor a step inside the workspace": met with nine (the six states behind `daemon_unreachable`, the full daemon, whose word names the state and no step, the export's place, and the line ended by Ctrl-C, which has no words at all). "At least one state in which the only way on that the words or the documents give touches another workspace": met with two (the sixteen connections; the daemon of an earlier build).

### The cases in which the statement O2.6 was not met

1. **Sixteen connections held by neighbours** (K01 to K07, K10; second pass K01 to K07): the memory of `alpha` could be neither created (the seeding put), read, archived, restored, transferred to a file (the export) nor deleted, 15 of 15 lines over both passes, while the neighbour's sixteen gateways went on finding. The way on is to end a gateway or a terminal of another workspace.
2. **The documents' cure for what `status` printed there** (K08, K12, K13): the warning `host_status_unobserved` with `inspect_daemon_process`, and the README's paragraph for it, ends at `kill -KILL` of the daemon that every workspace shares; behind it the neighbour's gateways answered `unavailable` and ended with status 1.
3. **A line of `alpha` takes a neighbour's Bind** (M01): with fifteen gateways bound, a delete of `alpha` held the sixteenth connection for 1.8 to 3.8 s, and a Bind of the neighbour sent meanwhile was refused with `daemon_busy`, 6 of 7.
4. **A daemon of an earlier build** (V01 to V06): no line of `alpha` until the shared daemon is stopped and this build's started; the README says of the way back that an older build "serves an archived workspace".

Met, by these runs: a creation, an archive, a restore, an export, an erase and a delete of `alpha` typed in a state in which they ran changed nothing of `beta` (`show` the same in every record of class `for` that has a look; the bound gateway of `beta` found its 4 memories before, during and behind the lines; the neighbour's delete of 1,980 memories and its 1,980 writes neither slowed nor held back a line of `alpha`); two operators at once on one workspace each got a true line; with memory switched off the operator's lines ran as the documents say.

### The documents' sentences against the runs

Contradicted:

- README, "Deleting one project's memory": "Where the delete has begun, the command prints one JSON line on standard output and one line on standard error that says what a delete leaves; that line is no error. Where it prints nothing on standard output, standard error says why, as for one memory." Ended by Ctrl-C behind its request, the delete had begun and was applied, and both streams were empty: 5 of 5, and 4 of 4 in the second pass.
- README, "Erasing one memory": "Where the command prints nothing on standard output, standard error says why." 1 of 1, and 1 of 1 in the second pass.
- README, "A daemon that makes no progress": the paragraph reads `host status`' warning `host_status_unobserved` as the mark of "a daemon whose process is stopped by a signal, sits in a frozen container or waits in a read that does not end" and leads to "Where the warning stays, end the process with `kill -KILL`". K08, K11 and K15 (and K08 of the second pass) show the warning beside a daemon that answered sixteen gateways.

Left out by the documents, and met by a run:

- The contract's Deployment section: "a host that stops its daemon by command keeps one connection free for that and binds at most fifteen gateways at a time". An operator's `workspace` line needs that connection too, for as long as it runs (M01); the README's sections of the commands say nothing of connections, and the README holds the word `daemon_busy` 0 times.
- No sentence of either document, and no line of the usage, says that a `workspace` line ended by hand may have been carried out.

Held, by a run each: "The operator's `workspace` commands still reach it" (O01 to O06); the contract's "works even where memory is turned off" (O05, O06); "serves its memory as off to every binding that reaches it, including one made before the archive" (G01); "An erase and a delete work on it as on any other" of an archived workspace (P6); "A workspace for which nothing was ever stored prints `done` as a rule" (C07); the 84 bytes of a data root were not tried.

### What the table leaves unestablished

One host, one build of the default branch, release 1's pinned build for the earlier daemon; each record once, the findings' lines a second time on a fresh data root; workspaces of 6 to 36 memories but for the neighbour's 1,980; gateways and no Pi or OpenCode terminal for the sixteen holders; no principal, search not set up, source capture and memory review off; SIGINT to the line's own process, not to a terminal's foreground group; the operator and the daemon one user, so a key that another user may not read was made by the file's mode alone. `show` reads counts and a state, no row: the seats h287, h265, h323 and h342 compared a neighbour's rows behind acts typed right.
