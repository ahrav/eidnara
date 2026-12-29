// patch-real4.ts: the daemon's process is the one that its own lifecycle record names; three clean deletes are timed
// first and the kills are spread over one and a half times their longest.
import { readFileSync, writeFileSync } from "node:fs";
const path = "/data/tsw/tmp/h227.VVhLF8/lab3/real4.ts";
let text = readFileSync(path, "utf8");
const from = text.indexOf("/** The processes of this data root's daemon");
const to = text.indexOf("const gone = async");
text =
    text.slice(0, from) +
    `/** The daemon's process, as its own lifecycle record names it (\`eidnara/run/host-lifecycle.json\`). This script's launcher started it. */
function daemonPids(): number[] {
    try {
        const record = JSON.parse(readFileSync(join(dataDir, "eidnara/run/host-lifecycle.json"), "utf8"));
        return typeof record.pid === "number" && record.phase === "running" ? [record.pid] : [];
    } catch {
        return [];
    }
}
` +
    text.slice(to);
text = text.replace(
    `for (const victim of victims) {
    const first = await wire(victim.session, victim.delay);`,
    `// Three clean deletes, timed, of sessions typed for it.
let longest = 0;
for (const n of [1, 2, 3]) {
    const tag = \`rc\${n}\`;
    const session = await h.createSession(pa);
    for (const m of [1, 2]) {
        await h.sendPrompt(session, say(tag, m));
        note(tag, \`plain\${m}\`, say(tag, m), session, "pa", "gone");
    }
    await Bun.sleep(4_000);
    const clean = await wire(session, undefined);
    longest = Math.max(longest, clean.ms);
    log(tag, { answer: clean.answer, ms: clean.ms, pids: clean.pids });
}
const span = Math.max(8, Math.ceil(longest * 1.5));
for (const [index, victim] of victims.entries()) {
    victim.delay = Math.round((index * span) / (victims.length - 1));
    const first = await wire(victim.session, victim.delay);`,
);
text = text.replace(
    `    log(victim.tag, { delay: victim.delay, killedAt: first.killedAt, first: first.answer, restart: again.status, second: second.answer });`,
    `    log(victim.tag, { delay: victim.delay, killedAt: first.killedAt, pids: first.pids, first: first.answer, restart: \`\${again.status} \${again.stdout.slice(0, 90)}\`, second: second.answer });`,
);
writeFileSync(path, text);
