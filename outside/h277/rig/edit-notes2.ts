// A second Pi window can open the session only once it holds a message: the first window says a line first.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-notes-restart.ts";
let t = readFileSync(file, "utf8");
const from = "const b = await PiSession.open(repo, env, `${OUT}/${label}.b.jsonl`, `--session ${sessionId}`);";
if (!t.includes(from)) throw new Error("not found");
t = t.replace(from, `await a.prompt("SAY ready");\n${from}`);
writeFileSync(file, t);
