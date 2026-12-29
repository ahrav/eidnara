// Edit of the peer and the cell: the last typed message of a long request in the log; a project's own file by variant;
// and in the long session a message that shares words with the folded history (the search hint of memory.auto_search).
import { readFileSync, writeFileSync } from "node:fs";
const must = (t: string, a: string, b: string): string => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 70)}`);
    return t.replace(a, b);
};
const peer = "/data/tsw/tmp/h229.nEBdg8/rig/peer.ts";
let p = readFileSync(peer, "utf8");
p = must(p, `        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),\n        lastToolResult:`, `        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),\n        lastUser: textOf([...(body.messages ?? [])].reverse().find((m) => m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string"))?.content).slice(0, 4000),\n        lastToolResult:`);
writeFileSync(peer, p);
const cell = "/data/tsw/tmp/h229.nEBdg8/rig/cell.ts";
let c = readFileSync(cell, "utf8");
c = must(c, `    if (v === "alloff") (c as Record<string, unknown>).enabled = false;`, `    if (v === "alloff") (c as Record<string, unknown>).enabled = false;\n    if (v === "asoff") (c.memory as Record<string, unknown>).auto_search = { enabled: false };`);
c = must(
    c,
    `mkdirSync(\`\${S}/out\`, { recursive: true });`,
    `mkdirSync(\`\${S}/out\`, { recursive: true });
// A project's own file, for the variants that the README gives a project: capture off, memory off.
const projectFile = \`\${repo}/.eidnara/eidnara.jsonc\`;
const projectConfig = variant === "projcap" ? { memory: { auto_capture: false } } : variant === "projmem" ? { memory: { enabled: false } } : undefined;
if (projectConfig) {
    mkdirSync(\`\${repo}/.eidnara\`, { recursive: true });
    writeFileSync(projectFile, \`\${JSON.stringify(projectConfig, null, 2)}\\n\`);
} else rmSync(projectFile, { force: true });`,
);
c = must(c, `const out: Record<string, unknown> = { cell, harness, variant, phases, suffix, lane: laneName, dataRoot, configHome, repo, userFile: config,`, `const out: Record<string, unknown> = { cell, harness, variant, phases, suffix, lane: laneName, dataRoot, configHome, repo, userFile: config, projectFile: projectConfig ?? null,`);
c = must(
    c,
    `                toolAnswer: tools ? short(tools.split("\\n").filter(Boolean).slice(-40).join("\\n"), 1800) : null,`,
    `                lastTyped: short(r.cut ? String((r.cut as { lastUser?: string }).lastUser ?? "") : [...(r.body?.messages ?? [])].reverse().filter((m) => m.role === "user").map((m) => (m.content ?? []).map((b) => (typeof b.text === "string" ? b.text : "")).join("\\n")).find((x) => x.length > 0) ?? "", 1500),
                toolAnswer: tools ? short(tools.split("\\n").filter(Boolean).slice(-40).join("\\n"), 1800) : null,`,
);
c = must(
    c,
    `        await typed(s, label, "S3 after the long part: a search for the first topic",`,
    `        await typed(s, label, "S3 a message that shares words with the folded history (is a search hint put beside it)", "Remind me of the ledger word for this session and of the topic1 module.");
        await typed(s, label, "S3 after the long part: a search for the first topic",`,
);
writeFileSync(cell, c);
console.log("edited");
