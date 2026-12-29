// Seat h277: how long the losing typed correction waits. Two windows correct one rule in the same moment; where one
// capture names a version that the other has just replaced, its message is read again later. This probe finds such a
// run, then leaves both windows idle and reads the list every few seconds; then it lets other windows speak.
// Run: bun probe-late.ts <series> <idleSeconds>
import { eidnaraCli, env, iso, lane, ms, OcSession, OUT, PiSession, readFileSync, repo, S, setCell, sleep, valuesOf, writeFileSync, existsSync } from "./hands";

const series = process.argv[2] ?? "l";
const idle = Number(process.argv[3] ?? 120);
const mode = process.argv[4] ?? "idle";
const DELAY = Number(process.env.H277_DELAY_MS ?? 0);
writeFileSync(`${S}/peer-${lane.name}/delay`, String(DELAY));

const label = `probe-late-${series}`;
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const peerFile = `${S}/peer-${lane.name}/logs/${label}.jsonl`;
const rows = (): Array<{ at: string; caller: string; agent?: string; reply?: { text?: string }; body?: unknown }> => (existsSync(peerFile) ? readFileSync(peerFile, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)) : []);
const pi = await PiSession.open(repo, env, `${OUT}/${label}.pi.jsonl`);
const SECOND_PI = process.env.H277_SECOND === "pi";
const oc: { prompt(t: string): Promise<string>; told: string[]; quit(): Promise<void>; command(name: string, args: string): Promise<string> } = SECOND_PI ? ((await PiSession.open(repo, env, `${OUT}/${label}.pi2.jsonl`)) as never) : await OcSession.open(repo, env, `${OUT}/${label}.oc.jsonl`);
const obs = await PiSession.open(repo, env, `${OUT}/${label}.obs.jsonl`);
const list = async (topic: string): Promise<string[]> => {
    const text = strip((await obs.commandFast(`/eidnara-memory-mark list ${topic}`)).join("\n"));
    return [...text.matchAll(/- (mem_[0-9a-f]{32})\n\s+([^\n]*)/g)].map((m) => `${m[1]} ${m[2]}`);
};
const out: Record<string, unknown> = { label, began: new Date().toISOString(), tries: [] as unknown[] };
const save = (): void => writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
// a first message in the OpenCode window, so that its title request is behind it
await oc.prompt("SAY ready");
await pi.prompt("SAY ready");
await sleep(2500);
let found: string | undefined;
const deltas = DELAY > 0 ? [700, -700, 1500, -1500, 300, -300, 2200, -2200] : [-15, -20, -10, -25, -5, -30, -12, -18, -8, -22, -35, -40, 0, -45, -50, -3];
for (let n = 0; n < deltas.length && !found; n++) {
    const topic = `${series}late${String(n + 1).padStart(2, "0")}`;
    const from = rows().length;
    await obs.prompt(`For ${topic} we use amber.`);
    await sleep(2500 + DELAY);
    const before = await list(topic);
    const d = deltas[n] as number;
    const t0 = ms();
    await Promise.all([
        (async () => { await sleep(Math.max(0, -d)); await pi.prompt(`For ${topic} we use birch.`); })(),
        (async () => { await sleep(Math.max(0, d)); await oc.prompt(`For ${topic} we use cedar.`); })(),
    ]);
    await sleep(2500 + DELAY + Math.abs(d));
    const after = await list(topic);
    const captures = rows().slice(from).filter((r) => r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes(`${topic} we use`) && /replaces/.test(String(r.reply?.text))).map((r) => `${r.at.slice(11, 23)} ${SECOND_PI ? (JSON.stringify(r.body ?? "").includes("we use cedar") ? "oc" : "pi") : /opencode/.test(String(r.agent)) ? "oc" : "pi"} ${String(r.reply?.text).slice(0, 220)}`);
    const values = valuesOf(after.join("\n"), topic);
    const conflict = captures.length === 2 && values.length === 1;
    (out.tries as unknown[]).push({ topic, delta: d, at: iso(t0), before, afterTwoAndAHalfSeconds: after, captures, conflict });
    save();
    console.log(`${iso()} ${topic} d=${d}: ${JSON.stringify(values)} captures=${captures.length}`);
    // one capture answered `replaces` for a version that was gone by its commit: the list holds one value, and it is
    // the one whose capture came first
    if (conflict) {
        const firstWho = (captures[0] as string).split(" ")[1];
        const holds = values[0];
        if ((firstWho === "pi" && holds === "birch") || (firstWho === "oc" && holds === "cedar")) found = topic;
    }
}
out.found = found ?? null;
save();
if (found) {
    const watch: string[] = [];
    out.idleWatch = watch;
    const began = ms();
    while (ms() - began < idle * 1000) {
        await sleep(5000);
        const now = await list(found);
        watch.push(`${Math.round((ms() - began) / 1000)} s idle: ${JSON.stringify(valuesOf(now.join("\n"), found))} ${now.join(" | ")}`);
        save();
        if (valuesOf(now.join("\n"), found).length !== 1 || watch.length > 1 && watch.at(-1)?.split(": ")[1] !== watch.at(-2)?.split(": ")[1]) break;
    }
    const steps: string[] = [];
    out.afterIdle = steps;
    const look = async (what: string): Promise<void> => {
        await sleep(2500 + DELAY);
        const now = await list(found as string);
        steps.push(`${iso()} ${what}: ${JSON.stringify(valuesOf(now.join("\n"), found as string))} ${now.join(" | ")}`);
        save();
        console.log(steps.at(-1));
    };
    await look("nothing typed");
    if (mode === "status") {
        const surfaces: Record<string, string> = {};
        out.whileHeldBack = surfaces;
        surfaces["Pi window /eidnara-status"] = strip((await pi.commandFast("/eidnara-status")).join("\n"));
        surfaces["Pi window /eidnara-memory-mark list <topic>"] = strip((await pi.commandFast(`/eidnara-memory-mark list ${found}`)).join("\n"));
        surfaces["OpenCode window /eidnara-status"] = strip(await oc.command("eidnara-status", ""));
        surfaces["OpenCode window /eidnara-memory-mark list <topic>"] = strip(await oc.command("eidnara-memory-mark", `list ${found}`));
        surfaces["OpenCode window /eidnara-memory-mark show <newest id>"] = strip(await oc.command("eidnara-memory-mark", `show ${(await list(found))[0]?.split(" ")[0]}`));
        surfaces["eidnara doctor --harness opencode"] = await eidnaraCli(["doctor", "--harness", "opencode"]);
        surfaces["eidnara daemon status"] = await eidnaraCli(["daemon", "status"]);
        surfaces["OpenCode toasts so far"] = JSON.stringify(oc.told.map(strip));
        save();
        await look("after the looks at status, list, doctor (the OpenCode window ran three commands, typed nothing)");
    }
    if (mode === "drop") {
        const said: Record<string, string> = {};
        out.dropWaiting = said;
        said["OpenCode window /eidnara-memory-mark drop-waiting"] = strip(await oc.command("eidnara-memory-mark", "drop-waiting"));
        if (/--yes/.test(said["OpenCode window /eidnara-memory-mark drop-waiting"] as string)) said["OpenCode window /eidnara-memory-mark drop-waiting --yes"] = strip(await oc.command("eidnara-memory-mark", "drop-waiting --yes"));
        said["OpenCode window /eidnara-status, its Memory line"] = (strip(await oc.command("eidnara-status", "")).split("\n").find((l) => l.startsWith("**Memory:**")) ?? "");
        said["eidnara daemon status, its capture queue"] = (/Capture queue:[^;]*;[^;]*;/.exec(await eidnaraCli(["daemon", "status"])) ?? [""])[0];
        save();
        await look("after drop-waiting in the OpenCode window");
    }
    if (mode === "newer") {
        await pi.prompt(`For ${found} we use dusk.`);
        await look("the Pi window typed a newer correction, dusk");
        steps.push(`${iso()} restart: ${(await eidnaraCli(["daemon", "restart"])).slice(0, 120)}`);
        await look("the daemon was restarted (eidnara daemon restart)");
    }
    // the window that won speaks of something else
    await pi.prompt("SAY The weather is fine.");
    await look("the Pi window typed an unrelated line");
    // a new window of the other harness opens in the project and speaks
    const oc2 = SECOND_PI ? await PiSession.open(repo, env, `${OUT}/${label}.pi3.jsonl`) : await OcSession.open(repo, env, `${OUT}/${label}.oc2.jsonl`);
    await oc2.prompt("SAY hello");
    await look("a new OpenCode window typed an unrelated line");
    await oc2.quit();
    // the window whose correction waits speaks of something else
    const said = strip(await oc.prompt("SAY The weather is fine."));
    await look(`the OpenCode window that typed the correction typed an unrelated line (answered: ${said})`);
    out.toldPi = pi.told.filter((x) => !x.startsWith("[setStatus]")).map(strip);
    out.toldOc = oc.told.map(strip);
    out.show = strip((await obs.commandFast(`/eidnara-memory-mark show ${(await list(found))[0]?.split(" ")[0]}`)).join("\n"));
    save();
}
writeFileSync(`${S}/peer-${lane.name}/delay`, "0");
await pi.quit();
await oc.quit();
await obs.quit();
console.log(`${iso()} done; found=${found}`);
process.exit(0);
