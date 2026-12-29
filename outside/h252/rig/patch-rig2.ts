// Seat h252: a cell name of its own for a shipped day; placeholders, a project's file and a starting file in the step runner.
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`${file}: not found: ${from.slice(0, 70)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
edit("/data/tsw/tmp/h252.y1G6YZ/rig/day.ts", [
    ['const [laneName, port, harness, wish] = process.argv.slice(2) as [string, string, "pi" | "opencode", string];', 'const [laneName, port, harness, wish, cellName] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string?];'],
    ['const cell = `${harness === "pi" ? "pi" : "oc"}-${wish}`;', 'const cell = cellName ?? `${harness === "pi" ? "pi" : "oc"}-${wish}`;'],
    ['    if (w === "w5") c.compaction = { enabled: false };', '    if (w === "w5") c.compaction = { enabled: false };\n    if (w === "nosum") delete (c as Record<string, unknown>).history_summarizer;'],
]);
edit("/data/tsw/tmp/h252.y1G6YZ/rig/steps.ts", [
    [
        "        if (typeof step.type === \"string\") {\n            let answer: string;\n            try {\n                answer = await s.prompt(step.type);",
        "        if (typeof step.type === \"string\") {\n            // {{id:WORD}} stands for the id of the memory whose line in the last block seen holds WORD.\n            step.type = step.type.replace(/\\{\\{id:(\\w+)\\}\\}/g, (_m: string, w: string) => new RegExp(`(mem_[0-9a-f]{32})[^\\\\n]*${w}`).exec(lastBlock)?.[1] ?? \"mem_00000000000000000000000000000000\");\n            let answer: string;\n            try {\n                answer = await s.prompt(step.type);",
    ],
    [
        "            await sleep(900);\n            steps.push({ session: session.name, step: step.what ?? \"typed\",",
        "            await sleep(900);\n            for (const r of sent(label, from)) if (typeof r.block === \"string\") lastBlock = r.block;\n            steps.push({ session: session.name, step: step.what ?? \"typed\",",
    ],
    [
        "        } else if (step.daemon) {",
        "        } else if (step.project !== undefined) {\n            mkdirSync(`${repo}/.eidnara`, { recursive: true });\n            if (step.project === null) rmSync(`${repo}/.eidnara/eidnara.jsonc`, { force: true });\n            else writeFileSync(`${repo}/.eidnara/eidnara.jsonc`, `${JSON.stringify(step.project, null, 2)}\\n`);\n            steps.push({ session: session.name, step: \"the person changes the project's file .eidnara/eidnara.jsonc\", at: now(), projectFile: step.project });\n        } else if (step.daemon) {",
    ],
    ["interface Open { told: string[];", "let lastBlock = \"\";\ninterface Open { told: string[];"],
    ['import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";', 'import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";'],
    [
        "if (spec.config) writeConfig(spec.config);",
        "if (!existsSync(configHome)) cpSync(`${S}/h/.config`, configHome, { recursive: true });\nmkdirSync(dataRoot, { recursive: true, mode: 0o700 });\nif (!existsSync(`${repo}/.git`)) {\n    mkdirSync(repo, { recursive: true });\n    run(\"bash\", [\"-c\", \"git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h252 -c user.email=h252@example.invalid commit -qm first\"], env, repo);\n}\nif ((spec as { project?: unknown }).project !== undefined) {\n    mkdirSync(`${repo}/.eidnara`, { recursive: true });\n    writeFileSync(`${repo}/.eidnara/eidnara.jsonc`, `${JSON.stringify((spec as { project?: unknown }).project, null, 2)}\\n`);\n}\nif (spec.config) writeConfig(spec.config);",
    ],
]);
console.log("patched");
