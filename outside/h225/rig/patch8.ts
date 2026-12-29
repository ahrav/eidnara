// the seat's eighth edit: the doctor of each harness at the moment the second harness did not get the decision.
import { readFileSync, writeFileSync } from "node:fs";
let d = readFileSync("deep.ts", "utf8");
const a = `        await capture(h2, \`\${cell}-s2\`, "s2 the correction", CORRECTION);
        await say(h2, "s2 list behind the correction", "/eidnara-memory-mark list");`;
if (!d.includes(a)) throw new Error("not found");
d = d.replace(a, `        for (const harness of ["pi", "opencode"] as const) steps.push({ step: \`eidnara doctor --harness \${harness} during s2\`, at: now(), said: eidnara(["doctor", "--harness", harness], person, place).out.split("\\n").filter((l) => /WARN|FAIL|Summary|wait|Wait|queue|capture|Capture/.test(l)).join("\\n").slice(0, 1800) });
${a}`);
writeFileSync("deep.ts", d);
