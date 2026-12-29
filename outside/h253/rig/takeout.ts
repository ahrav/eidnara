// Seat h253: one person takes Eidnara out one way, by the README's steps, and the seat looks at what stands behind it.
// bun takeout.ts <person> <way>   way 1: the plugin out of the harness and nothing else; way 2: README "Taking Eidnara out";
// way 3: way 2 and README "Removing what Eidnara stored", then the settings and npm's cache that the README names beside them.
// Behind the way: processes, a scan of the disk, the harness's configuration, the old session and a new one, the harness's own
// compaction, then Eidnara put back by the README's install steps and the old session opened again.
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, peerDir, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

const [person, wayArg] = process.argv.slice(2) as [string, string];
const way = Number(wayArg);
const harness = person.startsWith("p") ? "pi" : "opencode";
const env = personEnv(person);
const home = homeOf(person);
const repo = `${home}/work/shop`;
const install = `${home}/eidnara-install`;
const share = `${home}/.local/share`;
const tmp = `${S}/t/${person}`;
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string };
const out: Record<string, unknown> = { person, harness, way, oldSession: week.oldSession, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/takeout-${person}.json`, JSON.stringify(out, null, 1));
const short = (t: string, n = 3000): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);
const note = (step: string, more: Record<string, unknown> = {}): void => {
    steps.push({ step, at: now(), ...more });
    save();
};
/** One command line as the person types it, in the person's shell. */
function sh(what: string, line: string, cwd = home, timeoutMs = 240_000): { status: number | null; out: string } {
    const done = run("bash", ["-c", line], env, existsSync(cwd) ? cwd : home, timeoutMs);
    note(what, { typed: line, exit: done.status, said: short(done.out.replace(/\n\s*│\s*(?=\n)/g, "")) });
    return done;
}
const read = (file: string): string | null => (existsSync(file) ? readFileSync(file, "utf8") : null);

/** The processes of this person: the daemon and what it started, harness processes, and sockets under the data home. */
function processes(what: string): number {
    const line = `for pid in $(pgrep -u "$(id -u)" -x eidnara-host; pgrep -u "$(id -u)" -x node; pgrep -u "$(id -u)" -x opencode; pgrep -u "$(id -u)" -x pi; pgrep -u "$(id -u)" -x bun); do if tr '\\0' '\\n' < /proc/$pid/environ 2>/dev/null | grep -qx "HOME=$HOME"; then echo "pid $pid ppid $(ps -o ppid= -p $pid | tr -d ' ') up $(ps -o etimes= -p $pid | tr -d ' ')s rss $(ps -o rss= -p $pid | tr -d ' ')kB exe $(readlink /proc/$pid/exe) :: $(tr '\\0' ' ' < /proc/$pid/cmdline | cut -c1-160)"; fi; done; echo "--- sockets"; find "$HOME/.local/share" "$TMPDIR" -type s 2>/dev/null`;
    const done = run("bash", ["-c", line], env, home, 60_000);
    const lines = done.out.split("\n").filter((l) => l.startsWith("pid ") && !l.includes("takeout.ts") && !l.includes("/usr/bin/bun"));
    const sockets = done.out.split("--- sockets")[1]?.split("\n").filter(Boolean) ?? [];
    note(what, { processes: lines, daemons: lines.filter((l) => /eidnara-host/.test(l)).length, sockets });
    return lines.filter((l) => /eidnara-host/.test(l)).length;
}
/** The lines of the harness's configuration that name the product, and the compaction keys of OpenCode. */
function configuration(what: string): void {
    const files = harness === "pi" ? [`${home}/.pi/agent/settings.json`, `${repo}/.pi/settings.json`] : [`${home}/.config/opencode/opencode.json`, `${home}/.config/opencode/tui.jsonc`, `${home}/.config/opencode/package.json`, `${repo}/opencode.json`, `${repo}/.opencode/opencode.json`];
    const found: Record<string, unknown> = {};
    let naming = 0;
    for (const file of files) {
        const text = read(file);
        if (text === null) continue;
        const lines = text.split("\n").filter((l) => /eidnara/i.test(l));
        naming += lines.length;
        found[file.replace(`${home}/`, "~/")] = { text: short(text, 1500), linesThatNameTheProduct: lines.length };
    }
    const profile = `the person's shell profile: export PATH="${install}/node_modules/.bin:$PATH" (README Install); the directory ${existsSync(install) ? "stands" : "is gone"}`;
    note(what, { files: found, linesThatNameTheProduct: naming, userFile: read(`${home}/.config/eidnara/eidnara.jsonc`) === null ? "~/.config/eidnara/eidnara.jsonc is gone" : "~/.config/eidnara/eidnara.jsonc stands", profile });
}
function scan(label: string): void {
    const done = run("/usr/bin/bun", [`${S}/rig/scan.ts`, person, label], { PATH: "/usr/bin:/bin", HOME: `${S}/peerhome` }, `${S}/rig`, 300_000);
    note(`scan of the disk: ${label}`, { places: done.out.split("\n").filter(Boolean) });
}
const callers = (records: PeerRecord[]): Record<string, number> => {
    const by: Record<string, number> = {};
    for (const r of records) by[r.caller] = (by[r.caller] ?? 0) + 1;
    return by;
};
const requestOf = (r: PeerRecord): Record<string, unknown> => ({ caller: r.caller, bytes: r.bytes, messages: r.messages, marks: r.marks, eidnaraTools: (r.toolNames ?? []).filter((n) => /eidnara|todowrite/.test(n)), tools: (r.toolNames ?? []).length, reply: short(r.reply?.kind === "tool" ? `tool ${r.reply.name}` : (r.reply?.text ?? ""), 160) });

