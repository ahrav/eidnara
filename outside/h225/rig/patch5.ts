// the seat's fifth edit: the daemon started again by hand (`eidnara daemon start`, `eidnara daemon restart`, and a
// start from a shell that has none of the person's provider variables), and the cure of the folder below the root.
import { readFileSync, writeFileSync } from "node:fs";
let d = readFileSync("deep.ts", "utf8");
const mark = "    } else if (probe === \"named\") {";
if (!d.includes(mark)) throw new Error("deep: mark not found");
d = d.replace(mark, `    } else if (probe === "start" || probe === "restart" || probe === "barestart") {
        const place = \`\${root}/repo\`;
        const bare: Record<string, string> = { HOME: person.HOME as string, PATH: person.PATH as string, TERM: "xterm-256color", LANG: "C.UTF-8", TMPDIR: person.TMPDIR as string, XDG_DATA_HOME: person.XDG_DATA_HOME as string };
        const again = (n: number): void => {
            if (probe === "restart") steps.push({ step: \`eidnara daemon restart \${n}\`, at: now(), said: eidnara(["daemon", "restart"], person, place).out.slice(0, 700) });
            else {
                steps.push({ step: \`eidnara daemon stop \${n}\`, at: now(), said: daemon("stop").split("\\n")[0] });
                steps.push({ step: \`eidnara daemon start \${n}\${probe === "barestart" ? " (a shell without the provider's variables)" : ""}\`, at: now(), said: eidnara(["daemon", "start"], probe === "barestart" ? bare : person, place).out.slice(0, 900) });
            }
            steps.push({ step: \`eidnara daemon status \${n}\`, at: now(), said: daemon("status").split("\\n").slice(0, 6).join(" / ") });
        };
        const h1 = await open(order[0], place, \`\${cell}-s1\`);
        await capture(h1, \`\${cell}-s1\`, "s1 state", DECISION);
        await h1.quit();
        again(1);
        const h2 = await open(order[1], place, \`\${cell}-s2\`);
        await type(h2, \`\${cell}-s2\`, "s2 the question", QUESTION);
        await capture(h2, \`\${cell}-s2\`, "s2 the correction", CORRECTION);
        await say(h2, "s2 /eidnara-status", "/eidnara-status");
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        await h2.quit();
        steps.push({ step: "doctor behind s2", at: now(), said: eidnara(["doctor", "--harness", order[1]], person, place).out.split("\\n").filter((l) => /WARN|FAIL|Summary|wait|key|credential/i.test(l)).join("\\n").slice(0, 1500) });
        again(2);
        const h3 = await open(order[0], place, \`\${cell}-s3\`);
        await type(h3, \`\${cell}-s3\`, "s3 the question in the first harness", QUESTION);
        await say(h3, "s3 /eidnara-status", "/eidnara-status");
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\\n")[0] });
    } else if (probe === "p2cure") {
        // Behind the split of the folder below the root: how many statements, where, until every reader agrees.
        const place = \`\${root}/repo/pkg/app\`;
        const first = await open(order[0], place, \`\${cell}-1\`);
        await capture(first, \`\${cell}-1\`, \`\${order[0]} in the folder: the decision\`, DECISION);
        await first.quit();
        const second = await open(order[1], place, \`\${cell}-2\`);
        await capture(second, \`\${cell}-2\`, \`\${order[1]} in the folder: the correction\`, CORRECTION);
        await second.quit();
        const readers = async (n: number): Promise<void> => {
            for (const [harness, where] of [["pi", place], ["opencode", place], ["opencode", \`\${root}/repo\`]] as const) {
                const r = await open(harness, where, \`\${cell}-r\${n}-\${harness}-\${where === place ? "folder" : "root"}\`);
                await type(r, \`\${cell}-r\${n}-\${harness}-\${where === place ? "folder" : "root"}\`, \`readers \${n}: \${harness} in the \${where === place ? "folder" : "root"}\`, QUESTION);
                await r.quit();
            }
            await tools(\`readers \${n}: the tool mode bound to the folder\`, place);
        };
        await readers(1);
        // The cure by the product's own hint: the same correction once more, where the other project lists it.
        const cure = order[0] === "pi" ? await open("opencode", \`\${root}/repo\`, \`\${cell}-cure\`) : await open("opencode", place, \`\${cell}-cure\`);
        await capture(cure, \`\${cell}-cure\`, order[0] === "pi" ? "the cure: OpenCode at the root, the correction again" : "the cure: OpenCode in the folder, the correction again", CORRECTION);
        await say(cure, "the cure: list", "/eidnara-memory-mark list");
        await cure.quit();
        await readers(2);
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\\n")[0] });
${mark}`);
writeFileSync("deep.ts", d);
