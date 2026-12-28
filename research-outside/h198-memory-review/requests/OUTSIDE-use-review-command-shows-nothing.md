OUTSIDE use: the review that runs by default changes memories, and `eidnara review` shows none of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the default branch's tip `3bf3cb084d` made by the README's Install block, host x86_64, Pi 1.10.0. A proxy of my own stood before the product's first start (started 13:50:59 UTC, first Pi session 13:54:55 UTC): a CONNECT proxy on 127.0.0.1:18198 with a certificate of my own, Bedrock's host answered locally by a scripted model (the repository's `BedrockPeer` with my script), every other host refused with 403 (`~/research/outside/proxy/connects.jsonl`: 4 kinds of line, `pi.dev` and `models.opencode.ai` refused; `model-requests.jsonl` holds every request whole with its answer). Fixture key, made-up text.

**The run.** Project `pier`, 41 memories typed into three Pi sessions (forty statements and one later value). At 13:59:37 I wrote `"memory_reviewer": { "enabled": true }` into the user's `eidnara.jsonc`, as section 2 of `docs/memory-reviewer-operations.md` names the key, and set nothing else, so `review` is `session` and `apply` is `contest`. A fourth Pi session (14:00:41 to 14:02:13) typed six plain sentences; a fifth began at 14:03:27. The daemon's log, `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`:

    2026-12-28T14:03:53Z daemon: memory_reviewer change detection session=80c75cd1ff512fd5 messages=6 withheld=0 unjudged=0 left_out=0 statements=43 omitted=0 requests=1 render_refused=0 findings=6 ungrounded=0 replaced=2 contested=1 retired=2 ended=1 refused=0 covered=true

So one request went to the model (the proxy has it as seq 76) and six memories changed: two superseded, one marked contested, two taken out as no longer applying, one piece of open work ended.

**What the documented command says, 46 seconds later, in the project's directory** (`~/research/outside/runs/05-pi-after-review-cli.txt`):

    $ eidnara review list
    Project: /data/tsw/tmp/h198.8jxA/p/pier
    No completed outcomes on this page.
    End of walk. Outcomes completing behind the cursor appear on a fresh walk.
    $ eidnara review list --json
    {"kind":"page","project_root":"/data/tsw/tmp/h198.8jxA/p/pier","items":[],"next":null}
    $ eidnara review status        (every counter that is not 0)
    Activation (disclosure admission, not application): open
    metadata_quota_bytes: 268435456
    metadata_headroom_bytes: 268435456

All 35 other counters read 0, `attempts_attempted`, `jobs_completed` and `receipts_complete` among them. `eidnara review show <id of a changed memory>` answers `review show requires one lower-hex sha256 causal identity` (exit 2), and the list gives no such identity. `eidnara review outcome <id>` prints serve counts and no change.

**The counts.** Changes the review wrote: 6. Lines of `eidnara review list` that show one: 0. Model requests the review sent: 1 (proxy). `attempts_attempted` in `eidnara review status`: 0.

**Sentences that part from this.** Section 4 of the operations document opens: "`review.list` and `review.read` (wire document 7.8, protocol 3) are the only ways to see what the MemoryReviewer concluded." Under the default `review: session` they show nothing of what it concluded. The CLI's README says of `list` and `show`: they "read the completed MemoryReviewer outcomes of the project". Section 2 does say, 95 lines earlier (line 142) and inside one paragraph of about 700 words, that session requests "are not recorded in the attempt ledger and spend no review hold"; a person who came for "what did it change" reads section 4 and `eidnara review --help`, runs the list, and is told that nothing completed.

**Where the changes can be seen today.** `/eidnara-memory-mark list` in a session of the project (47 rows, ten pages of five) marks the changed rows `block, contested`, `not in block, replaced`, `not in block, no longer applies`, `not in block, ended`. Neither that list nor a search of it by id says that a review made the change, when, or by which sentence (see `OUTSIDE-use-review-change-names-no-cause.md`). The daemon's log line above has the counts and no memory.

**Where it stands.** `packages/cli/src/commands/review.ts` reads `review.list`, which pages the Memory Store's receipts; `crates/daemon/src/memory_reviewer/change_detection.rs` writes each change as a Kernel commit and records its pass as a Kernel receipt whose payload is the pass's counts, outside that ledger.

**What I would change.** Have `eidnara review list` (or a `review changes`) page the session review's changes from the Kernel: one line a change with the statement's id and opening words, the effect, the day, and the sentence that made it; and have `eidnara review status` count session passes and their requests. Until then, say in section 4 and in the CLI's README that the list covers the per-memory review alone and name `/eidnara-memory-mark list` as the place where a session review's changes show.
