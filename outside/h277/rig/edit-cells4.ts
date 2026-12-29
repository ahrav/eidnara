// Four more cells that round out the pairs: a corrected rule under an erase by its first id and under a reject of its
// newest id, a finding under revise and archive, a plan under an erase.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/cells.ts";
let t = readFileSync(file, "utf8");
const from = `    // ---- a note of the agent's memory tool ----`;
if (!t.includes(from)) throw new Error("not found");
t = t.replace(from, `    "corr-erase-correct": { code: "cc", kind: "rule corrected once", pair: "erase (by the first id) + correct", what: "operator erases under the rule's first id, Pi types birch", typed: true, setup: corrected, acts: (w, i) => [op(i.first), w.piTyped(rule(i.topic, "birch"))] },
    "corr-correct-reject": { code: "cd", kind: "rule corrected once", pair: "correct + archive (explicit_reject of the newest id)", what: "Pi types birch, OpenCode rejects the newest version", typed: true, setup: corrected, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocMark("explicit_reject", i.head ?? i.first)] },
    "finding-revise-archive": { code: "fc", kind: "finding with evidence", pair: "correct + archive", what: "Pi's agent revises to birch with evidence, OpenCode's agent archives", setup: (w, t) => notes(w, t, finding), acts: (w, i) => [w.piTool({ action: "revise", objectId: i.first, ...finding(i.topic, "birch") }), w.ocTool({ action: "archive", objectId: i.first })] },
    "plan-erase-change": { code: "pc", kind: "plan (open work)", pair: "erase + correct", what: "operator erases the plan, Pi changes it to birch", typed: true, setup: async (w, t) => { await typedSetup(w, t, (x) => plan(x, "amber")); return itemsByList(w, t); }, acts: (w, i) => [op(i.first), w.piTyped(plan(i.topic, "birch"))] },
${from}`);
writeFileSync(file, t);
console.log("changed");
