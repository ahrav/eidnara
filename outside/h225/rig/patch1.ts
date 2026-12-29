// applies the seat's own edits to cell.ts (kept as a record of what changed between the first run and the walk)
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("cell.ts", "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
rep("const memory = /<project-memory>[\\s\\S]*?<\\/project-memory>/.exec(`${system}\\n${talk}`)?.[0];", "const memory = /^<project-memory>[ \\t]*\\n[\\s\\S]*?<\\/project-memory>/m.exec(`${talk}\\n${system}`)?.[0];");
rep("async function open(harness: Harness, place: string, label: string): Promise<Open> {", "async function open(harness: Harness, place: string, label: string, env = person): Promise<Open> {");
rep("const env = personEnv(lane, `${S}/d/${cell}`);", "const env = personEnv(lane, `${S}/d/${cell}`);\nconst person = env;");
rep("async function ask(session: Open, label: string, harness: Harness, place: string, opened: number): Promise<void> {", "async function ask(session: Open, label: string, harness: Harness, place: string, opened: number, who = \"the person\"): Promise<void> {");
rep("steps.push({ step: `${label} ask`, harness, place, at: now(),", "steps.push({ step: `${label} ask`, who, harness, place, at: now(),");
rep("    steps.push({ step: \"stop 3\", at: now(), said: short(daemon(\"stop\", first), 400) });", `    steps.push({ step: "stop 3", at: now(), said: short(daemon("stop", first), 400) });
    if (direction === "PO" && style === "A" && option !== "kill") {
        // ---- the person who must get nothing: another home, the name "bob", the same directory and session name ----
        // (a) a data root of its own, as another login has it; (b) the first person's data root, as a shared volume gives it.
        for (const [variant, dataRoot] of [["a", \`\${S}/d/\${cell}u\`], ["b", env.XDG_DATA_HOME as string]] as const) {
            const other = personEnv(lane, dataRoot, \`\${S}/h2\`);
            mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
            for (const harness of ["pi", "opencode"] as const) {
                label = \`\${cell}-u\${variant}-\${harness}\`;
                t = Date.now();
                const u = await open(harness, second, label, other);
                await ask(u, label, harness, second, t, \`the second user, variant \${variant}\`);
                const list = await u.command("/eidnara-memory-mark list").catch((e) => \`FAILED: \${e}\`);
                steps.push({ step: \`\${label} list\`, at: now(), list: short(list, 900) });
                await u.quit();
            }
            steps.push({ step: \`stop u\${variant}\`, at: now(), said: short(eidnara(["daemon", "stop"], other, second).out.trim(), 300) });
        }
    }`);
writeFileSync("cell.ts", t);
