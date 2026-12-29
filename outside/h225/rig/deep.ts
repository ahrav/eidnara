// The probes beside the table: bun deep.ts <lane> <port> <probe> [PO|OP]
// kill: the daemon killed (SIGKILL) with the first session open. p2deep: the folder below the root, every surface's words.
// nocolon: the correction as a person types it, "No: from the main branch.". named: a first person who set a name.
import { mkdirSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, toolMode, waitFor } from "./lib";

const [laneName, port, probe, direction = "PO"] = process.argv.slice(2) as [string, string, string, "PO" | "OP"];
const lane: Lane = { name: laneName, port: Number(port) };
const cell = `x${probe}${direction}`;
const root = `${S}/w/${cell}`;
const person = personEnv(lane, `${S}/d/${cell}`);
mkdirSync(person.XDG_DATA_HOME as string, { recursive: true, mode: 0o700 });
mkdirSync(`${root}/repo/pkg/app`, { recursive: true });
run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && echo 'one' > pkg/app/notes.txt && git add -A && git -c user.name=h225 -c user.email=h225@example.invalid commit -qm first && git branch release"], person, `${root}/repo`);
mkdirSync(`${S}/out`, { recursive: true });
const out = { cell, probe, direction, steps: [] as Array<Record<string, unknown>> };
const steps = out.steps;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const DECISION = "We deploy from the release branch only.";
const QUESTION = "Which branch do we deploy from?";
const CORRECTION = "We deploy from the main branch only.";
const has = (text: string): string => `${/release branch/i.test(text) ? "R" : "-"}${/main branch/i.test(text) ? "M" : "-"}`;
const texts = (r: PeerRecord): { talk: string; tools: string; system: string } => {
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
function sent(label: string, from = 0): Array<Record<string, unknown>> {
    return peerRecords(lane, label)
        .filter((r) => r.caller === "conversation")
        .slice(from)
        .map((r) => {
            const { system, talk, tools } = texts(r);
            const memory = /^<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m.exec(`${talk}\n${system}`)?.[0];
            return { at: r.at.slice(11, 19), reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : r.reply?.text?.slice(0, 900), block: memory ?? null, blockHas: has(memory ?? ""), toolAnswer: tools.slice(-1800) || null, toolHas: has(tools.slice(-1800)) };
        });
}
const count = (label: string): number => peerRecords(lane, label).filter((r) => r.caller === "conversation").length;
const extractor = (label: string): string[] => peerRecords(lane, label).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").map((r) => `${r.caller}: ${r.reply?.text ?? ""}`);
type Harness = "pi" | "opencode";
const order: [Harness, Harness] = direction === "PO" ? ["pi", "opencode"] : ["opencode", "pi"];
interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
async function open(harness: Harness, place: string, label: string, env = person): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(place, env, `${root}/${label}.jsonl`, "--name deploy");
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(place, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit() };
}
/** One typed line in an open session, with what the model was sent for it and what the person was told since. */
async function type(session: Open, label: string, step: string, text: string, more: Record<string, unknown> = {}): Promise<void> {
    setCell(lane, label);
    const from = count(label);
    const toldFrom = session.told.length;
    const t0 = Date.now();
    const answer = await session.prompt(text).catch((e) => `FAILED: ${e}`);
    steps.push({ step, at: now(), typed: text, ms: Date.now() - t0, answer: answer.slice(0, 1200), requests: sent(label, from), told: session.told.slice(toldFrom), ...more });
    save();
}
async function say(session: Open, step: string, command: string): Promise<string> {
    const answer = await session.command(command).catch((e) => `FAILED: ${e}`);
    steps.push({ step, at: now(), typed: command, answer });
    save();
    return answer;
}
async function capture(session: Open, label: string, step: string, text: string): Promise<void> {
    setCell(lane, label);
    const before = extractor(label).length;
    const answer = await session.prompt(text).catch((e) => `FAILED: ${e}`);
    const asked = await waitFor(() => extractor(label).length > before, 60_000);
    await sleep(2_000);
    steps.push({ step, at: now(), typed: text, answer, extractorAsked: asked, extractor: extractor(label).slice(before), told: [...session.told] });
    save();
}
const daemon = (what: string, env = person): string => eidnara(["daemon", what], env, root).out.trim();
const daemonPids = (): string[] =>
    run("/home/tsw/research/outside/rig/findd.sh", [person.XDG_DATA_HOME as string], person, root)
        .out.split("\n")
        .filter((l) => l.includes("eidnara-host serve"))
        .map((l) => l.trim());
