// One more cell: no memory yet, and the two windows state the same topic with opposite values in the same moment.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/cells.ts";
let t = readFileSync(file, "utf8");
const from = `    "rule-typed-vs-tool": {`;
if (!t.includes(from)) throw new Error("not found");
t = t.replace(from, `    "rule-new-other-words": { code: "rj", kind: "no memory yet", pair: "two new rules that say the opposite", what: "Pi types amber, OpenCode types cedar", typed: true, setup: none, acts: (w, i) => [w.piTyped(rule(i.topic, "amber")), w.ocTyped(rule(i.topic, "cedar"))] },\n${from}`);
writeFileSync(file, t);
console.log("changed");
