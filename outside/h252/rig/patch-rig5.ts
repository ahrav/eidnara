// Seat h252: a step that makes the scripted extractor answer late (the peer's delay file of the lane).
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h252.y1G6YZ/rig/steps.ts";
let t = readFileSync(file, "utf8");
const from = "        } else if (step.daemon) {";
const to = "        } else if (typeof step.peerDelay === \"number\") {\n            writeFileSync(`${S}/peer-${lane.name}/delay`, String(step.peerDelay));\n            steps.push({ session: session.name, step: `the scripted extractor answers ${step.peerDelay} ms late from here on`, at: now() });\n        } else if (step.daemon) {";
if (!t.includes(from)) throw new Error("not found");
writeFileSync(file, t.replace(from, to));
console.log("patched");
