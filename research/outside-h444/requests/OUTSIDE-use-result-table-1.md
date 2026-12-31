OUTSIDE use: result table, part 1 of 3 (the path of a second provider of the pointer source, and every variant of its store against the published cases)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64 (`uname -m`; the session text says aarch64), 31 December, the default branch read at `0ca1ba89e8`. Branch `eid-outside/eid-1/outside-h444-usability` (head `cc5e5d2d9b` when this was written), everything named below under `research/outside-h444/` there and under `~/research/outside/outside-h444/` on this host.

### A. The path, as walked

The person: a developer who writes a provider of their own that serves `host_references`, with the README's sentence "A provider of your own implements `Provider`" (line 1337) and its paragraph on version 2's cases, `docs/portable-contract.md`, and the page of the crate `portable-conformance` (its documentation comments). The ten case files `reference-*.json` are the published check.

| step | what I did | typed lines | what stopped or cost |
| --- | --- | --- | --- |
| 1 | fetched, moved the checkout from `ec3143933c` to the tip | 2 | nothing |
| 2 | read the README's two paragraphs, about 700 of the contract's 2,231 lines (the checks, Bind, End, Find, Write with "References", keys, the caller's actions, "Read-only"), the crate's page for `Provider`, `Statement` and `StoreState`, and the ten case files | 0 | the sentences on the source stand in 25 places of the contract (lines that name it, counted as one place where they stand within 8 lines of each other); the seven sentences of "References" and the paragraph on classes under "Read-only" carry the provider's half |
| 3 | took outside seat h269's adapter (a Rust crate, 251 lines, `Provider` over a script) and brought it to this tip's interface: 16 lines for `Statement::Erase`, `Statement::Delete` and the member `has_repository`, which the crate gained since 29 December | 1 | nothing; the page names each |
| 4 | built the adapter | 2 | one stop, the host's and not the product's: `cargo build --offline` answered "failed to select a version for the requirement `serde = "^1"` ... version 1.0.229 is yanked"; a copy of the workspace's `Cargo.lock` beside the adapter ended it |
| 5 | wrote the pointer half into h269's script: 110 lines added and 14 changed (`provider-first-run.ts`, 441 lines), the variants' switches among them | 1 | three places where I had to choose with no sentence (C below) |
| 6 | ran the ten files: `./run.sh first-refs <the ten files>` | 1 | nothing: `pass=10 fail=0 not_served=0` at the first run, 14:14 UTC, 13 minutes behind the seat's first command and 8 behind the bet |

So: 7 typed lines, 1 stop (an offline host's), 0 of 10 case files failed by a provider written to the letter, at its first run. My guess of "at least one case that a provider written to the letter fails" did not hold. Over all 83 files of `fixtures-version-2` the same provider passes 62, fails 6 and is not served 15; none of the six is a reference file (five need a `capture` that the adapter does not carry; `host-records-change-between-finds` is h269's ranking).

For the statement: the sentences that #2544 landed are enough for a second implementer to answer every published line of the source as the cases expect, without reading the repository's own provider.

### B. What the first run did not ask of me

Each row is a provider that departs from the documents in one thing (`SECOND_MUT=<name>`), run over the directory twice with equal lines. Counts are over the 84 files of the branch, the prototype's case file among them (`variants-84-run1.tsv`, `variants-84-run2.tsv`, and a third run at the provider's last text with `keydigest` added, `variants-84-run3.tsv`, its 36 earlier lines equal; `variants-84-summary.tsv`); the provider that keeps the sentences reads `63 pass, 6 fail, 15 not served` there. Over the tip's 83 files the first 32 rows were run twice as well (`variants-final-a.tsv`, `variants-final-b.tsv`): each count of passes is one lower, and `refertext` then fails nothing. "Files" names the case files that fail beyond the six of the unchanged provider, `reference-` left off.