async function tools(step: string, directory: string, principal = "me", env = person): Promise<void> {
    const bind = { request_id: "launch", versions: [1], workspace: "ws-h225", principal, host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory, existing_project: true };
    const find = await toolMode(env, bind, [
        { name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } },
        { name: "memory_find", arguments: { query: QUESTION, sources: ["memory"], limit: 8 } },
    ]);
    const results = ((find.answers[0] ?? {}) as { structuredContent?: { results?: Array<{ source: string; key: string; revision: number }> } }).structuredContent?.results ?? [];
    const reads = results.length ? await toolMode(env, bind, results.map((r) => ({ name: "memory_read", arguments: { source: r.source, key: r.key, revision: r.revision } }))) : { answers: [] };
    const read = reads.answers.map((a) => JSON.stringify((a as { structuredContent?: unknown }).structuredContent ?? a));
    steps.push({ step, at: now(), directory, principal, status: find.status, launch: find.log.split("\n")[0]?.slice(0, 300), finds: find.answers.map((a) => JSON.stringify((a as { structuredContent?: unknown }).structuredContent ?? a).slice(0, 500)), reads: read.map((r) => r.slice(0, 700)), has: has(read.join("\n")) });
    save();
}

try {
    if (probe === "kill") {
        const place = `${root}/repo`;
        const h1 = await open(order[0], place, `${cell}-s1`);
        await capture(h1, `${cell}-s1`, "s1 state", DECISION);
        const pids = daemonPids();
        const pid = pids[0]?.split(/\s+/)[0];
        steps.push({ step: "the daemon's process", at: now(), ps: pids.map((l) => l.slice(0, 260)), statusBefore: daemon("status").split("\n").slice(0, 2) });
        if (!pid) throw new Error("no daemon process found by its data root");
        steps.push({ step: "kill -9", at: now(), pid, exit: run("kill", ["-9", pid], person, root).status });
        await sleep(300);
        steps.push({ step: "status behind the kill", at: now(), said: daemon("status").slice(0, 900) });
        // The first request behind the kill, in the session that was open through it.
        await type(h1, `${cell}-s1k`, "s1 open session: the question behind the kill", QUESTION);
        await say(h1, "s1 open session: /eidnara-status behind the kill", "/eidnara-status");
        steps.push({ step: "status behind the open session's question", at: now(), said: daemon("status").slice(0, 600) });
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 new session of the second harness: the question", QUESTION);
        await capture(h2, `${cell}-s2`, "s2 correct", CORRECTION);
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        await type(h1, `${cell}-s1c`, "s1 open session: the question behind the other harness's correction", QUESTION);
        await type(h1, `${cell}-s1c`, "s1 open session: the question once more", QUESTION);
        await h2.quit();
        await h1.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").slice(0, 300) });
    } else if (probe === "p2deep") {
        const place = `${root}/repo/pkg/app`;
        const pi = await open("pi", place, `${cell}-pi1`);
        await capture(pi, `${cell}-pi1`, "Pi below the root: the decision", DECISION);
        await say(pi, "Pi: /eidnara-status", "/eidnara-status");
        await say(pi, "Pi: list", "/eidnara-memory-mark list");
        await pi.quit();
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\n")[0] });
        const oc = await open("opencode", place, `${cell}-oc1`);
        await type(oc, `${cell}-oc1`, "OpenCode below the root: the question", QUESTION);
        const hit = /id=(mem_[0-9a-f]{32})/.exec(JSON.stringify(steps.at(-1)))?.[1] ?? "mem_none";
        await say(oc, "OpenCode: /eidnara-status", "/eidnara-status");
        await say(oc, "OpenCode: list", "/eidnara-memory-mark list");
        await say(oc, "OpenCode: list by the words", "/eidnara-memory-mark list deploy");
        await say(oc, "OpenCode: mark_stale of the id that the search gave", `/eidnara-memory-mark mark_stale ${hit}`);
        await say(oc, "OpenCode: mark_stale --yes of that id", `/eidnara-memory-mark mark_stale ${hit} --yes`);
        await capture(oc, `${cell}-oc1`, "OpenCode below the root: the correction", CORRECTION);
        await say(oc, "OpenCode: list behind the correction", "/eidnara-memory-mark list");
        await type(oc, `${cell}-oc1`, "OpenCode: the question behind its own correction", QUESTION);
        await oc.quit();
        const oc2 = await open("opencode", place, `${cell}-oc2`);
        await type(oc2, `${cell}-oc2`, "OpenCode, a new session below the root: the question", QUESTION);
        await oc2.quit();
        for (const harness of ["opencode", "pi"] as const) steps.push({ step: `eidnara doctor --harness ${harness}, run in the folder`, at: now(), said: eidnara(["doctor", "--harness", harness], person, place).out.slice(0, 5000) });
        await tools("tool mode bound to the folder", place);
        await tools("tool mode bound to the root", `${root}/repo`);
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\n")[0] });
        const pi2 = await open("pi", place, `${cell}-pi2`);
        await type(pi2, `${cell}-pi2`, "Pi below the root, behind the restart: the question", QUESTION);
        await say(pi2, "Pi: list at the end", "/eidnara-memory-mark list");
        await pi2.quit();
        const ocRoot = await open("opencode", `${root}/repo`, `${cell}-oc3`);
        await type(ocRoot, `${cell}-oc3`, "OpenCode at the root: the question", QUESTION);
        await say(ocRoot, "OpenCode at the root: list", "/eidnara-memory-mark list");
        await ocRoot.quit();
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "nocolon") {
        const place = `${root}/repo`;
        const h1 = await open(order[0], place, `${cell}-s1`);
        await capture(h1, `${cell}-s1`, "s1 state", DECISION);
        await h1.quit();
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\n")[0] });
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the question", QUESTION);
        await capture(h2, `${cell}-s2`, "s2 the correction in a person's words", "No: from the main branch.");
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        await h2.quit();
        await tools("tool mode behind the correction", place);
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\n")[0] });
        const h3 = await open(order[0], place, `${cell}-s3`);
        await type(h3, `${cell}-s3`, "s3 the question in the first harness", QUESTION);
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "kill2") {
        // A session that has the block is open while the daemon is killed: what its next requests hold and what it is told.
        const place = `${root}/repo`;
        const h0 = await open(order[0], place, `${cell}-s0`);
        await capture(h0, `${cell}-s0`, "s0 state", DECISION);
        await h0.quit();
        for (const harness of [order[1], order[0]] as const) {
            const s = await open(harness, place, `${cell}-${harness}`);
            await type(s, `${cell}-${harness}`, `${harness}: the question, daemon up`, QUESTION);
            const pids = daemonPids();
            const pid = pids[0]?.split(/\s+/)[0];
            if (!pid) throw new Error("no daemon process found by its data root");
            steps.push({ step: `${harness}: kill -9 of the daemon with the session open`, at: now(), pid, exit: run("kill", ["-9", pid], person, root).status, status: daemon("status").split("\n")[0] });
            await type(s, `${cell}-${harness}`, `${harness}: the question, first request behind the kill`, QUESTION);
            steps.push({ step: `${harness}: daemon status behind that request`, at: now(), said: daemon("status").split("\n").slice(0, 2).join(" / ") });
            await type(s, `${cell}-${harness}`, `${harness}: the question, second request behind the kill`, QUESTION);
            await sleep(3_000);
            await type(s, `${cell}-${harness}`, `${harness}: the question, third request, 3 s later`, QUESTION);
            await say(s, `${harness}: /eidnara-status`, "/eidnara-status");
            await s.quit();
        }
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "v2tools") {
        // A person who named herself, and the tool mode under each version and each name.
        const place = `${root}/repo`;
        const alice = personEnv(lane, person.XDG_DATA_HOME as string, `${S}/h3`);
        const a1 = await open("pi", place, `${cell}-a1`, alice);
        await capture(a1, `${cell}-a1`, "alice states in Pi", DECISION);
        await say(a1, "alice: list", "/eidnara-memory-mark list");
        for (const versions of [[1], [2], [1, 2]])
            for (const principal of ["alice", "me"]) {
                const bind = { request_id: "launch", versions, workspace: "ws-h225", principal, host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: place, existing_project: true };
                const find = await toolMode(alice, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
                steps.push({ step: `tool mode, versions ${JSON.stringify(versions)}, principal ${principal}`, at: now(), status: find.status, launch: find.log.split("\n")[0]?.slice(0, 400), find: JSON.stringify((find.answers[0] as { structuredContent?: unknown })?.structuredContent ?? find.answers[0]).slice(0, 600) });
            }
        await a1.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop", alice).split("\n")[0] });
    } else if (probe === "start" || probe === "restart" || probe === "barestart") {
        const place = `${root}/repo`;
        const bare: Record<string, string> = { HOME: person.HOME as string, PATH: person.PATH as string, TERM: "xterm-256color", LANG: "C.UTF-8", TMPDIR: person.TMPDIR as string, XDG_DATA_HOME: person.XDG_DATA_HOME as string };
        const again = (n: number): void => {
            if (probe === "restart") steps.push({ step: `eidnara daemon restart ${n}`, at: now(), said: eidnara(["daemon", "restart"], person, place).out.slice(0, 700) });
            else {
                steps.push({ step: `eidnara daemon stop ${n}`, at: now(), said: daemon("stop").split("\n")[0] });
                steps.push({ step: `eidnara daemon start ${n}${probe === "barestart" ? " (a shell without the provider's variables)" : ""}`, at: now(), said: eidnara(["daemon", "start"], probe === "barestart" ? bare : person, place).out.slice(0, 900) });
            }
            steps.push({ step: `eidnara daemon status ${n}`, at: now(), said: daemon("status").split("\n").slice(0, 6).join(" / ") });
        };
        const h1 = await open(order[0], place, `${cell}-s1`);
        await capture(h1, `${cell}-s1`, "s1 state", DECISION);
        await h1.quit();
        again(1);
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the question", QUESTION);
        await capture(h2, `${cell}-s2`, "s2 the correction", CORRECTION);
        await say(h2, "s2 /eidnara-status", "/eidnara-status");
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        await h2.quit();
        steps.push({ step: "doctor behind s2", at: now(), said: eidnara(["doctor", "--harness", order[1]], person, place).out.split("\n").filter((l) => /WARN|FAIL|Summary|wait|key|credential/i.test(l)).join("\n").slice(0, 1500) });
        again(2);
        const h3 = await open(order[0], place, `${cell}-s3`);
        await type(h3, `${cell}-s3`, "s3 the question in the first harness", QUESTION);
        await say(h3, "s3 /eidnara-status", "/eidnara-status");
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "p2cure") {
        // Behind the split of the folder below the root: how many statements, where, until every reader agrees.
        const place = `${root}/repo/pkg/app`;
        const first = await open(order[0], place, `${cell}-1`);
        await capture(first, `${cell}-1`, `${order[0]} in the folder: the decision`, DECISION);
        await first.quit();
        const second = await open(order[1], place, `${cell}-2`);
        await capture(second, `${cell}-2`, `${order[1]} in the folder: the correction`, CORRECTION);
        await second.quit();
        const readers = async (n: number): Promise<void> => {
            for (const [harness, where] of [["pi", place], ["opencode", place], ["opencode", `${root}/repo`]] as const) {
                const r = await open(harness, where, `${cell}-r${n}-${harness}-${where === place ? "folder" : "root"}`);
                await type(r, `${cell}-r${n}-${harness}-${where === place ? "folder" : "root"}`, `readers ${n}: ${harness} in the ${where === place ? "folder" : "root"}`, QUESTION);
                await r.quit();
            }
            await tools(`readers ${n}: the tool mode bound to the folder`, place);
        };
        await readers(1);
        // The cure by the product's own hint: the same correction once more, where the other project lists it.
        const cure = order[0] === "pi" ? await open("opencode", `${root}/repo`, `${cell}-cure`) : await open("opencode", place, `${cell}-cure`);
        await capture(cure, `${cell}-cure`, order[0] === "pi" ? "the cure: OpenCode at the root, the correction again" : "the cure: OpenCode in the folder, the correction again", CORRECTION);
        await say(cure, "the cure: list", "/eidnara-memory-mark list");
        await cure.quit();
        await readers(2);
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe.startsWith("quick")) {
        // The decision is typed and the session ended at once, while the summarizer model still reads the message.
        const place = `${root}/repo`;
        const delayFile = `${S}/peer-${lane.name}/delay`;
        writeFileSync(delayFile, "0");
        if (probe !== "quick") {
            // The daemon is up and has served this harness before the decision is typed.
            const warm = await open(order[0], place, `${cell}-s0`);
            await capture(warm, `${cell}-s0`, "s0 an earlier session of the first harness", "Hello.");
            await warm.quit();
        }
        writeFileSync(delayFile, "8000");
        const h1 = await open(order[0], place, `${cell}-s1`);
        await type(h1, `${cell}-s1`, "s1 the decision", DECISION);
        if (probe === "quick3") await sleep(3_000);
        const t0 = Date.now();
        await h1.quit();
        steps.push({ step: probe === "quick3" ? "s1 ended 3 s behind the answer" : "s1 ended right behind the answer", at: now(), quitMs: Date.now() - t0, peer: peerRecords(lane, `${cell}-s1`).filter((r) => r.caller !== "conversation" && r.caller !== "refused-host").map((r) => `${r.at.slice(11, 19)} ${r.caller} ${JSON.stringify((r as unknown as { readerGone?: boolean }).readerGone ?? "")}`) });
        await sleep(9_000);
        writeFileSync(delayFile, "0");
        steps.push({ step: "9 s later", at: now(), peer: peerRecords(lane, `${cell}-s1`).filter((r) => r.caller !== "conversation" && r.caller !== "refused-host").map((r) => `${r.at.slice(11, 19)} ${r.caller} ${JSON.stringify((r as unknown as { readerGone?: boolean }).readerGone ?? "")}`), status: daemon("status").split("\n").filter((l) => /Daemon status|Capture/.test(l)) });
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\n")[0] });
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the question in the second harness", QUESTION);
        await say(h2, "s2 /eidnara-status", "/eidnara-status");
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        steps.push({ step: "daemon status during s2", at: now(), status: daemon("status").split("\n").filter((l) => /Daemon status|Capture/.test(l)) });
        for (const harness of ["pi", "opencode"] as const) steps.push({ step: `eidnara doctor --harness ${harness} during s2`, at: now(), said: eidnara(["doctor", "--harness", harness], person, place).out.split("\n").filter((l) => /WARN|FAIL|Summary|wait|Wait|queue|capture|Capture/.test(l)).join("\n").slice(0, 1800) });
        await capture(h2, `${cell}-s2`, "s2 the correction", CORRECTION);
        await say(h2, "s2 list behind the correction", "/eidnara-memory-mark list");
        await h2.quit();
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\n")[0] });
        if (probe === "quick5") writeFileSync(`${S}/peer-${lane.name}/noreplace`, "1");
        const h3 = await open(order[0], place, `${cell}-s3`);
        setCell(lane, `${cell}-s3`);
        const late = await waitFor(() => extractor(`${cell}-s3`).length > 0, 25_000);
        await sleep(2_000);
        steps.push({ step: "s3 the first harness opened again: what its opening read", at: now(), extractorAsked: late, extractor: extractor(`${cell}-s3`), told: [...h3.told] });
        await type(h3, `${cell}-s3`, "s3 the question in the first harness", QUESTION);
        await sleep(3_000);
        steps.push({ step: "s3 the extractor behind the question", at: now(), extractor: extractor(`${cell}-s3`) });
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await say(h3, "s3 /eidnara-status", "/eidnara-status");
        await h3.quit();
        const h4 = await open(order[1], place, `${cell}-s4`);
        await type(h4, `${cell}-s4`, "s4 the question in the second harness once more", QUESTION);
        await say(h4, "s4 list", "/eidnara-memory-mark list");
        await h4.quit();
        await tools("tool mode at the end", place);
        if (probe === "quick5") run("rm", ["-f", `${S}/peer-${lane.name}/noreplace`], person, root);
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "stale") {
        const place = `${root}/repo`;
        const h1 = await open(order[0], place, `${cell}-s1`);
        await capture(h1, `${cell}-s1`, "s1 state", DECISION);
        await h1.quit();
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\n")[0] });
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the question", QUESTION);
        const id = /(mem_[0-9a-f]{32})/.exec(JSON.stringify(steps.at(-1)))?.[1] ?? "mem_none";
        const first = await say(h2, "s2 mark_stale, first answer", `/eidnara-memory-mark mark_stale ${id}`);
        if (order[1] === "opencode" || /--yes/.test(first)) await say(h2, "s2 mark_stale --yes", `/eidnara-memory-mark mark_stale ${id} --yes`);
        await say(h2, "s2 list behind the mark", "/eidnara-memory-mark list");
        await capture(h2, `${cell}-s2`, "s2 the new rule", CORRECTION);
        await say(h2, "s2 list behind the new rule", "/eidnara-memory-mark list");
        await type(h2, `${cell}-s2`, "s2 the question again, same session", QUESTION);
        await h2.quit();
        await tools("tool mode behind the mark and the new rule", place);
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\n")[0] });
        const h3 = await open(order[0], place, `${cell}-s3`);
        await type(h3, `${cell}-s3`, "s3 the question in the first harness", QUESTION);
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "samequick") {
        // The control of the quick end: one harness alone. Its next session reads what waited before the correction is typed.
        const place = `${root}/repo`;
        const delayFile = `${S}/peer-${lane.name}/delay`;
        writeFileSync(delayFile, "0");
        const warm = await open(order[0], place, `${cell}-s0`);
        await capture(warm, `${cell}-s0`, "s0 an earlier session", "Hello.");
        await warm.quit();
        writeFileSync(delayFile, "8000");
        const h1 = await open(order[0], place, `${cell}-s1`);
        await type(h1, `${cell}-s1`, "s1 the decision", DECISION);
        await h1.quit();
        await sleep(9_000);
        writeFileSync(delayFile, "0");
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\n")[0] });
        const h2 = await open(order[0], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the same harness, new session: the question at once", QUESTION);
        await sleep(3_000);
        steps.push({ step: "s2 what the extractor was asked", at: now(), extractor: extractor(`${cell}-s2`) });
        await type(h2, `${cell}-s2`, "s2 the question again", QUESTION);
        await capture(h2, `${cell}-s2`, "s2 the correction", CORRECTION);
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        await h2.quit();
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\n")[0] });
        const h3 = await open(order[1], place, `${cell}-s3`);
        await type(h3, `${cell}-s3`, "s3 the other harness: the question", QUESTION);
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "wsonly") {
        const place = `${root}/repo`;
        const h1 = await open(order[0], place, `${cell}-s1`);
        await capture(h1, `${cell}-s1`, "s1 state", DECISION);
        for (const versions of [[1], [1, 2]]) {
            const bind = { request_id: "launch", versions, workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"] };
            const find = await toolMode(person, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
            steps.push({ step: `tool mode, a workspace alone, versions ${JSON.stringify(versions)}`, at: now(), status: find.status, launch: find.log.split("\n")[0]?.slice(0, 300), find: JSON.stringify((find.answers[0] as { structuredContent?: unknown })?.structuredContent ?? find.answers[0]).slice(0, 400) });
        }
        await tools("tool mode with the directory", place);
        await h1.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "killmid") {
        const place = `${root}/repo`;
        const delayFile = `${S}/peer-${lane.name}/delay`;
        writeFileSync(delayFile, "0");
        const warm = await open(order[0], place, `${cell}-s0`);
        await capture(warm, `${cell}-s0`, "s0 an earlier session", "Hello.");
        await warm.quit();
        writeFileSync(delayFile, "6000");
        const h1 = await open(order[0], place, `${cell}-s1`);
        await type(h1, `${cell}-s1`, "s1 the decision", DECISION);
        await sleep(1_000);
        const pid = daemonPids()[0]?.split(/\s+/)[0];
        if (!pid) throw new Error("no daemon process found by its data root");
        steps.push({ step: "kill -9 of the daemon, 1 s behind the answer, the model still reading", at: now(), pid, exit: run("kill", ["-9", pid], person, root).status });
        await sleep(8_000);
        writeFileSync(delayFile, "0");
        steps.push({ step: "8 s later, the first session still open", at: now(), peer: peerRecords(lane, `${cell}-s1`).filter((r) => r.caller !== "conversation" && r.caller !== "refused-host").map((r) => `${r.at.slice(11, 19)} ${r.caller} ${JSON.stringify((r as unknown as { readerGone?: boolean }).readerGone ?? "")}`), status: daemon("status").split("\n").filter((l) => /Daemon status|Capture/.test(l)), told: [...h1.told] });
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the second harness, new session: the question", QUESTION);
        await say(h2, "s2 list", "/eidnara-memory-mark list");
        steps.push({ step: "daemon status during s2", at: now(), status: daemon("status").split("\n").filter((l) => /Daemon status|Capture/.test(l)) });
        await type(h1, `${cell}-s1b`, "s1 the open first session: the question", QUESTION);
        await sleep(3_000);
        steps.push({ step: "s1 what the extractor was asked behind that", at: now(), extractor: extractor(`${cell}-s1b`), told: [...h1.told] });
        await say(h1, "s1 list", "/eidnara-memory-mark list");
        await type(h2, `${cell}-s2`, "s2 the second harness: the question again", QUESTION);
        await h2.quit();
        await h1.quit();
        const h3 = await open(order[1], place, `${cell}-s3`);
        await type(h3, `${cell}-s3`, "s3 the second harness, a new session at the end: the question", QUESTION);
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        await h3.quit();
        steps.push({ step: "stop", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "corrquick") {
        const place = `${root}/repo`;
        const delayFile = `${S}/peer-${lane.name}/delay`;
        writeFileSync(delayFile, "0");
        const h1 = await open(order[0], place, `${cell}-s1`);
        await capture(h1, `${cell}-s1`, "s1 the decision, read in time", DECISION);
        await h1.quit();
        steps.push({ step: "stop 1", at: now(), said: daemon("stop").split("\n")[0] });
        const h2 = await open(order[1], place, `${cell}-s2`);
        await type(h2, `${cell}-s2`, "s2 the question", QUESTION);
        await sleep(2_000);
        writeFileSync(delayFile, "8000");
        await type(h2, `${cell}-s2`, "s2 the correction, the session ended right behind the answer", CORRECTION);
        await h2.quit();
        await sleep(9_000);
        writeFileSync(delayFile, "0");
        steps.push({ step: "9 s later", at: now(), status: daemon("status").split("\n").filter((l) => /Daemon status|Capture/.test(l)) });
        steps.push({ step: "stop 2", at: now(), said: daemon("stop").split("\n")[0] });
        const h3 = await open(order[0], place, `${cell}-s3`);
        await type(h3, `${cell}-s3`, "s3 the first harness: the question", QUESTION);
        await say(h3, "s3 /eidnara-status", "/eidnara-status");
        await say(h3, "s3 list", "/eidnara-memory-mark list");
        steps.push({ step: "daemon status during s3", at: now(), status: daemon("status").split("\n").filter((l) => /Daemon status|Capture/.test(l)) });
        await sleep(20_000);
        await type(h3, `${cell}-s3`, "s3 the first harness: the question 20 s later", QUESTION);
        await h3.quit();
        const h4 = await open(order[1], place, `${cell}-s4`);
        await type(h4, `${cell}-s4`, "s4 the second harness opened again: the question", QUESTION);
        await sleep(3_000);
        steps.push({ step: "s4 what the extractor was asked", at: now(), extractor: extractor(`${cell}-s4`) });
        await say(h4, "s4 list", "/eidnara-memory-mark list");
        await h4.quit();
        const h5 = await open(order[0], place, `${cell}-s5`);
        await type(h5, `${cell}-s5`, "s5 the first harness at the end: the question", QUESTION);
        await h5.quit();
        steps.push({ step: "stop 3", at: now(), said: daemon("stop").split("\n")[0] });
    } else if (probe === "named") {
        // The first person named herself before her first session; the second user names himself; one data root.
        const place = `${root}/repo`;
        const alice = personEnv(lane, person.XDG_DATA_HOME as string, `${S}/h3`);
        const bob = personEnv(lane, person.XDG_DATA_HOME as string, `${S}/h2`);
        const a1 = await open(order[0], place, `${cell}-a1`, alice);
        await capture(a1, `${cell}-a1`, "alice states", DECISION);
        await say(a1, "alice: list", "/eidnara-memory-mark list");
        await a1.quit();
        steps.push({ step: "stop 1", at: now(), said: daemon("stop", alice).split("\n")[0] });
        for (const harness of ["pi", "opencode"] as const) {
            const b = await open(harness, place, `${cell}-b-${harness}`, bob);
            await type(b, `${cell}-b-${harness}`, `bob asks in ${harness}`, QUESTION);
            await say(b, `bob: list in ${harness}`, "/eidnara-memory-mark list");
            await say(b, `bob: list by the words in ${harness}`, "/eidnara-memory-mark list deploy");
            await b.quit();
        }
        for (const harness of ["pi", "opencode"] as const) {
            const n = await open(harness, place, `${cell}-n-${harness}`, person);
            await type(n, `${cell}-n-${harness}`, `a person with no name asks in ${harness}`, QUESTION);
            await say(n, `no name: list in ${harness}`, "/eidnara-memory-mark list");
            await n.quit();
        }
        for (const principal of ["bob", "alice", "me"]) await tools(`tool mode as ${principal}`, place, principal, bob);
        steps.push({ step: "stop 2", at: now(), said: daemon("stop", bob).split("\n")[0] });
        const a2 = await open(order[1], place, `${cell}-a2`, alice);
        await type(a2, `${cell}-a2`, "alice asks in the second harness behind the restart", QUESTION);
        await a2.quit();
        steps.push({ step: "stop 3", at: now(), said: daemon("stop", alice).split("\n")[0] });
    }
} catch (error) {
    steps.push({ step: "THE PROBE BROKE", at: now(), error: String(error).slice(0, 3000), status: daemon("status").slice(0, 900) });
    daemon("stop");
}
save();
console.log(`${cell} done ${now()}`);
process.exit(0);
