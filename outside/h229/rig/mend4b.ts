// The count of cells that differ, behind the run on Pi 1.8.0.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-matrix-4.md";
let t = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
rep(
    "1. **Cells where the table and the run agree: 12 of 12, in that no run contradicts the table's word.** Four cells (the third row) name their capability, and each run agrees. Eight cells (Pi, OpenCode) say \"supported\" and name none; behind the README's setup with a summarizer model each of the eight worked.",
    "1. **Cells where the table and the run agree: 12 of 12 on the releases I installed first (Pi 1.12.0, OpenCode 1.19.6), in that no run contradicts the table's word.** Four cells (the third row) name their capability, and each run agrees. Eight cells (Pi, OpenCode) say \"supported\" and name none; behind the README's setup with a summarizer model each of the eight worked.",
);
rep(
    "2. **Cells where they differ: 0 against the table's words.** What a reader can still take the wrong way:",
    "2. **Cells where they differ: 1.** The first row reads \"Pi 1.8.0 or a later 1.x … supported\". On Pi 1.8.0 (`pi-old18`, the same install and user file) tool access, memory writes and capture ran as on 1.12.0, and history editing did not: 0 summarizer requests in 26 turns, and the session met the window before Pi compacted by itself (`OUTSIDE-use-table-row-pi-1-8-folds-nothing`). What a reader can also take the wrong way:",
);
writeFileSync(f, t);
console.log("mended");
