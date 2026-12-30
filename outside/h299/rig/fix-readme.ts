// Seat h299: the rig's README names the later records: bun fix-readme.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("README.md", "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 50)}`);
    t = t.replace(from, to);
};
swap(
    "rows written under the old rule and read under the new one. Twenty stories of a name by six kinds of row, in Pi 1.12.0",
    "rows written under the old rule and read under the new one. Twenty-five stories of a name by six kinds of row, in Pi 1.12.0",
);
swap(
    "- `out/`: round 3 (00:46 to 01:02 UTC), 39 runs, and `table-round3.txt`;",
    "- `out/`: round 3 (00:46 to 01:02 UTC, 39 runs of stories 1 to 20; 01:30 to 01:37 UTC, 10 runs of stories 21 to 25),\n  with `table-round3.txt` and `check-round3.txt`; `out-batch3-loaded/`: the first run of two stories that lost their\n  first capture to the load of the round and were run again alone; `out-tui/`: three tellings typed into OpenCode's own\n  terminal in a tmux pane (`rig/tui.sh`), a screen a step;",
);
writeFileSync("README.md", t);
console.log("fixed");
