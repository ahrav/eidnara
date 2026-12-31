OUTSIDE explore: table 1, each change that the contract does not weigh, by case directory and provider

## What I need

Nothing. This is an outside seat's result table for the lead, part 1 of 2.

## What I have

Seat h392 (explore, fields; for the source's statement O4.4). The run of record: 03:04 to 03:24 UTC on 31 December, host x86_64 (`uname -m`), 96 CPUs, branch `eid-outside/eid-1/outside-h392-fields` at `519870e078` (the default branch's `74b2e19ffc` and the generator), debug builds, the real build started as the daemon crate's own lane starts it (development payload, test seeder), the pinned build by `BuildProvider::from_release`. The command: `outside/h392/run-all.sh rec1` on the branch, then `outside/h392/tables.sh rec1`; its parts took 20 minutes on 24 shards.

**What a cell is.** A round is one whole case directory in which every file that the change finds something in stands as its variant, each written out as a case file and read back through `load_cases`, at the place of its original; the round's results are held, place by place, against a run of the directory as it stands on the same provider in the same process (the base). A variant that the loader's check refuses is left as its original and counted as refused. "Passing" counts the variants of cases that the provider passes as written; a variant of a case that is not served is held to staying not served. Turned: a variant whose result is not its original's.

The release's directory, `fixtures`, 51 files (the scripted provider passes 51; the pinned build of release 1 passes 39 and is not served 12; the build of the commit passes 42 and is not served 9). Version 2's directory, `fixtures-version-2`, 72 files (the scripted provider that serves `write` passes 72; the build of the commit passes 40 and is not served 32).

