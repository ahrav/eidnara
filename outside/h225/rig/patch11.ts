// the seat's eleventh edit: the tool mode launched with a workspace alone (the README's first launch), and the daemon
// killed while the summarizer still reads the typed decision, the session left open (probe `killmid`).
import { readFileSync, writeFileSync } from "node:fs";
let d = readFileSync("deep.ts", "utf8");
const mark = "    } else if (probe === \"named\") {";
if (!d.includes(mark)) throw new Error("deep: mark not found");
d = d.replace(mark, `    } else if (probe === "wsonly") {
        const place = \`\${root}/repo\`;
        const h1 = await open(order[0], place, \`\${cell}-s1\`);
        await capture(h1, \`\${cell}-s1\`, "s1 state", DECISION);
        for (const versions of [[1], [1, 2]]) {
            const bind = { request_id: "launch", versions, workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"] };
            const find = await toolMode(person, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
            steps.push({ step: \`tool mode, a workspace alone, versions \${JSON.stringify(versions)}\`, at: now(), status: find.status, launch: find.log.split("\\n")[0]?.slice(0, 300), find: JSON.stringify((find.answers[0] as { structuredContent?: unknown })?.structuredContent ?? find.answers[0]).slice(0, 400) });
        }
        await tools("tool mode with the directory", place);
        await h1.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\\n")[0] });
    } else if (probe === "killmid") {
        const place = \`\${root}/repo\`;
        const delayFile = \`\${S}/peer-\${lane.name}/delay\`;
        writeFileSync(delayFile, "0");
        const warm = await open(order[0], place, \`\${cell}-s0\`);
        await capture(warm, \`\${cell}-s0\`, "s0 an earlier session", "Hello.");
        await warm.quit();
        writeFileSync(delayFile, "6000");
        const h1 = await open(order[0], place, \`\${cell}-s1\`);
        await type(h1, \`\${cell}-s1\`, "s1 the decision", DECISION);
        await sleep(1_000);
        const pid = daemonPids()[0]?.split(/\\s+/)[0];
        if (!pid) throw new Error("no daemon process found by its data root");
        steps.push({ step: "kill -9 of the daemon, 1 s behind the answer, the model still reading", at: now(), pid, exit: run("kill", ["-9", pid], person, root).status });
        await sleep(8_000);
        writeFileSync(delayFile, "0");
        steps.push({ step: "8 s later, the first session still open", at: now(), peer: peerRecords(lane, \`\${cell}-s1\`).filter((r) => r.caller !== "conversation" && r.caller !== "refused-host").map((r) => \`\${r.at.slice(11, 19)} \${r.caller} \${JSON.stringify((r as unknown as { readerGone?: boolean }).readerGone ?? "")}\`), status: daemon("status").split("\\n").filter((l) => /Daemon status|Capture/.test(l)), told: [...h1.told] });
        const h2 = await open(order[1], place, \`\${cell}-s2\`);
        await type(h2, \`\${cell}-s2\`, "s2 the second harness, new session: the question", QUESTION);
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        steps.push({ step: "daemon status during s2", at: now(), status: daemon("status").split("\\n").filter((l) => /Daemon status|Capture/.test(l)) });
        await type(h1, \`\${cell}-s1b\`, "s1 the open first session: the question", QUESTION);
        await sleep(3_000);
        steps.push({ step: "s1 what the extractor was asked behind that", at: now(), extractor: extractor(\`\${cell}-s1b\`), told: [...h1.told] });
        await say(h1, "s1 list", "/eidnara-memory-mark list");
        await type(h2, \`\${cell}-s2\`, "s2 the second harness: the question again", QUESTION);
        await h2.quit();
        await h1.quit();
        const h3 = await open(order[1], place, \`\${cell}-s3\`);
        await type(h3, \`\${cell}-s3\`, "s3 the second harness, a new session at the end: the question", QUESTION);
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\\n")[0] });
${mark}`);
writeFileSync("deep.ts", d);
