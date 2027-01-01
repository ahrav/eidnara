# Outside seat h536 (use, ergonomics): the life of a host's reference under the five events of O4.5

The seat's bet of 4 hours from 11:01 UTC on 1 January 2027, for the source's statement O4.5, on the default branch at
`309d646ecdf9702a415cdeee5d98edc3dca507e3`. Nothing here is product code. The branch's first commit changes the
documents alone, its second is a prototype in `crates/portable-gateway/src/serve.rs`, and this directory holds the rig
and the records that both rest on.

- `rig/lib.ts`: a host's side of `eidnara-host gateway` under Bun 1.3.14. It writes one JSON line a request, keeps the
  client rules of `docs/portable-contract.md` (the cutoff at the deadline and 250 ms, the drop of an answer that is not
  pending), and writes every line sent, every answer and every line of the gateway's log to `records/<cell>.jsonl`
  with its time.
- `rig/cells-*.ts`: the cells. Each is the life of one record's reference in `host_references` under one event, with
  the host doing what the rows of "The caller's action for each word" say; a note in the record quotes the sentence
  that it followed. `rig/explore1.ts` and `rig/explore2.ts` are the first looks, the second the sweep of deadlines.
- `lateclient/`: the late retire of cell L2 with the repository's own client (`portable_contract::Client::spawn`) in
  the host's place, built outside the workspace.
- `records/`: the runs on the release build of the tip (program sha256 `1798a6a1…`). `table.jsonl` holds each cell's
  row as the rig printed it, the ten-run loops among them; `late-retire-ten-runs.out` and
  `late-retire-another-revision-ten-runs.out` hold the loops of L2, L2b, L2c, L2d and L2e.
- `records-second-pass/`: a second run on the tip of each cell that had one.
- `records-prototype/`: the same cells on a release build of this branch's second commit (program sha256 `6edfe301…`),
  and the cells P1 and P2.
- `requests/`: the seat's requests to the lead as filed, with the answers.

To run a cell: build the product by the README's Install block, start its daemon under a data root, a home and a
configuration directory of its own as the section "The contract release's pinned build" gives, copy the payload
directory to `<scratch>/c/build`, write the payload-manifest digest to `<scratch>/c/digest.txt`, and then, in `rig/`:

```bash
H536_SCRATCH=<scratch> bun run cells-a.ts L2
```

`H536_ROOT` names another directory than `c` under the scratch directory, and `H536_RECORDS` another than `records`.
The cells stop, kill and signal the daemon and the gateways that they find under that data root, and no other process.

## Behind pull request #2721 (added 13:02 UTC on 1 January)

Pull request #2721 (ticket #2662), a `retire` of `host_references` that names its `order`, landed on the default branch
at 11:17 UTC, sixteen minutes into the bet, and the build of `309d646ecd` above did not hold it. The lead ruled on the
seat's requests at 12:44 and 12:53 UTC; `requests/` holds each ruling.

- This branch's first two commits are the record that those rulings name, and are not proposed as they stand. The late
  `retire` that they answer is cured by #2721. The second commit, the prototype in the gateway, is not taken (row 1208).
  Of the first commit's sentences four still fit the tip's text; `doc-sentences-on-3f0574875c.patch` holds them against
  `3f0574875c`, and the tests that read the two documents pass with it applied. The rulings send those words to row 765
  and to #2734.
- `records-tip-3f05/`: every cell again on a release build of `3f0574875c` (program sha256 `73a5affa…`), with
  `H536_RETIRE_NAMES_ORDER=1`, which makes the rig's `retire` name its `order`; L2 and L2b keep the reference there,
  10 of 10 each. It also holds the cells that are new at that tip: N1 and N3 (`rig/cells-n.ts`, `rig/cells-n3.ts`: a
  `retire` with no `order`, and the log's `fault`), N2 (a count that fell back, by the contract's new words) and M1p,
  R2p and B1p (`rig/cells-owed.ts`: a host that sends its owed `retire`s ahead of its first Find).
- `records-tip-3f05-owed-second/`: the second run of M1p, R2p and B1p.
