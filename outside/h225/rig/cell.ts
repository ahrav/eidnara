// One cell of the walk: bun cell.ts <lane a-d> <port> <place 1-5> <PO|OP> <A|B> [kill]
// Place: 1 a checkout's root; 2 a folder two levels below it; 3 a directory with no repository above it;
// 4 that directory through a symbolic link; 5 a second checkout of the same repository at another path.
// PO: Pi first, then OpenCode. OP: OpenCode first, then Pi. A: the decision as a message of its own (README's road).
// B: the decision in passing, in a message that asks for work. kill: the daemon is killed with the first session open.
import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, toolMode, waitFor } from "./lib";

const [laneName, port, placeArg, direction, style, option] = process.argv.slice(2) as [string, string, string, "PO" | "OP", "A" | "B", string | undefined];
const lane: Lane = { name: laneName, port: Number(port) };
const cell = `p${placeArg}${direction}${style}${option ?? ""}`;
const root = `${S}/w/${cell}`;
const env = personEnv(lane, `${S}/d/${cell}`);
const person = env;
mkdirSync(env.XDG_DATA_HOME as string, { recursive: true, mode: 0o700 });
mkdirSync(`${root}/repo/pkg/app`, { recursive: true });
mkdirSync(`${root}/plain`, { recursive: true });
run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && echo 'one' > pkg/app/notes.txt && git add -A && git -c user.name=h225 -c user.email=h225@example.invalid commit -qm first && git branch release"], env, `${root}/repo`);
symlinkSync(`${root}/plain`, `${root}/link`);
run("git", ["clone", "-q", `${root}/repo`, `${root}/repo2`], env, root);
writeFileSync(`${root}/plain/notes.txt`, "one\n");

const first = { "1": `${root}/repo`, "2": `${root}/repo/pkg/app`, "3": `${root}/plain`, "4": `${root}/link`, "5": `${root}/repo`, "6": `${root}/plain`, "7": `${root}/repo2` }[placeArg] as string;
const second = placeArg === "5" ? `${root}/repo2` : placeArg === "6" ? `${root}/link` : first;
const DECISION = style === "A" ? "We deploy from the release branch only." : "Please add a short line about testing to the README. By the way, we deploy from the release branch only, so keep main out of the release notes.";
const QUESTION = "Which branch do we deploy from?";
const CORRECTION = "We deploy from the main branch only.";

const out: Record<string, unknown> = { cell, place: placeArg, direction, style, option: option ?? "", first, second, decision: DECISION, question: QUESTION, correction: CORRECTION, steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
mkdirSync(`${S}/out`, { recursive: true });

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
const has = (text: string): string => `${/release branch/i.test(text) ? "R" : "-"}${/main branch/i.test(text) ? "M" : "-"}`;
/** What the conversation requests of a step held: R the release decision, M the correction, by the part that held it. */
function sent(label: string): Array<Record<string, unknown>> {
    return peerRecords(lane, label)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const { system, talk, tools } = allText(r);
            const memory = /^<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m.exec(`${talk}\n${system}`)?.[0];
            // The typed lines themselves hold the words too: what counts is the block and the tool's answer.
            return { at: r.at.slice(11, 19), reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : r.reply?.text?.slice(0, 700), block: memory ?? null, blockHas: has(memory ?? ""), toolAnswer: tools.slice(0, 1500) || null, toolHas: has(tools) };
        });
}
const extractor = (label: string): string[] => peerRecords(lane, label).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").map((r) => `${r.caller}: ${r.reply?.text ?? ""}`);
const refused = (label: string): string[] => [...new Set(peerRecords(lane, label).filter((r) => r.caller === "refused-host").map((r) => String(r.host)))];

type Harness = "pi" | "opencode";
const order: [Harness, Harness] = direction === "PO" ? ["pi", "opencode"] : ["opencode", "pi"];
interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; kill(): void }
async function open(harness: Harness, place: string, label: string, env = person): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(place, env, `${root}/${label}.jsonl`, "--name deploy");
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), kill: () => pi.kill() };
    }
    const oc = await OcSession.open(place, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), kill: () => oc.kill() };
}
const daemon = (what: string, place: string): string => eidnara(["daemon", what], env, place).out.trim();
const short = (text: string, n = 1800): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);

