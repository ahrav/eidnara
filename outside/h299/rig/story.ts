// One story of a name, run by seat h299: bun story.ts <story> <pi|opencode|both> <port>
// Writes <S>/out/<story>-<harness>.json: for each epoch the name in the file, what the person was told, each reader's
// answer by made-up word, and what the stores hold of each word (owner by scope, queue, state).
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerDir, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";
import { scan } from "./scan";
import { type Epoch, STORIES } from "./stories";

const [storyId, harnessArg, portArg] = process.argv.slice(2) as [string, "pi" | "opencode" | "both", string];
const story = STORIES[storyId];
if (!story) throw new Error(`no story ${storyId}`);
const runName = `${storyId}-${harnessArg === "opencode" ? "oc" : harnessArg}${process.env.H299_TAG ?? ""}`;
const lane: Lane = { name: runName, port: Number(portArg) };
const home = `${S}/hl-${runName}`;
const work = `${S}/w/${runName}`;
const folder = `${work}/proj`;
const roots: Record<string, string> = { main: `${S}/d/${runName}`, fresh: `${S}/d/${runName}-f`, copy: `${S}/d/${runName}-c` };
const NAMES = ["alice", "bob", "alice "];
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;

rmSync(home, { recursive: true, force: true });
rmSync(work, { recursive: true, force: true });
for (const r of Object.values(roots)) rmSync(r, { recursive: true, force: true });
mkdirSync(home, { recursive: true });
mkdirSync(folder, { recursive: true });
mkdirSync(roots.main as string, { recursive: true, mode: 0o700 });
mkdirSync(`${S}/out`, { recursive: true });
cpSync(`${S}/h/.config`, `${home}/.config`, { recursive: true });
cpSync(`${S}/h/.pi`, `${home}/.pi`, { recursive: true });
rmSync(`${home}/.pi/agent/sessions`, { recursive: true, force: true });
if (INSTALL !== "i")
    for (const file of [`${home}/.pi/agent/settings.json`, `${home}/.config/opencode/opencode.jsonc`]) writeFileSync(file, readFileSync(file, "utf8").replaceAll("/i/node_modules/", `/${INSTALL}/node_modules/`));

// The scripted model of this run, a child of this process.
rmSync(peerDir(lane), { recursive: true, force: true });
mkdirSync(peerDir(lane), { recursive: true });
const peer: ChildProcess = spawn("/usr/bin/bun", [`${S}/rig/peer.ts`, peerDir(lane), String(lane.port)], { stdio: "ignore" });
if (!(await waitFor(() => existsSync(`${peerDir(lane)}/ready`), 30_000))) throw new Error("the peer did not come up");

let env = personEnv(lane, roots.main as string, home);
run("bash", ["-c", "git init -q -b main . && echo '# walk' > README.md && git add -A && git -c user.name=h299 -c user.email=h299@example.invalid commit -qm first"], env, folder);

function writeUserFile(name: string | null, hold: boolean): void {
    const file: Record<string, unknown> = {
        $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
        history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0", ...(hold ? { disable: true } : {}) },
        memory: { pasted_text: { enabled: false } },
        context_researcher: { disable: true },
        ...(name === null ? {} : { principal: name }),
    };
    writeFileSync(userFile, `${JSON.stringify(file, null, 2)}\n`);
}

const out: Record<string, unknown> = { run: runName, story: storyId, title: story.title, harness: harnessArg, commit: INSTALL === "i" ? "a611e993f" : "a611e993f with the prototype of the seat's branch", started: new Date().toISOString(), epochs: [] as unknown[] };
const epochsOut = out.epochs as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${runName}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 1800): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const marksIn = (text: string): string[] => [...new Set([...text.matchAll(/\bzq\d+[a-z]\d+\b/g)].map((m) => m[0]))].sort();
const allMarks: string[] = [...new Set(story.epochs.flatMap((e) => e.do.filter((a) => /^(c|w|n|q|d|say|mark):/.test(a)).map((a) => (a.startsWith("d:") ? a.split(":")[2] : a.split(":")[1]) as string)))];

