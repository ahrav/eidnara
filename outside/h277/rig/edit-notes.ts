// The session's id stands in the record's line that says where the window was opened, which is not the first line.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-notes.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(`const first = JSON.parse(readFileSync(\`\${OUT}/\${label}.a.jsonl\`, "utf8").split("\\n")[0] as string) as { state?: { data?: { sessionId?: string; sessionFile?: string } } };`,
     `const opened = (file: string): { state?: { data?: { sessionId?: string; sessionFile?: string } } } => readFileSync(file, "utf8").split("\\n").filter((l) => l.includes('"opened"')).map((l) => JSON.parse(l))[0] ?? {};\nconst first = opened(\`\${OUT}/\${label}.a.jsonl\`);`);
swap(`const second = JSON.parse(readFileSync(\`\${OUT}/\${label}.b.jsonl\`, "utf8").split("\\n")[0] as string) as { state?: { data?: { sessionId?: string } } };`, `const second = opened(\`\${OUT}/\${label}.b.jsonl\`);`);
swap(`step("the first window's session", JSON.stringify(first.state?.data ?? first.state).slice(0, 300));`, `step("the first window's session", \`\${first.state?.data?.sessionId} \${first.state?.data?.sessionFile}\`);`);
swap(`step("the second window's session", JSON.stringify(second.state?.data ?? second.state).slice(0, 300));`, `step("the second window's session", \`\${second.state?.data?.sessionId} \${second.state?.data?.sessionFile}\`);`);
writeFileSync(file, t);
console.log("changed");
