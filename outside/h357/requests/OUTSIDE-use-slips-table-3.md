OUTSIDE use: the slips table, part 3 of 4 (the shell of another data root, and the erase of one memory)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73, release build by the README's Install steps, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`; run between 17:58 and 18:07 UTC on 30 December. 97 records in four parts, in the order run; the whole of each record (both streams unshortened and `workspace show` of every workspace of every root before and behind the line) stands in `~/research/outside/slips.log` and under `outside/h357/out/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`; the rig that made it under `outside/h357/rig/`.

The key to a record and the recurring lines stand in part 1 (`OUTSIDE-use-slips-table-1.md`). The keys of the erase group: `mem_fcfe...` and `mem_9dc5...` are memories of the workspace alpha, `mem_2dca...` one of the workspace beta, `mem_6ced...` and `mem_472e...` of the project at `$P/alpha`, all of root a.

```
G01-other-root-show (b) means: the count of the workspace alpha of root a; the shell is the one of root b
  $ host workspace show --workspace alpha
  exit 0 | out: {"memories":9,"kept_for_one_person":0,"state":"open"} | err: [READ] | moved: nothing
G02-other-root-archive (b) means: archive the workspace alpha of root a; the shell is the one of root b
  $ host workspace archive --workspace alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:01:41Z"} | err: [ARCHIVED] | moved: b:alpha=9o->9a
G03-other-root-delete-project (b) means: delete the memory of the project at $P/alpha in root a; the shell is the one of root b
  $ host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: b:P/alpha=10o->0o
G04-no-root-show (none) means: the count of alpha; XDG_DATA_HOME is not set in this shell
  $ host workspace show --workspace alpha
  exit 1 | out: - | err: eidnara-host workspace: show refused with daemon_unreachable; nothing was written | moved: nothing
G05-no-root-archive (none) means: archive alpha; XDG_DATA_HOME is not set in this shell
  $ host workspace archive --workspace alpha --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: archive refused with daemon_unreachable; nothing was written | moved: nothing
G06-relative-root (none) means: archive alpha; XDG_DATA_HOME holds a relative path
  $ XDG_DATA_HOME=a host workspace archive --workspace alpha --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: no data directory; nothing was written | moved: nothing
G08-empty-root (none) means: archive alpha; XDG_DATA_HOME is set and empty
  $ XDG_DATA_HOME= host workspace archive --workspace alpha --operator op-1
  exit 1 | out: - | err: eidnara-host workspace: no data directory; nothing was written | moved: nothing
G07-which-root (a) means: which data root does this shell act on? each command of the host that reports on the daemon, searched for the data root's path (the string h357.yZYnu0 stands in it)
  $ for c in status probe --version release-info; do printf "%s: %s bytes, lines that hold the path of the data root: %s\n" "$c" "$(host $c 2>&1 | wc -c)" "$(host $c 2>&1 | grep -c "h357.yZYnu0")"; done; host status | jq -c "{state,reason,members:(keys)}"
  exit 0 | out: status: 526 bytes, lines that hold the path of the data root: 0 | probe: 526 bytes, lines that hold the path of the data root: 0 | --version: 113 bytes, lines that hold the path of the data root: 0 | release-info: 12290 bytes, lin... | err: - | moved: nothing
G09-no-root-show (none) means: the count of the workspace alpha of root a; a new shell in which XDG_DATA_HOME is not set, on a machine whose home holds a running product
  $ host workspace show --workspace alpha
  exit 0 | out: {"memories":11,"kept_for_one_person":0,"state":"open"} | err: [READ] | moved: nothing
G10-no-root-archive (none) means: archive the workspace alpha of root a; XDG_DATA_HOME not set
  $ host workspace archive --workspace alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:03:27Z"} | err: [ARCHIVED] | moved: c:alpha=11o->11a
G11-no-root-delete-project (none) means: delete the memory of the project at $P/alpha in root a; XDG_DATA_HOME not set
  $ host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: c:P/alpha=12o->0o
I01-erase-right (a) means: erase one memory of the workspace alpha (control, typed right)
  $ host workspace erase-record --workspace alpha --key mem_fcfe6d60fc39a91827cc9112438a814a --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [ERASE_PENDING] | moved: a:alpha=7o->6o
I02-erase-neighbour-id (a) means: erase a memory of alpha; the neighbour's id typed
  $ host workspace erase-record --workspace beta --key mem_9dc5f1ab724b89707ee79000dba6982a --operator op-1
  exit 1 | out: - | err: [NO_SUCH_KEY, add --directory] | moved: nothing
I03-erase-neighbour-key (a) means: erase a memory of alpha; the key of a memory of beta pasted
  $ host workspace erase-record --workspace alpha --key mem_2dca8155f3feacf852cf2d1f7e44846c --operator op-1
  exit 1 | out: - | err: [NO_SUCH_KEY, add --directory] | moved: nothing
I04-erase-project-key-no-dir (a) means: erase a memory of the project at $P/alpha; --directory left out
  $ host workspace erase-record --workspace alpha --key mem_6cedb78b9a68be1ea1787579d3fb5ff7 --operator op-1
  exit 1 | out: - | err: [NO_SUCH_KEY, add --directory] | moved: nothing
I05-erase-wrong-dir (a) means: erase a memory of the project at $P/alpha; the neighbour's directory
  $ host workspace erase-record --workspace alpha --directory $P/beta --key mem_6cedb78b9a68be1ea1787579d3fb5ff7 --operator op-1
  exit 1 | out: - | err: [NO_SUCH_KEY] | moved: nothing
I06-erase-other-root (b) means: erase a memory of alpha of root a; the shell of root b
  $ host workspace erase-record --workspace alpha --key mem_9dc5f1ab724b89707ee79000dba6982a --operator op-1
  exit 1 | out: - | err: [NO_SUCH_KEY, add --directory] | moved: nothing
I07-erase-key-typo (a) means: erase a memory of alpha; the last character of the key changed
  $ host workspace erase-record --workspace alpha --key mem_9dc5f1ab724b89707ee79000dba69820 --operator op-1
  exit 1 | out: - | err: [NO_SUCH_KEY, add --directory] | moved: nothing
I08-erase-again (a) means: the control's line again from history
  $ host workspace erase-record --workspace alpha --key mem_fcfe6d60fc39a91827cc9112438a814a --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [ERASE_PENDING] | moved: nothing
I09-erase-below-root (a) means: erase a memory of the project at $P/alpha; typed with a folder below its root
  $ host workspace erase-record --workspace alpha --directory $P/alpha/sub --key mem_6cedb78b9a68be1ea1787579d3fb5ff7 --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [ERASE_PENDING] | moved: a:P/alpha=8o->7o
I10-erase-id-not-read (a) means: erase a memory of the project at $P/alpha; the id of the neighbour beside the right directory
  $ host workspace erase-record --workspace beta --directory $P/alpha --key mem_472ec7cdcebd4ba5fd481c4bdc5428a0 --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [ERASE_PENDING] | moved: a:P/alpha=7o->6o
```
