OUTSIDE explore: one idea behind the findings: the driver keeps a ledger of what each arm had, and a cell agrees by it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5`, branch `eid-outside/eid-1/outside-h318-system`. The seat's other requests each name one input that differed between two arms and one small change for it. This one is the idea that the built system itself suggests when they are laid together.

**What stands today.** A head's four fixed inputs are digests of what the driver was asked (`fixedInputs` in `compare.ts`): the heads of a cell are equal by construction, and `cell_agreement` compares values that cannot differ (40 heads of nine runs of mine read two rows, one an age). Of twenty plants of one thing changed for one arm the driver refused three and the report told of none (`OUTSIDE-explore-table-2-plants.md`). The driver is, at the same time, the one process that sees everything an arm has: it made the arm's directories, it started the arm's processes, and every request of the arm passes one of its two gateways.

**The idea.** The driver writes, for each arm, a small ledger of what the arm had, taken where the driver already stands, and `cell_agreement` compares the ledgers by a rule a member: equal in a cell, equal in the pairs of means that the design makes alike (`none` with `keyed`, `eidnara` with `eidnara_off`), or stated and not compared. It is what the seat's recorder and its table did by hand (`outside/h318-what-else-changed/run.ts`, three calls in `runArm`; `table.ts`, which prints each input by arm and marks the rows that differ).

| member of the ledger | where the driver takes it | rule | which of the seat's plants it would have told |
| --- | --- | --- | --- |
| the harness's environment: names with a digest of each value, the arm's own directory and the ports taken out | `/proc/<harness pid>/environ` (the driver holds the pid) | equal in a cell | 1, 2 (the clock's shim), 15, 16 (the registry's address); a zone, a proxy, an operator's `NODE_OPTIONS` |
| the workspace's tree at the arm's start and ahead of each session | the directory the driver wrote | equal in a cell | 10, 11, 12 (a file more) |
| the harness's own configuration, the arm's directory and the ports taken out | the files the driver wrote (`opencode.json`, Pi's `settings.json` and `models.json`) | equal in the pairs | 4, 5 (the window), 8 (the output limit) |
| the system text and the tools of the agent's requests, the arm's directory taken out, and the settings sent with them | the main gateway | equal in the pairs, at every turn | 2 (the date), 8, 12, 20; a rule file above the run (h272) |
| the product's files: the fixture and the plugin's `dist` | the files | equal in the run | 20 (prototype `1137610e5`) |
| the arm's first and last instant, and its pace as lived | the driver's clock | stated, not compared | none; it makes the ten-fold pace of `OUTSIDE-explore-clock-of-an-arm.md` readable |

Ten of the twenty plants are told by the first five members; three more the driver already refuses; three are closed by the seat's other prototypes (7 by the budget's charge `8f074a2fa`, 13 and 14 by the arm's own `TMPDIR` `8cf57c435`). Four stay outside: 3 reached no arm, 17 and 18 are of the run and not of an arm (the length of `--out` and of `TMPDIR`, which the arm's own `TMPDIR` and a manifest line would hold), 19 is the workflow's (`OUTSIDE-explore-current-facts-of-the-two-projects.md`).

**What it costs: measured.** The seat's recorder is the fullest form of such a ledger: it writes every request whole (about 10 MB a run) and reads `/proc` of every process below the driver at every request. The whole comparison (four means, two ages, 8 arms, OpenCode), one run after another on this host with nothing else of mine running, the recorder off, on, off, on:

| run | recorder | whole run, s | median `elapsed_ms` of the six tasks: fresh none, keyed, eidnara, eidnara_off | aged none, keyed, eidnara, eidnara_off |
| --- | --- | --- | --- | --- |
| `ra` | off | 184.1 | 53, 108, 90, 85 | 61, 106, 90, 83 |
| `rb` | on | 188.6 | 62, 113, 98, 89 | 55, 106, 95, 86 |
| `rc` | off | 184.7 | 57, 105, 96, 85 | 62, 112, 91, 83 |
| `rd` | on | 188.8 | 55, 107, 92, 86 | 59, 111, 92, 84 |

The run is 4.3 s longer with the recorder (2.3 percent; the two runs of each kind lie 0.6 s and 0.2 s apart). A task's time shows no effect past the spread of the same build against itself: with the recorder off the medians of one arm lie up to 6 ms apart, and the recorder's lie inside or beside them in both directions (`fresh, none` 53 and 57 off, 62 and 55 on; `aged, none` 61 and 62 off, 55 and 59 on). Four runs, one host, 262 requests a run; a difference under about 10 percent of a task's time is not established by them. All four ran behind the seat's four prototypes.

**What I would build first.** The two members that cost a file read each and told the most: the environment's digest and the workspace's tree, as two digests in a head's `run`, compared by `cell_agreement`. They need the closed form of `compare.rs`, its reader, the driver and the document changed together, which is why they are an idea here and no prototype: the seat's four prototypes are the ones that fit inside the form as it stands.

Limits: the count of plants told is my reading of each plant against each member, not a run of a ledger that exists; the cost is of the recorder, which does more than a ledger would; one harness, the scripted model.
