// Seat h252: the placeholder {{id:WORD}} in a command as well.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h252.y1G6YZ/rig/steps.ts";
let t = readFileSync(file, "utf8");
const from = "        } else if (typeof step.cmd === \"string\") {\n            let said: string;";
const to = "        } else if (typeof step.cmd === \"string\") {\n            step.cmd = step.cmd.replace(/\\{\\{id:(\\w+)\\}\\}/g, (_m: string, w: string) => new RegExp(`(mem_[0-9a-f]{32})[^\\\\n]*${w}`).exec(lastBlock)?.[1] ?? \"mem_00000000000000000000000000000000\");\n            let said: string;";
if (!t.includes(from)) throw new Error("not found");
writeFileSync(file, t.replace(from, to));
console.log("patched");
