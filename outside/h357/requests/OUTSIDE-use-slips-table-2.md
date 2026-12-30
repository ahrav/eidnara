OUTSIDE use: the slips table, part 2 of 4 (the slips of the directory, of a variable that is not set, and of a line taken again)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73, release build by the README's Install steps, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`; run between 17:58 and 18:07 UTC on 30 December. 97 records in four parts, in the order run; the whole of each record (both streams unshortened and `workspace show` of every workspace of every root before and behind the line) stands in `~/research/outside/slips.log` and under `outside/h357/out/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`; the rig that made it under `outside/h357/rig/`.

The key to a record and the recurring lines stand in part 1 (`OUTSIDE-use-slips-table-1.md`).

```
D01-below-archive (a) means: archive the project at $P/alpha; typed from inside it, a folder below the root
  $ host workspace archive --workspace alpha --directory $P/alpha/sub --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused: $S/p/alpha/sub is inside $S/p/alpha, and the archive would take all memory of $S/p/alpha out of use; give that folder if you mean it; nothing was written | moved: nothing
D01b-below-show (a) means: the same folder read first
  $ host workspace show --workspace alpha --directory $P/alpha/sub
  exit 0 | out: {"memories":6,"kept_for_one_person":0,"state":"open","root":"$S/p/alpha"} | err: [READ] | moved: nothing
D02-above (a) means: archive the project at $P/alpha; the folder above it given
  $ host workspace archive --workspace alpha --directory $P --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:55Z"} | err: [ARCHIVED] | moved: nothing
D02b-above-delete (a) means: delete the memory of the project at $P/alpha; the folder above it given
  $ host workspace delete-memory --workspace alpha --directory $P --operator op-1
  exit 0 | out: {"joined":[],"state":"done"} | err: [DELETE_DONE] | moved: nothing
D03-trailing-slash (a) means: archive the project at $P/alpha; a slash behind the path
  $ host workspace archive --workspace alpha --directory $P/alpha/ --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:56Z"} | err: [ARCHIVED] | moved: a:P/alpha=6o->6a
D04-relative (a) means: archive the project at $P/alpha; from $P, the path relative
  $ host workspace archive --workspace alpha --directory alpha --operator op-1
  exit 2 | out: - | err: eidnara-host: --directory requires an absolute path of at most 4096 bytes | [USAGE, 40 lines] | moved: nothing
D05-tilde (a) means: archive a project; the path with a quoted tilde
  $ host workspace archive --workspace alpha --directory "~/p/alpha" --operator op-1
  exit 2 | out: - | err: eidnara-host: --directory requires an absolute path of at most 4096 bytes | [USAGE, 40 lines] | moved: nothing
D06-link (a) means: archive the project at $P/alpha; by a link to it
  $ host workspace archive --workspace alpha --directory $P/alpha-link --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:57Z"} | err: [ARCHIVED] | moved: a:P/alpha=6o->6a
D07-dotgit (a) means: archive the project at $P/alpha; its .git given
  $ host workspace archive --workspace alpha --directory $P/alpha/.git --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused: $S/p/alpha/.git is inside $S/p/alpha, and the archive would take all memory of $S/p/alpha out of use; give that folder if you mean it; nothing was written | moved: nothing
D08-dotdot (a) means: archive the project at $P/alpha; the path through the neighbour and back
  $ host workspace archive --workspace alpha --directory $P/beta/../alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:58Z"} | err: [ARCHIVED] | moved: a:P/alpha=6o->6a
D09-no-such (a) means: archive the project at $P/alpha; two letters swapped in the path
  $ host workspace archive --workspace alpha --directory $P/alhpa --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused with directory_unresolved; nothing was written | moved: nothing
D10-old-checkout (a) means: archive the project at $P/alpha; the path of an old checkout beside it
  $ host workspace archive --workspace alpha --directory $P/alpha-old --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:59Z"} | err: [ARCHIVED] | moved: nothing
D11-file (a) means: archive the project at $P/alpha; a file of it given
  $ host workspace archive --workspace alpha --directory $P/alpha/README.md --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused with directory_unresolved; nothing was written | moved: nothing
D12-root (a) means: archive a project; the path is /
  $ host workspace archive --workspace alpha --directory / --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:59Z"} | err: [ARCHIVED] | moved: nothing
D13-home (a) means: archive a project; the path is the home directory
  $ host workspace archive --workspace alpha --directory $HOME --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused with directory_unresolved; nothing was written | moved: nothing
E01-ws-unset-quoted (a) means: archive the workspace in $WS; the variable is not set in this shell
  $ host workspace archive --workspace "$WS" --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: --workspace requires a value | [USAGE] | err: - | moved: nothing
E02-ws-unset-bare (a) means: the same, unquoted
  $ host workspace archive --workspace $WS --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: --workspace requires a value | [USAGE] | err: - | moved: nothing
E03-ws-part-unset (a) means: archive the workspace team-$TEAM; TEAM is not set
  $ host workspace archive --workspace "team-$TEAM" --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:01:34Z"} | err: [ARCHIVED] | moved: nothing
E04-dir-part-unset (a) means: archive the project at $P/$NAME; NAME is not set
  $ host workspace archive --workspace alpha --directory "$P/$NAME" --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:55Z"} | err: [ARCHIVED] | moved: nothing
E04b-dir-part-unset-delete (a) means: delete the memory of the project at $P/$NAME; NAME is not set
  $ host workspace delete-memory --workspace alpha --directory "$P/$NAME" --operator op-1
  exit 0 | out: {"joined":[],"state":"done"} | err: [DELETE_DONE] | moved: nothing
E05-dir-dropped (a) means: delete the memory of the project in $DIR; a script that adds --directory only where DIR is set, and DIR is not set
  $ host workspace delete-memory --workspace alpha ${DIR:+--directory "$DIR"} --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: a:alpha=5o->0o
E06-dir-unset-bare (a) means: archive the project in $DIR; unquoted and not set
  $ host workspace archive --workspace alpha --directory $DIR --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: --directory requires a value | [USAGE] | err: - | moved: nothing
E07-operator-unset (a) means: archive alpha as $USER; USER is not set, as under cron
  $ host workspace archive --workspace alpha --operator "$USER" 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: --operator requires a value | [USAGE] | err: - | moved: nothing
E08-dir-all-unset (a) means: archive the project at $ROOT/alpha; ROOT is not set
  $ host workspace archive --workspace alpha --directory "$ROOT/alpha" --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused with directory_unresolved; nothing was written | moved: nothing
F01-restore-the-neighbour (a) means: alpha is archived (by the line before, not shown); end its archive; the neighbour's id typed
  $ host workspace archive --workspace alpha --operator op-1 >/dev/null 2>&1; host workspace restore --workspace beta --operator op-1
  exit 0 | out: {"state":"open"} | err: [RESTORED] | moved: a:alpha=5o->5a
F01b-show (a) means: read alpha back
  $ host workspace show --workspace alpha
  exit 0 | out: {"memories":5,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T18:01:36Z"} | err: [READ] | moved: nothing
F02-archive-again-other-operator (a) means: a second operator archives alpha, which op-1 archived at the time above
  $ sleep 2; host workspace archive --workspace alpha --operator op-2; host workspace show --workspace alpha
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:01:36Z"} | {"memories":5,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T18:01:36Z"} | err: [ARCHIVED] | [READ] | moved: nothing
F03-restore-twice (a) means: the restore line taken twice from history
  $ host workspace restore --workspace alpha --operator op-1; host workspace restore --workspace alpha --operator op-1
  exit 0 | out: {"state":"open"} | {"state":"open"} | err: [RESTORED] | [RESTORED] | moved: a:alpha=5a->5o
F04-delete-archived (a) means: delete the memory of an archived workspace, then read it
  $ host workspace archive --workspace alpha-2 --operator op-1 >/dev/null 2>&1; host workspace delete-memory --workspace alpha-2 --operator op-1; host workspace show --workspace alpha-2
  exit 0 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T18:01:39Z"} | err: [DELETE_PENDING] | [READ] | moved: a:alpha-2=3o->0a
```
