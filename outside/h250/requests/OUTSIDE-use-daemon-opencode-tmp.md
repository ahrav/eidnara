OUTSIDE use: the daemon's OpenCode puts 13 MB of its code into `/tmp` whatever `TMPDIR` says and leaves it there; the README's list of what to delete names `eidnara-` entries alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), from the count of files that an install and a first hour leave outside the directories the README names. Build: `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, OpenCode 1.19.6, host x86_64.

**What I saw.** Every person of the walk had a `TMPDIR` of their own (as a company profile sets one, and as a machine with a `noexec` or small `/tmp` needs). The person's own OpenCode and the plugins kept to it. The OpenCode that the daemon starts for a model run did not: behind the first summary of an OpenCode session, three entries of the person stood in the machine's `/tmp`:

```
$ find /tmp -maxdepth 1 -user "$(id -un)" -newer <a file from before the walk> -printf '%p %s bytes %TT\n'
/tmp/.bun-1001-71b650bef1b3e52c.node 514960 bytes 09:35:40
/tmp/.bun-1001-89812e6e6a68aaeb.so 12846400 bytes 09:35:40
/tmp/opencode 40 bytes 09:35:39
```

They were made as the daemon's OpenCode came up for its first run: the session of 16 long turns began at 09:35:29, and the first of 6 summarizer calls with the agent `opencode/1.19.6` reached the model at 09:35:41. The same two file names stand in the person's own `$TMPDIR` from their own OpenCode. The three entries were still there 27 minutes later, and behind `eidnara daemon stop` of that data root; nothing of the product removes them.

`strace -f -y -e trace=openat,mmap` on the daemon's tree during a second such session: in each of 6 model runs the daemon's OpenCode opened both files from `/tmp` and mapped them executable, 12 mappings in all:

```
mmap(ADDR, 10989568, PROT_READ|PROT_EXEC, MAP_PRIVATE|MAP_FIXED|MAP_DENYWRITE, 13</tmp/.bun-1001-89812e6e6a68aaeb.so>, ADDR)
mmap(ADDR, 331776, PROT_READ|PROT_EXEC, MAP_PRIVATE|MAP_FIXED|MAP_DENYWRITE, 13</tmp/.bun-1001-71b650bef1b3e52c.node>, ADDR)
```

**Where it stands.** `crates/host-runtime/src/model_execution/subprocess.rs` line 431 starts the child with `.env_clear()`; `crates/host-runtime/src/model_execution/opencode.rs` (lines 322 to 356) gives it `OPENCODE_DB`, `OPENCODE_CONFIG_CONTENT`, four switches and a fresh `HOME` below the data root, and no `TMPDIR`. `rg 'TMPDIR|temp_dir\(\)' crates/host-runtime/src/model_execution crates/daemon/src/bin/eidnara_host` finds 0 lines. A program that Bun compiled unpacks its native libraries into the temporary directory of its environment, which is then `/tmp`.

**What the README says.** "Removing what Eidnara stored" lists four places, the fourth: "In `/tmp` each file and directory of yours whose name begins with `eidnara-`", and "where `TMPDIR` is set, the fourth are there and not in `/tmp`". So a person who set `TMPDIR` is told that nothing of Eidnara's stands in `/tmp`, and the three entries above carry no `eidnara-` in their names. Count of the control walk: in `/tmp`, 3 entries and 13.4 MB that the list does not name; in the person's `$TMPDIR`, 2 files under `eidnara-<uid>` that it names.

**What a `/tmp` that refuses execution does: one run, with a limit.** Hardened company images mount `/tmp` with `noexec`, and the person then points `TMPDIR` at a place that allows it; the daemon's OpenCode would still load from `/tmp`. I could not mount; I had strace refuse every `mmap` of the two files in the daemon's tree (`-P <file> -e trace=mmap -e inject=mmap:error=EPERM`): 18 maps refused in 6 runs, and all 6 summaries were still made and published (`last history_summarizer: published seq 6`). So in this run the loss of the two libraries did not stop a model run. The limit: the injection refused the first, read-only map, where a `noexec` mount refuses the executable one; a real mount was not available.

**Why it counts.** (1) The removal list is short by these entries, and it tells a person with `TMPDIR` that `/tmp` is clean. (2) Where `/tmp` is memory, as on this host, 13.4 MB a user stand there until someone deletes them. (3) The path is fixed by the user id and a digest and lies in a directory every user can write; whether another user of the machine can put a file of that name there first is a question for a seat of the attack lens, and I did not try it.

**What I would change.** Give the daemon's harness copies a temporary directory below the run's own directory under the data root (`TMPDIR`, and `BUN_TMPDIR` for OpenCode), which the run's cleanup already removes; or hand on the starter's `TMPDIR` as the proxy settings are handed on. Until then, name `/tmp/.bun-<uid>-*` and `/tmp/opencode` in the README's list.

Records on the seat's host: `~/research/outside/evidence/tmp/` (`c1-tmp.strace.tmp-lines`, `c1-tmpnoexec.strace`, `c1-tmpnoexec.txt`). The seat removes its three entries from `/tmp` at its end.
