# Outside seat h200 (use, ergonomics): "I pasted something I should not have"

An evidence branch of an outside seat of the campaign eid-1, 28 December 2026. Nothing under this directory is for
landing, and the seat changed no code of the product. The findings and the tables are requests to the campaign's
lead; their texts are copied into `requests/`.

A person in Pi and in OpenCode pastes seven made-up values (five key shapes, a customer's name and address, an
internal host name) by seven roads (a typed message, a typed rule, a file the agent reads, a tool's output, the text
of a correction, a note the agent writes, the agent's to-do list) and wants each gone everywhere. The runs are on
the default branch's tip `501de1778`, host x86_64.

**A middle dot in every key-shaped value.** Every such value here is made up. So that a secret scanner that reads
this branch stays quiet, `tools/defang.ts` put a middle dot (U+00B7) behind the prefix of each of them, in the
sources, the evidence and the copied requests alike. The runs used the values without the dot. To run the lab, take
the dots out of `lab/src/plan.ts`, `lab/src/forms.ts` and `lab/steps/p01-probes.ts` first (`sed -i 's/\xc2\xb7//g'`).

- `requests/`: the bet, the proxy's standing, the three parts of the table, the five findings, the result.
- `proxy/h200-proxy.ts`, `env.sh`, `leaf.cnf`, `proxy.log`: the forward proxy that stood in the way of every call
  that left the host (after seat h187's): a CONNECT to loopback is tunnelled, every other host is answered 403
  locally. The keys and certificates of the seat's own authority are not here.
- `lab/src/`: `lab.ts` (one long-lived process a data root, which runs step modules against one shared context),
  `lib.ts` (the e2e package's harness code of the tree under test, after seats h181, h184 and h187), `peer.ts` (the
  scripted model: the e2e package's `BedrockPeer` with a log of each whole request, one tool call for a typed line
  that asks for a file, a command, a note or a to-do entry, and a tool's text said back), `plan.ts` and `forms.ts`
  (the values and the typed lines), `fill.ts` (one session, five roads).
- `lab/steps/`: `s01` the daemon and the project; `s10`, `s11` the fills; `s20` to `s22` the fold, the restart and
  the second sessions; `c01` to `c04` the cure noticed at once; `d02` to `d04` the cure a day later; `p01` to `p03`
  the rules whose value is no secret, the marks and the refused rule; `f01` twenty key shapes; `n10` notes and the
  to-do list; `zz` the stop.
- `tools/`: `scan.ts` (a snapshot of every place, then raw bytes a file, live rows a table and column, unpacked Git
  objects), `render.ts` (the tables), `show.mjs`, `modelscan.ts` and `modelsum.ts` (what the scripted model was
  sent), `ids.ts`, `q.ts`, `defang.ts`.
- `evidence/`: `scans/` (one JSON a root and a moment: `t*` is root `r2`, `d*` is `r3`, `n*` is `r5`), `table-r2.md`,
  `table-r3.md`, `table-r5.md` (with the cells that differ inside a class), `lab-out/<lab>/` (each step's answer;
  lab `b` is `r2`, `c` is `r3`, `d` is `r4`, `e` is `r5`), `model-requests-<lab>.jsonl.gz` (every request the
  scripted model was sent, whole) with `modelsum-<lab>.txt`, `r2-erase.log`, `r3-erase.log`, `r2-erase-forms.txt`,
  `r4-forms.scan.txt`.

The paths inside the files are those of the seat's host. The first fill of the seat (root `r1`, lab `a`) used key
values that the product's scanner does not take for keys, and is not here.
