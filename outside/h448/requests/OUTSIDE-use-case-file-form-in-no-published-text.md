OUTSIDE use: the form of a case file stands in no published text; an existing file is the author's only model

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`, 31 December. I sat as the engineer who adds one shared acceptance case, with the three published texts in hand: the README, `docs/portable-contract.md`, and the page of `cargo doc --locked -p portable-conformance --no-deps`.

**What I saw.** None of the three says how a case file is written.

- README (section "The contract release's pinned build" and what follows it): the words "case file" stand twice, line 1026 ("It names the contract, its case files, the reference client, the conformance suite and one pinned build") and line 1356 ("its case files still change between commits"). No line shows a case, a step or an expectation. The words "shared case" and "acceptance case" stand nowhere in it: `grep -c -i -E 'shared case|acceptance case' README.md` prints `0`.
- `docs/portable-contract.md` (2,231 lines): `grep -n -i -E 'case file|conformance|shared (acceptance )?case' docs/portable-contract.md` prints nothing; the one line that names the fixtures is 1431 ("A version 1 binding on such a build answers release 1's fixtures as release 1 does").
- The crate's page: 157 HTML pages under `target/doc/portable_conformance/`. It lists the Rust items (`Case`, `Step`, `FindExpect`, 17 variants of `Step`), and the head of the crate says what a case can state. It shows no case as JSON and no rule from an item to its JSON word:

```
$ D=target/doc/portable_conformance
$ find $D -name '*.html' | wc -l
157
$ grep -l -E '\{&quot;|\{"[a-z_]+":' -r $D --include=*.html
target/doc/portable_conformance/enum.Variation.html        # an answer line of a gateway, not a case
$ grep -l -i -E 'rename|snake' -r $D --include=*.html | wc -l
0
```

  The page of `Step` reads `Workspace(WorkspaceStatement)`, `Store(StoreState)`, `Find(FindCall)`; the file writes `{"workspace": {...}}`, `{"store": "restarted"}`, `{"find": {...}}`. The page of `KeyRef` reads `First(String)`; the file writes `{"first": "valve"}`. The serde attributes that make the form (`rename_all = "snake_case"`, `deny_unknown_fields`, `untagged`, `rename = "label"`, `tag = "result"`) stand in `crates/portable-conformance/src/case.rs` and `suite.rs` and on no page.

**What I did instead.** I read one existing file whole (`crates/portable-conformance/fixtures/shared-case-2-outside-a-repository.json`) and wrote `shared-case-2-corrected-twice.json` after it (14 steps: a workspace, a put, a Bind, a Find, a Read, two corrections, a close, a restart of the store, a Bind, two Reads, two Finds). It loaded and passed on the scripted provider at the first try, in each of the provider's four modes, and on a real build of the tip:

```
$ h448-author outside/h448/cases/first-try release
LOADED	1
CASE	shared case 2, corrected twice: a pair that a search answered ahead of	pass
RUN	passed=true	cases=1	not_served=0	contract_version=1	bound_versions={1}	build=scripted-provider-0.1.0	host_revision=h448-author
```

So the diary of facts taken from outside the three texts is short and whole: every word of the form (the member names, the statement words, `{"bound": {}}`, `{"first": …}`, `{"latest": …}`, `"restarted"`, one step an object of one member) came from the existing file, and none from a published sentence. The meaning came from the texts: what `changed`, `content` and `missing` say, what a capability is (the page of `Case`), what a close and a restart do.

**For the statement.** An existing file is a good model: a person who copies one gets a case that both runners take (table `OUTSIDE-use-table-mistakes`, row 00). The loader then teaches part of the rest: 8 of the 58 refusals I drew list the words that would be right (`expected one of …`), all 8 for a misspelled member or word.

**What it costs.** The copied file brings its own lines along. Its `capability` line is one of them, and a capability that no step of the new case needs is taken in silence (finding `OUTSIDE-use-leftover-capability-runs-on-one-runner`).

**Where it stands.** `crates/portable-conformance/src/lib.rs` lines 1 to 80 (the crate's head), `src/case.rs` lines 196 to 232 (`Case`), README lines 1024 to 1027 and 1341 to 1356.

**What I would change.** One short section on the crate's page, at the head of `lib.rs`: a whole small case as JSON (the file `round-trip.json` is 1 case that the README's tool-only harness already reads), and one sentence with the rule: a step is an object of one member, the member is the variant's name in lower case with `_`, a word is the variant's name the same way. No new document, since `docs/` holds one document a boundary and the crate's page is where the README sends a reader ("run `cargo doc --locked -p portable-conformance --no-deps`").

**Limits.** One author, one new case of 14 steps of version 1; a case of version 2 with `reach`, `write` or `capture` asks more of the page than mine did. Records on the branch `eid-outside/eid-1/outside-h448-ergonomics`: `outside/h448/cases/first-try/`, `outside/h448/author/` (the tool).
