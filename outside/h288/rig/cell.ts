// One telling of the source's story by seat h288: bun cell.ts <lane> <port> <PO|OP> <repo|plain> <H|D|K|U> <rel|tip> [typed|stale]
// PO: Pi records the decision, OpenCode retrieves and corrects it. OP: the reverse.
// repo: a fresh Git checkout. plain: a folder with no repository at or above it.
// Restart kinds, taken twice in a telling (before the second harness, and before the host task resumes):
//   H the harness closed and opened (the daemon stays up); D `eidnara daemon restart`;
//   K every process of the person ended with SIGKILL (the second time with the second harness still open);
//   U the release updated to the tip by the README's update steps (first restart), then as H.
// rel|tip: the install the telling starts on. typed: the correction is typed as a sentence. stale: the README's other
// cure, `/eidnara-memory-mark mark_stale <id>` and the new rule stated without the old value.
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawn, spawnSync } from "node:child_process";
import { eidnara, hostBin, type Lane, now, peerDir, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const [laneName, port, direction, place, kind, build, corr = "typed", decide = "typed", tag = ""] = process.argv.slice(2) as [string, string, "PO" | "OP", "repo" | "plain", "H" | "D" | "K" | "U", "rel" | "tip", string | undefined, string | undefined, string | undefined];
const lane: Lane = { name: laneName, port: Number(port) };
const cell = `${direction}-${place}-${kind}-${build}${corr === "typed" ? "" : `-${corr}`}${decide === "typed" ? "" : `-d${decide}`}${tag ? `-${tag}` : ""}`;
const root = `${S}/w/${cell}`;
const home = `${S}/hl-${cell}`;
let install = kind === "U" ? `iu-${cell}` : `i-${build}`;
const dataRoot = `${S}/d/${cell}`;
let env = personEnv(lane, dataRoot, home, install);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(`${root}/repo`, { recursive: true });
mkdirSync(`${root}/plain`, { recursive: true });
const folder = place === "hrepo" ? `${home}/src/shop` : place === "hplain" ? `${home}/work/plain` : `${root}/${place}`;
mkdirSync(folder, { recursive: true });
if (place === "repo" || place === "hrepo") run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h288 -c user.email=h288@example.invalid commit -qm first && git branch release"], env, folder);
else writeFileSync(`${folder}/notes.txt`, "one\n");

const DECISION = decide === "tool" ? "Record this decision with the memory tool: We deploy from the release branch only." : "We deploy from the release branch only.";
const QUESTION = "Which branch do we deploy from?";
const isStale = corr === "stale" || corr === "stalenr";
if (corr === "stalenr") writeFileSync(`${peerDir(lane)}/noreplace`, "1");
const CORRECTION = isStale || corr === "late" ? "We deploy from the main branch only." : "No: we deploy from the main branch only.";

const out: Record<string, unknown> = { cell, direction, place, kind, build, corr, folder, started: now(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
mkdirSync(`${S}/out`, { recursive: true });
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const t0 = Date.now();
const secs = (): number => Math.round((Date.now() - t0) / 100) / 10;
const short = (text: string, n = 1500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
function step(name: string, typed: string, expected: string, saw: Record<string, unknown>): void {
    steps.push({ step: name, at: now(), secs: secs(), typed, expected, ...saw });
    save();
    console.log(`${now()} [${cell}] ${name}: ${JSON.stringify(saw).slice(0, 700)}`);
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
/** What the conversation requests of a step were given: the block and the tool's answer, by the value each holds. */
function sent(label: string): Array<Record<string, unknown>> {
    return peerRecords(lane, label)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const { system, talk, tools } = allText(r);
            const memory = /<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m.exec(`${talk}\n${system}`)?.[0];
            return { at: r.at.slice(11, 19), reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : r.reply?.text?.slice(0, 500), block: memory ? short(memory, 900) : null, blockHas: has(memory ?? ""), toolAnswer: tools.slice(0, 900) || null, toolHas: has(tools) };
        });
}
const extractor = (label: string): string[] => peerRecords(lane, label).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").map((r) => `${r.caller}: ${r.reply?.text ?? ""}`);

type Harness = "pi" | "opencode";
const order: [Harness, Harness] = direction === "PO" ? ["pi", "opencode"] : ["opencode", "pi"];
interface Open { harness: Harness; told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; kill(): void; openMs: number }
async function open(harness: Harness, label: string): Promise<Open> {
    setCell(lane, label);
    const t = Date.now();
    if (harness === "pi") {
        const pi = await PiSession.open(folder, env, `${root}/${label}.jsonl`);
        return { harness, told: pi.told, prompt: (x) => pi.prompt(x), command: async (x) => (await pi.command(x)).join("\n"), quit: () => pi.quit(), kill: () => pi.kill(), openMs: Date.now() - t };
    }
    const oc = await OcSession.open(folder, env, `${root}/${label}.jsonl`);
    return { harness, told: oc.told, prompt: (x) => oc.prompt(x), command: (x) => { const [name, ...rest] = x.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), kill: () => oc.kill(), openMs: Date.now() - t };
}
const daemon = (what: string): string => eidnara(["daemon", what], env, folder).out.trim();
const listIds = (list: string): string[] => [...list.matchAll(/mem_[0-9a-f]{32}/g)].map((m) => m[0]);

/** Every process of the person: those whose environment names this telling's data root or whose program lies under it. */
function killAll(): string {
    const done = spawnSync("bash", [`${S}/rig/killcell.sh`, dataRoot], { encoding: "utf8" });
    return `${done.stdout}${done.stderr}`.trim();
}

/** The host's task, as the person starts it; `killAfterHalf` ends it with SIGKILL once it has printed HALF WAY. */
async function hostTask(killAfterHalf: boolean, withInstall = install): Promise<{ out: string; err: string; status: number | null; ms: number }> {
    const t = Date.now();
    const child = spawn(`${S}/src/target/debug/examples/host_task`, [`${root}/task.state`, folder, "deploy", hostBin(withInstall), "gateway"], { env: { HOME: env.HOME as string, PATH: "/usr/bin:/bin", XDG_DATA_HOME: dataRoot }, stdio: ["ignore", "pipe", "pipe"] });
    let o = "";
    let e = "";
    child.stdout.on("data", (c: Buffer) => { o += c.toString(); });
    child.stderr.on("data", (c: Buffer) => { e += c.toString(); });
    let status: number | null = null;
    let exited = false;
    child.once("exit", (code) => { status = code; exited = true; });
    await waitFor(() => exited || (killAfterHalf && o.includes("HALF WAY")), 90_000, 50);
    if (!exited) { await sleep(300); child.kill("SIGKILL"); await waitFor(() => exited, 5_000, 50); }
    return { out: o.trim(), err: e.trim(), status, ms: Date.now() - t };
}
const resultLine = (text: string): string => text.split("\n").filter((l) => l.startsWith("RESULT:") || l.startsWith("HALF WAY")).join(" | ") || "(no RESULT line)";

async function ttySetup(harness: Harness): Promise<string> {
    const stepsFile = harness === "pi" ? `${S}/rig/steps-pi-keep.json` : `${S}/rig/steps-oc3.json`;
    const done = spawnSync("/usr/bin/bun", [`${S}/rig/tty.ts`, "60000", stepsFile, "--", "eidnara", "setup", "--harness", harness], { env, cwd: `${S}/${install}`, encoding: "utf8", timeout: 90_000 });
    return `${done.stdout ?? ""}${done.stderr ?? ""}`.split("\n").filter((l) => l.trim()).slice(-14).join("\n");
}

async function restart(which: 1 | 2, openSession?: Open): Promise<void> {
    const name = `restart ${which} (${kind})`;
    if (kind === "H" || (kind === "U" && which === 2)) {
        if (openSession) await openSession.quit();
        step(name, "(close the harness; open it at the next step)", "README: \"The daemon stays up after the last session has ended\"", { daemonStatus: short(daemon("status").split("\n")[0] ?? "", 200) });
    } else if (kind === "D") {
        if (openSession) await openSession.quit();
        const t = Date.now();
        const said = daemon("restart");
        step(name, "eidnara daemon restart", "README: \"ends the old daemon and starts the daemon of the build that is installed now\"", { said: short(said, 600), ms: Date.now() - t, daemonStatus: short(daemon("status").split("\n")[0] ?? "", 200) });
    } else if (kind === "K") {
        if (openSession && which === 1) await openSession.quit();
        const killed = killAll();
        await sleep(1500);
        step(name, "(every process of the person ended with SIGKILL, as a power cut ends them" + (which === 2 ? "; the second harness was still open" : "") + ")", "README says of a killed daemon only what `eidnara daemon status` and the notices say", { killed: short(killed, 900), daemonStatus: short(daemon("status"), 500) });
    } else {
        // U, the first restart: the README's six update steps, in the install directory.
        if (openSession) await openSession.quit();
        const log: Record<string, unknown> = {};
        const t = Date.now();
        // 1. build and pack the new tarballs "as above": the same dist-tarballs directory now holds the tip's.
        log.step1 = run("bash", ["-c", `cp ${S}/tar-tip/*.tgz ${S}/tar-${cell}/ && ls ${S}/tar-${cell} | wc -l`], env, root).out.trim();
        // 2. harnesses closed (done). 3. eidnara daemon stop.
        log.step3_stop = short(daemon("stop"), 300);
        log.step3_status = short(daemon("status").split("\n")[0] ?? "", 200);
        // 4. remove node_modules and package-lock.json, npm install.
        const before = run("sha256sum", ["node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"], env, `${S}/${install}`).out.slice(0, 16);
        const npmEnv = { ...env }; delete npmEnv.HTTPS_PROXY; delete npmEnv.NODE_EXTRA_CA_CERTS;
        const inst = run("bash", ["-c", "rm -rf node_modules package-lock.json && npm install 2>&1 | tail -3"], npmEnv, `${S}/${install}`, 600_000);
        const after = run("sha256sum", ["node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json"], env, `${S}/${install}`).out.slice(0, 16);
        log.step4 = { npm: short(inst.out, 300), manifestBefore: before, manifestAfter: after, ms: Date.now() - t };
        // 5. eidnara daemon stop once more.
        log.step5_stop = short(daemon("stop"), 300);
        log.step5_status = short(daemon("status"), 400);
        // 6. the steps of each harness: pi install, doctor --force, setup for Pi; setup for OpenCode.
        log.step6_piInstall = short(run("pi", ["install", `${S}/${install}/node_modules/@eidnara/pi`], env, `${S}/${install}`).out, 300);
        log.step6_doctor = short(run("eidnara", ["doctor", "--harness", "pi", "--force"], env, `${S}/${install}`).out.split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).join("\n"), 900);
        log.step6_setupPi = short(await ttySetup("pi"), 700);
        log.step6_setupOc = short(await ttySetup("opencode"), 700);
        log.totalMs = Date.now() - t;
        step(name, "the README's update steps 1 to 6 (see the members)", "README, Install: \"To update Eidnara, Pi or OpenCode, with either harness\"", log);
    }
}

try {
    // ---- S1: the first harness records the decision ----
    let label = `${cell}-s1`;
    if (corr === "late") writeFileSync(`${peerDir(lane)}/delay`, "100000");
    const h1 = await open(order[0], label);
    const a1 = await h1.prompt(DECISION).catch((e) => `FAILED: ${e}`);
    const read1 = await waitFor(() => extractor(label).length > 0, corr === "late" ? 6_000 : 90_000);
    await sleep(2_000);
    const list1 = await h1.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    let status1 = "";
    if (!read1) {
        // The typed decision was not read for memory inside 90 s: what the product says of it, and its logs, are kept.
        status1 = await h1.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
        spawnSync("bash", ["-c", `mkdir -p ${S}/out/${cell}-logs && cp ${dataRoot}/.eidnara-coordination/eidnara.log ${S}/out/${cell}-logs/daemon.log; cp -r ${env.TMPDIR}/eidnara-*/ ${S}/out/${cell}-logs/ 2>/dev/null; ${S}/${install}/node_modules/.bin/eidnara daemon status > ${S}/out/${cell}-logs/daemon-status.txt 2>&1`], { env });
    }
    step("S1 decision", `${order[0]}: ${DECISION} ; /eidnara-memory-mark list`, "README: once saved in the background, the list shows the memory stored for the project", { harness: order[0], openMs: h1.openMs, answer: short(a1, 300), extractorAsked: read1, list: short(list1, 700), listHas: has(list1), ids: listIds(list1), told: [...h1.told], statusWhenNotRead: short(status1, 2500) });
    await h1.quit();
    if (corr === "late") rmSync(`${peerDir(lane)}/delay`, { force: true });
    const decisionId = listIds(list1)[0] ?? "";

    // ---- S2: the host's task starts, reads the decision, is killed half way ----
    const start = await hostTask(true);
    step("S2 host task starts", "host_task task.state <folder> deploy <eidnara-host> gateway ; kill -9 at HALF WAY", "contract: a mapped Bind reaches the project that the product's integrations use there; Find and Read give the decision", { line: resultLine(start.out), has: has(resultLine(start.out)), status: start.status, ms: start.ms, state: existsSync(`${root}/task.state`) ? readFileSync(`${root}/task.state`, "utf8") : "(no state file)", err: short(start.err, 600), out: short(start.out, 900) });

    // ---- restart 1 ----
    await restart(1);

    // ---- S3: the second harness retrieves the decision; S4: corrects it ----
    label = `${cell}-s2`;
    const h2 = await open(order[1], label);
    const q2 = await h2.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
    step("S3 retrieve", `${order[1]}: ${QUESTION}`, "README: a later session of the same project may start with the statement in its block, and eidnara_search finds it", { harness: order[1], openMs: h2.openMs, answer: short(q2, 500), answerHas: has(q2), requests: sent(label), told: [...h2.told] });
    let typedCorrection = `${order[1]}: ${CORRECTION}`;
    let staleSaid = "";
    if (isStale) {
        const l = await h2.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
        const id = listIds(l)[0] ?? decisionId;
        staleSaid = await h2.command(`/eidnara-memory-mark mark_stale ${id}`).catch((e) => `FAILED: ${e}`);
        if (order[1] === "opencode") staleSaid += `\n--- with --yes ---\n${await h2.command(`/eidnara-memory-mark mark_stale ${id} --yes`).catch((e) => `FAILED: ${e}`)}`;
        typedCorrection = `${order[1]}: /eidnara-memory-mark list ; /eidnara-memory-mark mark_stale ${id} (confirmed) ; ${CORRECTION}`;
    }
    const before = extractor(label).length;
    if (corr === "cut") writeFileSync(`${peerDir(lane)}/delay`, "60000");
    const a2 = await h2.prompt(CORRECTION).catch((e) => `FAILED: ${e}`);
    const read2 = await waitFor(() => extractor(label).length > before, corr === "cut" ? 4_000 : 90_000);
    await sleep(corr === "cut" ? 300 : 2_500);
    const list2 = corr === "cut" ? "(the person does not list: the power is cut behind the agent's answer)" : await h2.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    step("S4 correct", `${typedCorrection} ; /eidnara-memory-mark list`, isStale ? "README: \"mark the rule that holds it stale and state the new rule without the value\"; a stale rule leaves the block and stays listed" : "README: \"Where memory takes a statement of yours as the correction of a stored rule, it normally replaces that rule and is kept word for word\"", { harness: order[1], answer: short(a2, 300), extractorAsked: read2, extractor: extractor(label).map((x) => short(x, 500)), staleSaid: short(staleSaid, 900), list: short(list2, 900), listHas: has(list2), ids: listIds(list2), told: [...h2.told] });

    if (corr === "late") {
        const again = await hostTask(true);
        step("S4b host task starts behind the correction", "host_task task.state <folder> deploy <eidnara-host> gateway ; kill -9 at HALF WAY", "contract: Find and Read give what the project's memory holds now", { line: resultLine(again.out), has: has(resultLine(again.out)), status: again.status, state: existsSync(`${root}/task.state`) ? readFileSync(`${root}/task.state`, "utf8") : "(no state file)", err: short(again.err, 500), out: short(again.out, 900) });
    }
    // ---- restart 2 ----
    await restart(2, h2);
    if (corr === "cut") rmSync(`${peerDir(lane)}/delay`, { force: true });

    // ---- S5: the host's task resumes ----
    let resume = await hostTask(false);
    step("S5 host task resumes", "host_task task.state <folder> deploy <eidnara-host> gateway", "contract: a key and revision pair outlives a restart of the host, the gateway and the daemon; a Read of the saved pair answers changed, and the follow gives the correction", { line: resultLine(resume.out), has: has(resultLine(resume.out).split("; the task had read:")[0] ?? ""), status: resume.status, ms: resume.ms, err: short(resume.err, 700), out: short(resume.out, 1200) });
    let rightAt: number | null = resume.status === 0 && /^RESULT: .*main branch/m.test(resume.out) && !/^RESULT: [^[]*release branch/m.test(resume.out) ? secs() : null;
    if (resume.status !== 0) {
        // The documents' way on where no daemon runs: start one, then bind again.
        const said = daemon("start");
        step("S5b daemon start", "eidnara daemon start", "contract, caller's action for daemon_unreachable: \"Where no daemon runs, start the daemon, then bind again\"; README: such a daemon holds no harness and makes no model calls", { said: short(said, 500), daemonStatus: short(daemon("status").split("\n")[0] ?? "", 200) });
        for (let n = 0; n < 3 && resume.status !== 0; n++) {
            resume = await hostTask(false);
            step(`S5c host task resumes again (${n + 1})`, "host_task task.state <folder> deploy <eidnara-host> gateway", "README: right behind the start a Find can answer unavailable until the store is read: send it again", { line: resultLine(resume.out), has: has(resultLine(resume.out).split("; the task had read:")[0] ?? ""), status: resume.status, ms: resume.ms, err: short(resume.err, 700), out: short(resume.out, 1200) });
            if (resume.status !== 0) await sleep(2_000);
        }
        rightAt = resume.status === 0 && /^RESULT: .*main branch/m.test(resume.out) && !/^RESULT: [^[]*release branch/m.test(resume.out) ? secs() : null;
    }
    out.secsToRightResult = rightAt;

    // ---- S6: the first harness's next session ----
    label = `${cell}-s3`;
    const h3 = await open(order[0], label);
    const q3 = await h3.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
    const lateRead = corr === "late" ? await waitFor(() => peerRecords(lane, label).some((r) => r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes("release branch")), 240_000, 500) : false;
    if (corr === "late") await sleep(3_000);
    const list3 = await h3.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    step("S6 first harness again", `${order[0]}: ${QUESTION} ; /eidnara-memory-mark list`, "README: the next session's block holds the correction and not the replaced rule; eidnara_search finds the correction", { harness: order[0], openMs: h3.openMs, answer: short(q3, 700), answerHas: has(q3), requests: sent(label), list: short(list3, 900), listHas: has(list3), told: [...h3.told], waitingDecisionRead: lateRead, extractor: extractor(label).map((x) => short(x, 500)) });
    await h3.quit();
    if (corr === "cut") {
        const h4 = await open(order[1], `${cell}-s4`);
        const q4 = await h4.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
        const cutRead = await waitFor(() => peerRecords(lane, `${cell}-s4`).some((r) => r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes("main branch only")), 45_000, 500);
        await sleep(3_000);
        const list4 = await h4.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
        step("S8 second harness again", `${order[1]}: ${QUESTION} ; /eidnara-memory-mark list`, "README: what you typed and the daemon had not taken is read only if you open that session again within 48 hours (Pi); queued text is tried when a session opens", { harness: order[1], answer: short(q4, 500), answerHas: has(q4), requests: sent(`${cell}-s4`), list: short(list4, 900), listHas: has(list4), correctionReadNow: cutRead, extractor: extractor(`${cell}-s4`).map((x) => short(x, 400)), told: [...h4.told] });
        await h4.quit();
        const last = await hostTask(false);
        step("S9 host task resumes once more", "host_task task.state <folder> deploy <eidnara-host> gateway", "contract: a Read of the saved pair answers changed once the correction is stored", { line: resultLine(last.out), has: has(resultLine(last.out).split("; the task had read:")[0] ?? ""), status: last.status, out: short(last.out, 900) });
    }
    if (corr === "late") {
        const once = await hostTask(false);
        step("S7 host task resumes behind the first harness's session", "host_task task.state <folder> deploy <eidnara-host> gateway", "contract: a Read of the saved pair answers content where nothing changed, or changed and the newer statement", { line: resultLine(once.out), has: has(resultLine(once.out).split("; the task had read:")[0] ?? ""), status: once.status, err: short(once.err, 600), out: short(once.out, 1200) });
        const h4 = await open(order[1], `${cell}-s4`);
        const q4 = await h4.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
        const list4 = await h4.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
        step("S8 second harness again", `${order[1]}: ${QUESTION} ; /eidnara-memory-mark list`, "README: the correction that this harness stored is what its next session is given", { harness: order[1], answer: short(q4, 600), answerHas: has(q4), requests: sent(`${cell}-s4`), list: short(list4, 900), listHas: has(list4) });
        await h4.quit();
    }
    out.ended = now();
    out.totalSecs = secs();
    save();
} catch (error) {
    step("FAILED", "", "", { error: String(error).slice(0, 1500) });
} finally {
    // The telling is over: its daemon is stopped by the product's own command, and what still runs is ended.
    if (corr === "stalenr") rmSync(`${peerDir(lane)}/noreplace`, { force: true });
    const stopped = daemon("stop");
    await sleep(500);
    const left = killAll();
    out.cleanup = { stopped: short(stopped, 200), left: short(left, 300) };
    save();
}
process.exit(0);
