// Seat h288's second change to its own cell.ts: the variant `late`, in which the summarizer model is slow once.
// The first harness's capture request gets no answer while that session is open (the scripted model's `delay`), so the
// typed decision waits in the queue; the second harness states the right value; the host's task starts behind that;
// the first harness is opened again, which reads what waits; and the host's task is resumed once more behind it.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/data/tsw/tmp/h288.RugW/rig/cell.ts";
let t = readFileSync(f, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 80)}`);
    t = t.replace(from, to);
};
swap(`import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";`, `import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";`);
swap(`import { eidnara, hostBin, type Lane, now,`, `import { eidnara, hostBin, type Lane, now, peerDir,`);
swap(`const CORRECTION = corr === "stale" ? `, `const CORRECTION = corr === "stale" || corr === "late" ? `);
swap(`    const h1 = await open(order[0], label);\n`, `    if (corr === "late") writeFileSync(\`\${peerDir(lane)}/delay\`, "100000");\n    const h1 = await open(order[0], label);\n`);
swap(`    const read1 = await waitFor(() => extractor(label).length > 0, 90_000);\n    await sleep(2_000);`, `    const read1 = await waitFor(() => extractor(label).length > 0, corr === "late" ? 6_000 : 90_000);\n    await sleep(2_000);`);
swap(`    await h1.quit();\n    const decisionId`, `    await h1.quit();\n    if (corr === "late") rmSync(\`\${peerDir(lane)}/delay\`, { force: true });\n    const decisionId`);
swap(`    // ---- restart 2 ----\n    await restart(2, h2);`, `    if (corr === "late") {\n        const again = await hostTask(true);\n        step("S4b host task starts behind the correction", "host_task task.state <folder> deploy <eidnara-host> gateway ; kill -9 at HALF WAY", "contract: Find and Read give what the project's memory holds now", { line: resultLine(again.out), has: has(resultLine(again.out)), status: again.status, state: existsSync(\`\${root}/task.state\`) ? readFileSync(\`\${root}/task.state\`, "utf8") : "(no state file)", err: short(again.err, 500), out: short(again.out, 900) });\n    }\n    // ---- restart 2 ----\n    await restart(2, h2);`);
swap(`    const list3 = await h3.command("/eidnara-memory-mark list").catch((e) => \`FAILED: \${e}\`);`, `    const lateRead = corr === "late" ? await waitFor(() => peerRecords(lane, label).some((r) => r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes("release branch")), 240_000, 500) : false;\n    if (corr === "late") await sleep(3_000);\n    const list3 = await h3.command("/eidnara-memory-mark list").catch((e) => \`FAILED: \${e}\`);`);
swap(`requests: sent(label), list: short(list3, 900), listHas: has(list3), told: [...h3.told] });\n    await h3.quit();`, `requests: sent(label), list: short(list3, 900), listHas: has(list3), told: [...h3.told], waitingDecisionRead: lateRead, extractor: extractor(label).map((x) => short(x, 500)) });\n    await h3.quit();\n    if (corr === "late") {\n        const once = await hostTask(false);\n        step("S7 host task resumes behind the first harness's session", "host_task task.state <folder> deploy <eidnara-host> gateway", "contract: a Read of the saved pair answers content where nothing changed, or changed and the newer statement", { line: resultLine(once.out), has: has(resultLine(once.out).split("; the task had read:")[0] ?? ""), status: once.status, err: short(once.err, 600), out: short(once.out, 1200) });\n        const h4 = await open(order[1], \`\${cell}-s4\`);\n        const q4 = await h4.prompt(QUESTION).catch((e) => \`FAILED: \${e}\`);\n        const list4 = await h4.command("/eidnara-memory-mark list").catch((e) => \`FAILED: \${e}\`);\n        step("S8 second harness again", \`\${order[1]}: \${QUESTION} ; /eidnara-memory-mark list\`, "README: the correction that this harness stored is what its next session is given", { harness: order[1], answer: short(q4, 600), answerHas: has(q4), requests: sent(\`\${cell}-s4\`), list: short(list4, 900), listHas: has(list4) });\n        await h4.quit();\n    }`);
writeFileSync(f, t);
console.log("patched");
