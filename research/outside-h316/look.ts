/**
 * What the person sees behind a return: a session in each harness on the home as it stands, and what the files hold.
 *   bun ~/research/outside/look.ts CASE
 * Writes ~/research/outside/cases/CASE.json and prints one line per surface.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import * as L from "./lib.ts";

const name = process.argv[2] ?? "case";
const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const sh = (command: string) => {
    const ran = spawnSync("bash", ["-c", command], { encoding: "utf8", maxBuffer: 64 << 20 });
    return `${ran.stdout}${ran.stderr}`.trim();
};
const ids = JSON.parse(readFileSync(join(L.S, "snap", "ids.json"), "utf8")) as Record<string, { id: string; file: string }>;
const RULES = Object.entries(L.RULE);
const held = (text: string): string[] => RULES.filter(([, rule]) => text.includes(rule)).map(([rule]) => rule);
const out: Record<string, unknown> = { case: name, home: L.H };
const step = async (what: string, run: () => Promise<unknown>): Promise<void> => {
    try {
        out[what] = await run();
    } catch (error) {
        out[what] = { REFUSED: String(error).slice(0, 1_500) };
    }
    say(`${what}: ${JSON.stringify(out[what]).slice(0, 1_200)}`);
};
const w = await L.world();
L.scriptCaptures(w);

/** Opens a session, greets until the request has the memory block or four requests went out, and says what it held. */
const greet = async (harness: "pi" | "opencode", project: string) => {
    const terminal = harness === "pi" ? await L.openPi(w, project) : await L.openOc(w, project);
    let sent = "";
    let tries = 0;
    for (; tries < 4 && !sent.includes("<project-memory"); tries += 1) {
        if (tries > 0) await Bun.sleep(2_500);
        await terminal.prompt(`Good morning, qzlook${tries}.`);
        sent = L.lastConversation(w);
    }
    return { terminal, seen: { requests: tries, block: sent.includes("<project-memory"), rules: held(sent), told: [...terminal.told] } };
};
try {
    out.install = sh(`sha256sum ${L.P.pkg("host-linux-x64-gnu")}/payload-manifest.json 2>&1 | cut -c1-16; cat ${L.P.data}/eidnara/lifecycle/current-profile.json 2>&1 | cut -c1-120`);
    out.statusBefore = L.cli(undefined, "daemon", "status").slice(0, 600);
    say(`install and status: ${JSON.stringify([out.install, out.statusBefore])}`);
    await step("pi alpha", async () => {
        const { terminal, seen } = await greet("pi", "alpha");
        await terminal.quit();
        return seen;
    });
    out.statusOpen = L.cli(undefined, "daemon", "status").slice(0, 900);
    await step("pi /eidnara-forget", async () => {
        const pi = L.piScreen(w, "alpha");
        await pi.until(L.MODEL);
        await pi.say("/eidnara-forget");
        const drawn = await L.waitFor("an answer of /eidnara-forget", () => (/Type yes to delete:|whose file is gone|Which one is to be deleted|bedrock peer answer/.test(pi.text()) ? pi.text() : undefined), 30_000, () => pi.text().slice(-1_500));
        await Bun.sleep(1_500);
        const text = pi.text().replace(/─+/g, "─").replace(/\s+/g, " ").trim();
        const asks = text.includes("Type yes to delete:");
        if (asks) {
            await pi.say("no");
            await Bun.sleep(1_500);
        }
        const lists = text.includes("Which one is to be deleted");
        if (lists) {
            pi.press("\x1b");
            await Bun.sleep(1_000);
        }
        await pi.quit();
        if (lists || text.includes("bedrock peer answer")) return { lists, sentToTheModel: text.includes("bedrock peer answer"), namesA3: text.includes(ids.a3?.id ?? "-"), text: text.slice(-900) };
        return { asks, namesA3: text.includes(ids.a3?.id ?? "-"), text: (asks ? text : drawn.replace(/\s+/g, " ")).slice(-500) };
    });
    for (const project of ["beta", "gamma", "gamma2"])
        await step(`pi ${project}`, async () => {
            if (!existsSync(L.P.proj(project))) return "no such folder";
            const { terminal, seen } = await greet("pi", project);
            await terminal.quit();
            return seen;
        });
    out.stopPi = (await L.stopDaemon()).slice(0, 200);
    await step("opencode alpha", async () => {
        const { terminal, seen } = await greet("opencode", "alpha");
        const pages: string[] = [];
        for (const page of ["", "2", "3", "4"]) pages.push((await terminal.command?.("eidnara-memory-mark", `list ${page}`.trim())) ?? "");
        const status = (await terminal.command?.("eidnara-status", "")) ?? "";
        await terminal.prompt(L.RULE.after);
        await Bun.sleep(6_000);
        const after = L.memories(L.RULE.after).length;
        await terminal.quit();
        const listed = pages.join("\n");
        return { ...seen, listed: held(listed), listHead: pages[0]?.slice(0, 700), status: status.slice(0, 1_200), capturedTheNewRule: after };
    });
    await step("opencode beta", async () => {
        const { terminal, seen } = await greet("opencode", "beta");
        await terminal.quit();
        return seen;
    });
    out.stopOc = (await L.stopDaemon()).slice(0, 200);
    for (const harness of ["pi", "opencode"])
        out[`doctor ${harness}`] = sh(
            `cd ${L.P.proj("alpha")} && HOME=${L.H} XDG_DATA_HOME=${L.P.data} XDG_CONFIG_HOME=${L.P.config} XDG_CACHE_HOME=${L.P.cache} PI_CODING_AGENT_DIR=${L.P.agent} OPENCODE_CONFIG_DIR=${L.P.config} timeout 120 node ${L.P.pkg("cli")}/dist/index.js doctor --harness ${harness} 2>&1 | grep -E 'FAIL|WARN|Summary|older|copy|restor|backup' | cut -c1-300`,
        );
    say(`doctor: ${JSON.stringify([out["doctor pi"], out["doctor opencode"]])}`);
} catch (error) {
    out.NOT_READ = String(error).slice(0, 2_000);
    say(`NOT READ: ${error}`);
    out.stopFailed = (await L.stopDaemon()).slice(0, 200);
} finally {
    await w.close();
}
const files: Record<string, unknown> = {};
for (const [rule, text] of RULES) {
    const mark = rule === "move" ? "profile qzmove." : L.MARK(rule);
    const stored = L.memories(text);
    files[rule] = { memories: stored.length, rows: L.rowsWith(L.P.data, mark), files: L.filesWith(L.H, mark).length };
}
for (const session of ["a3", "a4"])
    files[session] = { rows: L.rowsWith(L.P.data, ids[session]?.id ?? "-"), piFile: session === "a3" ? existsSync(ids.a3?.file ?? "") : undefined };
out.files = files;
out.logTail = sh(`tail -c 1500 ${L.P.data}/.eidnara-coordination/eidnara.log 2>/dev/null | tr '\\n' ' '`);
mkdirSync(join(homedir(), "research/outside/cases"), { recursive: true });
writeFileSync(join(homedir(), "research/outside/cases", `${name}.json`), JSON.stringify(out, null, 2));
say(`files: ${JSON.stringify(Object.fromEntries(Object.entries(files).map(([key, value]) => [key, (value as { memories?: number }).memories ?? Object.keys((value as { rows: object }).rows).length])))}`);
process.exit(0);
