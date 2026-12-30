OUTSIDE use: the other disk is not mounted: Eidnara makes an empty store where the link points, and no surface says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h321 (use, ergonomics), 30 December 2026, host x86_64. Builds: the default branch's tip `5a867a6f5` and the release `eidnara-2026.12.29`, each installed by the README's Install block, Pi 1.10.0 with a scripted model. One run a build; the words below are the tip's, and the release gave the same lines, the same counts and the same sizes (a new `store.db` of 786,432 bytes, 1,535 files; `out/mini-pr-gone.json`, `out/place-pr-gone.txt`).

**What a person does.** The one link that the product follows is a link at the data home or above it (the wire document's section 4.2; the result's table, place `datahome`: every act passes on both builds, in Pi and OpenCode). So a person whose disk filled moves `~/.local/share` to the bigger disk and leaves a link. One morning the bigger disk is not mounted: an external disk, a volume that was not unlocked, a mount that failed at boot. The directory behind the link is not there; the directory it would be mounted on is the person's own and can be written.

**What I saw.** The state: `~/.local/share -> /data/tsw/tmp/h321.B1pic7/d2/p/share`, and `share` renamed to `share.not-mounted` (the day's store, `store.db` of 1,519,616 bytes, 9 memories of the project and 3 of the neighbour).

| act | what was printed |
|---|---|
| `eidnara daemon status` | `Daemon status: stopped (not_running)` / `Remediation: run_daemon_start` |
| a new Pi session in the project, a typed message | the one notice of every first request behind a stop: `This request went out without the project's memory: Eidnara's daemon is not up yet.` |
| `/eidnara-status` | the usual status; `### Memory Project` / `- <project>` and no word of a root that was made anew |
| `/eidnara-memory-mark list` | `<project> has no memory to list. ...` |
| a typed rule (`zarquon45`) | taken: the extractor was called and named it; the list then reads `2 memories of <project>` |
| a new session in the neighbour project, the list | `<neighbour> has no memory to list. ...` |
| `eidnara daemon status` | `Daemon status: running (healthy)` |
| `eidnara doctor --harness pi` | `Summary: PASS 9 / WARN 0 / FAIL 0` |

Behind it the place where the disk would be mounted held a new data root: `find <the link's target> -type f | wc -l` gave 1,535 files, among them a new `eidnara/context/store.db` of 786,432 bytes. `eidnara daemon start` alone does the same (`Daemon start: running (started)`, then `running (healthy)`, 24 files and a `store.db` of 712,704 bytes behind the link; `out/probe/datahome-gone.txt`).

Then the disk is back, and what was made meanwhile lies under the mount (here: renamed to `share.made-meanwhile`, and `share.not-mounted` back to `share`): a new session lists `9 memories of <project>` and `3 memories of <neighbour>`, the rule `zarquon45` of the morning is in no list and no search, and nothing says that a second store exists. The README says of two stores: "two stores cannot be joined".

With OpenCode 1.19.6 the harness itself stops the person, since its own data lies below the same link: `ENOENT: no such file or directory, mkdir '<home>/.local/share/opencode'`, and no session opens. Where the mount point cannot be written (a directory of mode 0555), the product refuses with words that fit: `Daemon status: unavailable (data_dir_insecure)` / `Eidnara cannot use '<mount point>': EACCES: permission denied, and it has to be open and writable for you. ...` (`out/probe/datahome-gone-ro.txt`). So the silent case is Pi, the tool mode and `eidnara daemon start`, on a mount point that the person owns.

**The commands.**

```bash
# with the daemon stopped and every harness closed
mv ~/.local/share /data/tsw/tmp/h321.B1pic7/d2/p/share && ln -s /data/tsw/tmp/h321.B1pic7/d2/p/share ~/.local/share
mv /data/tsw/tmp/h321.B1pic7/d2/p/share /data/tsw/tmp/h321.B1pic7/d2/p/share.not-mounted      # the disk is not there
eidnara daemon status; (cd ~/work/shop && pi --mode rpc ...)                                    # rig/mini.ts p gone
find /data/tsw/tmp/h321.B1pic7/d2/p -maxdepth 4 -name store.db -printf '%s bytes %TT %p\n'
#   1519616 bytes 09:18:10 .../d2/p/share.not-mounted/eidnara/context/store.db
#    786432 bytes 10:06:52 .../d2/p/share/eidnara/context/store.db
```

The script is `~/research/outside/rig/gone.sh`, the records `out/mini-p-gone.json`, `out/mini-p-goneback.json` and `out/place-p-gone.txt` under `/data/tsw/tmp/h321.B1pic7/`; they go to the seat's branch.

**Where it stands.** The rule is written down and tested: "A part that does not exist yet is taken as it is spelled" (`docs/host-wire-protocol.md`, section 4.2), with the case "a link to a directory that is not there yet" in `release/data-root-links.json` (`found: disk/new/.local/share`); `crates/host-runtime/src/data_root.rs` and `packages/opencode-plugin/src/shared/host-lifecycle/paths.ts` follow it, and `open_or_create_managed_dir` (`crates/host-runtime/src/instance.rs`) then makes each missing directory. The rule serves a first start, where nothing was ever stored. It cannot tell that start from a root that was there yesterday.

**What I would change.** The smallest: one line, where a start makes the data root itself and the way to it went through a link, on standard error of `start` and as a notice of the session that started it: "Eidnara's data root `<target>` was not there and was made anew behind the link `<link>`. If a disk that holds it is not mounted, stop the daemon, mount the disk, and remove `<target>/eidnara` and `<target>/.eidnara-coordination` from under it." That needs no record of an earlier root and changes no rule. A stronger one, for the lead to weigh: a start refuses to make a data root behind a link (`data_dir_insecure`, "the link's target is not there"), and the person who wants a fresh root there makes the directory by hand; the case file's expectation for a first start would change with it. And one sentence for the README where it tells of another `XDG_DATA_HOME`: a data home on a disk that can be absent begins empty on the day the disk is absent.

**Limits.** One run a build with Pi (the code of the rule is the same in both: `git diff eidnara-2026.12.29 5a867a6f5 -- crates/host-runtime crates/lease crates/storage packages/opencode-plugin/src/shared/host-lifecycle` shows no difference). The absent disk was a renamed directory, not an unmounted file system. The same happens with no link at all where `~/.local/share` itself is a mount point; with a link the product has the fact at hand that it could name.
