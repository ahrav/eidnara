// the seat's seventh edit: the quick end with the daemon already up (quick2), and 3 s behind the answer (quick3).
import { readFileSync, writeFileSync } from "node:fs";
let d = readFileSync("deep.ts", "utf8");
const rep = (a: string, b: string): void => {
    if (!d.includes(a)) throw new Error(`not found: ${a.slice(0, 70)}`);
    d = d.replace(a, b);
};
rep(`    } else if (probe === "quick") {`, `    } else if (probe.startsWith("quick")) {`);
rep(`        writeFileSync(delayFile, "8000");
        const h1 = await open(order[0], place, \`\${cell}-s1\`);`, `        writeFileSync(delayFile, "0");
        if (probe !== "quick") {
            // The daemon is up and has served this harness before the decision is typed.
            const warm = await open(order[0], place, \`\${cell}-s0\`);
            await capture(warm, \`\${cell}-s0\`, "s0 an earlier session of the first harness", "Hello.");
            await warm.quit();
        }
        writeFileSync(delayFile, "8000");
        const h1 = await open(order[0], place, \`\${cell}-s1\`);`);
rep(`        const t0 = Date.now();
        await h1.quit();
        steps.push({ step: "s1 ended right behind the answer"`, `        if (probe === "quick3") await sleep(3_000);
        const t0 = Date.now();
        await h1.quit();
        steps.push({ step: probe === "quick3" ? "s1 ended 3 s behind the answer" : "s1 ended right behind the answer"`);
writeFileSync("deep.ts", d);