type Harness = "pi" | "opencode";
interface Open { harness: Harness; told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; id: string; file?: string; pi?: PiSession; oc?: OcSession }
let open: Open | undefined;
let lastSession: Partial<Record<Harness, { id: string; file?: string }>> = {};
let prevSession: Partial<Record<Harness, { id: string; file?: string }>> = {};

const sessionOf: Record<string, { harness: Harness; id: string; file?: string }> = {};
async function openHarness(harness: Harness, label: string, resume: boolean, from?: string, place: string = folder): Promise<Open> {
    setCell(lane, label);
    const record = `${work}/${label}.jsonl`;
    if (harness === "pi") {
        const pi = await PiSession.open(place, env, record, from && sessionOf[from]?.file ? `--session "${sessionOf[from].file}"` : resume ? "-c" : "");
        const openedLine = readFileSync(record, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
        const state = JSON.parse(openedLine) as { state?: { data?: { sessionId?: string; sessionFile?: string } } };
        const id = state.state?.data?.sessionId ?? "";
        const file = state.state?.data?.sessionFile;
        return { harness, told: pi.told, prompt: (x) => pi.prompt(x), command: async (x) => (await pi.command(x)).join("\n"), quit: () => pi.quit(), id, file, pi };
    }
    const oc = await OcSession.open(place, env, record, from && sessionOf[from] ? sessionOf[from].id : resume ? lastSession.opencode?.id : undefined);
    return { harness, told: oc.told, prompt: (x) => oc.prompt(x), command: (x) => { const [name, ...rest] = x.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), id: oc.id, oc };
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
/** The block of a conversation request: its marks, those on a line that says "(for this user alone)", and the marks of the request outside the block. */
function blockOf(r: PeerRecord | undefined): Record<string, unknown> | null {
    if (!r) return null;
    const { system, talk, tools } = allText(r);
    const whole = `${talk}\n${system}`;
    const memory = /<project-memory>[ \t]*\n[\s\S]*?<\/project-memory>/m.exec(whole)?.[0] ?? "";
    const own = memory.split("\n").filter((l) => l.includes("for this user alone"));
    const outside = `${whole.replace(memory, "")}\n${tools}`;
    return { has: memory.length > 0, marks: marksIn(memory), ownMarks: marksIn(own.join("\n")), outsideMarks: marksIn(outside), text: short(memory, 1500) };
}
const conversation = (label: string): PeerRecord[] => peerRecords(lane, label).filter((r) => r.caller === "conversation");
const extractorHolds = (label: string, mark: string): boolean => peerRecords(lane, label).some((r) => r.caller === "memory_capture" && (r.reply?.text ?? "").includes(mark));
const extractorAsked = (label: string, mark: string): boolean => peerRecords(lane, label).some((r) => r.caller === "memory_capture" && JSON.stringify(r.body?.messages ?? []).includes(mark));
const disk = (root: string) => scan(root, NAMES, allMarks);
const ownerLine = (root: string, mark: string): string => {
    const h = disk(root).held.find((x) => x.mark === mark);
    if (!h) return "-";
    const d = h.decisions.filter((x) => x.id.startsWith("mem_")).map((x) => `${x.owner}${x.live ? "" : "(ended)"}`);
    const j = h.jobs.map((x) => `queue of ${x.queue.slice(9)}: ${x.state}${x.textHolds ? "" : " (text released)"}`);
    return [...d, ...j].join("; ") || "-";
};

async function act(a: string, label: string, root: string, seen: Record<string, unknown>[]): Promise<void> {
    if (!open) throw new Error("no harness is open");
    const [kind, arg = ""] = a.split(":") as [string, string | undefined];
    const t = Date.now();
    const base = { act: a, at: now() };
    if (kind === "c" || kind === "w") {
        const answer = await open.prompt(`We always keep the zqwalk rule ${arg} in mind.`);
        let captured = false;
        if (kind === "c") captured = await waitFor(() => extractorHolds(label, arg), 30_000, 500);
        else await sleep(5_000);
        if (captured) await waitFor(() => disk(root).held.some((h) => h.mark === arg && h.decisions.length > 0), 15_000, 500);
        seen.push({ ...base, answer: short(answer, 200), extractorAsked: extractorAsked(label, arg), extractorAnswered: extractorHolds(label, arg), onDisk: ownerLine(root, arg), ms: Date.now() - t });
    } else if (kind === "d") {
        const mark = a.split(":")[2] as string;
        const answer = await open.prompt(`We always deploy from the ${arg} branch in the zqwalk project ${mark}.`);
        const captured = await waitFor(() => extractorHolds(label, mark), 30_000, 500);
        if (captured) await waitFor(() => disk(root).held.some((h) => h.mark === mark && h.decisions.length > 0), 15_000, 500);
        await sleep(1_500);
        seen.push({ ...base, answer: short(answer, 200), extractorAsked: extractorAsked(label, mark), extractorAnswered: extractorHolds(label, mark), extractorSaid: peerRecords(lane, label).filter((r) => (r.caller === "memory_capture" || r.caller === "statement_change") && (r.reply?.text ?? "").includes(mark)).map((r) => `${r.caller}: ${(r.reply?.text ?? "").slice(0, 400)}`), onDisk: ownerLine(root, mark), ms: Date.now() - t });
    } else if (kind === "q") {
        // A rule typed as the last thing before the harness is closed: no wait for its capture.
        const answer = await open.prompt(`We always keep the zqwalk rule ${arg} in mind.`);
        seen.push({ ...base, answer: short(answer, 200), onDisk: ownerLine(root, arg), ms: Date.now() - t });
    } else if (kind === "newsession") {
        if (open.pi) {
            const state = (await open.pi.newSession()) as { data?: { sessionId?: string; sessionFile?: string } };
            open.id = state.data?.sessionId ?? "";
            open.file = state.data?.sessionFile;
        } else if (open.oc) open.id = await open.oc.newSession();
        prevSession[open.harness] = lastSession[open.harness];
        lastSession[open.harness] = { id: open.id, file: open.file };
        seen.push({ ...base, session: open.id });
    } else if (kind === "n") {
        const answer = await open.prompt(`Record this decision with the memory tool: the zqwalk note ${arg} stands.`);
        await sleep(1_500);
        seen.push({ ...base, answer: short(answer, 500), onDisk: ownerLine(root, arg), ms: Date.now() - t });
    } else if (kind === "say") {
        const answer = await open.prompt(`Please use the zqwalk word ${arg} as the name of this chat only.`);
        seen.push({ ...base, answer: short(answer, 200), ms: Date.now() - t });
    } else if (kind === "status") {
        const text = await open.command("/eidnara-status");
        seen.push({ ...base, status: short(text, 6000), waiting: /(\d+) messages? waits?/.exec(text)?.[1] ?? "0" });
    } else if (kind === "mark") {
        const id = disk(root).held.find((h) => h.mark === arg)?.decisions.find((d) => d.id.startsWith("mem_"))?.id ?? "mem_00000000000000000000000000000000";
        const text = await open.command(`/eidnara-memory-mark mark_stale ${id} --yes`);
        await sleep(1_000);
        seen.push({ ...base, id, answer: short(text, 1500), onDisk: ownerLine(root, arg) });
    } else if (kind === "drop") {
        const text = await open.command("/eidnara-memory-mark drop-waiting --yes");
        await sleep(1_000);
        seen.push({ ...base, answer: short(text, 1500), queues: disk(root).queues });
    } else if (kind === "wait") {
        await sleep(Number(arg) * 1000);
        seen.push({ ...base });
    } else if (kind === "read") {
        const status = await open.command("/eidnara-status");
        let list = await open.command("/eidnara-memory-mark list");
        const pages = Math.min(Number(/page 1 of (\d+)/.exec(list)?.[1] ?? "1"), 6);
        for (let page = 2; page <= pages; page++) list += `\n${await open.command(`/eidnara-memory-mark list ${page}`)}`;
        const search = await open.prompt("Search memory for: zqwalk");
        const named = disk(root).held.flatMap((h) => h.decisions.filter((d) => d.id.startsWith("mem_") && d.owner !== "project").map((d) => d.id));
        const direct = named.length > 0 ? await open.prompt(`Search memory for: ${[...new Set(named)].join(" ")}`) : "(no named row on disk)";
        const requests = conversation(label);
        seen.push({
            ...base,
            status: short(status, 6000),
            waiting: /(\d+) messages? waits?/.exec(status)?.[1] ?? "0",
            listCount: /(\d+) memor(?:y|ies) of/.exec(list)?.[1] ?? (/has no memory to list/.test(list) ? "0" : null),
            memories: /Memories: (\d+)/.exec(status)?.[1] ?? null,
            list: marksIn(list),
            listOwn: marksIn(list.split("\n").filter((l, i, all) => /for this user alone|this user/i.test(`${l} ${all[i + 1] ?? ""}`)).join("\n")),
            listText: short(list, 2500),
            search: marksIn(search),
            searchText: short(search, 1500),
            direct: marksIn(direct),
            directText: short(direct, 1200),
            firstBlock: blockOf(requests[0]),
            lastBlock: blockOf(requests.at(-1)),
        });
    } else if (kind === "del") {
        await del(base, root, seen);
    } else throw new Error(`no such act: ${a}`);
    save();
}

/** The session before this one is deleted as its harness deletes it, and the rows that name it are counted before and behind. */
async function del(base: Record<string, unknown>, root: string, seen: Record<string, unknown>[]): Promise<void> {
    if (!open) return;
    const target = prevSession[open.harness];
    if (!target) {
        seen.push({ ...base, error: "no earlier session to delete" });
        return;
    }
    const count = (): Record<string, unknown> => {
        const s = scan(root, NAMES, [target.id]);
        return { rowsThatNameIt: s.held[0]?.elsewhere ?? {}, memoriesThatNameIt: (s.held[0]?.decisions ?? []).map((d) => `${d.id.slice(0, 12)} ${d.owner}${d.live ? "" : "(ended)"}`), queue: s.queues.filter((q) => q.session === target.id) };
    };
    const before = count();
    const toldFrom = open.told.length;
    let answer = "";
    if (open.harness === "opencode" && open.oc) {
        const response = await fetch(`${open.oc.url}/session/${target.id}`, { method: "DELETE", signal: AbortSignal.timeout(60_000) });
        answer = `DELETE /session/${target.id}: ${response.status} ${(await response.text()).slice(0, 200)}`;
        await sleep(6_000);
    } else if (open.pi && target.file) {
        // Pi's Ctrl+D in /resume removes the session's file; then the product's own command.
        if (existsSync(target.file)) unlinkSync(target.file);
        open.pi.choose = (options) => options.find((o) => o.includes(target.id) || o.includes(target.id.slice(0, 8))) ?? (options[0] as string);
        open.pi.typed = "yes";
        answer = (await open.pi.command("/eidnara-forget", 15_000)).join("\n");
        open.pi.choose = undefined;
        open.pi.typed = undefined;
    }
    seen.push({ ...base, target: target.id, answer: short(answer, 2500), told: open.told.slice(toldFrom), before, behind: count() });
}

function exported(harness: Harness, session: { id: string; file?: string } | undefined): Record<string, unknown> | null {
    if (!session) return null;
    let text = "";
    if (harness === "pi") text = session.file && existsSync(session.file) ? readFileSync(session.file, "utf8") : "";
    else text = run("opencode", ["export", session.id], env, folder, 60_000).out;
    return { bytes: text.length, marks: marksIn(text), holdsBlockTag: text.includes("<project-memory>"), holdsForThisUserAlone: text.includes("for this user alone") };
}

let fileName: string | null = null;
const usedRoots = new Set<string>();
for (const e of story.epochs as Epoch[]) {
    const harness: Harness = e.harness ?? (harnessArg as Harness);
    const label = `${runName}-${e.tag}`;
    if (e.name !== undefined) fileName = e.name;
    const hold = e.hold === true;
    writeUserFile(fileName, hold);
    const rootKey = e.root ?? "main";
    const root = roots[rootKey] as string;
    const rec: Record<string, unknown> = { tag: e.tag, harness, fileName, who: e.who ?? null, hold, session: e.session ?? "new", root: rootKey, started: now(), acts: [] };
    epochsOut.push(rec);
    try {
        if (e.session === "same") {
            if (!open) throw new Error("no session was left open");
            setCell(lane, label);
            if (e.daemon === "restart-under") rec.daemonSaid = short(eidnara(["daemon", "restart"], env, folder).out.trim(), 400);
            env = personEnv(lane, root, home, e.who ? { EIDNARA_WHO: e.who } : {});
        } else {
            if (open) {
                await open.quit();
                open = undefined;
            }
            if (e.daemon !== "keep") for (const used of usedRoots) rec.daemonSaid = short(eidnara(["daemon", "stop"], personEnv(lane, used, home), folder).out.trim(), 300);
            if (rootKey === "copy" && !existsSync(root)) rec.copied = spawnSync("cp", ["-a", roots.main as string, root], { encoding: "utf8" }).status;
            if (rootKey === "fresh") mkdirSync(root, { recursive: true, mode: 0o700 });
            env = personEnv(lane, root, home, e.who ? { EIDNARA_WHO: e.who } : {});
            usedRoots.add(root);
            const resume = e.session === "resume" || (e.session ?? "").startsWith("resume:");
            const place = (e as { place?: string }).place === "other" ? `${work}/proj2` : folder;
            if (place !== folder && !existsSync(place)) {
                mkdirSync(place, { recursive: true });
                run("bash", ["-c", "git init -q -b main . && echo '# other' > README.md && git add -A && git -c user.name=h299 -c user.email=h299@example.invalid commit -qm first"], env, place);
            }
            open = await openHarness(harness, label, resume, (e.session ?? "").startsWith("resume:") ? (e.session as string).slice(7) : undefined, place);
            if (lastSession[harness]?.id !== open.id) prevSession[harness] = lastSession[harness];
            lastSession[harness] = { id: open.id, file: open.file };
        }
        rec.sessionId = open.id;
        sessionOf[e.tag] = { harness, id: open.id, file: open.file };
        const toldFrom = e.session === "same" ? open.told.length : 0;
        for (const a of e.do) await act(a, label, root, rec.acts as Record<string, unknown>[]);
        rec.told = open.told.slice(toldFrom).filter((t) => !t.startsWith("[setStatus]") && !t.startsWith("[notify] ## Eidnara"));
        rec.statusLine = open.told.filter((t) => t.startsWith("[setStatus]")).at(-1) ?? null;
        if (!e.keepOpen) {
            await open.quit();
            open = undefined;
        }
    } catch (error) {
        rec.error = String(error instanceof Error ? (error.stack ?? error.message) : error).slice(0, 2000);
        try {
            await open?.quit();
        } catch {
            /* it was gone */
        }
        open = undefined;
    }
    await sleep(1_000);
    rec.disk = disk(root);
    rec.exported = exported(harness, lastSession[harness]);
    rec.ended = now();
    save();
    console.log(`${now()} [${runName}] ${e.tag} name=${JSON.stringify(fileName)} who=${e.who ?? "-"} hold=${hold}: ${JSON.stringify(rec.acts).slice(0, 600)}`);
}
if (open) await open.quit();
for (const used of usedRoots) eidnara(["daemon", "stop"], personEnv(lane, used, home), folder);
await sleep(1_000);
peer.kill("SIGTERM");
// The case has ended: its data roots go; the records, the peer's log and the sessions' files stay.
for (const r of Object.values(roots)) rmSync(r, { recursive: true, force: true });
rmSync(`${home}/.local`, { recursive: true, force: true });
rmSync(`${home}/.cache`, { recursive: true, force: true });
out.ended = new Date().toISOString();
save();
console.log(`STORY-DONE ${runName} ${now()}`);
process.exit(0);
