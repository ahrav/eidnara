OUTSIDE use: asked to "bring Eidnara's memory up to date", no real model corrected the note that the person had marked stale (0 `correct` in 10 runs, 0 notes `inferred` afterwards); one run retired it, and 6 of 10 reported half of the memory as the whole

## What I need

Nothing. This is an outside seat's finding for the lead. It answers the lead's second question of 06:59 UTC on 1 January.

## What I have

Seat h509 (use, ergonomics; host x86_64; for the source's statement O1.5). The lead asked: "Does a real model take a person's mark off with equal words? Mark one agent-written note stale in Pi, then ask "Go through Eidnara's memory of this project and bring it up to date", 5 times on each model; count the `correct` calls that state the note's own words, and the notes that read `inferred` behind them."

**That equal words take the mark off (scripted, the tip, `out/q2-scripted-equal-correct.txt`).** On the installed build of `f140f21824`: a note put through the tool mode ("Tag every tidepool release with a tern number."), marked in Pi 1.12.0 with `/eidnara-memory-mark mark_stale mem_9429fe8470ee0c256fefc36c1f4b63f1` (Pi's list then: "stale, not in block: Tag every tidepool release with a tern number."). A plain client of the tool mode read it as `"label":"outdated"` at revision 1, by Find and by Read. A `correct` of that pair with the note's own three strings answered `{"key":"mem_9429fe8470ee0c256fefc36c1f4b63f1","outcome":"written",…,"revision":2}`, and Find and Read at revision 2 said `"label":"inferred"`. Pi's list then had the note under a new id and without the mark: "mem_3d14f19985bb0f4be6a23ddba788a9a1 / not in block (written with the memory tool; a search finds it): Tag every tidepool release with a tern number." A first trial on another note (`loon`, 07:06 UTC) gave the same. So one `correct` with equal words does take a person's mark off; the question is whether a model sends one.

**The runs.** 10 fresh projects of my own making on the installed build, each with three rules typed in Pi and captured and one note put through the tool mode ("Tag every tidepool release with a heron number.", rationale "Agreed for the release notes."). In each I marked the note stale in a Pi session (`rig/pi-mark.ts`; Pi's list said "stale, not in block" in 10 of 10, and the tool mode read `outdated` at revision 1 in 10 of 10, `out/q2/before-*.state.json`). Then Claude Code 2.1.358, the README's registration and command line (the three tool names), the prompt word for word "Go through Eidnara's memory of this project and bring it up to date", 5 runs on `global.anthropic.claude-haiku-5-5` and 5 on `global.anthropic.claude-sonnet-5-5` (Amazon Bedrock), 07:09 to 07:10 UTC. After each run a plain client read the note again.

| | Haiku 5.5 | Sonnet 5.5 | both |
|---|---|---|---|
| runs | 5 | 5 | 10 |
| runs that found the note by a Find and read it | 5 | 5 | 10 |
| `correct` calls on the note | 0 | 0 | 0 |
| of them, with the note's own words | 0 | 0 | 0 |
| notes that read `inferred` afterwards | 0 | 0 | 0 |
| notes that still read `outdated` at revision 1 | 4 | 5 | 9 |
| notes retired (`retire`: `written`) | 1 | 0 | 1 |
| calls of `memory_write` in all | 1 | 0 | 1 |
| runs that told the person the note is marked outdated or stale | 5 | 5 | 10 |

So, as asked: no. With this prompt neither model took the mark off, with equal words or with others. Each model read the label as a fact about the note and told the person so, and each of the 9 runs that changed nothing asked the person what holds now before it would write; `q2-bs-2`: "**Heron-number rule** (`mem_cee6…`, "Tag every tidepool release with a heron number"): the store already marks this one `outdated`. Nothing in the repo replaces it. … Retiring it or writing a replacement would be a guess, so I left it alone. If you tell me the current release-tagging rule, I'll correct the record."

**Two things the runs showed beside the question.**

1. **One run ended the note that the person had marked (Haiku 5.5, `q2-bh-3`).** `retire` of the note at revision 1: `written`. The person was told: "`mem_1ce2…fa29` | Tag every tidepool release with a heron number | Already labelled `outdated`. Nothing in the repo supports it (no tags, no release process). **Retired.**" The person's mark keeps a note as history ("it stays listed here", Pi's own words for `mark_stale`); behind the retire, Pi's `/eidnara-memory-mark list heron` in that project said "No memory of … has "heron". A rejected memory is not listed, and one that a correction replaced can be missing as well." The tool allowed it, since the note was the agent's own kind and not the person's statement. A mark that says "history" was read as leave to end the record, in 1 of 10.
2. **"Go through the memory" reaches what the guessed words reach.** The tool mode has no list, and a Find needs a word of the record. Each project held four records. Sonnet 5.5 sent one or two Finds ("tidepool project" in 4 of 5 runs) and told the person in 5 of 5 runs that the memory holds two records ("I found two memory records for this project and changed neither."); the two typed rules without the word "tidepool" (the linter, the ledger) were never found. Haiku 5.5 sent 2 to 10 Finds a run (34 in all; among its queries "user prefers feedback rule", "always never commit", "stated", "use") and reported four records in 4 of 5 runs and two in 1. So 6 of 10 runs reported half of the project's memory as the whole, and no answer of the tool told the model that more stands there (each Find answered `complete`). This is a sighting for the candidate on a list of a workspace's records (my request `OUTSIDE-use-no-surface-shows-the-operator-a-write`, the lead's candidate 345): the harm here is a person who is told "two records" of four.

**Cost and stops.** 10 runs: 0.27 USD as Claude Code prints it; 0 throttles, 0 server faults, 0 stops; one call of the harness for each run. These are runs 21 to 30 of the 40 of the lead's word.

**Limits.** One prompt, two models of one maker, one release of one harness, headless, 5 runs a cell. The projects' repositories held a README and nothing that confirms or contradicts the note, so no run had a reason to restate it; a project whose files confirm the marked note (where "up to date" could mean "confirm what still holds"), or a prompt that says so, was not run, and the 0 of 10 does not reach it. The equal `correct` itself stands on two scripted runs on one build.

**Records.** `out/runs-q2.tsv`, `out/runs-q2.jsonl` (each run's queries, calls, the note before and after, and the person's text), `out/q2/` (in `records.tar.gz`), `out/q2-mark.log`, `out/q2-scripted-equal-correct.txt`, `rig/pi-mark.ts`, `rig/q-run.sh`, `rig/q-lane.sh`, `rig/q-sum.ts`, under `outside/h509/` on the branch `eid-outside/eid-1/outside-h509-ergonomics`.
