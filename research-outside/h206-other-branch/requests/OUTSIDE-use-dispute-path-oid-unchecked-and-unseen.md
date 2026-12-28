OUTSIDE use: the one command that takes a git object id takes any forty hex characters, shows the citation nowhere afterwards, and its mark holds on the branch where the cited file says the opposite

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), bet "That rule was for the other branch". Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, a scripted model behind my proxy, a made-up repository `tidewater-pi`. Evidence: `research-outside/h206-other-branch/runs/t11-*` on `eid-outside/eid-1/outside-h206-usability`.

**Why a person on two branches comes here.** `/eidnara-memory-mark` is the only documented command that knows of git: `mark_disputed` and `contradict` "cite evidence with --evidence, --path, or both", and "--path names a relative repository path without spaces and a 40- or 64-character lowercase hex git object id". A person on `main` who is given `On this branch run the tests with the flag --strict-ledger.` reads this as the way to say "the file here speaks against that rule".

**Run 1, a real file at a real commit.** On `main`: `/eidnara-memory-mark mark_disputed mem_82bb502fa1e4983881cba738d134697f --path scripts/test.sh@0a5ec00da6acd21b7092ed9f110c4727c80f9102` (the commit of `main`, whose `scripts/test.sh` takes no flag). The dialog: `mark_disputed on mem_82bb… changes what is served (active -> disputed):` / `- auto_inject: visible -> hidden` / `- auto_search: visible -> hidden` / `- explicit_search: visible -> labeled`. Enter: `## Eidnara Memory: Applied` / `Disposition active -> disputed, by mark_disputed on mem_82bb502fa1e4983881cba738d134697f` / `Receipt #190.`

Then `git checkout ledger-v2`, where `scripts/test.sh` does take `--strict-ledger` and the cited file says nothing against the rule: the new session's request (150) does not hold the rule. The mark is the project's; the evidence was one branch's.

**Run 2, a file and an object that exist nowhere.** `/eidnara-memory-mark mark_disputed mem_fdd0441917f653e3d55bd2df0d2e2408 --path no/such/file.txt@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`: the same dialog, Enter, `## Eidnara Memory: Applied` / `Disposition active -> disputed, by mark_disputed on mem_fdd0441917f653e3d55bd2df0d2e2408` / `Receipt #196.` The usage's line of refusals reads "invalid_input (missing or malformed evidence), not_found (unknown, retired, or foreign evidence or object)"; a person takes from it that a path or an object that is not there is refused. It is not: a mistyped commit disputes the rule all the same.

**Where the citation can be read afterwards.** Nowhere that I found: the list says `not in block: User stated: On this branch run the tests with the flag --strict-ledger.` (the same words as for a rule marked stale, so the two marks cannot be told apart there); the search tool says `trust=[labeled] (kept for search; no line of its own in <project-memory>)` with the capture's rationale and no path; the gateway's `memory_read` says `"provenance":{"label":"disputed","lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}`. Three surfaces, zero show the path or the object id that the person typed.

**Where it stands in the code.** `crates/daemon/src/kernel_routes/commit.rs`, on `evidence_ref`: "The route stores the bytes it received and does not look the object up in the repository." So this is as built; the usage text and the README do not say it.

**What I would change.** (1) Say in the usage that the path and the id are stored as typed and not looked up, or look them up in the session's repository and refuse what is not there. (2) Show the citation where the mark is shown: `not in block (disputed: scripts/test.sh@0a5ec00)` in the list and in the search result. (3) Say in the usage that a mark holds on every branch. Limits: Pi alone, each run once.
