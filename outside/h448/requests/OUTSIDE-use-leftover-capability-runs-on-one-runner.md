OUTSIDE use: a capability line left from the copied file, or misspelled, is taken in silence; the case is then run by one runner or by none, and the run passes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`, debug build, each run once. This is the one class of my 67 mistakes that goes against the statement's first half ("fixtures that a scripted provider and the real build both run").

**How a person gets there.** No published text gives the form of a case file (`OUTSIDE-use-case-file-form-in-no-published-text`), so an author copies an existing file and changes its steps. The file's third line, `"capability"`, comes along. 70 of the 134 case files hold one; 5 of the 51 files of the release name `derived`, `find`.

**What I saw.** Four rows of the table `OUTSIDE-use-table-mistakes`, each the base file (14 steps, Binds that ask `"sources": ["memory"]`, `"operations": ["find", "read"]`, `"versions": [1]`) with one line changed. `load_cases` takes all four:

```
row  the line                                                   scripted provider (new())                real build of the checkout
55   "capability": {"source": "derived", "operation": "find"}   pass                                     not_served, derived find
53   "capability": {"source": "memroy", "operation": "read"}    not_served, memroy read                  not_served, memroy read
56   "capability": {"source": "memory", "operation": "write"}   not_served, memory write                 not_served, memory write
30   "versions": [3] in the first Bind, "expect": {"bound": {}}  not_served, version 3                    not_served, version 3
```

Row 55 is the leftover line of `shared-case-2-delayed-search.json`: no step of the new case asks `derived`, the scripted provider lists that source and runs the case, and the real build, which lists none, never runs it. Rows 53, 56 and 30 leave a case that neither runner runs.

A run that holds such a case beside one that passes reports `passed: true` on both runners, since a run passes "when at least one case passes, no case fails and `listed_but_not_served` is empty" (`suite.rs`, `Report::passed`):

```
$ h448-author two-b release          # the base file, row 30 and row 53 in one directory
LOADED	3
CASE	shared case 2, corrected twice: …	pass
CASE	shared case 2, corrected twice: …	NotServed { capability: Version { version: 3 } }
CASE	shared case 2, corrected twice: …	NotServed { capability: Capability(Needed { source: "memroy", operation: Read }) }
RUN	passed=true	cases=3	not_served=2	contract_version=1	bound_versions={1}	build=scripted-provider-0.1.0	host_revision=h448-author

the same directory on a real build (the probe of my branch), and the base file beside row 55:
{"passed":true,"cases":["pass","not_served","not_served"],"not_served":[{"version":3},{"source":"memroy","operation":"read"}],"contract_version":1,"bound_versions":[1],"build":"737453485686…","host_revision":"h448-author"}
{"passed":true,"cases":["pass","not_served"],"not_served":[{"source":"derived","operation":"find"}],"contract_version":1,"bound_versions":[1],"build":"737453485686…","host_revision":"h448-author"}
```

Records: `outside/h448/records/passed-with-a-case-not-run/` and `records/mistakes/taken.*` on the branch.

**What the tree's own lanes say** (the same files put into `crates/portable-conformance/fixtures/` as `shared-case-2-corrected-twice.json`, nothing else changed; table `OUTSIDE-use-table-seams`). They do go red, because they pin the unserved cases by name:

- Row 55: 14 tests fail (8 of the conformance crate, 5 of `portable_build`, 1 of `portable_gateway`). One names the case and what happened: `portable_build.rs:299`, `"shared case 2, corrected twice: …: NotServed { capability: Capability(Needed { source: \"derived\", operation: Find }) }"`. The others ask the author to enter the case in the lists of unserved cases: `release.rs:170` prints `not_served is not [` and the manifest's whole list as one line of 3,118 bytes; `scripted.rs:85` (`the cases that name the derived source`) and `conformance.rs:852` (`the stale cases need the derived source`) print two unordered sets of five and six sentences, the larger of them 995 bytes on one line. The edits that these words ask for pin the case as one that the real build and the pinned build do not run (`stale_files` in `portable_build.rs`, the two sets, `release/contract-release.json`); I did not make them, so whether the tree is green behind them is not shown. No line says that no step of the case asks the source.
- Row 53: 23 tests fail; `scripted.rs:53` names the case and `NotServed { … source: "memroy" … }`. Row 30: 24 tests fail.

So inside the tree the pins catch the three rows that I put there (row 56 I did not). Outside it nothing does: a second repository that follows the README holds `report.passed` and one count (`assert_eq!(report.not_served.len(), 6, …)`), and a directory of its own cases has no count.

**Where it stands.** `crates/portable-conformance/src/case.rs`, `Case::walk`, lines 2258 to 2262: the capability is held to `source_name` alone (a well-formed word). `suite.rs`, the rule of `passed`.

**What I would change.** One rule in `Case::walk`: refuse a case whose `capability` names a source and an operation that no Bind of the case asks together. All 70 files that name a capability keep it: in each, a Bind that asks the capability's source asks its operation too (`outside/h448/records/capabilities.tsv` and `capability-operations.tsv`, by `jq` over the two directories). It refuses rows 53, 55 and 56 at the load, with the case's own words, e.g. `the case names the capability find on "derived", which no Bind of the case asks`. Row 30 is another rule (a Bind that offers no version the contract has and expects `bound`) and I leave it as a line here. I made the first rule a trial on my branch; the lead may know a case that needs a capability no Bind asks, which my count over the present files cannot show.

**Limits.** Four rows, one base file, version 1's directory; one run each; the count of 70 is of the files at `0c8b9e4804`.

**Added 16:22 UTC, behind the lead's answer of 16:02: the trial of that rule.** I wrote the rule into `Case::walk` and ran the crate's tests. Both directories of the tip load as before (51 and 83 cases), and rows 53, 55 and 56 are refused at the load: `the case names the capability find on "derived", which no Bind of the case asks`. But 3 of the crate's 350 tests fail, and each builds a case with a capability that no Bind of it asks, on purpose: `tests/cases.rs:1181`, `tests/references.rs:1080` ("A capability under a name that begins `host_` loads, which this crate need not know") and `tests/version_2_checks.rs:1417`. So the crate's own tests hold a capability beside the Binds to be a case's right; the rule would change the grammar, and I did not keep it in the prototype (`OUTSIDE-use-prototype`; the trial's patch and its three failing tests stand in `outside/h448/records/prototype/trial-with-the-capability-rule.*`). What is left without it: the loader takes the three rows, a run that holds one passes, and the tree's pins are what catches them. A change that touches no rule would be one sentence on the page of `Case::capability`: a file that is copied from another keeps its capability line, and a capability that no call of the case needs leaves the case not served wherever a provider does not list it.
