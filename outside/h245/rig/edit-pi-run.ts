// Adds a line kind to pi-run.ts: "SH <command>" runs a command in the person's shell between two typed lines.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/data/tsw/tmp/h245.N53wAB/rig/pi-run.ts";
let t = readFileSync(f, "utf8");
t = t.replace('import { type Lane, now, peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";', 'import { type Lane, now, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";');
t = t.replace('    } else if (line === "WAITCAPTURE") {', '    } else if (line.startsWith("SH ")) {\n        const done = run("bash", ["-c", line.slice(3)], env, place);\n        say({ shell: line.slice(3), status: done.status, out: done.out.split("\\n").filter((l) => l.trim()).slice(0, 8) });\n    } else if (line === "WAITCAPTURE") {');
writeFileSync(f, t);