| variant | what the provider does | pass / fail / not served | files that fail |
| --- | --- | --- | --- |
| (none) | keeps the sentences | 63 / 6 / 15 | none |
| `keydigest` | the least store the class allows: behind a `retire` it drops the key and keeps its SHA-256 | 63 / 6 / 15 | none, as is right |
| `keepretired` | keeps the revision and the fields behind a `retire` | 63 / 6 / 15 | **none** |
| `keepold` | keeps every earlier hand-in of a key | 63 / 6 / 15 | **none** |
| `keepdigest` | keeps the byte length and SHA-256 of each hand-in's fields | 63 / 6 / 15 | **none** |
| `refkeeptime` | keeps the time of the hand-in, its host session and `write_id` | 63 / 6 / 15 | **none** (no sentence either way) |
| `refertext` | takes a `refer` with a `text` or `content` member and keeps it | 62 / 7 / 15 | `write-with-a-member-beside-its-form` (the prototype's; **none** over the tip's 83) |
| `deleterefs` | drops a workspace's pointers at an operator's delete | 63 / 6 / 15 | **none** (no sentence either way) |
| `refscankey` | reads the pointers least key first under the bound | 63 / 6 / 15 | **none** (the provider's choice) |
| `refscanoldest` | reads them oldest hand-in first | 63 / 6 / 15 | **none** (the provider's choice) |
| `norefs` | lists no pointer source | 52 / 6 / 26 | none: the ten and the prototype's are not served |
| `noclass` | lists the source and names no class | 62 / 7 / 15 | `capability` |
| `refread` | lists `read` for the source and answers a Read from the fields | 3 / 80 / 1 | 65 files: the suite's own rule on a Bind answer of version 2 |
| `refv1` | lists and searches the source on a binding of version 1 | 53 / 17 / 14 | 11 files, `of-its-principal` and `version-1-binding` among them |
| `refput` | takes a `put` or a `correct` of the source and keeps the text | 62 / 7 / 15 | `forms-of-each-source` |
| `fieldsover` | takes fields past 16 entries or 512 bytes | 62 / 7 / 15 | `fields-bound` |
| `refacross` | matches a term across two fields | 62 / 7 / 15 | `fields-bound` |
| `refnomatch` | returns a pointer that holds no term | 58 / 11 / 15 | `fields-bound`, `forms-of-each-source`, `handed-in-again`, `of-its-principal`, `order` |
| `refotherprincipal` | finds the pointers of every principal of the workspace | 61 / 8 / 15 | `of-its-principal`, `under-a-scan-bound` |
| `refotherworkspace` | finds the principal's pointers of every workspace | 61 / 8 / 15 | `of-its-principal`, `under-a-scan-bound` |
| `sessionrefs` | keeps a pointer for the host session that handed it in alone | 60 / 9 / 15 | `forms-of-each-source`, `handed-in-again`, `under-a-scan-bound` |
| `retiredfound` | still finds a retired pointer | 59 / 10 / 15 | `handed-in-again`, `of-its-principal`, `order`, `under-a-scan-bound` |
| `refendserved` | serves the source behind its `end` | 62 / 7 / 15 | `forms-of-each-source` |
| `endretires` | retires the principal's pointers at an `end` of the source | 62 / 7 / 15 | `forms-of-each-source` |
| `anyorder` | takes a `refer` at any order | 61 / 8 / 15 | `handed-in-again`, `order` |
| `forgetorder` | forgets a key's order at its `retire` | 61 / 8 / 15 | `handed-in-again`, `order` |
| `samechanged` | answers the standing `refer`, sent again, `changed` | 60 / 9 / 15 | `forms-of-each-source`, `of-its-principal`, `order` |
| `retireany` | retires at any revision | 62 / 7 / 15 | `order` |
| `retiredmissing` | answers a `retire` of a retired key `missing` | 62 / 7 / 15 | `order` |
| `writeidrefs` | reads the `write_id` as it reads one of `memory` | 61 / 8 / 15 | `handed-in-again`, `order` |
| `norestart` | loses the pointers at a restart | 62 / 7 / 15 | `handed-in-again` |
| `refnobound` | holds the source to no scan bound | 62 / 7 / 15 | `under-a-scan-bound` |
| `refcurrent` | reports `current` behind a term | 53 / 16 / 15 | all ten |
| `refstalenoterm` | reports `stale` for a query with no term | 62 / 7 / 15 | `stale` |
| `reflabel`, `refprov`, `reffields` | a result carries a label, a provenance, or the fields | 53 / 16 / 15 each | all ten |

Read by what O3.2 rules out: of what a provider may not **serve** (a pointer under another principal, workspace or version, a retired one, one behind an `end`, an older hand-in behind a newer, a Read, a text put to the source, a field past the bounds, anything but the pair in a result), every variant fails a published file. Of what a provider may not **keep**, no variant fails a file at the tip: three stores that keep what the class rules out (`keepretired`, `keepold`, `keepdigest`) and one that takes a text beside the pair (`refertext`) pass as the right one does, and so does a fifth (`refkeeptime`) on which no sentence speaks. The expectation of the bet ("at least two wrong providers that keep or serve what O3.2 rules out and pass every published case") is met by four, all on the side of keeping; the two I named are among them.

### C. The places where I chose with no sentence (the diary)

1. What an operator's delete of a workspace's memory does with the workspace's pointers. I kept them. Finding `OUTSIDE-use-a-deleted-workspace-keeps-its-pointers.md`.
2. Whether the store may keep anything of its own beside a standing pointer, such as its place among the writes, which reading the latest hand-in first needs. I kept a count. Finding `OUTSIDE-use-latest-first-needs-what-the-class-does-not-name.md`.
3. What a Find of the source answers on a binding made while memory is off, and whether a `retire` is a `write` that such a binding denies. By the letter it is denied; for the Find I served the pointers. Finding `OUTSIDE-use-memory-off-denies-the-retire-of-a-dead-pointer.md`.

Three, as the bet expected ("at least three"). Everything else that the pointer half needed stood in a sentence: the capability's form, the order rule, what `changed` names for a `refer` (the pair that stands, which can equal the pair sent), that a retired key keeps its order, that a `write_id` tells nothing, the report `stale`, the bound, the `end` of the source, the bounds of `fields`.

### D. The retention walk over nine stores

`./walk.sh <variant>` (two runs, equal: `walks-run1.tsv`, `walks-run2.tsv`): the walk of the finding `OUTSIDE-use-no-published-check-of-what-a-provider-keeps.md` ends with status 0 on `keydigest` (the retired key 0 times in the file, its digest in the row's name), on the provider that keeps the sentences (store file 587 bytes, and 609 once the walk gave each hand-in a revision of twelve digits: two standing pointers with six things each, one retired key with four) and on `refkeeptime` (one row "kept; no sentence"), and with status 1 on `keepretired` (marker B1, and the retired revision in the walk's last text), `keepold` (A1, A2, and the replaced revision), `keepdigest` (B1's digest and that of A1 with A2), `refertext` (T1, T2 and two answers `written`), `refput` (P1 and an answer `written`), `fieldsover` (F1 and an answer `written`) and `retiredfound` (B1 and a Find that names the retired key).
