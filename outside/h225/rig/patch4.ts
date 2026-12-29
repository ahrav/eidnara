// the seat's fourth edit: (1) the scripted extractor paraphrases a correction typed as "No: from the main branch." in
// its `content` as a model would, and still quotes the sentence whole; (2) two more probes in deep.ts.
import { readFileSync, writeFileSync } from "node:fs";
let p = readFileSync("peer.ts", "utf8");
const a = "                        content: quote,";
if (!p.includes(a)) throw new Error("peer: content line not found");
p = p.replace(a, "                        content: /^no[:,]/i.test(quote) ? `The team deploys from the ${branch} branch, not from the release branch.` : quote,");
writeFileSync("peer.ts", p);
let d = readFileSync("deep.ts", "utf8");
const mark = "    } else if (probe === \"named\") {";
if (!d.includes(mark)) throw new Error("deep: mark not found");
d = d.replace(mark, `    } else if (probe === "kill2") {
        // A session that has the block is open while the daemon is killed: what its next requests hold and what it is told.
        const place = \`\${root}/repo\`;
        const h0 = await open(order[0], place, \`\${cell}-s0\`);
        await capture(h0, \`\${cell}-s0\`, "s0 state", DECISION);
        await h0.quit();
        for (const harness of [order[1], order[0]] as const) {
            const s = await open(harness, place, \`\${cell}-\${harness}\`);
            await type(s, \`\${cell}-\${harness}\`, \`\${harness}: the question, daemon up\`, QUESTION);
            const pids = daemonPids();
            const pid = pids[0]?.split(/\\s+/)[0];
            if (!pid) throw new Error("no daemon process found by its data root");
            steps.push({ step: \`\${harness}: kill -9 of the daemon with the session open\`, at: now(), pid, exit: run("kill", ["-9", pid], person, root).status, status: daemon("status").split("\\n")[0] });
            await type(s, \`\${cell}-\${harness}\`, \`\${harness}: the question, first request behind the kill\`, QUESTION);
            steps.push({ step: \`\${harness}: daemon status behind that request\`, at: now(), said: daemon("status").split("\\n").slice(0, 2).join(" / ") });
            await type(s, \`\${cell}-\${harness}\`, \`\${harness}: the question, second request behind the kill\`, QUESTION);
            await sleep(3_000);
            await type(s, \`\${cell}-\${harness}\`, \`\${harness}: the question, third request, 3 s later\`, QUESTION);
            await say(s, \`\${harness}: /eidnara-status\`, "/eidnara-status");
            await s.quit();
        }
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\\n")[0] });
    } else if (probe === "v2tools") {
        // A person who named herself, and the tool mode under each version and each name.
        const place = \`\${root}/repo\`;
        const alice = personEnv(lane, person.XDG_DATA_HOME as string, \`\${S}/h3\`);
        const a1 = await open("pi", place, \`\${cell}-a1\`, alice);
        await capture(a1, \`\${cell}-a1\`, "alice states in Pi", DECISION);
        await say(a1, "alice: list", "/eidnara-memory-mark list");
        for (const versions of [[1], [2], [1, 2]])
            for (const principal of ["alice", "me"]) {
                const bind = { request_id: "launch", versions, workspace: "ws-h225", principal, host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: place, existing_project: true };
                const find = await toolMode(alice, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
                steps.push({ step: \`tool mode, versions \${JSON.stringify(versions)}, principal \${principal}\`, at: now(), status: find.status, launch: find.log.split("\\n")[0]?.slice(0, 400), find: JSON.stringify((find.answers[0] as { structuredContent?: unknown })?.structuredContent ?? find.answers[0]).slice(0, 600) });
            }
        await a1.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop", alice).split("\\n")[0] });
${mark}`);
writeFileSync("deep.ts", d);
