// One-time edit of the copied peer: where the file quietresults stands, the scripted agent answers a tool's result
// with "Done." and repeats nothing of it.
import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/peer.ts`;
let s = readFileSync(f, "utf8");
const a = "return { caller: \"conversation\", reply: { kind: \"text\", text: `TOOL SAID: ${said.slice(0, 6000)}` } };";
if (!s.includes(a)) throw new Error("not found");
s = s.replace(a, "return { caller: \"conversation\", reply: { kind: \"text\", text: existsSync(join(DIR, \"quietresults\")) ? \"Done.\" : `TOOL SAID: ${said.slice(0, 6000)}` } };");
writeFileSync(f, s);
