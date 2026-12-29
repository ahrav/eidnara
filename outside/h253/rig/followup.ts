// Seat h253: follow-up runs behind the three ways. bun followup.ts <what> <person>
//   tools <p>      Pi, Eidnara put back: the old session opened again, and once more with Pi's --tools +name entries.
//   compacton <o>  OpenCode, Eidnara on: a typed message in the old session, then /compact "once it has answered" (README, Turning Eidnara off).
//   dirgone <p|o>  the install directory deleted and nothing else: what the harness says, then the README's steps for a directory that is gone.
//   short <p|o>    the plugin out of the harness (as way 1): the short session of the week (ten rules, one note of the agent) opened again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

const [what, person] = process.argv.slice(2) as [string, string];
const harness = person.startsWith("p") ? "pi" : "opencode";
const env = personEnv(person);
const home = homeOf(person);
const repo = `${home}/work/shop`;
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string; session1: string };
const out: Record<string, unknown> = { person, harness, what, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/followup-${what}-${person}.json`, JSON.stringify(out, null, 1));
const short = (t: string, n = 3000): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);
const note = (step: string, more: Record<string, unknown> = {}): void => {
    steps.push({ step, at: now(), ...more });
    save();
};
function sh(whatStep: string, line: string, cwd = home, timeoutMs = 240_000): { status: number | null; out: string } {
    const done = run("bash", ["-c", line], env, existsSync(cwd) ? cwd : home, timeoutMs);
    note(whatStep, { typed: line, exit: done.status, said: short(done.out.replace(/\n\s*│\s*(?=\n)/g, "")) });
    return done;
}
/** Every process of this login whose HOME is the person's: the daemon shows as `3` in ps's COMMAND column. */
function processes(whatStep: string): void {
    const line = `for pid in $(pgrep -u "$(id -u)"); do if tr '\\0' '\\n' < /proc/$pid/environ 2>/dev/null | grep -qx "HOME=$HOME"; then [ "$(cat /proc/$pid/comm 2>/dev/null)" = bash ] && continue; echo "pid $pid comm $(cat /proc/$pid/comm) ppid $(ps -o ppid= -p $pid | tr -d ' ') up $(ps -o etimes= -p $pid | tr -d ' ')s rss $(ps -o rss= -p $pid | tr -d ' ')kB exe $(readlink /proc/$pid/exe) :: $(tr '\\0' ' ' < /proc/$pid/cmdline | cut -c1-120)"; fi; done; echo "--- sockets"; find "$HOME/.local/share" "$TMPDIR" -type s 2>/dev/null; echo "--- by name"; echo "pgrep -x eidnara-host: $(pgrep -x eidnara-host | wc -l) ; pidof eidnara-host: $(pidof eidnara-host | wc -w) ; pgrep -f 'eidnara-host serve': $(pgrep -f 'eidnara-host serve' | wc -l)"`;
    const done = run("bash", ["-c", line], env, home, 60_000);
    const [procs = "", rest = ""] = done.out.split("--- sockets");
    const [sockets = "", byName = ""] = rest.split("--- by name");
    note(whatStep, { processes: procs.split("\n").filter((l) => l.startsWith("pid ")), sockets: sockets.split("\n").filter(Boolean), byNameOnThisHostForAllSixPersons: byName.trim() });
}
const requestOf = (r: PeerRecord): Record<string, unknown> => ({ caller: r.caller, bytes: r.bytes, messages: r.messages, marks: r.marks, tools: (r.toolNames ?? []).join(","), reply: short(r.reply?.kind === "tool" ? `tool ${r.reply.name}` : (r.reply?.text ?? ""), 200) });
const callers = (records: PeerRecord[]): Record<string, number> => {
    const by: Record<string, number> = {};
    for (const r of records) by[r.caller] = (by[r.caller] ?? 0) + 1;
    return by;
};
interface Open { told: string[]; stderr(): string; prompt(t: string): Promise<string>; command(t: string): Promise<string>; compact(): Promise<string>; quit(): Promise<void> }
async function open(label: string, session: string | undefined, extra = ""): Promise<Open> {
    setCell(person, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${rec}/${label}.jsonl`, `${session ? `--session ${session}` : ""} ${extra}`);
        return { told: pi.told, stderr: () => pi.stderr, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), compact: async () => JSON.stringify(await pi.rpc("compact", {}, 180_000)).slice(0, 1500), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${rec}/${label}.jsonl`, session);
    return { told: oc.told, stderr: () => oc.stderr, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, compact: () => oc.compact(), quit: () => oc.quit(), fork: async (n: number) => { const users = (await oc.messages()).filter((m) => (m.info as { role?: string }).role === "user"); const at = users.at(-n)?.info as { id?: string }; const r = await fetch(`${oc.url}/session/${oc.id}/fork`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ messageID: at.id }) }); const made = (await r.json()) as { id?: string }; const from = oc.id; oc.id = made.id ?? ""; return `HTTP ${r.status}: ${from} at ${at.id} -> ${made.id}; ${users.length} user messages`; } } as Open;
}
async function typed(s: Open, label: string, whatStep: string, line: string): Promise<void> {
    const from = peerRecords(person, label).length;
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 900)}`;
    }
    await sleep(1500);
    const all = peerRecords(person, label).slice(from);
    note(whatStep, { typed: line, answered: short(answer, 900), modelWasSent: all.filter((r) => ["conversation", "refused-too-long", "harness_compaction"].includes(r.caller)).map(requestOf), otherCalls: callers(all.filter((r) => !["conversation", "refused-too-long", "harness_compaction"].includes(r.caller))), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 900)), stderrTail: short(s.stderr().slice(-900), 900) });
}
async function session(label: string, sessionRef: string | undefined, extra: string, work: (s: Open) => Promise<void>): Promise<void> {
    let s: Open;
    try {
        s = await open(label, sessionRef, extra);
    } catch (error) {
        note(`${label}: THE SESSION DID NOT OPEN`, { error: short(String(error), 3000) });
        return;
    }
    note(`${label}: opened`, { toldAtOpen: s.told.map((t) => short(t, 900)), stderrAtOpen: short(s.stderr().slice(-2000), 2000) });
    try {
        await work(s);
    } catch (error) {
        note(`${label}: a step failed`, { error: short(String(error), 1500) });
    }
    await s.quit().catch(() => undefined);
    note(`${label}: closed`, { stderrAtClose: short(s.stderr().slice(-1500), 1500), allCalls: callers(peerRecords(person, label)) });
}

