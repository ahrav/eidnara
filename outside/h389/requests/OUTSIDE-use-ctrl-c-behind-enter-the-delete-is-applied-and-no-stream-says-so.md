OUTSIDE use: Ctrl-C a hundredth of a second behind Enter: the delete is applied whole and neither stream holds a word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h389 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O2.6. Release build of the default branch at 74b2e19ffc49872457d1832683178f0392c4f977 made by the README's Install block (`eidnara-host --version`: `sha256: 8f9c6adcb8648dc97e225b8b89901d4c45b12aa6a51a362dc445020a2a4d7ba3`), one daemon under a data root of the seat's own (`$S/a`), the unmapped workspaces `alpha` and `beta` made with the README's seeding statement. The records are `I-del-1`, `I-del-0.3`, `I-del-0.05`, `I-del-0.01`, `I-again`, `I-erase-0.3`, `I-erase-again`, `I-arch-0.005`, `I-arch-0.012`, `I-del-status`, `U01`, `R03` of `~/research/outside/out/states.log` (the same under `outside/h389/out/` on the seat's branch).

**What I did.** An operator types the delete of a workspace, sees the wrong id on the line, and presses Ctrl-C. I typed `workspace delete-memory --workspace alpha --operator op-1` on a workspace whose memories had been written a moment before (so the line waits some seconds for the daemon's work behind its commit) and ended the line's one process with SIGINT 1 s, 0.3 s, 0.05 s and 0.01 s behind its start (`timeout -s INT`), reading `workspace show` of `alpha` and of the neighbour before and behind.

**What I saw, 5 of 5 deletes and 1 of 1 erase:**

```
## I-del-0.01
$ hostint 0.01 workspace delete-memory --workspace alpha --operator op-1
stdout:
stderr:
exit: 124   wall: 17 ms            (124 is `timeout`'s; the line's own status is 130, record I-del-status)
show before: alpha=6o beta=4o
show behind: alpha=0o beta=4o
```

The same for 1 s (12 memories to 0), 0.3 s (6 to 0), 0.05 s (6 to 0) and, with the line's own status handed on, `I-del-status` (9 to 0, `exit: 130`). An erase of one memory ended 0.3 s behind its start: both streams empty, `show` 7 to 6. In each case standard output held 0 bytes and standard error held 0 bytes, and the memory was gone. The neighbour read `beta=4o` throughout. The same line typed again answered `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and exit 1 (`I-again`, `I-erase-again`), which is what it answers behind a delete that printed its line, so nothing in it says that the first line had done the work. An archive is quicker than the hand: ended 0.005 s behind its start it had written nothing (`alpha=6o`), and 0.012 s behind its start it had printed its line and exit 0.

So the window in which Ctrl-C is read as "stopped in time" and is in fact "deleted, with no way back" is the whole time in which the line prints nothing: from about a hundredth of a second behind Enter to the answer, 1.7 to 4.9 s in this seat's runs and up to 30 s by the command's own bound.

**The product has the words for this, on the other side.** Where the daemon, and not the operator, cut the line short, the same command says what to do:

- the daemon's process stopped by a signal 0.3 s behind the line's start (`U01`): `eidnara-host workspace: delete outcome unknown (deadline_expired: reason_withheld); the delete may have begun, so run the same command again; data root: $S/a`, exit 1, after 30,014 ms; `show` read 0 behind it;
- the daemon ended by SIGKILL 0.3 s behind the line's start (`R03`): `eidnara-host workspace: delete outcome unknown (eof: reason_withheld); the delete may have begun, so run the same command again; data root: $S/a`, exit 1, 303 ms.

**The documents' sentences that these runs contradict.**

- README, "Deleting one project's memory": "Where the delete has begun, the command prints one JSON line on standard output and one line on standard error that says what a delete leaves; that line is no error. Where it prints nothing on standard output, standard error says why, as for one memory." Here the delete had begun and was applied, standard output held nothing, and standard error said nothing (5 of 5).
- README, "Erasing one memory": "Where the command prints nothing on standard output, standard error says why." (1 of 1.)

Neither section, and no line of the usage, says that a line which is ended by hand may have been carried out.

**Where it stands in the code.** `order_memory` and `erase_record` in `crates/daemon/src/bin/eidnara-host.rs` run `runtime.inner.block_on(order.send(&config))` and print only behind the answer; the process keeps the default disposition of SIGINT and SIGTERM, so the signal ends it while the one `kernel.commit` of `MemoryOrder::send` (`crates/portable-gateway/src/delete.rs`) is at the daemon. The daemon commits at once and then waits for its claim consumer inside the request's 25 s (`DEADLINE_MS`); the client's `begun` words "outcome unknown ... may have begun" for every end of the answer but this one.

**What I would change.** The smallest change is the client's: while an order or an erase is at the daemon, the command takes SIGINT and SIGTERM (the daemon crate has Tokio's `signal` feature), prints on standard error the line that it already has for an answer that did not come, as "delete ended by a signal while the daemon was at work; the delete may have begun, so run the same command again" with the data root, and exits with 130 or 143. It takes nothing back: the README says that there is no way back, and the line then says so at the one moment at which an operator believes otherwise. The two README sentences above gain the case. For the lead to weigh beside it: a delete that asked before it took (a first line that prints what `show` prints and waits for a second run with a word such as `--yes`) would give Ctrl-C the meaning that the operator expects; seat h357's prototype prints what a delete took, behind the act.

**What a pass leaves unestablished.** One host, one build, each delay once on the first data root (the 0.3 s delay three times: `I-del-0.3`, `I-del-status`, `I-erase-0.3`) and once more on a fresh data root (`out/states-2.log`: 4 of 4 deletes and 1 of 1 erase with both streams empty and the memory gone, `R03` with the same words), SIGINT to the line's own process and not to a terminal's foreground group, workspaces of 6 to 12 memories. Below about 5 ms the signal can come ahead of the commit (the archive at 0.005 s wrote nothing); I did not look for the shortest delay at which a delete is still not sent. One record of mine was a slip and is out of the log: a first form of `I-del-status` sent the signal to a background job of a non-interactive shell, which ignores SIGINT, so that line ran to its end.
