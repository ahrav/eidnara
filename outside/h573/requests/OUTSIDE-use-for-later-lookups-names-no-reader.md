OUTSIDE use: "for later lookups": with the switch on, the agent's search finds no word of a kept listed file, standard or ranked, and the README names no lookup that reads the copy

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h573 (use, usability; for the source's statement O3.5), build `e3c773141c3a555ed2e1fc34af4bdb7dab2ce98f` by the README's Install block, Pi 1.10.0, a scripted model of my own.

**The README's sentence (Configuration, line 2552).** "`source_capture.enabled` stores the text of your messages, the results of tools and the project documents for later lookups, and `memory_reviewer.enabled` stores them too." It is the one sentence that tells a person what the kept copy of a listed file is for.

**What I did.** With the copy of `ARCHITECTURE.md` stored (one object, one live row in the Kernel) I had the scripted agent call its search with the file's own sentence, in a new session of the same project:

- Person `p1`, a standard installation. `CALL eidnara_search {"query":"zarnwick gateway owns every write to the ledger"}`. The tool answered: "Memory: ranked search is not set up on this installation, or the daemon has just started; this answer reads the stored rows. Found 1 result ...: [1] [memory] score=0.13 id=mem_b21e2bff2964c59389c6f1018b00e237 ... User stated: We deploy from the qvx11zed branch." The one result is a typed memory that shares no word with the query but "the"; the file is not among the results (`out/walk-p1-s3-search.txt`).
- Person `p3`, ranked search set up by the repository's test-only admission records (`search status`: `admitted`, `current`), where the file's text stands in the search family's lexical tables (`lexical.original 1 rows`, `payloads.bytes 1 rows` for the other project's file by `rig/cells.ts`). `CALL eidnara_search {"query":"zarnpike gateway owns every write to the ledger"}`: "Memory: the fused ranking matched no current memory decisions. No results found for "zarnpike gateway owns every write to the ledger" in the memories of .../p3/work/shop." (`out/walk-p3-s1-search.txt`).

Two runs, 0 results that are the file. The tool's own parameter `sources` takes `memory` and `session` and nothing else. The gateway's Read "can quote source words without supplying the cited source itself" (`docs/portable-contract.md`, line 1027). I found no command of the person's and no tool of the agent's that reads a kept listed file.

**What reads it, by the schema's words (`assets/eidnara.schema.json`).** `source_capture.enabled`: "retain the exact bytes ... as Kernel source descriptors for later authorized reading". The readers that the schema names are three switches that are each off by default: `memory_reviewer.enabled`, `contradiction_candidates.enabled` ("score each settled source publication against the project's live memory decisions") and `verifier.enabled` ("re-read the repository bytes a memory decision cites"). So a person who turns on the one switch that the README's sentence names gets exact copies of `ARCHITECTURE.md` and `STRUCTURE.md` of every project kept with no end ("however old"), and nothing in that installation looks them up.

**Where the path misleads.** "for later lookups" reads, to a person, as "the agent can look it up later". The run says the opposite for a listed file, and the README's own block `<project-docs>` already gives the agent the file at each session's start without any copy being kept. The cost side is real (findings `OUTSIDE-use-listed-file-bytes-stay-14-days` and `OUTSIDE-use-removal-recipe-is-one-projects`); the benefit side has no reader a person can name.

**What I would change.** Words: "for the memory review, the contradiction candidates and the verifier, where you turn those on; no search of yours or of the agent reads them". Whether a listed file should be kept at all while none of the three readers is on is the lead's question; the measured fact for it is that with the switch alone the copies have 0 readers.

**Limits.** Two searches, one a kind of installation; Pi alone. I read the schema for the three readers and ran none of them; whether each of them reads a listed file I did not run.
