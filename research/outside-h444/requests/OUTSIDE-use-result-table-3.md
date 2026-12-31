OUTSIDE use: result table, part 3 of 3 (three fresh readers, for and against the statement, what is not established, the runs)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch read at `0ca1ba89e8`; branch `eid-outside/eid-1/outside-h444-usability`, everything under `research/outside-h444/`.

### I. Three fresh readers of the published texts

Five of my findings rest on "no sentence says". To hold that to account I started three helper sessions, each with the same brief (`reader-brief.md`) and a copy of the texts as the default branch has them (`README.md`, `docs/portable-contract.md`, the documentation comments of the crate's `lib.rs` and `provider.rs`, the 83 case files), outside the checkout, so that none saw my provider, my prototype or my requests. Each answered eight questions as the developer of a provider, with the sentence that decides and its line, or "no sentence found" with the words searched. Their answers stand under `readers/`. Each ended by itself; none was stopped.

| # | the question | reader 1 | reader 2 | reader 3 |
| --- | --- | --- | --- | --- |
| 1 | do the texts say that the passing reference files checked what the store keeps? | no; the run checks answers (page, `lib.rs` 36, `provider.rs` 144) | no sentence | no sentence |
| 2 | may the store keep a time, a place among the writes, the session, the `write_id` beside a standing pointer? | not decided; "nothing else" stands only behind a `retire` | not decided; "the metadata the host permits" is defined nowhere | not decided |
| 3 | which pointers does a bounded Find read first, and what do the page and the bounded case require? | the provider's choice; the page says latest first; the file states a count and no pair | the same; "the page and the file differ" | the same; the page and the README "say more than this file asks" |
| 4 | what does an operator's delete do with the workspace's pointers? | no sentence found | no sentence found | no sentence found |
| 5 | a `retire` on a binding made while memory is off? | `denied`, do not resend; no sentence on how to retire meanwhile | `denied`; the same | `denied`; the same |
| 6 | a Find of the source on that binding? | no sentence found | no sentence found | no sentence found |
| 7 | a `refer` with one member more, and does a case send one? | `malformed_request`; none of 240 `write` steps does | the same; 50 `refer` forms with four members alone | the same; two `write` steps expect `malformed_request`, both for the bound of `fields` |
| 8 | what reaches a pointer past the scan bound? | no Find and no Read; a `write` of its key answers what stands | the same; no answer says that it lies there | the same |

24 answers of 24 go with my reading, and no reader found a sentence that I had missed. Two things the readers added and I took into my findings: a `refer` sent again equal tells the host that a pointer stands though no Find reads it (question 8), and the counts of question 7, which I checked (240 `write` steps, 50 of them a `refer`, 12 members `extra` in 4 files and on no `write`). What this leaves open: the readers are sessions of language models, three of one kind, and a person may read otherwise.

### J. For and against O3.2, from the provider's chair

For the statement:

- The sentences that #2544 landed determine what a provider answers. A provider written from them alone passed the ten reference files at its first run, and each of 26 variants that answer otherwise than the sentences give fails a published file or the suite's own rule on a Bind answer (part 1, B).
- The builds that a person can hold today keep nothing of a host's pointer lines: 0 of 21 markers in every file of the data root and in the gateway's log, for the pinned build of release 1 and for a debug build of the tip, three walks each, with a control that the same search finds a stored memory (part 2, G).
- The repository's own provider keeps of a pointer the order and, while it stands, the key, the revision and the fields, and its own unit test holds it to that.

Against it:

- What a provider's store keeps is checked by nothing that is published. Stores that keep the revision and fields behind a `retire`, every earlier hand-in, or a length and digest pass all 83 files, and so does one that keeps a time, a session and a `write_id`, of which no sentence speaks. (`OUTSIDE-use-no-published-check-of-what-a-provider-keeps.md`)
- A provider that takes a text beside the pair and keeps it passes all 83 files, and no case file can state the line. (`OUTSIDE-use-no-case-can-hold-a-member-beside-a-write-form.md`)
- Behind an operator's delete of a workspace the pointers and their fields stand on both providers, no sentence says which is meant, and the design of the branch in work reads the other way. (`OUTSIDE-use-a-deleted-workspace-keeps-its-pointers.md`)
- Whether a provider may keep anything of its own beside a standing pointer is unsaid, the crate's page leads to an order of scan that needs it, and two providers written from one text read a bounded Find differently. (`OUTSIDE-use-latest-first-needs-what-the-class-does-not-name.md`)
- On a binding made while memory is off the sentences deny the host's `retire`, so the identifiers and fields of a deleted record stay for that time; of an archived workspace they do not say. (`OUTSIDE-use-memory-off-denies-the-retire-of-a-dead-pointer.md`)
- No build serves the source, as outside seat h423 reported; every `written` of this seat is my provider's or the scripted one's.

Sentences of the documents that a run contradicts: one clause of the crate's page, "as version 2's bounded cases do" (`provider.rs`, line 86; the README's line 1338 says the same of "the cases with a scan bound"), by `reference-under-a-scan-bound.json` passing under three orders of scan. No sentence of the contract.

### K. Against the bet's expectations

| expected | found |
| --- | --- |
| at least three facts needed from outside the three texts | three (the delete, a provider's own bookkeeping beside a pointer, the source on a binding made while memory is off), each a finding |
| at least one case that a provider written to the letter fails | none: 10 of 10 at the first run |
| at least two wrong providers that keep or serve what O3.2 rules out and pass every published case; my guess, one that keeps a handed-in text and one that keeps retired pointers | four, all on the side of keeping, the two guessed among them, and a fifth store on which no sentence speaks; none on the side of serving |
| at least two lines that the two providers answer differently where the documents let both | three (`p3`, `p5`, `p7`), and a fourth where my provider breaks the crate's page unseen (`p8`) |

### L. What a pass of mine leaves unestablished

A real build that serves the source: nothing here says what #2434 and #2435 will keep, and the walk has not run against them. A store that does not hold a marker as plain bytes, or a revision as decimal text: the walk would pass it. Of the daemon crate's tests under the prototype I ran the three that run version 2's directory (on the gateway library, on a real build, and through a program on a real build; each passed) and no other. The prototype carries no `extra` for a `reach`, an `end`, a `capture` or a `write` sent again. Every variant is planted by me in a script of 465 lines; a real provider can fail in ways that I did not plant. The memory-off switch of my provider is my reading of two sentences. No timing was measured. The newest product release tag, `eidnara-2026.12.29`, was not built: the two builds are the pinned one of release 1 and the tip's. The tool mode sends no pointer line and was not walked.

### M. The runs, each with its command

All from `research/outside-h444/` on the branch; the adapter builds with `CARGO_TARGET_DIR=/data/tsw/checkout/target cargo build --offline` in `adapter/`.

- `./run.sh first-refs <a directory of the ten reference files>`: the first whole run, 10 pass (`runs/first-refs.json`).
- `./variant.sh <name>`: one variant over a case directory; 37 variants, twice over the tip's 83 files (`SECOND_DIR=<a copy of them>`; `variants-83-run1.tsv`, `variants-83-run2.tsv`) and twice over the branch's 85 (`variants-85-run1.tsv`, `variants-85-run2.tsv`); the earlier runs over the tip's 83 files at earlier texts of the provider (`variants-final-a.tsv`, `variants-final-b.tsv`, `variants-run1.tsv`) stand beside them and give the same lines for the variants they hold.
- `./walk.sh <name>`: the retention walk under a variant; nine, twice at each of two texts of the walk (`walks-run1.tsv` to `walks-run4.tsv`), and ten once more at the provider's last text (`walks-run5.tsv`).
- `./probe.sh <name> [variant]`: a case file of mine on both providers; seventeen probes, the first fifteen twice (`probes-run1.tsv`, `probes-run2.tsv`), all but the last once more (`probes-run3.tsv`), the last twice (`probes-p2b.tsv`).
- `bun off-walk.ts <store> provider.ts`: memory on, off and on again, under two readings (`runs/off-walk-letter.tsv`, `runs/off-walk-refoffhidden.tsv`).
- `./build-walk.sh release-1 ...` and `WALK_DEV=1 ./build-walk.sh tip ...`: the walk over the two real builds, three times each (`runs/build-walk-*`), with the controls `runs/build-walk-release-1-control.txt` and `runs/build-walk-tip-control.txt`.
- In the checkout: `cargo test -p portable-conformance --offline --locked --no-fail-fast` (350 passed, 0 failed, 16 targets, with the prototype), `cargo clippy -p portable-conformance --all-targets --all-features --offline --locked -- -D warnings` and `cargo fmt --all -- --check` (status 0 each); `cargo test -p daemon --offline --locked --test portable_gateway every_case_of_version_2_that_the_library_serves_passes_through_it`, and `--test portable_build` with `every_case_of_version_2_that_a_real_build_serves_passes_on_it` and `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build` (1 passed each).

Spread: no figure here is a timing. Every count above is of a deterministic run, and each was made at least twice with equal output, but for the first whole run, the two off-walks and the two controls, which were made once.

### N. The three open places beside the specification, read behind the runs

I sat with the published texts alone until the runs were made, then read the body of #2433 (15:41 UTC), the document diff of the branch `eid/eid-1/2435-anew-reference-rows` at `ab949554ab`, and `docs/DECISIONS.md` by its headings and by the source's names, with D24 and D135 whole. I ran and reviewed nothing of a ticket.

| the place where the published texts are silent | what the specification decided for the build | what is published or landed today |
| --- | --- | --- |
| an operator's delete and the pointers | KTD13: the delete takes the rows; ids and orders stand; the host hands in again above its last order; checked in T3a's daemon tests (R7) | no sentence in the contract; the scripted provider leaves the pointers; no case |
| a Find of the source on a binding made while memory is off | KTD9: it finds nothing; its sentence lands in T3b; no case, since no statement turns memory off | no sentence yet; a second provider can serve the pointers there |
| a `retire` on such a binding | not said: KTD9 and KTD13 speak of a `refer` | by line 1076 it is `denied` with every `write`; nothing says what the host owes then |
| what a provider may keep of its own beside a standing pointer, and the order of a bounded scan | not said (KTD5 lists what is kept; KTD6 says that the bound holds) | the class's paragraph lists six things and no "nothing else"; the crate's page says latest first; its provider reads least key first |
| a check of what the store keeps | R4: a scan of the data root in T3a's tests and a scan for a body in T3b's | for the scripted provider a unit test of its own map; for a second provider nothing |
| a `refer` with a member beside its form | KTD15: each rule that a case can hold is a case file with the wrong provider it rejects | no case can hold it at the tip; the prototype's two files and two planted faults do |

D135 of `docs/DECISIONS.md` says of the source what the contract says and decides none of these six.