if (what === "tools") {
    await session("tools-again", week.oldSession, "", async (s) => {
        await typed(s, "tools-again", "the old session a second time with Eidnara back: a typed message", "One more thing for the importer.");
        note("tools-again: /eidnara-status", { said: short(await s.command("/eidnara-status"), 2500) });
    });
    sh("eidnara doctor --harness pi (does it name the missing tools?)", `cd "$HOME/eidnara-install" && eidnara doctor --harness pi 2>&1 | grep -i -E "tool|WARN|FAIL|Summary"`);
    await session("tools-plus", week.oldSession, "--tools +eidnara_search,+eidnara_memory,+eidnara_note,+eidnara_reduce", async (s) => {
        await typed(s, "tools-plus", "the old session with Pi's --tools +eidnara_search,+eidnara_memory,+eidnara_note,+eidnara_reduce: a typed message", "And another thing for the importer.");
    });
    await session("tools-after-plus", week.oldSession, "", async (s) => {
        await typed(s, "tools-after-plus", "the old session opened plainly behind that: a typed message", "A last thing for the importer.");
    });
}
if (what === "compacton") {
    await session("compacton", week.oldSession, "", async (s) => {
        await typed(s, "compacton", "Eidnara on: a typed message in the old session (it answers)", "Where were we with the importer.");
        const from = peerRecords(person, "compacton").length;
        const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 600)}`);
        await sleep(2500);
        note("Eidnara on: /compact once it has answered (README, Turning Eidnara off)", { said: short(said, 1500), modelWasSent: peerRecords(person, "compacton").slice(from).map(requestOf), toldUnasked: s.told.slice(-4).map((t) => short(t, 900)) });
        await typed(s, "compacton", "Eidnara on: a typed message behind the /compact", "And the next step.");
    });
}
if (what === "dirgone") {
    processes("before: processes");
    sh("the directory that was installed into, deleted, and nothing else", `rm -rf "$HOME/eidnara-install"; echo removed`);
    sh("eidnara daemon status (the shell's PATH still names the directory)", "eidnara daemon status");
    if (harness === "pi") sh("pi list", "pi list");
    await session("dirgone-old", week.oldSession, "", async (s) => {
        await typed(s, "dirgone-old", "the old session, the directory gone: a typed message", "Let us go on with the shop importer.");
    });
    await session("dirgone-new", undefined, "", async (s) => {
        await typed(s, "dirgone-new", "a new session, the directory gone: a typed message", "Hello again.");
    });
    processes("behind the sessions: processes");
    // README, Taking Eidnara out: "If that directory is gone already, do steps 2 and 3 all the same ... stop the daemon with its own copy, by payload/bin/eidnara-host stop"
    if (harness === "pi") {
        sh("README: pi list has the first line alone", "pi list");
        sh("README: pi remove with the first line written out in full from ~/.pi/agent", `pi remove "$HOME/.pi/agent/../../eidnara-install/node_modules/@eidnara/pi"; pi list`);
    }
    sh("README: the directory that current-profile.json names", `cat "$HOME/.local/share/eidnara/lifecycle/current-profile.json"; echo; ls "$HOME/.local/share/eidnara/lifecycle/generations/"`);
    sh("README: payload/bin/eidnara-host stop, from the daemon's own copy", `cd "$HOME/.local/share/eidnara/lifecycle/generations/"*/ && payload/bin/eidnara-host stop; echo "exit $?"`);
    sh("README: payload/bin/eidnara-host status", `cd "$HOME/.local/share/eidnara/lifecycle/generations/"*/ && payload/bin/eidnara-host status; echo "exit $?"`);
    processes("behind the stop: processes");
}
if (what === "short") {
    if (harness === "pi") sh("pi remove", `pi remove "$HOME/eidnara-install/node_modules/@eidnara/pi"; pi list`);
    else {
        for (const name of ["opencode.json", "tui.jsonc"]) {
            const file = `${home}/.config/opencode/${name}`;
            const json = JSON.parse(readFileSync(file, "utf8")) as { plugin?: string[] };
            if (Array.isArray(json.plugin)) json.plugin = json.plugin.filter((p) => !p.includes("@eidnara/opencode"));
            if (json.plugin?.length === 0) delete json.plugin;
            writeFileSync(file, `${JSON.stringify(json, null, 2)}\n`);
        }
        note("the entries that name @eidnara/opencode deleted from opencode.json and tui.jsonc", { opencode: readFileSync(`${home}/.config/opencode/opencode.json`, "utf8") });
    }
    await session("short-old", week.session1, "", async (s) => {
        await typed(s, "short-old", "the week's short session (ten rules, one note), the plugin out: a typed message", "Let us look at the linter next.");
        const from = peerRecords(person, "short-old").length;
        const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 600)}`);
        await sleep(1500);
        note("short-old: the harness's own compaction", { said: short(said, 900), modelWasSent: peerRecords(person, "short-old").slice(from).map(requestOf) });
        await typed(s, "short-old", "short-old: a typed message behind the compaction", "And then the formatter.");
    });
    const last = peerRecords(person, "short-old").filter((r) => r.caller === "conversation")[0];
    note("short-old: the first request whole, as the scripted model got it", { body: short(JSON.stringify(last?.body ?? last?.cut ?? null), 9000) });
}
if (what === "compactshort") {
    await session("compactshort", week.session1, "", async (s) => {
        await typed(s, "compactshort", "Eidnara on: a typed message in the short session", "Where were we with the linter.");
        const from = peerRecords(person, "compactshort").length;
        const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 600)}`);
        await sleep(2500);
        note("Eidnara on: /compact in the short session", { said: short(said, 1500), modelWasSent: peerRecords(person, "compactshort").slice(from).map(requestOf), toldUnasked: s.told.slice(-4).map((t) => short(t, 900)) });
        await typed(s, "compactshort", "Eidnara on: a typed message behind the /compact", "And the next step.");
    });
}
if (what === "offon") {
    // README, Turning Eidnara off: "enabled": false in the user file, and on again by changing the file.
    const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
    const original = readFileSync(userFile, "utf8");
    let fresh = "";
    setCell(person, "offon-1");
    {
        const pi = await PiSession.open(repo, env, `${rec}/offon-1.jsonl`, "");
        fresh = ((await pi.rpc("get_state")) as { data?: { sessionFile?: string } }).data?.sessionFile ?? "";
        await pi.prompt("Hello, a new piece of work.");
        await sleep(1200);
        note("a new session with Eidnara on: a typed message", { session: fresh, modelWasSent: peerRecords(person, "offon-1").filter((r) => r.caller === "conversation").map(requestOf) });
        await pi.quit();
    }
    const off = JSON.parse(original) as Record<string, unknown>;
    off.enabled = false;
    writeFileSync(userFile, `${JSON.stringify(off, null, 2)}\n`);
    note("the user file with enabled: false", { file: readFileSync(userFile, "utf8") });
    sh("eidnara doctor --harness pi, Eidnara off", `cd "$HOME/eidnara-install" && eidnara doctor --harness pi 2>&1 | grep -i -E "disabled|enabled|WARN|FAIL|Summary"`);
    await session("offon-2", fresh, "", async (s) => {
        await typed(s, "offon-2", "the same session while Eidnara is off: a typed message", "One step further.");
    });
    writeFileSync(userFile, original);
    note("the user file as it was (enabled taken out again)", { file: readFileSync(userFile, "utf8") });
    await session("offon-3", fresh, "", async (s) => {
        await typed(s, "offon-3", "the same session with Eidnara on again: a typed message", "And one more step.");
        note("offon-3: /eidnara-status", { said: short(await s.command("/eidnara-status"), 2500) });
    });
    await session("offon-4", undefined, "", async (s) => {
        await typed(s, "offon-4", "a new session with Eidnara on again: a typed message", "Hello once more.");
    });
    const lines = readFileSync(fresh, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l) as { type?: string; timestamp?: string; message?: { role?: string; toolsAdded?: Array<{ name: string }>; toolsRemoved?: Array<{ name: string }> } });
    note("the session file: its system messages", { entries: lines.filter((l) => l.type === "message" && l.message?.role === "system").map((l) => ({ at: l.timestamp, toolsAdded: (l.message?.toolsAdded ?? []).map((x) => x.name), toolsRemoved: (l.message?.toolsRemoved ?? []).map((x) => x.name) })) });
}
if (what === "goon") {
    // o3: everything deleted, Eidnara back on an empty store; the long session was refused and a toast said to send a short message.
    sh("eidnara setup --harness opencode (the plugin back)", `cd "$HOME/eidnara-install" && /usr/bin/bun ${S}/rig/auto.ts 150000 -- eidnara setup --harness opencode | tail -n 4`, home, 200_000);
    await session("goon", week.oldSession, "", async (s) => {
        for (let i = 1; i <= 6; i++) {
            await typed(s, "goon", `go on, try ${i}`, "go on");
            await sleep(6000);
            const last = steps.at(-1) as { modelWasSent?: Array<{ caller: string }> };
            if (last.modelWasSent?.some((r) => r.caller === "conversation")) break;
        }
        note("goon: /eidnara-status", { said: short(await s.command("/eidnara-status"), 1500) });
    });
}
if (what === "fork") {
    // o2: no plugin, no install directory. OpenCode own fork of the long session, from an earlier prompt.
    await session("fork", week.oldSession, "", async (s) => {
        const oc = s as unknown as { fork(n: number): Promise<string> };
        note("fork from the 12th prompt from the end", { said: await oc.fork(12) });
        await typed(s, "fork", "the fork: a typed message", "Let us go on with the shop importer.");
        note("fork: compact", { said: await s.compact() });
        await typed(s, "fork", "the fork behind its compaction: a typed message", "And the next step.");
    });
}
out.ended = new Date().toISOString();
save();
console.log(`FOLLOWUP-DONE ${what} ${person} ${now()}`);
process.exit(0);