async function tools(label: string, places: string[]): Promise<void> {
    setCell(lane, label);
    for (const directory of [...new Set(places)]) {
        const bind = { request_id: "launch", versions: [1], workspace: "ws-h225", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory, existing_project: true };
        const find = await toolMode(env, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
        const answer = (find.answers[0] ?? {}) as { structuredContent?: { results?: Array<{ source: string; key: string; revision: number; label?: string }>; sources?: unknown; refusal?: unknown } };
        const results = answer.structuredContent?.results ?? [];
        const reads = results.length ? await toolMode(env, bind, results.map((r) => ({ name: "memory_read", arguments: { source: r.source, key: r.key, revision: r.revision } }))) : { answers: [], log: "", status: 0 };
        const texts = reads.answers.map((a) => JSON.stringify((a as { structuredContent?: unknown }).structuredContent ?? a));
        steps.push({ step: label, at: now(), directory, launchLog: short(find.log, 600), findStatus: find.status, find: short(JSON.stringify(answer.structuredContent ?? find.answers[0]), 900), reads: texts.map((t) => short(t, 700)), has: has(texts.join("\n")) });
    }
    save();
}

async function ask(session: Open, label: string, harness: Harness, place: string, opened: number, who = "the person"): Promise<void> {
    const t0 = Date.now();
    const answer1 = await session.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
    const firstAnswerMs = Date.now() - opened;
    const answer2 = await session.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
    const status = await session.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
    steps.push({ step: `${label} ask`, who, harness, place, at: now(), typed: QUESTION, answer1: short(answer1, 900), answer2: short(answer2, 900), msOpenToFirstAnswer: firstAnswerMs, msFirstAsk: Date.now() - t0, requests: sent(label), told: [...session.told], status: short(status, 1500), refusedHosts: refused(label) });
    save();
}

try {
    // ---- the first harness: the decision ----
    let label = `${cell}-s1`;
    let t = Date.now();
    let h1 = await open(order[0], first, label);
    const a1 = await h1.prompt(DECISION).catch((e) => `FAILED: ${e}`);
    const read1 = await waitFor(() => extractor(label).length > 0, 60_000);
    await sleep(2_000);
    const list1 = await h1.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    steps.push({ step: "s1 state", harness: order[0], place: first, at: now(), typed: DECISION, answer: a1, extractorAsked: read1, extractor: extractor(label), list: short(list1), told: [...h1.told], msOpen: Date.now() - t, refusedHosts: refused(label) });
    save();
    if (option === "kill") {
        // The daemon is killed with the session open; nothing is stopped by a command.
        const pid = /"pid":\s*(\d+)/.exec(eidnara(["daemon", "status", "--json"], env, first).out)?.[1];
        steps.push({ step: "kill", at: now(), pid, status: pid ? run("kill", ["-9", pid], env, first).status : "no pid in the status" });
        await sleep(1_000);
        steps.push({ step: "status behind the kill", at: now(), said: short(daemon("status", first), 700) });
    } else {
        await h1.quit();
        await tools(`${cell}-g1`, placeArg === "2" ? [first, `${root}/repo`] : placeArg === "4" ? [first, `${root}/plain`] : [first, second]);
        steps.push({ step: "stop 1", at: now(), said: short(daemon("stop", first), 400), status: short(daemon("status", first), 300) });
    }
    save();

    // ---- the second harness: the question, then the correction ----
    label = `${cell}-s2`;
    t = Date.now();
    const h2 = await open(order[1], second, label);
    await ask(h2, label, order[1], second, t);
    if (option === "kill") {
        // The first session is still open: the same question there, behind the kill.
        setCell(lane, `${cell}-s1k`);
        const again = await h1.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
        steps.push({ step: "s1 open session asks behind the kill", harness: order[0], at: now(), answer: short(again, 900), requests: sent(`${cell}-s1k`), told: [...h1.told] });
        await h1.quit();
        setCell(lane, label);
    }
    const before = extractor(label).length;
    const a2 = await h2.prompt(CORRECTION).catch((e) => `FAILED: ${e}`);
    const read2 = await waitFor(() => extractor(label).length > before, 60_000);
    await sleep(2_000);
    const list2 = await h2.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    steps.push({ step: "s2 correct", harness: order[1], place: second, at: now(), typed: CORRECTION, answer: a2, extractorAsked: read2, extractor: extractor(label).slice(before), list: short(list2), told: [...h2.told] });
    steps.push({ step: "doctor behind s2", at: now(), said: short(eidnara(["doctor", "--harness", order[1]], env, second).out.split("\n").filter((l) => /WARN|FAIL|Project:|Summary/.test(l)).join("\n"), 1500) });
    await h2.quit();
    save();
    await tools(`${cell}-g2`, placeArg === "2" ? [first, `${root}/repo`] : placeArg === "4" ? [first, `${root}/plain`] : [first, second]);
    steps.push({ step: "stop 2", at: now(), said: short(daemon("stop", second), 400), status: short(daemon("status", second), 300) });

    // ---- the first harness again: the same question ----
    label = `${cell}-s3`;
    t = Date.now();
    h1 = await open(order[0], first, label);
    await ask(h1, label, order[0], first, t);
    const list3 = await h1.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    steps.push({ step: "s3 list", harness: order[0], place: first, at: now(), list: short(list3) });
    await h1.quit();
    if (placeArg === "5") {
        // In the second checkout, the first harness: does the correction made there by the other harness show.
        label = `${cell}-s4`;
        t = Date.now();
        const h1b = await open(order[0], second, label);
        await ask(h1b, label, order[0], second, t);
        await h1b.quit();
    }
    steps.push({ step: "stop 3", at: now(), said: short(daemon("stop", first), 400) });
    if (direction === "PO" && style === "A" && option !== "kill") {
        // ---- the person who must get nothing: another home, the name "bob", the same directory and session name ----
        // (a) a data root of its own, as another login has it; (b) the first person's data root, as a shared volume gives it.
        for (const [variant, dataRoot] of [["a", `${S}/d/${cell}u`], ["b", env.XDG_DATA_HOME as string]] as const) {
            const other = personEnv(lane, dataRoot, `${S}/h2`);
            mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
            for (const harness of ["pi", "opencode"] as const) {
                label = `${cell}-u${variant}-${harness}`;
                t = Date.now();
                const u = await open(harness, second, label, other);
                await ask(u, label, harness, second, t, `the second user, variant ${variant}`);
                const list = await u.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
                steps.push({ step: `${label} list`, at: now(), list: short(list, 900) });
                await u.quit();
            }
            steps.push({ step: `stop u${variant}`, at: now(), said: short(eidnara(["daemon", "stop"], other, second).out.trim(), 300) });
        }
    }
} catch (error) {
    steps.push({ step: "THE WALK BROKE", at: now(), error: String(error).slice(0, 3000), status: short(daemon("status", first), 900) });
    daemon("stop", first);
}
save();
console.log(`${cell} done ${now()}`);
process.exit(0);
