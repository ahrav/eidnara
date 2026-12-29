// The new session's block is read from the first request of that session, also where an earlier try wrote the same label.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/race.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(`        setCell(lane, label);\n        const session = harness === "pi"`, `        setCell(lane, label);\n        const labelFrom = peerLines(label);\n        const session = harness === "pi"`);
swap(`const first = peerRows(label).filter((r) => r.caller === "conversation").at(0);`, `const first = peerRows(label, labelFrom).filter((r) => r.caller === "conversation").at(0);`);
writeFileSync(file, t);
console.log("changed");
