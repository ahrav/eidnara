// The probe's fourth mode ("drop"): while the correction is held back, the window that typed it runs the documented
// command for messages that wait, /eidnara-memory-mark drop-waiting, and then another window of its harness speaks.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-late.ts";
let t = readFileSync(file, "utf8");
const from = `    if (mode === "newer") {`;
if (!t.includes(from)) throw new Error("not found");
t = t.replace(from, `    if (mode === "drop") {\n        const said: Record<string, string> = {};\n        out.dropWaiting = said;\n        said["OpenCode window /eidnara-memory-mark drop-waiting"] = strip(await oc.command("eidnara-memory-mark", "drop-waiting"));\n        if (/--yes/.test(said["OpenCode window /eidnara-memory-mark drop-waiting"] as string)) said["OpenCode window /eidnara-memory-mark drop-waiting --yes"] = strip(await oc.command("eidnara-memory-mark", "drop-waiting --yes"));\n        said["OpenCode window /eidnara-status, its Memory line"] = (strip(await oc.command("eidnara-status", "")).split("\\n").find((l) => l.startsWith("**Memory:**")) ?? "");\n        said["eidnara daemon status, its capture queue"] = (/Capture queue:[^;]*;[^;]*;/.exec(await eidnaraCli(["daemon", "status"])) ?? [""])[0];\n        save();\n        await look("after drop-waiting in the OpenCode window");\n    }\n${from}`);
writeFileSync(file, t);
console.log("changed");
