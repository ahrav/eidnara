OUTSIDE use: addendum to the data root that refuses execution: the launcher does say "Permission denied", on a stream that every caller drains and drops

## What I need

Nothing. This is an outside seat's finding for the lead. It adds one run to `OUTSIDE-use-noexec-data-root` and changes nothing of it.

## What I have

Seat h250, same build (`532923fca776c43ba5387160766a2edce79a460a`), same condition and means: the exec of the daemon's copy below the data root made to fail with EACCES by `strace -f -e trace=execve,write -e inject=execve:error=EACCES -p <launcher>`.

**What the launcher wrote.** The trace of the launcher's own writes during `eidnara daemon start` (record `evidence/c3/c3inj4.<pid>.strace`):

```
write(2, "eidnara-host: ", 14)
write(2, "daemon child failed before exec", 31)
write(2, " (", 2)
write(2, "Permission denied", 17)
write(2, " (os error ", 11)
write(2, "13", 2)
write(2, ")", 1)
write(2, ")\n", 2)
write(1, "{\"schema\":\"eidnara.daemon/v1\",\"command\":\"start\",\"ok\":false,\"state\":\"stopped\",\"reason\":\"internal_error\",\"remediation\":\"report_bug\", ...
```

So the launcher knows the cause and says `eidnara-host: daemon child failed before exec (Permission denied (os error 13))` on its standard error.

**What the person got.** `eidnara daemon start` in the same run printed `Daemon start: stopped (internal_error)`, `Remediation: report_bug` and the three check lines; `grep -c 'Permission denied\|failed before exec'` over its whole output (`evidence/c3/c3-start4.out`, both streams) gives 0. The daemon log is empty, since no daemon ran to write one. `eidnara doctor --harness pi --issue` without a terminal answered `A report asks for a title and a description, and with no terminal nobody can give them. Nothing was written.`

**Where it stands.** `packages/opencode-plugin/src/shared/host-lifecycle/native-launcher.ts`: the head comment says of the launcher's answer that "stderr is tainted", and the child's stderr is resumed and destroyed unread (lines 276 to 307); `LaunchFailure` is documented as "Never carries stdout/stderr bytes or raw paths". That rule keeps secrets and paths out of notices, and it is why the one line that names the cause reaches nobody: with a closed vocabulary of reasons and a dropped stderr, a cause outside the vocabulary has no road to the person.

**What I would change, beside the first request's list.** Either a reason of the closed vocabulary for "the copy below the data root could not be executed" (the launcher has the errno at that point: `EACCES` and `EPERM` separate a refusing file system from a missing file), or a place where the launcher's last line is kept for the person to read, as the daemon log is: the launcher could append its `eidnara-host:` line to `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, which `eidnara doctor` already names, so that "see the daemon log" is true also where no daemon ever started.