interface Open { told: string[]; stderr(): string; prompt(t: string): Promise<string>; command(t: string): Promise<string>; compact(): Promise<string>; quit(): Promise<void> }
async function open(label: string, old: boolean): Promise<Open> {
    setCell(person, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${rec}/${label}.jsonl`, old ? `--session ${week.oldSession}` : "");
        return { told: pi.told, stderr: () => pi.stderr, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), compact: async () => JSON.stringify(await pi.rpc("compact", {}, 180_000)).slice(0, 1500), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${rec}/${label}.jsonl`, old ? week.oldSession : undefined);
    return { told: oc.told, stderr: () => oc.stderr, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, compact: () => oc.compact(), quit: () => oc.quit() };
}
/** One typed line in an open session: the answer, what the model was sent, what the person was told, what else was called. */
async function typed(s: Open, label: string, what: string, line: string): Promise<void> {
    const from = peerRecords(person, label).length;
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 600)}`;
    }
    await sleep(1500);
    const all = peerRecords(person, label).slice(from);
    note(what, { typed: line, answered: short(answer, 700), modelWasSent: all.filter((r) => ["conversation", "refused-too-long", "harness_compaction"].includes(r.caller)).map(requestOf), otherCalls: callers(all.filter((r) => !["conversation", "refused-too-long", "harness_compaction"].includes(r.caller))), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)), stderrTail: short(s.stderr().slice(-600), 600) });
}
async function session(tag: string, old: boolean, work: (s: Open, label: string) => Promise<void>): Promise<void> {
    const label = `${tag}-${old ? "old" : "new"}`;
    let s: Open;
    try {
        s = await open(label, old);
    } catch (error) {
        note(`${label}: THE SESSION DID NOT OPEN`, { error: short(String(error), 2500) });
        return;
    }
    note(`${label}: opened`, { toldAtOpen: s.told.map((t) => short(t, 700)), stderrAtOpen: short(s.stderr().slice(-1200), 1200) });
    try {
        await work(s, label);
    } catch (error) {
        note(`${label}: a step failed`, { error: short(String(error), 1500) });
    }
    await s.quit().catch(() => undefined);
    note(`${label}: closed`, { allCallsOfThisSession: callers(peerRecords(person, label)) });
}
/** The old session and a new one in the same folder, and the harness's own compaction once. */
async function look(tag: string, withProduct: boolean): Promise<void> {
    await session(tag, true, async (s, label) => {
        await typed(s, label, `${label}: a typed message in the old session`, "Let us go on with the shop importer.");
        if (withProduct) {
            note(`${label}: /eidnara-status`, { said: short(await s.command("/eidnara-status").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`), 3500) });
            note(`${label}: /eidnara-memory-mark list`, { said: short(await s.command("/eidnara-memory-mark list").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`), 2500) });
        } else {
            const from = peerRecords(person, label).length;
            const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 600)}`);
            await sleep(1500);
            note(`${label}: the harness's own compaction, once`, { said: short(said, 1500), modelWasSent: peerRecords(person, label).slice(from).map(requestOf), toldUnasked: s.told.filter((t) => !/^\[setStatus\]/.test(t)).slice(-3).map((t) => short(t, 500)) });
            await typed(s, label, `${label}: a typed message behind the compaction`, "And now the next step of the importer.");
        }
    });
    await session(tag, false, async (s, label) => {
        await typed(s, label, `${label}: a first typed message in a new session of the same folder`, "Hello again.");
        if (withProduct) note(`${label}: /eidnara-memory-mark list`, { said: short(await s.command("/eidnara-memory-mark list").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`), 2500) });
    });
}
/** The entry of OpenCode's files that names the product, deleted as in an editor; with `compaction` also `auto` and `prune` where false. */
function editOpenCode(compactionToo: boolean): void {
    for (const name of ["opencode.json", "tui.jsonc"]) {
        const file = `${home}/.config/opencode/${name}`;
        const before = read(file);
        if (before === null) continue;
        const json = JSON.parse(before) as { plugin?: string[]; compaction?: Record<string, unknown> };
        if (Array.isArray(json.plugin)) {
            json.plugin = json.plugin.filter((p) => !p.includes("@eidnara/opencode"));
            if (json.plugin.length === 0) delete json.plugin;
        }
        if (compactionToo && json.compaction) {
            if (json.compaction.auto === false) delete json.compaction.auto;
            if (json.compaction.prune === false) delete json.compaction.prune;
            if (Object.keys(json.compaction).length === 0) delete json.compaction;
        }
        writeFileSync(file, `${JSON.stringify(json, null, 2)}\n`);
        note(`edited ~/.config/opencode/${name}: the entry that names @eidnara/opencode deleted${compactionToo && name === "opencode.json" ? "; auto and prune under compaction deleted where false" : ""}`, { before: short(before, 800), after: read(file) });
    }
}

// ================= the way out
note(`way ${way} begins`, { readme: way === 1 ? "no section: the plugin is taken out of the harness as any plugin is" : way === 2 ? "README, Taking Eidnara out, steps 1 to 4" : "README, Taking Eidnara out and Removing what Eidnara stored" });
processes("before the way: processes");
configuration("before the way: the harness's configuration");
if (way >= 2 && harness === "opencode") {
    // README, Turning Eidnara off, first paragraph: "In OpenCode, run /compact first, while Eidnara is still on, in each long session that you want to go on with."
    await session("precompact", true, async (s, label) => {
        const from = peerRecords(person, label).length;
        const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 600)}`);
        await sleep(2500);
        note(`${label}: /compact while Eidnara is still on (README, Turning Eidnara off, first paragraph)`, { said: short(said, 1500), modelWasSent: peerRecords(person, label).slice(from).map(requestOf), toldUnasked: s.told.slice(-4).map((t) => short(t, 600)) });
    });
}
if (way >= 2) {
    sh("step 1: eidnara daemon stop", "eidnara daemon stop");
    sh("step 1: eidnara daemon status", "eidnara daemon status");
}
if (harness === "pi") {
    const list = sh("step 2: pi list", "pi list");
    const full = list.out.split("\n").map((l) => l.trim()).find((l) => l.startsWith("/") && l.includes("@eidnara/pi")) ?? `${install}/node_modules/@eidnara/pi`;
    sh("step 2: pi remove with the full path (the second line of pi list)", `pi remove ${full}`);
    sh("step 2: pi list again", "pi list");
} else editOpenCode(way >= 2);
if (way === 3) {
    sh("Removing what Eidnara stored: eidnara daemon status once more (go on only at stopped (not_running))", "eidnara daemon status");
    sh("Removing what Eidnara stored: the four places of the list", `rm -rf "$HOME/.local/share/eidnara" "$HOME/.local/share/search-families" "$HOME/.local/share/search-lifecycle" "$HOME/.local/share/.eidnara-coordination"; rm -rf "$TMPDIR"/eidnara-*; echo removed`);
}
if (way >= 2) sh("step 4: delete the directory that you installed into", `rm -rf "$HOME/eidnara-install"; echo removed`);
// The scripted model answers a reading for memory at once from here on: a daemon that still runs can read what waits.
rmSync(`${peerDir(person)}/delay`, { force: true });
setCell(person, `way${way}-quiet`);
processes("behind the way: processes");
configuration("behind the way: the harness's configuration");
scan(`way${way}`);
if (way === 3) {
    sh("the README names the settings beside the list: the user file's directory and the project's .eidnara; and npm's cache", `rm -rf "$HOME/.config/eidnara" "$HOME/work/shop/.eidnara"; npm cache clean --force 2>&1 | tail -n 2; echo removed`);
    scan("way3b");
}
// ================= behind the way: the old session, a new one, the harness's own compaction
await look(`way${way}`, false);
processes("behind the sessions: processes (was a daemon started again?)");
note("calls that reached the scripted model between the way out and here, by caller", { quiet: callers(peerRecords(person, `way${way}-quiet`)), old: callers(peerRecords(person, `way${way}-old`)), fresh: callers(peerRecords(person, `way${way}-new`)), readingsOfTheWaitingRule: [`way${way}-quiet`, `way${way}-old`, `way${way}-new`].flatMap((l) => peerRecords(person, l)).filter((r) => r.caller === "memory_capture" && (r.marks?.wait ?? 0) > 0).length });
scan(`way${way}-after-sessions`);
// ================= Eidnara put back
setCell(person, `way${way}-back-setup`);
if (way >= 2) {
    const done = run("bash", [`${S}/rig/install.sh`, person], { PATH: "/usr/bin:/bin", HOME: home }, home, 600_000);
    note("put back: the README's install into the same directory (package.json, npm install)", { said: short(done.out, 600) });
}
if (harness === "pi") {
    sh("put back: pi install", `cd "$HOME/eidnara-install" && pi install "$PWD/node_modules/@eidnara/pi"`);
    sh("put back: eidnara doctor --harness pi --force", `cd "$HOME/eidnara-install" && eidnara doctor --harness pi --force`);
    sh("put back: eidnara setup --harness pi (answered at a terminal)", `cd "$HOME/eidnara-install" && /usr/bin/bun ${S}/rig/auto.ts 150000 -- eidnara setup --harness pi`, home, 200_000);
} else sh("put back: eidnara setup --harness opencode (answered at a terminal)", `cd "$HOME/eidnara-install" && /usr/bin/bun ${S}/rig/auto.ts 150000 -- eidnara setup --harness opencode`, home, 200_000);
configuration("put back: the harness's configuration");
sh("put back: eidnara daemon status (before a harness opens)", "eidnara daemon status");
await look(`way${way}-back`, true);
sh("put back: eidnara daemon status (behind the sessions)", "eidnara daemon status");
sh(`put back: eidnara doctor --harness ${harness}`, `cd "$HOME/eidnara-install" && eidnara doctor --harness ${harness}`);
processes("put back: processes");
scan(`way${way}-back`);
out.ended = new Date().toISOString();
save();
console.log(`TAKEOUT-DONE ${person} way ${way} ${now()}`);
process.exit(0);
