/**
 * The ordinary acts between a copy and its return, on the live home.
 *   bun ~/research/outside/acts.ts
 * Leaves `snap/after` (the whole home with everything closed) and `snap/acts.json`.
 */
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const sh = (command: string) => {
    const ran = spawnSync("bash", ["-c", command], { encoding: "utf8", maxBuffer: 64 << 20 });
    return `${ran.stdout}${ran.stderr}`.trim();
};
const ids = JSON.parse(readFileSync(join(L.S, "snap", "ids.json"), "utf8")) as Record<string, { id: string; file: string }>;
const NEW = join(L.S, "inst29");
const record: Record<string, unknown> = {};
const w = await L.world();
L.scriptCaptures(w);
let failed = false;
try {
    say("act 1: the product is updated by the README's steps (every harness closed, daemon stop, node_modules and package-lock.json removed, npm install, daemon stop)");
    say(await L.stopDaemon());
    say(sh(`rm -rf ${L.P.inst}/node_modules ${L.P.inst}/package-lock.json && cp -a ${NEW}/node_modules ${NEW}/package.json ${NEW}/package-lock.json ${L.P.inst}/ && sha256sum ${L.P.pkg("host-linux-x64-gnu")}/payload-manifest.json`));
    say(await L.stopDaemon());

    say("act 8: one more turn in the Pi session a3 under the new release, which notes where its file is");
    const a3 = await L.openPi(w, "alpha", ids.a3?.file);
    await a3.prompt("One more word on qzpiwords.");
    await L.settled(a3);
    await a3.quit();
    say(`  rows that name a3: ${JSON.stringify(L.rowsWith(L.P.data, ids.a3?.id ?? "-"))}`);
    const pi = L.piScreen(w, "alpha");
    await pi.until(L.MODEL);
    await pi.say("/resume");
    await pi.until("Resume Session");
    await Bun.sleep(3_000);
    pi.press('"qzpiwords"');
    await Bun.sleep(3_000);
    pi.press("\x04");
    await pi.until("Delete session?");
    pi.press("\r");
    await L.waitFor("the end of Pi's file", () => !existsSync(ids.a3?.file ?? "") || undefined, 60_000, () => pi.text().slice(-2_000));
    await Bun.sleep(3_000);
    pi.press("\x1b");
    await Bun.sleep(3_000);
    const turns = () => w.peer.callers().filter((caller: string) => caller === "conversation").length;
    const before = turns();
    await pi.say("Good evening, qzeveningpi.");
    await L.waitFor("an answer", () => turns() > before || undefined, 60_000, () => pi.text().slice(-2_000));
    await Bun.sleep(3_000);
    await pi.say("/eidnara-forget");
    await pi.until("Type yes to delete:");
    const asked = pi.text().replace(/─+/g, "─").replace(/\s+/g, " ").trim().slice(-900);
    await pi.say("yes");
    await pi.until("Deleted: ");
    await Bun.sleep(3_000);
    say(`act 9: a3 deleted in Pi's list, and /eidnara-forget with yes. It had asked: ${asked}`);
    say(`  rows that name a3: ${JSON.stringify(L.rowsWith(L.P.data, ids.a3?.id ?? "-"))}; Pi's file is there: ${existsSync(ids.a3?.file ?? "")}`);

    await pi.quit();
    const a7 = await L.openPi(w, "alpha");
    await L.awake(a7, "Good morning, qzhelloaseven.");
    await a7.prompt(L.RULE.postpi);
    say(`act 10: a new rule typed in Pi, read: ${await L.settled(a7)}: ${JSON.stringify(L.memories(L.MARK("postpi")))}; told: ${JSON.stringify(a7.told)}`);
    await a7.quit();

    say(`act 12: the project gamma is moved: ${sh(`mv ${L.P.proj("gamma")} ${L.P.proj("gamma2")} && ls ${join(L.H, "proj")}`)}`);
    const g2 = await L.openPi(w, "gamma2");
    await L.awake(g2, "Good morning, qzhellogtwo.");
    await g2.prompt(L.RULE.moved2);
    say(`act 13: a rule typed in the moved project; read: ${await L.settled(g2)}; the request held the old rule: ${L.lastConversation(w).includes(L.MARK("move"))}`);
    await g2.quit();

    say(`Pi's acts end, and OpenCode's begin under a daemon of its own: ${await L.stopDaemon()}`);
    const a6 = await L.openOc(w, "alpha");
    await L.awake(a6, "Good morning, qzhelloasix.");
    say(`a6 (opencode, alpha) ${a6.sessionId}; told: ${JSON.stringify(a6.told)}`);
    const list = await a6.command?.("eidnara-memory-mark", "list");
    say(`act 2: /eidnara-memory-mark list answers:\n${list}`);
    const erase = L.memories(L.MARK("erase")).find(({ live }) => live);
    const stale = L.memories(L.MARK("stale")).find(({ live }) => live);
    record.erase = erase;
    record.stale = stale;
    const eraseArgs = ["workspace", "erase-record", "--workspace", "any", "--directory", L.P.proj("alpha"), "--key", erase?.id ?? "", "--operator", "me"];
    for (let run = 1; run <= 4; run += 1) {
        const said = L.host(...eraseArgs);
        say(`act 3: erase-record of ${erase?.id}, run ${run}: ${said}`);
        if (said.startsWith("exit 0")) break;
        if (said.includes("search_projection")) say(`search rebuild: ${L.host("search", "rebuild")}`);
        await Bun.sleep(3_000);
    }
    say(`act 4: mark_stale of ${stale?.id}: ${await a6.command?.("eidnara-memory-mark", `mark_stale ${stale?.id} --yes`)}`);
    await a6.prompt(L.RULE.newport);
    await a6.prompt(L.RULE.postoc);
    say(`act 5 and 6: the correction and a new rule typed; read for memory: ${await L.settled(a6)}`);
    say(`  old port: ${JSON.stringify(L.memories(L.MARK("oldport")))}; new port: ${JSON.stringify(L.memories(L.MARK("newport")))}`);
    say(`act 7: OpenCode deletes the session a4 ${ids.a4?.id}: ${await a6.deleteSession?.(ids.a4?.id ?? "")}`);
    await a6.prompt("Good evening, qzeveningasix.");
    await Bun.sleep(3_000);
    say(`  rows that name a4: ${JSON.stringify(L.rowsWith(L.P.data, ids.a4?.id ?? "-"))}`);
    await a6.quit();

    const betaArgs = ["workspace", "delete-memory", "--workspace", "any", "--directory", L.P.proj("beta"), "--operator", "me"];
    for (let run = 1; run <= 4; run += 1) {
        const said = L.host(...betaArgs);
        say(`act 11: delete-memory of beta, run ${run}: ${said}`);
        if (said.startsWith("exit 0")) break;
        if (said.includes("search_projection")) say(`search rebuild: ${L.host("search", "rebuild")}`);
        await Bun.sleep(3_000);
    }

    const file = join(L.P.config, "eidnara", "eidnara.jsonc");
    const settings = JSON.parse(readFileSync(file, "utf8"));
    settings.memory.auto_capture = false;
    writeFileSync(file, JSON.stringify(settings, null, 2));
    say("act 14: memory.auto_capture set to false in the user file");
    say(`night: ${await L.stopDaemon()}`);
    say(`status: ${L.cli(undefined, "daemon", "status")}`);
    say(`copy after: ${sh(`cp -a ${L.H} ${join(L.S, "snap", "after")} && du -sh ${join(L.S, "snap", "after")}`)}`);
    writeFileSync(join(L.S, "snap", "acts.json"), JSON.stringify(record, null, 2));
    for (const name of Object.keys(L.RULE)) say(`${L.MARK(name)}: ${JSON.stringify(L.memories(L.MARK(name)))} ${JSON.stringify(L.rowsWith(L.P.data, L.MARK(name)))}`);
    say(`peer: ${L.callers(w)}`);
} catch (error) {
    failed = true;
    console.log(`NOT READ: ${error}`);
} finally {
    if (failed) console.log(`stop: ${await L.stopDaemon()}`);
    await w.close();
}
process.exit(failed ? 1 : 0);
