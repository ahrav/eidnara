OUTSIDE use: while the daemon is gone the issue report says "error, class Error, code other", and names no cause

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, the repository's pinned Pi 1.10.0, fixture daemon, mock provider. The cell ran three times at the tip (`outside/h416/records/m1`, `m2`, `m3`, session `crashed`) and three times with the change below (`outside/h416/proto/p1`, `p2`, `p3`), on `eid-outside/eid-1/outside-h416-ergonomics`.

**What I did.** A real Pi session of a rule and twelve turns. Behind the seventh turn the daemon's process was ended (SIGKILL of the fixture that the rig started), two turns were typed, the daemon was started again, three more turns were typed. Then `eidnara doctor --issue --harness pi` at a pseudo terminal, on that session.

`cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_NAME=m1 H416_TURNS=12 H416_SESSIONS=plain,paused,crashed,stopped,long,forged H416_DOCTORS=one,each,all bun outside-h416/walk.ts`

**What I saw, word for word.** Both turns went out as Pi made them (17 and 19 messages, no `<session-history>`), and the report says so truly: `served_from raw, applied false`. Of the cause it says (`m1/doctor-session-4.eidnara-pi-issue-*.md`, lines 80 to 83):

```
- 2026-12-31 08:14, session 1: error, class Error, code other
- 2026-12-31 08:14, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 17
- 2026-12-31 08:14, session 1: error, class Error, code other
- 2026-12-31 08:14, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 6, daemon_ms 0, messages 19
```

2 of 2 unapplied passes carry "class Error, code other" (5 of 5 in an earlier run of the cell, where five turns fell inside the transport's pause of one second). The plugin's log has the cause beside each fact, in lines that the report counts and does not repeat:

```
rust transform failed; serving the input unchanged: shared-memory setup failed (GenericFailure) | Error: shared-memory setup failed
rust transform failed; serving the input unchanged: daemon connection backoff active for another 988 ms (EIDNARA_HOST_CONNECTION_BACKOFF) | Error: daemon connection backoff active ...
```

Beside it, the cell `paused` (the daemon's process held for one turn) is named: "error, class HostCallError, code request_deadline". So the maintainer who reads a report can tell a slow daemon, and cannot tell that there was none, which is the most ordinary reason for a request that goes out without its history edit.

**The same words stand on what the person typed.** With automatic capture on, as the product has it by default (the cells above ran with it off), the same two turns give, three runs alike (`outside/h416/records/k1` to `k3`, `H416_CAPTURE=1 H416_SESSIONS=plain,crashed`):

```
- capture, event pending, class Error, code other: 4 times, 2026-12-31 09:06 to 2026-12-31 09:06
- error, class Error, code other: 10 times, 2026-12-31 09:06 to 2026-12-31 09:06
```

So the report says that typed text waited for capture and gives the same "other" for why, 4 of 4 and 10 of 10. With the change below the same cell reads `capture, event pending, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF: 3 times` and `code GenericFailure: once`, and the `error` lines 7 and 3 (`proto/kp1` to `kp3`). The table of facts has no kind for a text that was captured later, so the report does not say whether the four reached memory once the daemon was back.

**Where it stands in the code.** `ERROR_CODES` of `packages/opencode-plugin/src/shared/log-facts.ts` ("The codes that such an error can carry: of the runtime, of SQLite, of the client for the daemon, and of the daemon") holds neither the code that the plugin's own transport gives its pause (`CONNECTION_BACKOFF_CODE = "EIDNARA_HOST_CONNECTION_BACKOFF"`, `packages/opencode-plugin/src/hooks/context/module-transport.ts` line 105, set at `connectionBackoffError`) nor the one that the native addon's failed dial carries (`GenericFailure`). `checkedFields` turns each text that is no member into "other".

**The change, as a prototype.** Commit "Prototype (outside seat h416): a pass that finds no daemon is told by its code" on the branch; as a file, `~/research/outside/h416-error-codes.patch`. Three lines in `log-facts.ts` (the two codes and their comment) and two cases in `log-facts.test.ts`, one of which takes the code from the transport's own constant, so that a renamed code fails the test.

- The test at the tip, with the cases and without the change: 7 pass, 1 fail, `- "code": "GenericFailure"` / `+ "code": "other"`. With the change: 8 pass, 0 fail (`cd packages/opencode-plugin && bun test src/shared/log-facts.test.ts`). The file's own test "has no list that takes a text of the user's: each member is a plain word" passes with the two members.
- The report of the same cell with the change, three runs alike (`proto/p1/doctor-one.eidnara-pi-issue-*.md`):

```
- 2026-12-31 08:27, session 1: error, class Error, code GenericFailure
- 2026-12-31 08:27, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 7, daemon_ms 0, messages 17
- 2026-12-31 08:27, session 1: error, class Error, code EIDNARA_HOST_CONNECTION_BACKOFF
- 2026-12-31 08:27, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 6, daemon_ms 0, messages 19
```

- Checks run with the change on this host: `biome check` of the two files (clean), `bun run typecheck` of `packages/opencode-plugin` (exit 0), and the test sets of `packages/cli`, `packages/opencode-plugin` and `packages/pi-plugin`, whose ends stand in `outside/h416/proto/checks.txt`.

**A further step that I did not build.** The product already has one word for what such a failure means: `answersLater` of `module-transport.ts` gives `starting`, `absent`, `full` or `failed` ("What a failed call says of the same one a moment later"). A `pass` fact that carried it as a member of its own list would say "absent" where the report now needs two codes to be read together.

**Limits.** Pi's flow; a fixture daemon behind an explicit connection file, so no start of a managed daemon was refused or told. `GenericFailure` is the native addon's general code, so it names the dial only for a reader who knows that; the pause's code behind it is the plugin's own.
