# Outside seat h200 (use, ergonomics): "I pasted something I should not have"

An evidence branch of an outside seat of the campaign eid-1, 28 December 2026. Nothing under this directory is for
landing, and the seat changed no code of the product. The findings and the tables are requests to the campaign's
lead; their texts are copied into `requests/` (start with `OUTSIDE-use-result.md`).

A person in Pi and in OpenCode pastes seven made-up values (five key shapes, a customer's name and address, an
internal host name) by nine roads (a typed message, a typed rule, a file the agent reads, a tool's output, the text
of a correction, a note the agent writes, the agent's to-do list, a pasted log over 16 KiB, the agent's memory
tool) and wants each gone everywhere. The runs are on the default branch's tip `501de1778`, host x86_64.

**A middle dot in every key-shaped value.** Every such value here is made up. So that a secret scanner that reads
this branch stays quiet, `tools/defang.ts` put a middle dot (U+00B7) behind the prefix of each of them, in the
sources, the evidence and the copied requests alike. The runs used the values without the dot. To run the lab, take
the dots out of `lab/src/plan.ts`, `lab/src/forms.ts` and `lab/steps/p01-probes.ts` first (`sed -i 's/\xc2\xb7//g'`).

- `requests/`: the bet, the proxy's standing, the three parts of the table, the six findings, the result.
- `proxy/h200-proxy.ts`, `env.sh`, `leaf.cnf`, `proxy.log`: the forward proxy that stood in the way of every call
  that left the host (after seat h187's): a CONNECT to loopback is tunnelled, every other host is answered 403
  locally. The keys and certificates of the seat's own authority are not here.
- `lab/src/`: `lab.ts` (one long-lived process a data root, which runs step modules against one shared context),
  `lib.ts` (the e2e package's harness code of the tree under test, after seats h181, h184 and h187), `peer.ts` (the
  scripted model: the e2e package's `BedrockPeer` with a log of each whole request, one tool call for a typed line
  that asks for a file, a command, a note, a to-do entry or a memory, and a tool's text said back), `plan.ts` and
  `forms.ts` (the values and the typed lines), `fill.ts` (one session, five roads).
- `lab/steps/`: `s01` the daemon and the project; `s10`, `s11` the fills; `s20` to `s22` the fold, the restart and
  the second sessions; `c01` to `c04` the cure noticed at once; `d02` to `d04` the cure a day later; `p01` to `p03`
  the rules whose value is no secret, the marks' answers and the refused rule; `q01`, `q02` the refused rule alone
  and its variants; `f01` twenty key shapes; `n10` notes and the to-do list; `l10` the pasted log; `r10` the memory
  tool; `m10`, `m11` mark_stale and explicit_reject against what later sessions send; `zz` the stop.
- `tools/`: `scan.ts` (a snapshot of every place, then raw bytes a file, live rows a table and column, unpacked Git
  objects), `render.ts` (the tables), `show.mjs`, `modelscan.ts` and `modelsum.ts` (what the scripted model was
  sent), `ids.ts`, `q.ts`, `defang.ts`.
- `evidence/`: `scans/` (one JSON a root and a moment), the three rendered tables with the cells that differ inside
  a class, `lab-out/<lab>/` (each step's answer), `model-requests-<lab>.jsonl.gz` (every request the scripted model
  was sent, whole) with `modelsum-<lab>.txt`, the erases' logs, `r4-forms.scan.txt`.

Data roots and labs: `r2` lab `b` (five roads, noticed at once; scans `t*`; the probes `p*`), `r3` lab `c` (a day
later; scans `d*`), `r4` lab `d` (twenty key shapes), `r5` lab `e` (notes and the to-do list; scans `n*`), `r6` lab
`f` (source capture on; scans `s*`), `r7` lab `g` (the refused rule), `r8` lab `h` (the pasted log; scan `L0`), `r9`
lab `i` and `r10` lab `j` (the marks), `r11` lab `k` (the memory tool; scans `M*`). The first fill of the seat (root
`r1`, lab `a`) used key values that the product's scanner does not take for keys, and is not here.

The paths inside the files are those of the seat's host.
