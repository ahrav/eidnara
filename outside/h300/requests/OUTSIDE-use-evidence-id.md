OUTSIDE use: a mark's usage asks for "a live evidence id of this project", and no surface of a default install prints one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, built and installed by the README's Install block on this x86_64 host, Pi 1.10.0 and OpenCode 1.19.6, a scripted Bedrock peer (the rig of seats h225 and h288 with one added line that makes the agent call a tool). One run of each command; a default install (`source_capture`, `memory_reviewer` and `contradiction_candidates` not set).

**What I saw.** A person wants to mark a stored rule disputed. `/eidnara-memory-mark mark_disputed mem_97e6325030e1fe43488a510279dad074` in Pi answers with the usage, whose lines for this case read, word for word:

```
mark_disputed and contradict cite evidence with --evidence, --path, or both; the other events take neither.
--evidence names a live evidence id of this project; --path names a relative repository path without spaces and a 40- or 64-character lowercase hex git object id.
Refusals: invalid_input (missing or malformed evidence), not_found (unknown, retired, or foreign evidence or object), admission_policy (also where the daemon has memory off for this project), class_over_declared, operation_key_reused.
```

I did what it says with every id that the product had shown me for this memory. `/eidnara-memory-mark show mem_97e6…` prints "session: 01a2c457-744c-7523-97a0-43ceac4d18d6" and "message: 5d8b2079"; the list prints `mem_` ids; the agent's `eidnara_search` prints the same three and `"citation":"source_capture_off"`.

```
/eidnara-memory-mark mark_disputed mem_97e6325030e1fe43488a510279dad074 --evidence 5d8b2079
## Eidnara Memory: Preview Refused
The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)

/eidnara-memory-mark mark_disputed mem_97e6325030e1fe43488a510279dad074 --evidence 01a2c457-744c-7523-97a0-43ceac4d18d6
## Eidnara Memory: Preview Refused
The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)

/eidnara-memory-mark mark_disputed mem_97e6325030e1fe43488a510279dad074 --path README.md@310f3980a081a8b4db0c21b53c3994c75fb2e367
## Eidnara Memory: Applied
mark_disputed: evidence speaks against it. It leaves the block and stays listed, and a search can still find it.
Disposition active -> disputed, by mark_disputed on mem_97e6325030e1fe43488a510279dad074
Receipt #5.
```

So `--path` can be followed (the id came from `git rev-parse HEAD:README.md`; the usage says "git object id" and names neither a blob nor a commit) and `--evidence` cannot on a default install: 0 of the 3 kinds of id a person is shown is an evidence id, and the refusal says "the named object", which reads as the memory, whose id was right.

Where an evidence id does show, found by reading the source and one more run: (1) with `"source_capture": {"enabled": true}` in the user's file the agent's `eidnara_search` prints, inside the JSON line under a result, `"citation_evidence":["srcev:50eebadba10487f877484d2b67acb1622ee1c4a89a5119dfa2aa29426f84efaf"]`, and `/eidnara-memory-mark mark_disputed mem_0ec04b9566b5cc13705f4642c679126e --evidence srcev:50eebadba10487f877484d2b67acb1622ee1c4a89a5119dfa2aa29426f84efaf` then answered "Applied … Disposition active -> disputed … Receipt #51" (that id is the memory's own source, so the run shows the form and nothing about what counts as evidence against it); neither `list` nor `show` prints it. (2) The agent's `candidates` action (`evidenceId: item.evidence_id` in `packages/opencode-plugin/src/tools/eidnara-memory/candidates.ts`), which both harnesses refuse on a default install: Pi "Validation failed for tool \"eidnara_memory\": action: expected one of [\"create\",\"get\",\"revise\",\"archive\",\"merge\"]", OpenCode "Error: Action 'candidates' is not allowed in this context."; with the setting that admits it, it answered "off in the daemon" in every try (the finding `OUTSIDE-use-candidates-stay-off.md`). The usage names neither place. The README names `--evidence` once, as a flag that needs `--` in `opencode run`.

Also seen behind the applied mark: the list shows the memory as "not in block: User stated: …" with no word "disputed" and no legend line for it (the legend has one for "stale"), and the answer names no way back; `show` alone says "It cannot enter the block: the daemon holds it as disputed."

**Where.** `packages/opencode-plugin/src/shared/memory-mark-command.ts` lines 66 to 75 (the usage), `renderToolStateText` for `invalid:not_found`, `packages/opencode-plugin/src/shared/memory-list.ts` (the legend).

**What I would change.** The sentence that would have been true: "--evidence names an evidence id, of the form srcev: and 64 hex characters. With source_capture.enabled the agent's memory search prints it as citation_evidence; without it no surface does, so cite a file with --path <path>@<the output of `git rev-parse HEAD:<path>`>." And a refusal that says which of the two named things was not found: "No evidence of this project has the id 5d8b2079." A legend line for "disputed" beside the one for "stale".

Records: `~/research/outside/out/c3-01-told.txt`, `c3-02-told.txt`, `c3-03-search.txt`, `c10-01-subdir.txt`, `c11-09-sourcecap.txt`, `c11-12-candidates3.txt` (and the same files on the branch `eid-outside/eid-1/outside-h300-usability` under `outside/h300/out/`).
