OUTSIDE use: what a host's capture stores is kept for the binding's principal alone, and the contract's text on capture does not say so

Seat outside-h501 (use, usability), for O1.6. Build: default branch at afc17cd30a, built by the README's Install block on x86_64 Linux (locked inputs from the release eidnara-2026.12.29, 8 of 8 sums equal). Client: my own step driver (Perl) at the gateway's pipes; hand-made outputs in the place of a model.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

What I did. Under workspace `notes-app`, principal `ada`, host session `chat-1`, version 2, my client handed in the part `{"id":"m-1","by":"user","text":"From now on, always write dates as day, month, year in this project."}`, was leased the piece, handed back a good output and got `taken` (run `walk2`). Then three other bindings of the same workspace asked `{"find":{...,"query":"dates","sources":["memory"],"limit":5,"deadline_ms":5000}}`:

    who3  ada, version 2, host session chat-7:  {"request_id":"f-1","results":[{"source":"memory","key":"mem_fee8bede06c0237fbd525fedb1a883e4","revision":1,"provenance":{"scope":"principal","author":"ada","applies_to":"ada"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
    who2  bob, version 2:                       {"request_id":"f-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
    who1  ada, version 1:                       {"request_id":"f-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}

The same for a part of `assistant` (`asst`, `asst2`, `asst3`): the record reads `"summary":"Assistant reported: The build uses Rust 1.98 for all crates."` with `"label":"inferred"` and `"scope":"principal","author":"ada","applies_to":"ada"`; bob at version 2 and ada at version 1 each got `"results":[]` with `complete` and `current`. Every record that my captures stored up to this note, 14 Finds with a result over 9 workspaces, carried `"scope":"principal"`; none carried `workspace`.

What the documents say. The contract defines the scope (`principal`: "the record is found and read under the binding's principal alone") and says in its first paragraph that version 2 "keeps a record that is one principal's own from every binding of another principal and from every version 1 binding". It does not say which scope a `capture` stores under. The section "Capture" and the item "A `capture` of `memory`" of "What the default branch's build serves" hold no sentence on scope, `author` or `applies_to` (`grep -n -i -E "(captured|capture|statement|stores).{0,160}(binding's principal|principal alone)" docs/portable-contract.md` gives one line, 1944, on which records a `write` may not correct). The shared acceptance table says "A record of scope `workspace` is entered by a `write` of the form `put`" (row 2.1b); of a capture's scope it says nothing. The README tells the user of Pi and OpenCode the rule for their sessions (about line 1959: a `principal` in the user's file is optional, "Eidnara saves captured statements under that name and delivers them only to sessions of the same project that name the same principal", and "What was captured before you set it still belongs to the project"). A host has no such choice: Bind requires `principal`.

What it means for a stranger's client, by the runs and by those sentences:
1. A second person of the same workspace, bound under another principal, is answered nothing of what the first person's client captured, with `complete` and `current`, so the second client reads "no such rule" where the first reads the rule. A developer who builds a client for a team learns it from a Find that finds nothing.
2. The README's own check at the end of its walk, `reference_client <workspace> <word> ...`, binds version 1 (`versions: vec![CONTRACT_VERSION]` in `crates/portable-conformance/examples/reference_client.rs`), so it answers "the Find named no result" for a captured statement that stands. The README's list of causes under that message names the `principal` of the user's configuration and not this.
3. Not run, and left unestablished by me: a Pi or an OpenCode session of the same project whose user file names no `principal`. By the README's sentence above it is delivered no statement kept for a named principal, so what a person types into a stranger's client would not reach that person's Pi session unless the user's file names the same principal as the client's Bind, which no message of the contract lets a client read.

What I would change: one sentence in "Capture" (or in the build's item): "What a `capture` stores is a record of scope `principal`, kept for the binding's principal: a Find and a Read answer it to a version 2 binding of that principal alone", and one clause in the README's list under "the Find named no result". Whether a host should be able to capture for the whole workspace, as a `put` writes for it, is a question for a ticket and not for this note.

Limits. One build, one host; parts of `user` and of `assistant`; unmapped workspaces only (no `existing_project`); no Pi or OpenCode session ran. Record: `~/research/outside/runs/walk2.log`, `who1.log` to `who3.log`, `asst.log`, `asst2.log`, `asst3.log`.
