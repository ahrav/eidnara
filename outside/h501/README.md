# Seat outside-h501 (use, usability): capture as a stranger's client meets it

The rig and the records of one outside seat's bet of 1 January 2027 on the default branch at afc17cd30a, for the
source's statement O1.6. Nothing here is part of the product, and no ticket lands this directory.

- `client/notes-client.pl`: the seat's own client, written from `docs/portable-contract.md`: a filter between a host
  and a gateway (`filter`), and a small chat host (`chat`). `client/notes-client-faulty.pl` is the same with one
  planted fault (`filter:<fault>`). `client/gw.pl` drives a gateway from a step file and logs each line.
  `client/stub-model.sh` stands in for a model and judges nothing.
- `steps/<run>.steps` and `runs/<run>.log`: each run's request lines and the gateway's answers, with the gateway's own
  log beside it (`.log.stderr`). Handles are masked. `out/` holds the hand-made outputs.
- `second/`: the second repository, which takes the two crates as git dependencies and runs the case files through
  the client's program over a build of the same commit. `second-rel/` takes them at the tag `eidnara-2026.12.29`,
  `second-r1/` at the tag `contract-release-1` with the pinned build, by the README's two blocks.
- `reports/`: the suite's reports (`v2-through.json`, `v2-interface.json`, `v1-through.json`, `capture-through.json`,
  `fault-<name>.json` and `wfault-<name>.json` for the planted faults, `rel-v2-through.json`, `rel-v2-interface.json`,
  `r1-interface.json`, `r1-through.json`).
- `daemon-logs/`: the two daemons' own logs (`eidnara.log` of each data root), which hold the lines that the findings quote.
- `requests/`: the seat's bet, findings, table and result as they were filed.
- `env.sh`, `run.sh`, `run4.sh`, `run-filter.sh`, `run-suite.sh`: how each run was started. The paths in them are the
  seat's scratch directory.

No model ran. The locked inputs of the build came from the release `eidnara-2026.12.29`, not from `inputs:fetch`.
