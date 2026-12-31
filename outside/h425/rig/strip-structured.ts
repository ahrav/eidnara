// Seat h425, a prototype: the tool mode's lines with `structuredContent` taken out of each result, so that a client
// which hands its model the structured answer alone (Codex CLI 0.180.0) hands it the text blocks. The launch is the
// wrapper `launch-cwd.sh`; nothing else of a line is changed. usage (as a server's command): bun strip-structured.ts
import { spawn } from "node:child_process";
const child = spawn("/data/tsw/tmp/h425.NqDb/rig/launch-cwd.sh", [], { stdio: ["pipe", "pipe", "inherit"] });
process.stdin.pipe(child.stdin);
let buf = "";
child.stdout.on("data", (d) => {
  buf += d;
  let i;
  while ((i = buf.indexOf("\n")) >= 0) {
    const line = buf.slice(0, i);
    buf = buf.slice(i + 1);
    try {
      const o = JSON.parse(line);
      if (o.result && "structuredContent" in o.result) delete o.result.structuredContent;
      process.stdout.write(JSON.stringify(o) + "\n");
    } catch {
      process.stdout.write(line + "\n");
    }
  }
});
child.on("exit", (c) => process.exit(c ?? 1));
