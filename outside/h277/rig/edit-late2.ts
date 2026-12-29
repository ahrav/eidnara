// The probe's third mode ("status"): while the correction is held back, what each surface a person has says of it.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-late.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    `    await look("nothing typed");\n    if (mode === "newer") {`,
    `    await look("nothing typed");\n    if (mode === "status") {\n        const surfaces: Record<string, string> = {};\n        out.whileHeldBack = surfaces;\n        surfaces["Pi window /eidnara-status"] = strip((await pi.commandFast("/eidnara-status")).join("\\n"));\n        surfaces["Pi window /eidnara-memory-mark list <topic>"] = strip((await pi.commandFast(\`/eidnara-memory-mark list \${found}\`)).join("\\n"));\n        surfaces["OpenCode window /eidnara-status"] = strip(await oc.command("eidnara-status", ""));\n        surfaces["OpenCode window /eidnara-memory-mark list <topic>"] = strip(await oc.command("eidnara-memory-mark", \`list \${found}\`));\n        surfaces["OpenCode window /eidnara-memory-mark show <newest id>"] = strip(await oc.command("eidnara-memory-mark", \`show \${(await list(found))[0]?.split(" ")[0]}\`));\n        surfaces["eidnara doctor --harness opencode"] = await eidnaraCli(["doctor", "--harness", "opencode"]);\n        surfaces["eidnara daemon status"] = await eidnaraCli(["daemon", "status"]);\n        surfaces["OpenCode toasts so far"] = JSON.stringify(oc.told.map(strip));\n        save();\n        await look("after the looks at status, list, doctor (the OpenCode window ran three commands, typed nothing)");\n    }\n    if (mode === "newer") {`,
);
writeFileSync(file, t);
console.log("changed");
