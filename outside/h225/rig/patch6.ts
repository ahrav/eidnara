// the seat's sixth edit: (1) the scripted model can take as long over an extraction as a model does (the file
// <peer dir>/delay holds the milliseconds), and records whether its late answer still had a reader;
// (2) the probe `quick`: the first session is ended right behind the typed decision; (3) cell.ts takes a run suffix
// and a sixth place (the directory by its real path in the first harness, through the link in the second).
import { readFileSync, writeFileSync } from "node:fs";
const rep = (t: string, a: string, b: string): string => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 70)}`);
    return t.replace(a, b);
};
let p = readFileSync("peer.ts", "utf8");
p = rep(p, `        res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
        res.end(stream(reply));`, `        let wait = 0;
        if (caller === "memory_capture") {
            try {
                wait = Number(readFileSync(join(DIR, "delay"), "utf8").trim()) || 0;
            } catch {
                wait = 0;
            }
        }
        const label = cell();
        setTimeout(() => {
            if (wait > 0) appendFileSync(join(DIR, "logs", \`\${label}.jsonl\`), \`\${JSON.stringify({ at: new Date().toISOString(), caller: "late-answer", waitedMs: wait, readerGone: res.destroyed || req.destroyed })}\\n\`);
            if (res.destroyed) return;
            res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
            res.end(stream(reply));
        }, wait);`);
writeFileSync("peer.ts", p);

let d = readFileSync("deep.ts", "utf8");
const mark = "    } else if (probe === \"named\") {";
d = rep(d, mark, `    } else if (probe === "quick") {
        // The decision is typed and the session ended at once, while the summarizer model still reads the message.
        const place = \`\${root}/repo\`;
        const delayFile = \`\${S}/peer-\${lane.name}/delay\`;
        writeFileSync(delayFile, "8000");
        const h1 = await open(order[0], place, \`\${cell}-s1\`);
        await type(h1, \`\${cell}-s1\`, "s1 the decision", DECISION);
        const t0 = Date.now();
        await h1.quit();
        steps.push({ step: "s1 ended right behind the answer", at: now(), quitMs: Date.now() - t0, peer: peerRecords(lane, \`\${cell}-s1\`).filter((r) => r.caller !== "conversation" && r.caller !== "refused-host").map((r) => \`\${r.at.slice(11, 19)} \${r.caller} \${JSON.stringify((r as unknown as { readerGone?: boolean }).readerGone ?? "")}\`) });
        await sleep(9_000);
        writeFileSync(delayFile, "0");
        steps.push({ step: "9 s later", at: now(), peer: peerRecords(lane, \`\${cell}-s1\`).filter((r) => r.caller !== "conversation" && r.caller !== "refused-host").map((r) => \`\${r.at.slice(11, 19)} \${r.caller} \${JSON.stringify((r as unknown as { readerGone?: boolean }).readerGone ?? "")}\`), status: daemon("status").split("\\n").filter((l) => /Daemon status|Capture/.test(l)) });
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\\n")[0] });
        const h2 = await open(order[1], place, \`\${cell}-s2\`);
        await type(h2, \`\${cell}-s2\`, "s2 the question in the second harness", QUESTION);
        await say(h2, "s2 /eidnara-status", "/eidnara-status");
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        steps.push({ step: "daemon status during s2", at: now(), status: daemon("status").split("\\n").filter((l) => /Daemon status|Capture/.test(l)) });
        await capture(h2, \`\${cell}-s2\`, "s2 the correction", CORRECTION);
        await say(h2, "s2 list behind the correction", "/eidnara-memory-mark list");
        await h2.quit();
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\\n")[0] });
        const h3 = await open(order[0], place, \`\${cell}-s3\`);
        setCell(lane, \`\${cell}-s3\`);
        const late = await waitFor(() => extractor(\`\${cell}-s3\`).length > 0, 25_000);
        await sleep(2_000);
        steps.push({ step: "s3 the first harness opened again: what its opening read", at: now(), extractorAsked: late, extractor: extractor(\`\${cell}-s3\`), told: [...h3.told] });
        await type(h3, \`\${cell}-s3\`, "s3 the question in the first harness", QUESTION);
        await sleep(3_000);
        steps.push({ step: "s3 the extractor behind the question", at: now(), extractor: extractor(\`\${cell}-s3\`) });
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await say(h3, "s3 /eidnara-status", "/eidnara-status");
        await h3.quit();
        const h4 = await open(order[1], place, \`\${cell}-s4\`);
        await type(h4, \`\${cell}-s4\`, "s4 the question in the second harness once more", QUESTION);
        await say(h4, "s4 list", "/eidnara-memory-mark list");
        await h4.quit();
        await tools("tool mode at the end", place);
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\\n")[0] });
${mark}`);
writeFileSync("deep.ts", d);

let c = readFileSync("cell.ts", "utf8");
c = rep(c, "const cell = `p${placeArg}${direction}${style}${option === \"kill\" ? \"k\" : \"\"}`;", "const cell = `p${placeArg}${direction}${style}${option ?? \"\"}`;");
c = rep(c, "const first = { \"1\": `${root}/repo`, \"2\": `${root}/repo/pkg/app`, \"3\": `${root}/plain`, \"4\": `${root}/link`, \"5\": `${root}/repo` }[placeArg] as string;", "const first = { \"1\": `${root}/repo`, \"2\": `${root}/repo/pkg/app`, \"3\": `${root}/plain`, \"4\": `${root}/link`, \"5\": `${root}/repo`, \"6\": `${root}/plain` }[placeArg] as string;");
c = rep(c, "const second = placeArg === \"5\" ? `${root}/repo2` : first;", "const second = placeArg === \"5\" ? `${root}/repo2` : placeArg === \"6\" ? `${root}/link` : first;");
writeFileSync("cell.ts", c);
