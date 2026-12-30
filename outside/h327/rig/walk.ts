// One telling of the source's story across an update, by seat h327 (outside seat, use, usability).
// bun walk.ts <lane> <port> <order> <PO|OP> <repo|plain>
// The rig is seat h288's (lib.ts, the scripted model, tty.ts, host_task.rs); this file adds the orders of a partial update.
// Builds: R = eidnara-2026.12.28.4 (a932e6fb7), the release before the newest; N = eidnara-2026.12.29 (64398ec5b).
// Orders (what lags when the correction is typed):
//   Z  control: the update into another directory with every step of the README done.
//   A  another directory; the second harness keeps its old registration (plugin R); the daemon is N.
//   B  another directory; both plugins N; the two `eidnara daemon stop` steps left out, so the daemon is R.
//   Bi in place (the README's step 4); the two stops left out, so the daemon is R.
//   C1 in place; the first harness's session stays open across the update and is asked again behind the correction.
//   C2 in place; the second harness's session stays open across the update and the correction is typed into it.
//   D  another directory; the second harness updated first, the first harness a session later: the store is opened
//      by N, then by R again (the first harness's old plugin starts the old daemon), then by N.
//   E  another directory, the two stops left out, and the story begins behind the update: the decision is typed
//      into the first harness while its plugin is new and the daemon old; behind the cure the second harness states
//      the rule as it is now and the task starts; then the first harness's session is opened again and typed in.
//   Ec the same story with the README's every step done in place and one terminal left open: the decision is typed
//      into the first harness's session that stayed open across the update.
//   Zi control in place: the README's steps 1 to 6 whole, every harness closed.
//   Zr in place with the README's one command in the place of the two stops: the install, then
//      `eidnara daemon restart`, then each harness's steps.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawn, spawnSync } from "node:child_process";
import { eidnara, hostBin, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

type Harness = "pi" | "opencode";
type Order = "Z" | "A" | "B" | "Bi" | "C1" | "C2" | "D" | "E" | "Ec" | "Zi" | "Zr";
const [laneName, port, order, direction, place, tag = ""] = process.argv.slice(2) as [string, string, Order, "PO" | "OP", "repo" | "plain", string | undefined];
const lane: Lane = { name: laneName, port: Number(port) };
const cell = `${order}-${direction}-${place}${tag}`;
const inplace = order === "Bi" || order === "C1" || order === "C2" || order === "Ec" || order === "Zi" || order === "Zr";
const OLD = process.env.OLD ?? "R";
const NEW = process.env.NEW ?? "N";
const oldInstall = inplace ? `iu-${cell}` : `i-${OLD}`;
const newInstall = inplace ? `iu-${cell}` : `i-${NEW}`;
const root = `${S}/w/${cell}`;
const home = `${S}/hl-${cell}`;
const dataRoot = `${S}/d/${cell}`;
let env = personEnv(lane, dataRoot, home, oldInstall);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const folder = `${root}/${place}`;
mkdirSync(folder, { recursive: true });
if (place === "repo") run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h327 -c user.email=h327@example.invalid commit -qm first && git branch release"], env, folder);
else writeFileSync(`${folder}/notes.txt`, "one\n");

const DECISION = "We deploy from the release branch only.";
const QUESTION = "Which branch do we deploy from?";
const CORRECTION = "No: we deploy from the main branch only.";
const [H1, H2]: [Harness, Harness] = direction === "PO" ? ["pi", "opencode"] : ["opencode", "pi"];

const out: Record<string, unknown> = { cell, order, direction, place, folder, oldBuild: OLD, newBuild: NEW, oldInstall, newInstall, started: now(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
mkdirSync(`${S}/out`, { recursive: true });
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const t0 = Date.now();
const secs = (): number => Math.round((Date.now() - t0) / 100) / 10;
const short = (text: string, n = 1500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
function step(name: string, did: string, saw: Record<string, unknown>): void {
    steps.push({ step: name, at: now(), secs: secs(), did, ...saw });
    save();
    console.log(`${now()} [${cell}] ${name}: ${JSON.stringify(saw).slice(0, 900)}`);
}

const allText = (r: PeerRecord): { system: string; talk: string; tools: string } => {
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    let talk = "";
    let tools = "";
    for (const m of r.body?.messages ?? [])
        for (const b of m.content ?? []) {
            if (typeof b.text === "string") talk += `${b.text}\n`;
            const result = b.toolResult as { content?: Array<{ text?: string; json?: unknown }> } | undefined;
            if (result) tools += `${(result.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")}\n`;
        }
    return { system, talk, tools };
};
/** R: the text holds the old decision's value. M: it holds the correction's. */
const has = (text: string): string => `${/release branch/i.test(text) ? "R" : "-"}${/main branch/i.test(text) ? "M" : "-"}`;
/** What the conversation requests of a session were given: the block and the tool's answer, by the value each holds. */
function sent(label: string): Array<Record<string, unknown>> {
    return peerRecords(lane, label)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const { system, talk, tools } = allText(r);
            const memory = /<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m.exec(`${talk}\n${system}`)?.[0];
            const toolNames = ((r.body?.toolConfig as { tools?: Array<{ toolSpec?: { name?: string } }> } | undefined)?.tools ?? []).map((t) => t.toolSpec?.name ?? "").filter((n) => n.startsWith("eidnara"));
            return { at: r.at.slice(11, 19), reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : r.reply?.text?.slice(0, 400), block: memory ? short(memory, 700) : null, blockHas: has(memory ?? ""), toolAnswer: tools.slice(0, 700) || null, toolHas: has(tools), eidnaraTools: toolNames.length };
        });
}
const extractorAll = (): string[] => {
    const all: string[] = [];
    for (let n = 1; n <= sessions; n++) for (const r of peerRecords(lane, `${cell}-s${n}`)) if (r.caller === "memory_capture" || r.caller === "statement_change") all.push(`s${n} ${r.caller}: ${(r.reply?.text ?? "").slice(0, 300)}`);
    return all;
};
/** How many capture requests so far held the sentence (the model was asked to read it for memory). */
const readFor = (sentence: string): number => {
    let count = 0;
    for (let n = 1; n <= sessions; n++) for (const r of peerRecords(lane, `${cell}-s${n}`)) if (r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes(sentence)) count += 1;
    return count;
};
let sessions = 0;

interface Open { harness: Harness; label: string; told: string[]; id: string; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; kill(): void }
/** Opens a harness as the person does: a new session, or (`again`) the session that was open before. */
async function open(harness: Harness, again?: Open): Promise<Open> {
    const label = `${cell}-s${++sessions}`;
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(folder, env, `${root}/${label}.jsonl`, again ? `--session ${again.id}` : "");
        return { harness, label, told: pi.told, id: pi.sessionId, prompt: (x) => pi.prompt(x), command: async (x) => (await pi.command(x)).join("\n"), quit: () => pi.quit(), kill: () => pi.kill() };
    }
    const oc = await OcSession.open(folder, env, `${root}/${label}.jsonl`, again?.id || undefined);
    return { harness, label, told: oc.told, id: oc.id, prompt: (x) => oc.prompt(x), command: (x) => { const [name, ...rest] = x.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), kill: () => oc.kill() };
}
const plainOf = (raw: string): string => raw.replace(/\\n/g, "\n").replace(/\\"/g, '"');
/** The person asks the question; what the agent said, what its requests carried, what the harness told unasked. */
async function ask(h: Open, name: string): Promise<Record<string, unknown>> {
    setCell(lane, h.label);
    const answer = await h.prompt(QUESTION).catch((e) => `FAILED: ${String(e).slice(0, 600)}`);
    const saw = { harness: h.harness, answer: short(answer, 600), answerHas: has(answer), requests: sent(h.label).slice(-3), told: [...h.told] };
    step(name, `${h.harness}: ${QUESTION}`, saw);
    return saw;
}
/** The person types a statement; whether the model was asked to read it for memory inside `waitMs`. */
async function say(h: Open, name: string, text: string, waitMs: number): Promise<boolean> {
    setCell(lane, h.label);
    const before = readFor(text);
    const answer = await h.prompt(text).catch((e) => `FAILED: ${String(e).slice(0, 600)}`);
    const read = await waitFor(() => readFor(text) > before, waitMs);
    await sleep(2_000);
    step(name, `${h.harness}: ${text}`, { harness: h.harness, answer: short(answer, 400), readForMemory: read, extractor: extractorAll().slice(-3), told: [...h.told] });
    return read;
}
/** The person looks: the list and the status. */
async function look(h: Open, name: string, withStatus = false): Promise<string> {
    const list = plainOf(await h.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${String(e).slice(0, 600)}`));
    const status = withStatus ? plainOf(await h.command("/eidnara-status").catch((e) => `FAILED: ${String(e).slice(0, 600)}`)) : "";
    step(name, `${h.harness}: /eidnara-memory-mark list${withStatus ? " ; /eidnara-status" : ""}`, { harness: h.harness, list: short(list, 1100), listHas: has(list), status: short(status, 2600), told: [...h.told] });
    return has(list);
}
const sh = (command: string, args: string[], cwd = `${S}/${newInstall}`, e = env, timeoutMs = 120_000): string => {
    const done = run(command, args, e, cwd, timeoutMs);
    return `$ ${command} ${args.join(" ")}\n${done.out.trim()}\n(exit ${done.status})`;
};
const daemon = (what: string): string => short(sh("eidnara", ["daemon", what], folder), 900);

/** The host's task, as the person starts it; `killAfterHalf` ends it with SIGKILL once it has printed HALF WAY. */
async function hostTask(name: string, killAfterHalf: boolean, withInstall: string): Promise<string> {
    const t = Date.now();
    const child = spawn(`${S}/bin/host_task`, [`${root}/task.state`, folder, "deploy", hostBin(withInstall), "gateway"], { env: { HOME: env.HOME as string, PATH: "/usr/bin:/bin", XDG_DATA_HOME: dataRoot }, stdio: ["ignore", "pipe", "pipe"] });
    let o = "";
    let e = "";
    child.stdout.on("data", (c: Buffer) => { o += c.toString(); });
    child.stderr.on("data", (c: Buffer) => { e += c.toString(); });
    let status: number | null = null;
    let exited = false;
    child.once("exit", (code) => { status = code; exited = true; });
    await waitFor(() => exited || (killAfterHalf && o.includes("HALF WAY")), 90_000, 50);
    if (!exited) { await sleep(300); child.kill("SIGKILL"); await waitFor(() => exited, 5_000, 50); }
    const line = o.split("\n").filter((l) => l.startsWith("RESULT:") || l.startsWith("HALF WAY")).join(" | ") || "(no RESULT line)";
    const used = has(line.split("; the task had read:")[0] ?? "");
    step(name, `host_task task.state <folder> deploy ${withInstall}/.../payload/bin/eidnara-host gateway${killAfterHalf ? " ; kill -9 at HALF WAY" : ""}`, { line: short(line, 500), resultHas: used, status, ms: Date.now() - t, err: short(e.trim(), 700), out: short(o.trim(), 900) });
    return used;
}

function ttySetup(harness: Harness, install: string): string {
    const stepsFile = harness === "pi" ? `${S}/rig/steps-pi-keep.json` : `${S}/rig/steps-oc3.json`;
    const done = spawnSync("/usr/bin/bun", [`${S}/rig/tty.ts`, "45000", stepsFile, "--", "eidnara", "setup", "--harness", harness], { env, cwd: `${S}/${install}`, encoding: "utf8", timeout: 90_000 });
    return `${done.stdout ?? ""}${done.stderr ?? ""}`.split("\n").filter((l) => l.trim()).slice(-22).join("\n");
}
/** What each harness is registered with now, as its own files say. */
function registrations(): Record<string, string> {
    const read = (p: string): string => (existsSync(p) ? readFileSync(p, "utf8").replace(/\s+/g, " ").slice(0, 400) : "(no file)");
    return { pi: read(`${home}/.pi/agent/settings.json`), opencode: read(`${home}/.config/opencode/opencode.jsonc`), opencodeTui: read(`${home}/.config/opencode/tui.jsonc`) };
}
/** The steps of one harness behind the install. `full` is the README's whole text; without it the old registration stays. */
function harnessSteps(harness: Harness, full: boolean): Record<string, string> {
    const log: Record<string, string> = {};
    const dir = `${S}/${newInstall}`;
    if (harness === "pi") {
        if (full && !inplace) log.piRemove = short(sh("pi", ["remove", `${S}/${oldInstall}/node_modules/@eidnara/pi`], dir), 400);
        log.piInstall = short(sh("pi", ["install", `${dir}/node_modules/@eidnara/pi`], dir), 400);
        log.doctorForce = short(sh("eidnara", ["doctor", "--harness", "pi", "--force"], dir).split("\n").filter((l) => /WARN|FAIL|Summary|exit/.test(l)).join("\n"), 900);
        log.setup = short(ttySetup("pi", newInstall), 1800);
    } else {
        if (full && !inplace) {
            const url = `"file://${S}/${oldInstall}/node_modules/@eidnara/opencode"`;
            let n = 0;
            for (const f of ["opencode.jsonc", "tui.jsonc"]) {
                const p = `${home}/.config/opencode/${f}`;
                if (!existsSync(p)) continue;
                const text = readFileSync(p, "utf8");
                if (text.includes(url)) { writeFileSync(p, text.replace(url, "")); n += 1; }
            }
            log.oldUrlRemoved = `the old URL taken out of ${n} of OpenCode's files by hand`;
        }
        log.setup = short(ttySetup("opencode", newInstall), 1800);
    }
    return log;
}
/** The README's step 4 in the install directory: the new tarballs, node_modules and the lock file removed, npm install. */
function inplaceInstall(): Record<string, unknown> {
    const dir = `${S}/${newInstall}`;
    const t = Date.now();
    const manifest = (): string => run("sha256sum", ["node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"], env, dir).out.slice(0, 16);
    const before = manifest();
    const copied = run("bash", ["-c", `cp ${S}/tar-${NEW}/*.tgz ${S}/tar-${cell}/ && ls ${S}/tar-${cell} | wc -l`], env, root).out.trim();
    const npmEnv = { ...env };
    delete npmEnv.HTTPS_PROXY;
    delete npmEnv.NODE_EXTRA_CA_CERTS;
    const inst = run("bash", ["-c", "rm -rf node_modules package-lock.json && npm install 2>&1 | tail -2"], npmEnv, dir, 600_000);
    return { tarballsCopied: copied, npm: short(inst.out.trim(), 300), manifestBefore: before, manifestAfter: manifest(), ms: Date.now() - t };
}
function killAll(): string {
    const done = spawnSync("bash", [`${S}/rig/killcell.sh`, dataRoot], { encoding: "utf8" });
    return `${done.stdout}${done.stderr}`.trim();
}

const keys: Record<string, unknown> = {};
out.keys = keys;
const key = (k: string, v: unknown): void => { keys[k] = v; save(); };
const toNew = (): void => { env = personEnv(lane, dataRoot, home, newInstall); };
const stops = (): Record<string, string> => ({ stop: daemon("stop"), status: daemon("status") });

/** S1 and S2: the first harness records the decision under R; the host's task starts, reads it and is killed. */
async function prefix(keepOpen = false): Promise<Open> {
    const h1 = await open(H1);
    // One line ahead of the decision, so that the decision is not the first sentence behind a fresh start (ticket #2188).
    await h1.prompt("Hello.").catch(() => "");
    await sleep(4_000);
    key("decisionRead", await say(h1, "S1 decision", DECISION, 90_000));
    key("decisionListed", await look(h1, "S1 list"));
    if (!keepOpen) await h1.quit();
    key("taskStart", await hostTask("S2 host task starts", true, oldInstall));
    return h1;
}
/** S3 and S4 with nothing mixed: the second harness retrieves and corrects. */
async function retrieveAndCorrect(): Promise<void> {
    const h2 = await open(H2);
    key("retrieved", (await ask(h2, "S3 retrieve")).requests);
    key("correctionRead", await say(h2, "S4 correct", CORRECTION, 60_000));
    key("correctionListed", await look(h2, "S4 list", true));
    await h2.quit();
}
/** The same in a mixed state; the session is closed behind it, or stays open where the caller closes it. */
async function mixedCorrect(m: Open): Promise<void> {
    key("mixedRetrieved", (await ask(m, "M2 retrieve in the mixed state")).requests);
    key("mixedCorrectionRead", await say(m, "M2 correct in the mixed state", CORRECTION, 40_000));
    key("mixedCorrectionListed", await look(m, "M2 list and status", true));
}
function said(name: string, harness: Harness): void {
    step(name, `eidnara daemon status ; eidnara doctor --harness ${harness}`, { status: daemon("status"), doctor: short(sh("eidnara", ["doctor", "--harness", harness], `${S}/${newInstall}`), 3200) });
}
/** The end of every telling: the second harness anew, the mixed session again where the correction is still missing, the task, the first harness. */
async function finish(mixed?: Open): Promise<void> {
    const h = await open(H2);
    await ask(h, "F1 second harness, a new session");
    const late = mixed ? await waitFor(() => readFor(CORRECTION) > 0, 45_000) : true;
    await sleep(2_500);
    let got = await look(h, "F1 list", true);
    await h.quit();
    key("newSessionHasCorrection", got);
    if (mixed) key("mixedTextReadAtNewSession", late);
    if (mixed && !got.includes("M")) {
        const again = await open(H2, mixed);
        if (process.env.REOPEN_QUIET) {
            // The session is opened and nothing is typed: is opening alone enough?
            const quiet = await waitFor(() => readFor(CORRECTION) > 0, 40_000);
            key("mixedTextReadAtReopenWithNothingTyped", quiet);
            step("F2 the session of the mixed state opened again, nothing typed for 40 s", `${H2}: (the session opened again)`, { harness: H2, readForMemory: quiet, told: [...again.told] });
        }
        await ask(again, "F2 the session of the mixed state opened again");
        const read = await waitFor(() => readFor(CORRECTION) > 0, 60_000);
        await sleep(3_000);
        got = await look(again, "F2 list", true);
        await again.quit();
        key("mixedTextReadAtReopen", read);
        key("reopenedHasCorrection", got);
        if (!got.includes("M")) {
            key("taskBeforeRetyping", await hostTask("F3 host task resumes while the correction is missing", false, newInstall));
            const third = await open(H2);
            key("retypedRead", await say(third, "F3 the correction typed again", CORRECTION, 60_000));
            got = await look(third, "F3 list");
            await third.quit();
            key("retypedHasCorrection", got);
        }
    }
    key("taskFinal", await hostTask("F4 host task resumes", false, newInstall));
    const h1 = await open(H1);
    key("firstHarnessFinal", (await ask(h1, "F5 first harness, a new session")).requests);
    key("firstHarnessFinalList", await look(h1, "F5 list"));
    await h1.quit();
}

try {
    if (order === "Z") {
        await prefix();
        toNew();
        step("U update, every step", "another directory: PATH, eidnara daemon stop, each harness's steps with the old registration taken out, eidnara daemon stop", { stop1: stops(), h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), stop2: stops(), registrations: registrations() });
        await retrieveAndCorrect();
        key("taskFinal", await hostTask("S5 host task resumes", false, newInstall));
        const h1 = await open(H1);
        key("firstHarnessFinal", (await ask(h1, "S6 first harness again")).requests);
        key("firstHarnessFinalList", await look(h1, "S6 list"));
        await h1.quit();
    } else if (order === "A") {
        await prefix();
        toNew();
        step("U update, the second harness keeps its old registration", `another directory: PATH, eidnara daemon stop, ${H1}'s steps whole, ${H2}'s steps without taking the old registration out, eidnara daemon stop`, { stop1: stops(), h1: harnessSteps(H1, true), h2: harnessSteps(H2, false), stop2: stops(), registrations: registrations() });
        const a = await open(H1);
        await ask(a, "M1 first harness (updated) opened, starts the new daemon");
        await a.quit();
        step("M1 daemon", "eidnara daemon status", { status: daemon("status") });
        const m = await open(H2);
        await mixedCorrect(m);
        await m.quit();
        key("taskMixedOldPath", await hostTask("M3 host task resumes, gateway by the old path", false, oldInstall));
        key("taskMixedNewPath", await hostTask("M3 host task resumes, gateway by the new path", false, newInstall));
        said("M4 what the commands say", H2);
        step("C1 the cure the notice names first", "eidnara daemon restart", { restart: daemon("restart"), status: daemon("status") });
        const c = await open(H2);
        key("afterCure", (await ask(c, "C2 second harness again behind the cure")).requests);
        await look(c, "C2 list and status", true);
        await c.quit();
        step("U2 the second harness's steps, whole, a session later", "eidnara daemon stop ; the old registration taken out ; the harness's steps", { stop: stops(), h2: harnessSteps(H2, true), registrations: registrations() });
        await finish(m);
    } else if (order === "B" || order === "Bi") {
        await prefix();
        toNew();
        step("U update, the two stops left out", order === "B" ? "another directory: PATH, each harness's steps whole; no eidnara daemon stop" : "in place: node_modules and the lock file removed, npm install, each harness's steps; no eidnara daemon stop", { status0: daemon("status"), install: order === "Bi" ? inplaceInstall() : "(another directory)", h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations(), status: daemon("status") });
        const m = await open(H2);
        await mixedCorrect(m);
        await m.quit();
        if (order === "B") key("taskMixedOldPath", await hostTask("M3 host task resumes, gateway by the old path", false, oldInstall));
        key("taskMixedNewPath", await hostTask("M3 host task resumes, gateway by the new path", false, newInstall));
        said("M4 what the commands say", H2);
        step("C1 the cure the notice names", "eidnara daemon stop", stops());
        await finish(m);
    } else if (order === "C1") {
        const left = await prefix(true);
        step("U update in place, the first harness's session open", "eidnara daemon stop ; node_modules and the lock file removed, npm install ; eidnara daemon stop ; each harness's steps", { stop1: stops(), install: inplaceInstall(), stop2: stops(), h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations(), status: daemon("status") });
        await retrieveAndCorrect();
        key("taskAfterCorrection", await hostTask("S5 host task resumes", false, newInstall));
        key("leftOpenAsked", (await ask(left, "M5 the session left open is asked")).requests);
        key("leftOpenList", await look(left, "M5 list and status", true));
        step("M5 daemon", "eidnara daemon status", { status: daemon("status") });
        await left.quit();
        key("taskFinal", await hostTask("F4 host task resumes once more", false, newInstall));
        const h1 = await open(H1);
        key("firstHarnessFinal", (await ask(h1, "F5 first harness, a new session")).requests);
        key("firstHarnessFinalList", await look(h1, "F5 list", true));
        await h1.quit();
        const again = await open(H2);
        key("secondHarnessFinal", (await ask(again, "F6 second harness again")).requests);
        await look(again, "F6 list and status", true);
        await again.quit();
    } else if (order === "C2") {
        await prefix();
        const m = await open(H2);
        key("retrieved", (await ask(m, "S3 retrieve; the session then stays open")).requests);
        step("U update in place, the second harness's session open", "eidnara daemon stop ; node_modules and the lock file removed, npm install ; eidnara daemon stop ; each harness's steps", { stop1: stops(), install: inplaceInstall(), stop2: stops(), h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations(), status: daemon("status") });
        key("mixedCorrectionRead", await say(m, "M2 correct in the session left open", CORRECTION, 40_000));
        key("mixedCorrectionListed", await look(m, "M2 list and status", true));
        key("taskMixedNewPath", await hostTask("M3 host task resumes", false, newInstall));
        said("M4 what the commands say", H2);
        await m.quit();
        await finish(m);
    } else if (order === "D") {
        await prefix();
        toNew();
        step("U update, the second harness first", `another directory: PATH, eidnara daemon stop, ${H2}'s steps whole, eidnara daemon stop; ${H1}'s steps a session later`, { stop1: stops(), h2: harnessSteps(H2, true), stop2: stops(), registrations: registrations() });
        await retrieveAndCorrect();
        key("taskAfterCorrection", await hostTask("S5 host task resumes, gateway by the new path", false, newInstall));
        const m = await open(H1);
        key("oldPluginAtNewDaemon", (await ask(m, "M5 first harness (old plugin) at the new daemon")).requests);
        await look(m, "M5 list and status", true);
        await m.quit();
        step("C1 the cure the notice names for an update of a harness", "eidnara daemon stop", stops());
        const r = await open(H1);
        key("oldBuildOnNewStore", (await ask(r, "D1 first harness starts the old daemon on the store the new one wrote")).requests);
        key("oldBuildList", await look(r, "D1 list and status", true));
        await r.quit();
        step("D1 daemon", "eidnara daemon status", { status: daemon("status") });
        key("taskOldDaemonOldPath", await hostTask("D2 host task resumes, gateway by the old path", false, oldInstall));
        key("taskOldDaemonNewPath", await hostTask("D2 host task resumes, gateway by the new path", false, newInstall));
        const x = await open(H2);
        key("newPluginAtOldDaemon", (await ask(x, "D3 second harness (new plugin) at the old daemon")).requests);
        await look(x, "D3 list and status", true);
        await x.quit();
        step("U2 the first harness's steps, whole", "eidnara daemon stop ; the old registration taken out ; the harness's steps ; eidnara daemon stop", { stop1: stops(), h1: harnessSteps(H1, true), stop2: stops(), registrations: registrations() });
        const n = await open(H1);
        key("firstHarnessFinal", (await ask(n, "F5 first harness, a new session")).requests);
        key("firstHarnessFinalList", await look(n, "F5 list", true));
        await n.quit();
        key("taskFinal", await hostTask("F6 host task resumes", false, newInstall));
        const y = await open(H2);
        key("secondHarnessFinal", (await ask(y, "F7 second harness again")).requests);
        await look(y, "F7 list", true);
        await y.quit();
    } else if (order === "E") {
        // The first harness under the old build starts the old daemon; nothing of the story is said yet.
        const warm = await open(H1);
        await warm.prompt("Hello.").catch(() => "");
        await sleep(4_000);
        await warm.quit();
        toNew();
        step("U update, the two stops left out", "another directory: PATH, each harness's steps whole; no eidnara daemon stop", { h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations(), status: daemon("status") });
        const m = await open(H1);
        key("mixedDecisionRead", await say(m, "M1 the decision typed in the mixed state", DECISION, 40_000));
        key("mixedDecisionListed", await look(m, "M1 list and status", true));
        await m.quit();
        step("C1 the cure the notice names", "eidnara daemon stop", stops());
        const h2 = await open(H2);
        key("retrieved", (await ask(h2, "S3 the second harness is asked")).requests);
        key("correctionRead", await say(h2, "S4 the rule as it is now, typed in the second harness", CORRECTION, 60_000));
        key("correctionListed", await look(h2, "S4 list", true));
        await h2.quit();
        key("taskStart", await hostTask("S2 host task starts behind the correction", true, newInstall));
        const again = await open(H1, m);
        key("firstAgain", (await ask(again, "F2 the first harness's session of the mixed state opened again and asked")).requests);
        key("lateDecisionRead", await waitFor(() => readFor(DECISION) > 0, 60_000));
        await sleep(3_000);
        key("listAfterLateDecision", await look(again, "F2 list", true));
        await again.quit();
        key("taskFinal", await hostTask("F4 host task resumes", false, newInstall));
        const y = await open(H2);
        key("secondHarnessFinal", (await ask(y, "F7 second harness, a new session")).requests);
        key("secondHarnessFinalList", await look(y, "F7 list"));
        await y.quit();
    } else if (order === "Ec") {
        const left = await open(H1);
        await left.prompt("Hello.").catch(() => "");
        await sleep(4_000);
        step("U update in place, the first harness's session open", "eidnara daemon stop ; node_modules and the lock file removed, npm install ; eidnara daemon stop ; each harness's steps", { stop1: stops(), install: inplaceInstall(), stop2: stops(), h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations(), status: daemon("status") });
        key("mixedDecisionRead", await say(left, "M1 the decision typed into the session left open", DECISION, 40_000));
        key("mixedDecisionListed", await look(left, "M1 list and status", true));
        await left.quit();
        const h2 = await open(H2);
        key("retrieved", (await ask(h2, "S3 the second harness is asked")).requests);
        key("correctionRead", await say(h2, "S4 the rule as it is now, typed in the second harness", CORRECTION, 60_000));
        key("correctionListed", await look(h2, "S4 list", true));
        await h2.quit();
        key("taskStart", await hostTask("S2 host task starts behind the correction", true, newInstall));
        const again = await open(H1, left);
        key("firstAgain", (await ask(again, "F2 the session left open, opened again and asked")).requests);
        key("lateDecisionRead", await waitFor(() => readFor(DECISION) > 0, 60_000));
        await sleep(3_000);
        key("listAfterLateDecision", await look(again, "F2 list", true));
        await again.quit();
        key("taskFinal", await hostTask("F4 host task resumes", false, newInstall));
        const y = await open(H2);
        key("secondHarnessFinal", (await ask(y, "F7 second harness, a new session")).requests);
        key("secondHarnessFinalList", await look(y, "F7 list"));
        await y.quit();
    } else if (order === "Zi" || order === "Zr") {
        await prefix();
        const update =
            order === "Zi"
                ? { stop1: stops(), install: inplaceInstall(), stop2: stops(), h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations(), status: daemon("status") }
                : { status0: daemon("status"), install: inplaceInstall(), statusBehindTheInstall: daemon("status"), restart: daemon("restart"), status: daemon("status"), h1: harnessSteps(H1, true), h2: harnessSteps(H2, true), registrations: registrations() };
        step(order === "Zi" ? "U update in place, every step" : "U update in place, eidnara daemon restart for the two stops", order === "Zi" ? "eidnara daemon stop ; node_modules and the lock file removed, npm install ; eidnara daemon stop ; each harness's steps" : "node_modules and the lock file removed, npm install ; eidnara daemon restart ; each harness's steps", update);
        await retrieveAndCorrect();
        step("S4 daemon", "eidnara daemon status", { status: daemon("status") });
        key("taskFinal", await hostTask("S5 host task resumes", false, newInstall));
        const h1 = await open(H1);
        key("firstHarnessFinal", (await ask(h1, "S6 first harness again")).requests);
        key("firstHarnessFinalList", await look(h1, "S6 list", true));
        await h1.quit();
    }
    out.ended = now();
    out.totalSecs = secs();
    save();
} catch (error) {
    step("FAILED", "", { error: String((error as Error)?.stack ?? error).slice(0, 1800) });
} finally {
    const stopped = daemon("stop");
    await sleep(500);
    const leftOver = killAll();
    out.cleanup = { stopped: short(stopped, 300), left: short(leftOver, 400) };
    save();
}
process.exit(0);
