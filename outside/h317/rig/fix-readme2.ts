// One-time edit of the directory's README: the further runs behind the third walk.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/research/outside/h317/README.md";
let s = readFileSync(f, "utf8");
const a = "- The model: a script";
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, "- Further runs on that build, with ivy: her tool-mode registration removed by mistake and put back, and the tool\n  mode's membership taken at a fold at work in each harness (`out/33-tool-mode-fold-at-work.txt`, and\n  `out/console.log` from the lines `--- the wrong one, by the tool mode` and `--- the membership by the tool mode, a\n  fold at work`).\n" + a);
const b = "- `requests/`: the seat's requests as filed: the bet, five findings, the table in three parts, the sentences held\n  against the runs, and the result.";
if (!s.includes(b)) throw new Error("nf2");
writeFileSync(f, s);