| change | rounds, release | variants | refused | of passing, pinned build | of passing, build of the commit | rounds, version 2 | variants | refused | of passing, build of the commit | turned, any provider |
|---|---|---|---|---|---|---|---|---|---|---|
| control (the file written anew) | 1 | 51 | 0 | 39 | 42 | 1 | 72 | 0 | 40 | 0 |
| rename workspace | 3 | 153 | 0 | 117 | 126 | 3 | 216 | 0 | 120 | 0 |
| rename principal | 3 | 153 | 0 | 117 | 126 | 3 | 216 | 0 | 120 | 0 |
| rename host session | 3 | 153 | 0 | 117 | 126 | 3 | 216 | 0 | 120 | 0 |
| rename directory | 3 | 21 | 0 | 21 | 21 | 3 | 24 | 0 | 9 | 0 |
| rename gateway | 3 | 153 | 0 | 117 | 126 | 3 | 216 | 0 | 120 | 0 |
| rename alias | 3 | 0 | 0 | 0 | 0 | 3 | 60 | 0 | 60 | 0 |
| rename write id | 3 | 0 | 0 | 0 | 0 | 3 | 75 | 0 | 24 | 0 |
| rename memory (the file's own) | 3 | 150 | 0 | 117 | 123 | 3 | 192 | 0 | 111 | 0 |
| rename call (the file's own) | 3 | 60 | 0 | 36 | 45 | 3 | 135 | 0 | 66 | 0 |
| frame: a neighbour workspace | 3 | 143 | 5 | 107 | 116 | 3 | 206 | 4 | 116 | 0 |
| twin: the neighbour holds the case's bytes | 3 | 143 | 3 | 110 | 116 | 3 | 169 | 0 | 107 | 0 |
| swap of two independent neighbours | 24 | 129 | 0 | 125 | 126 | 20 | 219 | 0 | 160 | 0 |
| stutter, same expectation | 1 | 51 | 0 | 39 | 42 | 1 | 71 | 0 | 40 | 0 |
| stutter, equal to the first | 1 | 51 | 0 | 39 | 42 | 1 | 69 | 0 | 39 | 1 |
| rebind ahead of a call | 24 | 331 | 0 | 240 | 256 | 16 | 94 | 0 | 56 | 0 |
| restart ahead of a call | 24 | 337 | 0 | 246 | 262 | 16 | 94 | 0 | 56 | 0 |
| order of a Bind's lists | 1 | 41 | 0 | 30 | 32 | 1 | 72 | 0 | 40 | 0 |
| order of a Find's sources (version 1) | 1 | 5 | 0 | 1 | 2 | 1 | 0 | 0 | 0 | 0 |
| longest deadlines | 1 | 46 | 0 | 34 | 37 | 1 | 71 | 0 | 40 | 0 |
| query in upper case | 1 | 49 | 0 | 37 | 40 | 1 | 70 | 0 | 40 | 0 |
| query with more spaces | 1 | 49 | 0 | 37 | 40 | 1 | 70 | 0 | 40 | 0 |
| query with a word twice | 1 | 49 | 0 | 37 | 40 | 1 | 70 | 0 | 40 | 0 |
| query's words turned | 1 | 14 | 0 | 9 | 11 | 1 | 5 | 0 | 5 | 0 |
| texts in upper case | 1 | 49 | 0 | 38 | 40 | 1 | 55 | 0 | 31 | 0 |
| the directory's cases in the opposite order | 1 | 51 | 0 | 39 | 42 | 1 | 72 | 0 | 40 | 0 |
| each shared-case file alone | 6 | 6 | 0 | 4 | 4 | 5 | 5 | 0 | 4 | 0 |
| total | 123 | 2,438 | 8 | 1,853 | 1,983 | 102 | 2,834 | 4 | 1,644 | 1 |

Eight providers ran these rounds, and the counts of rounds, variants and refusals are the same on each of one directory. On the release's directory: the scripted provider (`ScriptedProvider::new()`), the scripted provider of both versions, the contract crate's client in front of the scripted provider (`ThroughClient`), the pinned build of release 1, the build of the commit, and the client in front of the build of the commit; the first three pass every case, so all 2,438 of their variants are of passing cases, and the client in front of the build has the build's 1,983. On version 2's directory: the scripted provider that serves `write`, and the build of the commit. In all, 20,296 variant runs, 17,611 of them of cases that the provider passes, 7,463 of those on a real build (1,853 on the pinned build, 1,983, 1,983 and 1,644 on the build of the commit).

**Turned: one, on the scripted provider alone, and it is the suite's.** The one turned result is a variant of `fixtures-version-2/capture-by-tool-and-assistant.json` under "stutter, equal to the first", on the scripted provider that serves `write`: a fault of the run and not of a provider, filed as `OUTSIDE-explore-equal-find-loses-the-count`. No variant turned on the pinned build, on the build of the commit, through the client, or on the other two scripted providers.

**The base runs.** Each shard ran the directory as it stands first. The 24 base runs of the pinned build gave one list of results (digest `dba3ddfcd97e90f5`), the 24 of the build of the commit on the release's directory one (`cd0fc5392c261a6b`), the 24 through the client that same one, and the 24 on version 2's directory one (`4f42ba58c4e76192`). The staged runs ahead of the run of record, 02:15 to 02:47 UTC, gave 50 more base runs of each of the three real cells with the same three digests, and the same counts in every row above.

**What each change is, and the sentence that makes it none.** Three ways to choose new names: each name with `-h392` behind it; the names of the kind numbered downward in the order of their first use, so that their order in bytes turns; and one letter once, twice and so on, so that each name is the opening of the next.

- Workspace, principal, host session: "`workspace`, `principal` and `host_session` are each compared byte for byte as decoded values, without normalization, trimming or folding letter case", and "A workspace's identity is opaque to a host". The suite sends a workspace as `case-<number>-<name>`.
- Directory: the path component under the provider's root, also where the workspace maps an existing project there. Alias (version 2): "a name the host chooses, from which a provider derives nothing"; only names of the source-name form are renamed. Write id: the caller's own. Gateway: the suite's label of a gateway process. Memory and call: the file's own names, which no provider is sent; with the control they hold the generator and the loader to each other.
- Frame and twin: "Two Binds with different ids that no statement maps share nothing but the memory that a `reach` of either maps, whatever else they hold in common", and of a scan bound "the bound counts only records the binding may see". The neighbour has one record that no query of the case can match, written first or just ahead of the last Find, or a gateway of its own that is bound and finds while the case runs; the twin's record holds the category, texts, writer and lineage of the case's first put (written ahead of it or behind it) or of its last put ahead of the last Find.
- Swap: "Bind, `reach`, `end`, Find and Read change no record", and each gateway holds a binding of its own. Two neighbouring calls of these kinds on two gateways, neither with the other's handle nor compared with the other by name, or two neighbouring workspace statements.
- Stutter: the same sentence, and "within one build equal records ranked, query and limit [...] give equal results in equal order". Each Find and Read once more behind itself, under its own expectation, or held to the first answer by `equal_to`.
- Rebind: "Two Binds with one workspace id and no statement reach one workspace's memory". Restart: "a key and revision pair outlives a restart of the host, the gateway and the daemon within one store". Both keep to the 63 files that hold no `reach`, `end`, `write`, `capture`, erase or delete and send no gateway another's handle, and to places where the store stands and the gateway has not lost it.
- A Bind's lists: "`sources` and `operations` list what the host allows this binding". A Find's sources: one report a source "in the request's order"; version 2 alone breaks a tie by that order, so the change keeps to files that bind version 1 alone. Deadlines: an answer that came within the shorter deadline comes within the longer.
- A query's letter case and a text's: a record matches a term "compared without regard to ASCII letter case". A query's spaces: "In a query that holds ASCII letters and spaces (U+0020) alone, each term is one whole run of its letters". A word twice, and the words turned: the same sentence for which records match; that the order of the results stays is the suite's own rule and not the contract's, where "Scoring is the provider's".
- The order of the cases and a file alone: the case's number in its run, which stands in every workspace id, and the count of the run's puts, by which a provider over a build names what it seeds (`put-<n>`).

**The 12 refusals, none a finding.** Eight on the release's directory. Six are the three frame and the three twin variants of `find-matched-text.json`, whose `all_or_none` asks for a limit above every memory put in the case, also one in a workspace that no binding of the case reaches (`case.rs`, `all_or_none`, `declared.memories.len()`): a rule of the loader's that is stricter than the contract and costs an author one unit of `limit`. Two are the variants with a neighbour's gateway of `denied.json` and `unavailable.json`, which hold four gateways at once already, the contract's own bound ("a case holds at most 4 gateways bound at once"). Four on version 2's directory, all of that bound.

**Limits.** One host, debug builds, one run of record with 24 base runs a real cell beside it and the staged runs ahead of it; no release build of the commit. A variant is held to its file's own expectations, renamed, so a file that states little holds little under any change. The 32 files of version 2 that the build of the commit does not serve (`write`, `capture` and the three other words) and the 9 and 12 of the release's directory were held to staying not served and say nothing more. Nothing ran through the tool mode or through a client that is a program.

**Added 03:48 UTC, behind the run of record: one more change, a second binding** (the generator at `c6550ac255`; `outside/h392/run-tip.sh <directory> 24 out10 second` and `run-pinned.sh 24 out10 second`, 03:42 to 03:47 UTC). A second gateway is bound as the gateway of the n-th Find or Read on a standing binding is: the same workspace, principal, sources and operations, under the same host session or under one of its own. The call is sent on it too and held to the first answer by `equal_to`, and the second gateway is closed. The sentences: "Two Binds with one workspace id and no statement reach one workspace's memory", and equal records, query and limit "give equal results in equal order". It keeps to the 63 files of the rebind.

| change | rounds, release | variants | refused | of passing, pinned build | of passing, build of the commit | rounds, version 2 | variants | refused | of passing, build of the commit | turned, any provider |
|---|---|---|---|---|---|---|---|---|---|---|
| second binding, the same host session | 24 | 327 | 4 | 236 | 252 | 16 | 94 | 0 | 56 | 0 |
| second binding, a host session of its own | 24 | 327 | 4 | 236 | 252 | 16 | 94 | 0 | 56 | 0 |

Run on the release's scripted provider, the pinned build, the build of the commit and the client in front of it, and on version 2's directory on the scripted provider that serves `write` and the build of the commit: 2,992 variant runs more, 1,592 of them of passing cases on a real build, and none turned. Two gateways bound at once under one workspace, principal and host session both serve, and answer alike. The four refusals of each kind are of `find-matched-text.json`, at four of its Finds: `all_or_none` "stands in a Find with no name that joins no other". Each real cell's 24 base runs gave its digest of the run of record once more.
