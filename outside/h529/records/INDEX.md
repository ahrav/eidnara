# The records of outside seat h529, by the build that each run used

Each file is what one run printed. The rows of a run stand behind `H529`, tab separated. All runs are of 1 January 2027
on one x86_64 host; a binary named "with debug assertions" is of `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo
build --release`.

| file | what ran | the `eidnara-host` that ran |
| --- | --- | --- |
| `cases-tip-e2a98aa3ad-run1.log` | the first 11 rows of the cases | the default branch at `e2a98aa3ad`, with debug assertions |
| `cases-tip-e2a98aa3ad-run2.log` | all 14 rows of the cases | the same |
| `cases-prototype-9bd7b50cc7-run1.log` | the first 11 rows | the branch at `9bd7b50cc7` |
| `cases-prototype-run2-with-deleted-and-second-writer.log` | all 14 rows | `9bd7b50cc7` with the ask that counts no memory, ahead of its commit |
| `cases-prototype-6e1b1863ec.log` | all 14 rows | the branch at `6e1b1863ec` |
| `cases-prototype-991cb3e4c0.log` | all 14 rows | the branch at `991cb3e4c0`, the final form |
| `costs-tip-1000-a.log`, `-b`, `costs-tip-10000-a.log`, `-b`, `costs-tip-100000-a.log` | the cost run | the default branch at `e2a98aa3ad` |
| `costs-proto-1000-1.log`, `-a`, `-b`, `costs-proto-10000-a.log` | the cost run | the branch at `9bd7b50cc7`, whose ask also counted the project's memories |
| `costs-proto-1000-c.log`, `-d`, `costs-proto-10000-b.log`, `costs-proto-100000-a.log` | the cost run | the branch at `6e1b1863ec`, one lock for the process |
| `costs-proto-1000-e.log`, `-f`, `costs-proto-10000-c.log`, `costs-proto-100000-b.log`, `costs-proto-100000-c.log` | the cost run | the branch at `991cb3e4c0`, the final form |
| `costs-tip-100000-b.log` | the cost run, a second time at 100,000 | the default branch at `e2a98aa3ad` |
| `cases-head-deleted.log` | the cases `deleted` and `emptied`, with a hand-in at its old order and at a new one behind the operator's delete | the branch's head, debug profile |
| `rule-tests-head.log` | the three tests of `workspace_lifecycle/outside_h529.rs` | the test's own process at the branch's head, release profile |
| `two-writers-run1.log`, `two-writers-6e1b1863ec.log`, `two-writers-991cb3e4c0.log` | two writers and an asker | `9bd7b50cc7`, `6e1b1863ec`, `991cb3e4c0` |
| `rule-tests-run1.log`, `rule-tests-6e1b1863ec.log`, `rule-tests-991cb3e4c0.log` | the two tests of `workspace_lifecycle/outside_h529.rs` | the test's own process, release profile |
| `gates-991cb3e4c0.txt` | the repository's gates and the landed suites, by command, with the counts of their tests | the tree of `991cb3e4c0`, and the branch's head for the part added at 12:37 UTC |

The cost runs of the tip at 1,000 and 10,000 are of an earlier form of the driver, which printed no row for the host's
own work of its level and, but for `costs-tip-10000-b.log`, none for the first Find behind the 200 further hand-ins.
