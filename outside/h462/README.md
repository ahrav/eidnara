# Outside seat h462 (use, ergonomics; O5.3): who else edits this history?

The operator's road by which Eidnara finds, names and removes a second editor of the session history that it
edits itself, on `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d` (x86_64, OpenCode 1.19.6,
`@tarquinen/opencode-dcp` 3.2.2, Pi 1.10.0), 17:50 to 21:50 UTC on 31 December 2026 at the latest.

The findings are the files under `requests/`, with the result table in `OUTSIDE-use-table-1.md` and
`OUTSIDE-use-table-2.md`. This directory holds what they rest on.

| Path | Holds |
|---|---|
| `m-run.sh <state> [suffix]` | one state of a second editor in a scratch home, then `eidnara doctor`, `opencode debug config`, `eidnara doctor --force`, and the first two again |
| `m/<state>/` | its records: `doctor1.txt`, `oc1.txt` and `oc1.json`, `doctor2-force.txt`, `written.diff`, `written-files.diff`, `doctor3.txt`, `oc2.txt`; `m/<state>-proto/` and `-proto2/` are the same states on the prototype's build |
| `m-sum.sh <state>...`, `table.sh` | the records side by side, and the table of part 1 made from them |
| `s-run.sh <state>`, `s/<state>/` | `eidnara setup --harness opencode` at a pseudo-terminal in a fresh home, and what stood behind it |
| `notice.ts` | the notice that the plugin's own functions give for a state's files (`m/<state>/notice.txt`) |
| `packages/e2e-tests/outside-h462/two-editors.ts`, `prune.ts` | one OpenCode session over the repository's runner, read at the provider, in arms that differ by one file or one plugin entry |
| `r/<run>/<arm>.json` | what the provider received, request by request, with the plugin's log beside it; `shape.sh <record> <turn>` prints one request's messages |
| `proto/` | the ends of the test runs behind the two prototype commits, and the new cases failing ahead of each |
| `pi/` | `eidnara doctor --harness pi` and a dry run of setup beside a second package |
| `sync.sh` | copies all of this from the seat's research directory into the branch |

The prototype is two commits on this branch: `packages/opencode-plugin/src/shared/conflict-detector.ts` with
its tests, and three tests that say what its wider reading means for the isolation of the test preload and of
the e2e runner.

The scripts name the seat's scratch directory and its build; change `S=`, `R=` and `TIP=` at their heads to run
them elsewhere. A home of a run is a scratch home: no command here reads or writes the login's own
configuration.
