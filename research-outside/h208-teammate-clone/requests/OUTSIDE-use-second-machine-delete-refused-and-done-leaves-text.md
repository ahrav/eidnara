OUTSIDE use: on a second machine the documented delete of the first person's project is refused, and "done" leaves her typed text

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64. The run continues `OUTSIDE-use-copy-serves-first-persons-path-alone`: Ben's data root holds a whole copy of Ada's `eidnara/context`, made by the README's steps for another machine. Ada then leaves the project, and Ben wants nothing of hers on his machine.

**What I saw.** The documents name one command for one project, `eidnara-host workspace delete-memory --workspace <id> --operator <id> --directory <dir>` (README, "Deleting one project's memory"), and say of `--directory`: "so a project that has moved is named by a directory at its old path". On Ben's machine Ada's path does not exist (I had taken her home off the disk for this part). Run as Ben, 18:27 UTC:

```
$ eidnara-host workspace delete-memory --workspace harborlight --operator ben --directory .../home/ada/work/harborlight
eidnara-host workspace: delete refused with directory_unresolved; nothing was written
exit 1
```

The refusal names no cure. The cure I found: make an empty directory at the other person's path and run the same line again (`mkdir -p .../home/ada/work/harborlight`), which on a real second machine is `/home/ada/...` and needs root. Then:

```
{"cause":"claim_artifacts","joined":[],"state":"pending"}      exit 1   (first run)
{"joined":[],"state":"done"}                                    exit 0   (second run, 5 s later)
```

Behind `done`, with the daemon still up, the scan of Ben's data home (`grep -r -a -o -F`) gave: Ada's project path 8 times; "Which file holds the tide table code" (a typed question) 1; "We tried caching the ledger totals in Redis and dropped it" (typed) 1; "Keep the staging port at 4777" 7; "Print every timestamp in UTC." 4; "Keep the staging port at 4610." (a rule she had corrected) 1; all in `eidnara/context/store.db`. The command's own second line says so in general ("a delete does not reach the stored history and prompt text of a session ..."), and the README says it too. What neither says is what that means here: every rule of the deleted project still stands in the store as text, because each of Ada's sessions was shown the block and typed the rules.

The same holds for one rule that Ben took in by pasting (see `OUTSIDE-use-pasted-rules-become-the-receivers-own`). `eidnara-host workspace erase-record --workspace x --key <id> --operator ben --directory ~/work/harborlight` for the two memories that held "Print every timestamp in UTC." took four runs (each first run `{"cause":"claim_artifacts",...,"state":"pending"}`, exit 1; each second run `{"joined":[],"state":"done"}`). The sentence stood 31 times in Ben's data home before and 23 times after, all in `eidnara/context/store.db-wal`, and twice in Pi's own session file under `~/.pi/agent/sessions/`.

So the only documented act that takes the other person's text off the second machine is "Removing what Eidnara stored": stop the daemon and delete `~/.local/share/eidnara` and its neighbours, which takes the second person's own memory of every project with it, plus deleting the Pi session files by hand.

**Counts.** Runs of the documented delete until `done`: 3 (one refused, one pending, one done) and one `mkdir` that the documents do not name. Of seven texts of Ada's that I looked for, still in Ben's store behind `done`: 6 (gone: the stored text of one rejected approach, "Cache the ledger totals in Redis.", 0).

**Where it stands.** `README.md`, "Erasing one memory" and "Deleting one project's memory" (lines 1217 to 1297). The refusal's word: `crates/portable-gateway/src/identity.rs` (the mapped root, line 141).

**What I would change.** (1) Have the refusal say what it needs: "no directory stands at <path>; the project is named by a directory at the path it was stored under: make one there, or name the project another way". (2) Give the delete a way to name a project that needs no directory on this machine, for a store that came from elsewhere (the path as text, or an id that the list prints). (3) In "Deleting one project's memory", say in one sentence that the rules of the project remain as text in the stored history of every session that was given them or typed them, and that only deleting all removes those.

Evidence on this host: this session's commands of 18:27 and 18:41 UTC; `~/research/outside/shots/typed.log`.
