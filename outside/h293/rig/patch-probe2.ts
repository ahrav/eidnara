import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("probe.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
// The restoring extension as one of the project's own (.pi/extensions), which Pi loads behind the user's packages.
must(
    `let s = await open(probe === "unapplied" ? \`-e \${S}/rig/restore-ext.ts\` : "");`,
    `if (probe === "unapplied") {
    mkdirSync(\`\${repo}/.pi/extensions\`, { recursive: true });
    cpSync(\`\${S}/rig/restore-ext.ts\`, \`\${repo}/.pi/extensions/restore.ts\`);
}
let s = await open(probe === "unapplied-e" ? \`-e \${S}/rig/restore-ext.ts\` : "");`,
);
// Behind an undo: the rows of the queue, by the call that asked for each.
must(
    `    await sleep(1500);
    note(harness === "pi" ? "a fork from the message STEP 9"`,
    `    await sleep(1500);
    try {
        const q = (sql: string): string => run("sqlite3", [\`file:\${dataRoot}/eidnara/context/store.db?mode=ro\`, sql], env, repo).out.trim();
        note("the queue behind the undo, by the call that asked", { rows: q("select session_id, target_id, command_id from pending_agent_drops order by id").split("\\n").map((l) => l.replace(/^[^|]*\\|/, "").replace(/\\|.*(tooluse_h293_\\d+)$/, " by $1")).join("; ").slice(0, 1500) });
    } catch (error) {
        note("the queue behind the undo was not read", { said: String(error).slice(0, 200) });
    }
    note(harness === "pi" ? "a fork from the message STEP 9"`,
);
writeFileSync("probe.ts", t);
console.log("probe patched 2");
