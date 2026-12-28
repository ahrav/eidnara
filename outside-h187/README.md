# Outside seat h187 (use, ergonomics): "How long does it keep what I said?"

An evidence branch of an outside seat of the campaign eid-1. Nothing under this directory is for landing, and the
seat changed no code of the product. The findings and the table are requests to the campaign's lead; their texts
are copied into `requests/` (`OUTSIDE-use-table-1`, `-2`, `OUTSIDE-use-seven-days-not-kept`,
`OUTSIDE-use-drop-waiting-leaves-text`, `OUTSIDE-use-tool-output-kept-unsaid`, `OUTSIDE-use-source-store-30-days`, `OUTSIDE-use-result`).

- `proxy/h187-proxy.ts`, `proxy/env.sh`, `proxy/proxy.log`: the forward proxy that stood in the way of every call
  that left the host (after seat h184's): a CONNECT to loopback is tunnelled, every other host is answered 403
  locally. The keys of the seat's own certificate authority are not here.
- `lab/src/`, `lab/steps/`, `lab/mk.sh`, `lab/start-lab.sh`, `lab/start-lab-cfg.sh`, `lab/run-step.sh`: the fill and
  the later sessions, through the e2e package's own harness and scripted peers of the tree under test (after
  seats h181 and h184). A lab is one long-lived process that runs step modules against one shared context.
  `s01` to `s08` fill a data root with the eight kinds; `t01`, `t02`, `u01` to `u03` are the later sessions on aged
  copies; `e01`, `e02` the drop and the deletes; `v01`, `v02` `eidnara_reduce` and `compaction.enabled: false`;
  `p05` a Pi fold.
- `tools/age.ts`: sets the stamps of a stopped copy of the Memory Store back by a number of days.
  `tools/wordscan.sh`, `tools/tablescan.ts`, `tools/pages.sh`, `tools/hour-scan.sh`, `tools/q.ts`, `tools/schema.ts`:
  the scans (plain bytes a file; live rows a table; the page that holds a raw copy).
- `evidence/`: the scans that the requests cite, a root and a moment each, and `lab-out/`: each step's answer.

The paths inside the files are those of the seat's host. Every text in the fill is invented.
