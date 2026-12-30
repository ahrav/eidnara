/**
 * The scripted days ahead of the copies: three projects, both harnesses, one data root, with the earlier release installed.
 *   bun ~/research/outside/fill.ts
 * Leaves `snap/c1-night` (the whole home with everything closed) and `snap/c2-open` (the whole home while a Pi session
 * is open and the daemon runs), and `snap/ids.json` with the sessions.
 */
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const sh = (command: string) => {
    const ran = spawnSync("bash", ["-c", command], { encoding: "utf8", maxBuffer: 64 << 20 });
    return `${ran.stdout}${ran.stderr}`.trim();
};
const ids: Record<string, { harness: string; project: string; id: string; file: string }> = {};

for (const project of ["alpha", "beta", "gamma"]) {
    mkdirSync(L.P.proj(project), { recursive: true });
    writeFileSync(join(L.P.proj(project), "README.md"), `# ${project}\n`);
    sh(`cd ${L.P.proj(project)} && git init -q && git -c user.name=person -c user.email=person@example.com add -A && git -c user.name=person -c user.email=person@example.com commit -q -m first`);
}
const w = await L.world();
L.scriptCaptures(w);
let failed = false;
try {
    L.writeSettings(w);
    const talk = async (name: string, harness: "pi" | "opencode", project: string, lines: string[]): Promise<L.Terminal> => {
        const terminal = harness === "pi" ? await L.openPi(w, project) : await L.openOc(w, project);
        ids[name] = { harness, project, id: terminal.sessionId, file: terminal.session };
        await L.awake(terminal, `Good morning, qzhello${name}.`);
        for (const line of lines) await terminal.prompt(line);
        const read = await L.settled(terminal);
        say(`${name} (${harness}, ${project}) ${terminal.sessionId}: ${lines.length} lines, read for memory: ${read}; told: ${JSON.stringify(terminal.told).slice(0, 400)}`);
        return terminal;
    };
    say("day 1");
    await (await talk("a1", "pi", "alpha", [L.RULE.erase, L.RULE.keep])).quit();
    await (await talk("a2", "opencode", "alpha", [L.RULE.oldport, L.RULE.stale])).quit();
    await (await talk("b1", "pi", "beta", [L.RULE.betapi])).quit();
    await (await talk("g1", "pi", "gamma", [L.RULE.move])).quit();
    say("day 2");
    await (await talk("a3", "pi", "alpha", [L.RULE.pigone, "The parser session talks of qzpiwords and nothing else."])).quit();
    await (await talk("a4", "opencode", "alpha", [L.RULE.ocgone, "The lexer session talks of qzocwords and nothing else."])).quit();
    await (await talk("b2", "opencode", "beta", [L.RULE.betaoc])).quit();
    say(`night 2: ${await L.stopDaemon()}`);
    say(`status: ${L.cli(undefined, "daemon", "status")}`);
    mkdirSync(join(L.S, "snap"), { recursive: true });
    say(`copy c1-night: ${sh(`cp -a ${L.H} ${join(L.S, "snap", "c1-night")} && du -sh ${join(L.S, "snap", "c1-night")}`)}`);
    say("day 3");
    const a5 = await talk("a5", "pi", "alpha", [L.RULE.day3]);
    say(`copy c2-open, with a5 open and the daemon running: ${sh(`cp -a ${L.H} ${join(L.S, "snap", "c2-open")} 2>&1; du -sh ${join(L.S, "snap", "c2-open")}`)}`);
    say(`status while open: ${L.cli(undefined, "daemon", "status")}`);
    await a5.quit();
    say(`evening 3: ${await L.stopDaemon()}`);
    say(`status: ${L.cli(undefined, "daemon", "status")}`);
    writeFileSync(join(L.S, "snap", "ids.json"), JSON.stringify(ids, null, 2));
    for (const name of Object.keys(L.RULE)) {
        const rows = L.rowsWith(L.P.data, L.MARK(name));
        if (Object.keys(rows).length) say(`${L.MARK(name)}: ${JSON.stringify(rows)}`);
    }
} catch (error) {
    failed = true;
    console.log(`NOT READ: ${error}`);
} finally {
    if (failed) console.log(`stop: ${await L.stopDaemon()}`);
    await w.close();
}
process.exit(failed ? 1 : 0);
