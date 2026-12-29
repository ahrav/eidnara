import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("probe.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
// The probe "dead": the tip's own state with the fold on, as setup leaves it, typed until the provider refuses; then
// what a person can do: a short message, /eidnara-wrapup, /eidnara-flush, and the harness's own compaction.
must(
    `writeFileSync(userFile, \`\${JSON.stringify(editsAlone, null, 2)}\\n\`);`,
    `writeFileSync(userFile, \`\${JSON.stringify(probe === "dead" ? { ...base, history_summarizer: { model: MODEL } } : editsAlone, null, 2)}\\n\`);`,
);
must(
    `if (harness === "opencode") setOc({ auto: true });`,
    `if (harness === "opencode") setOc(probe === "dead" ? { auto: false, prune: false } : { auto: true });`,
);
must(
    `} else if (probe === "unapplied") {`,
    `} else if (probe === "dead") {
    for (const n of [11, 12, 13, 14, 15, 16]) await typed(\`STEP \${n}\`);
    await typed("go on");
    for (const line of ["/eidnara-wrapup", "/eidnara-flush"]) {
        const from = records().length;
        let said: string;
        try {
            said = await s.command(line);
        } catch (error) {
            said = \`NO ANSWER: \${String(error).slice(0, 300)}\`;
        }
        await sleep(6000);
        note(\`the person types \${line}\`, { said: short(said, 1500), requests: rows(from), told: s.told.slice(-3) });
        await typed("go on");
    }
    {
        const from = records().length;
        let said: string;
        try {
            if (s.pi) said = JSON.stringify(await s.pi.rpc("compact")).slice(0, 900);
            else said = JSON.stringify(await (s.oc as OcSession).api("POST", \`/session/\${(s.oc as OcSession).id}/summarize\`, { providerID: "amazon-bedrock", modelID: MODEL_ID })).slice(0, 900);
        } catch (error) {
            said = \`NO ANSWER: \${String(error).slice(0, 400)}\`;
        }
        await sleep(4000);
        note("the person asks the harness for its own compaction", { said, requests: rows(from), told: s.told.slice(-3) });
        await typed("go on");
        await typed("STEP 17");
    }
} else if (probe === "unapplied") {`,
);
writeFileSync("probe.ts", t);
console.log("probe patched 4");
