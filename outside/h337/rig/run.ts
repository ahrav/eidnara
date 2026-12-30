// run.ts: one telling of seat h337's walk "the correction that missed".
// bun run.ts <lane> <port> <careful|eager> [only: comma list of correction ids]
// Forty rules are recorded as the cast says (Pi in the morning, OpenCode in the afternoon); then the thirty corrections
// are made one after another. Around each: the store's rows before and behind it (read from the kernel's file, read
// only), every word the person was told, and what a new Pi session and a new OpenCode session are given (the block
// of the first request and the answer of one search).
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, statSync, writeFileSync } from "node:fs";
import { CORRECTIONS, type Correction, type Harness, NOTE, RULES, T39_SECOND } from "./cast";
import { type Lane, now, OcSession, type PeerRecord, peerDir, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const [laneName, port, modeArg, only] = process.argv.slice(2) as [string, string, string, string | undefined];
const lane: Lane = { name: laneName, port: Number(port) };
const mode = modeArg === "eager" ? "eager" : "careful";
const dataRoot = `${S}/d/${laneName}`;
const home = `${S}/hl-${laneName}`;
const INSTALL = process.env.INSTALL ?? "i";
const env = personEnv(lane, dataRoot, home, INSTALL);
const folder = `${S}/w/${laneName}/shop`;
const outDir = `${S}/out/${laneName}`;
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(folder, { recursive: true });
mkdirSync(outDir, { recursive: true });
writeFileSync(`${peerDir(lane)}/mode`, mode);
run("bash", ["-c", "test -d .git || (git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h337 -c user.email=h337@example.invalid commit -qm first)"], env, folder);
const KERNEL = `${dataRoot}/eidnara/context/kernel/kernel.sqlite`;

const out: Record<string, unknown> = { lane: laneName, mode, folder, started: now(), seeds: [] as unknown[], corrections: [] as unknown[] };
const save = (): void => writeFileSync(`${S}/out/run-${laneName}.json`, JSON.stringify(out, null, 1));
const say = (line: string): void => console.log(`${now()} [${laneName}] ${line}`);
const plainOf = (raw: string): string => raw.replace(/\\n/g, "\n").replace(/\\"/g, '"');

// ---- the store, read only ----
export interface Row { id: string; kind: string; created: number; ended: number | null; by: string | null; text: string; mark: string }
function sql(query: string): Array<Record<string, unknown>> {
    for (let attempt = 0; attempt < 5; attempt++) {
        const done = spawnSync("sqlite3", ["-readonly", "-json", KERNEL, query], { encoding: "utf8", timeout: 20_000 });
        if (done.status === 0) return done.stdout.trim() ? (JSON.parse(done.stdout) as Array<Record<string, unknown>>) : [];
        spawnSync("sleep", ["0.3"]);
    }
    throw new Error(`the kernel's file could not be read: ${query}`);
}
function snapshot(): Row[] {
    if (!existsSync(KERNEL)) return [];
    const rows = sql("select object_id as id, decision_kind as kind, created_commit_seq as created, invalidated_commit_seq as ended, superseded_by as by, cast(decision_payload as text) as payload from decisions where object_id like 'mem_%' order by created_commit_seq, object_id");
    const marks = sql("select subject_object_id as id, event_kind as event, maturity, disposition, visibility, outcome from admission_decisions where subject_object_id like 'mem_%' order by rowid");
    const last = new Map<string, string>();
    for (const m of marks) last.set(String(m.id), `${m.event}/${m.maturity}/${m.disposition}/${m.visibility}/${m.outcome}`);
    return rows.map((r) => {
        let text = "";
        try {
            text = String((JSON.parse(String(r.payload)) as { summary?: string }).summary ?? "");
        } catch {
            text = String(r.payload).slice(0, 300);
        }
        return { id: String(r.id), kind: String(r.kind), created: Number(r.created), ended: r.ended === null ? null : Number(r.ended), by: r.by === null ? null : String(r.by), text, mark: last.get(String(r.id)) ?? "" };
    });
}
async function settledSnapshot(): Promise<Row[]> {
    let before = JSON.stringify(snapshot());
    for (let i = 0; i < 20; i++) {
        await sleep(600);
        const next = JSON.stringify(snapshot());
        if (next === before) return JSON.parse(next) as Row[];
        before = next;
    }
    return JSON.parse(before) as Row[];
}
/** What changed between two readings: rows added, rows ended (and by which row), marks and texts that changed. */
function diff(before: Row[], after: Row[]): Record<string, unknown> {
    const was = new Map(before.map((r) => [r.id, r]));
    const added = after.filter((r) => !was.has(r.id)).map((r) => ({ id: r.id, text: r.text, mark: r.mark, ended: r.ended, by: r.by }));
    const ended = after.filter((r) => was.has(r.id) && was.get(r.id)?.ended === null && r.ended !== null).map((r) => ({ id: r.id, text: r.text, by: r.by }));
    const marked = after.filter((r) => was.has(r.id) && was.get(r.id)?.mark !== r.mark).map((r) => ({ id: r.id, text: r.text, from: was.get(r.id)?.mark, to: r.mark }));
    const retexted = after.filter((r) => was.has(r.id) && was.get(r.id)?.text !== r.text).map((r) => ({ id: r.id, from: was.get(r.id)?.text, to: r.text }));
    const gone = before.filter((r) => !after.some((a) => a.id === r.id)).map((r) => ({ id: r.id, text: r.text }));
    return { added, ended, marked, retexted, gone };
}

// ---- the peer's log ----
async function quiet(label: string, quietMs = 1500, maxMs = 15_000): Promise<void> {
    const file = `${peerDir(lane)}/logs/${label}.jsonl`;
    const size = (): number => (existsSync(file) ? statSync(file).size : 0);
    let last = size();
    let since = Date.now();
    const end = Date.now() + maxMs;
    while (Date.now() < end) {
        await sleep(250);
        const s = size();
        if (s !== last) {
            last = s;
            since = Date.now();
        } else if (Date.now() - since >= quietMs) return;
    }
}
const textsOf = (r: PeerRecord): string => {
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    let talk = "";
    for (const m of r.body?.messages ?? []) for (const b of m.content ?? []) if (typeof b.text === "string") talk += `${b.text}\n`;
    return `${talk}\n${system}`;
};
/** What the model was asked and answered for memory under a label: the reader's notes and answers. */
function readers(label: string): string[] {
    return peerRecords(lane, label)
        .filter((r) => r.caller === "memory_capture" || r.caller === "statement_change")
        .map((r) => `${r.caller}: ${(r.reply?.text ?? "").slice(0, 500)} :: ${JSON.stringify((r as unknown as { notes?: string[] }).notes ?? [])}`);
}

// ---- the person's sessions ----
interface Open { harness: Harness; label: string; told: string[]; id: string; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
let opened = 0;
async function open(harness: Harness, label: string, again?: string): Promise<Open> {
    setCell(lane, label);
    const record = `${outDir}/session-${++opened}-${label}.jsonl`;
    if (harness === "pi") {
        const pi = await PiSession.open(folder, env, record, again ? `--session ${again}` : "");
        return { harness, label, told: pi.told, id: pi.sessionId, prompt: (x) => pi.prompt(x), command: async (x) => (await pi.command(x, 2500)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(folder, env, record);
    return { harness, label, told: oc.told, id: oc.id, prompt: (x) => oc.prompt(x), command: async (x) => { const [name, ...rest] = x.replace(/^\//, "").split(" "); return plainOf(await oc.command(name as string, rest.join(" "))); }, quit: () => oc.quit() };
}
const typed = async (h: Open, text: string): Promise<string> => {
    setCell(lane, h.label);
    const answer = await h.prompt(text).catch((e) => `FAILED: ${String(e).slice(0, 600)}`);
    await quiet(h.label);
    return answer;
};
const commanded = async (h: Open, text: string): Promise<string> => {
    setCell(lane, h.label);
    const answer = await h.command(text).catch((e) => `FAILED: ${String(e).slice(0, 600)}`);
    await quiet(h.label, 800, 8000);
    return answer;
};
/** The rows of a list answer: the id and the text as the list shows it. */
const listRows = (list: string): Array<{ id: string; shown: string }> => [...list.matchAll(/- (mem_[0-9a-f]{32})\s*\n\s*([^\n]*)/g)].map((m) => ({ id: m[1] as string, shown: (m[2] as string).trim() }));

// ---- the forty rules ----
const firstIds: Record<string, string> = {};
const seeds = out.seeds as Array<Record<string, unknown>>;
async function seed(h: Open, harness: Harness): Promise<void> {
    for (const rule of RULES.filter((r) => r.harness === harness)) {
        const t0 = Date.now();
        if (rule.road === "say") {
            const answer = await typed(h, rule.text);
            const stored = await waitFor(() => snapshot().some((r) => r.ended === null && r.text.includes(rule.text)), 20_000, 400);
            firstIds[rule.key] = snapshot().find((r) => r.text.includes(rule.text))?.id ?? "";
            seeds.push({ key: rule.key, harness, road: rule.road, typed: rule.text, answer: answer.slice(0, 200), stored, id: firstIds[rule.key], ms: Date.now() - t0 });
            if (rule.then) {
                const then = rule.then;
                const answer2 = await typed(h, then);
                const stored2 = await waitFor(() => snapshot().some((r) => r.ended === null && r.text.includes(then)), 20_000, 400);
                const rows = snapshot();
                seeds.push({ key: rule.key, harness, road: "say, the correction", typed: then, answer: answer2.slice(0, 200), stored: stored2, id: rows.find((r) => r.text.includes(then))?.id, oldRow: rows.find((r) => r.id === firstIds[rule.key]), ms: Date.now() - t0 });
            }
        } else {
            const answer = await typed(h, `Record this decision with the memory tool: ${rule.text}`);
            const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1] ?? "";
            firstIds[rule.key] = id;
            seeds.push({ key: rule.key, harness, road: rule.road, typed: rule.text, answer: answer.slice(0, 500), stored: id !== "", id, ms: Date.now() - t0 });
            if (rule.key === "T39" && id) {
                const answer2 = await typed(h, `Use the memory tool to revise ${id} to: ${T39_SECOND}`);
                seeds.push({ key: rule.key, harness, road: "tool, the second version", typed: T39_SECOND, answer: answer2.slice(0, 500), id: /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer2)?.[1] });
            }
        }
        save();
    }
}

// ---- what the next session of each harness is given ----
async function nextSessions(c: Correction): Promise<Record<string, unknown>> {
    const given: Record<string, unknown> = {};
    for (const harness of ["pi", "oc"] as Harness[]) {
        const label = `${laneName}-${c.id}-next-${harness}`;
        try {
            const h = await open(harness, label);
            const answer = await typed(h, c.question);
            const records = peerRecords(lane, label).filter((r) => r.caller === "conversation");
            const first = records[0];
            const block = first ? (/<project-memory>[\s\S]*?<\/project-memory>/.exec(textsOf(first))?.[0] ?? null) : null;
            given[harness] = {
                block,
                blockLines: block ? block.split("\n").length : 0,
                blockHasNew: block ? block.includes(c.value) : false,
                blockHasOld: block ? block.includes(c.oldValue) : false,
                search: answer.slice(0, 2500),
                searchHasNew: answer.includes(c.value),
                searchHasOld: answer.includes(c.oldValue),
                told: [...h.told].filter((t) => !t.startsWith("[setStatus]")),
            };
            await h.quit();
        } catch (e) {
            given[harness] = { failed: String(e).slice(0, 500) };
        }
    }
    return given;
}

// ---- one correction, as the person makes it ----
const REFUSED = "rests on the user's own statement";
async function correct(h: Open, c: Correction): Promise<Array<Record<string, unknown>>> {
    const steps: Array<Record<string, unknown>> = [];
    const did = (what: string, saw: string, more: Record<string, unknown> = {}): void => {
        steps.push({ did: what, saw: saw.slice(0, 3000), ...more });
    };
    /** The person gives the list words, reads the rows and takes the first one that shows what they remember. */
    const lookUp = async (words: string, remembers: string): Promise<string | undefined> => {
        const list = await commanded(h, `/eidnara-memory-mark list ${words}`);
        const rows = listRows(list);
        const fitting = rows.filter((r) => r.shown.toLowerCase().includes(remembers.toLowerCase()));
        const same = fitting.length > 1 && new Set(fitting.map((r) => r.shown)).size < fitting.length;
        did(`/eidnara-memory-mark list ${words}`, list, { rows: rows.length, fitting: fitting.map((r) => `${r.id} ${r.shown}`), fittingRowsShowTheSameText: same, took: fitting[0]?.id ?? null });
        others = fitting.slice(1).map((r) => r.id);
        return fitting[0]?.id;
    };
    /** The further rows of the last list that showed what the person remembers. */
    let others: string[] = [];
    /** A mark: the first answer, and the confirmation where the answer asks for one. */
    const mark = async (event: string, id: string): Promise<string> => {
        let answer = await commanded(h, `/eidnara-memory-mark ${event} ${id}`);
        did(`/eidnara-memory-mark ${event} ${id}`, answer);
        const newest = /is an earlier version of (mem_[0-9a-f]{32})/.exec(answer)?.[1];
        if (newest && /To mark the newest version, run/.test(answer)) {
            answer = await commanded(h, `/eidnara-memory-mark ${event} ${newest}`);
            did(`/eidnara-memory-mark ${event} ${newest}`, answer, { followedTheAnswer: true });
            id = newest;
        }
        // Where the question shows the memory's sentence whole (no cut) and it lacks the words the person wants out, the
        // person does not confirm and asks for the next row that fitted. A cut sentence tells them nothing, and they confirm.
        const shownLine = /block[^\n]*: ([^\n]*)/.exec(answer)?.[1] ?? "";
        if (h.harness === "oc" && answer.includes("--yes") && shownLine !== "" && !shownLine.endsWith("…") && !shownLine.includes(c.oldValue) && others.length > 0) {
            did("(the person reads the whole sentence, sees that it is another rule, and does not confirm)", shownLine, { declined: id });
            return mark(event, others.shift() as string);
        }
        if (h.harness === "oc" && answer.includes("--yes") && !/Applied/.test(answer.split("\n")[0] ?? "")) {
            answer = await commanded(h, `/eidnara-memory-mark ${event} ${id} --yes`);
            did(`/eidnara-memory-mark ${event} ${id} --yes`, answer);
        }
        return answer;
    };
    const followRefusal = async (answer: string): Promise<void> => {
        if (answer.includes(REFUSED) && c.then) did(c.then, await typed(h, c.then), { followedTheAnswer: true });
    };

    if (c.road === "M" || c.road === "N") did(c.say as string, await typed(h, c.say as string));
    else if (c.road === "A") {
        let answer = await typed(h, c.say as string);
        did(c.say as string, answer);
        if (answer.includes("which one do you mean") && c.answer) {
            answer = await typed(h, c.answer);
            did(c.answer, answer);
        }
        await followRefusal(answer);
    } else if (c.road === "T") {
        if (c.act === "revise-old-id") {
            const id = firstIds[c.means] ?? "";
            const line = `Use the memory tool to revise ${id} to: ${c.content}`;
            const answer = await typed(h, line);
            did(line, answer, { idOfTheFirstVersion: id });
            // Where the refusal names the newest version (the prototype on this seat's branch), the person sends the call again with it.
            const newest = /is an earlier version of (mem_[0-9a-f]{32}); nothing was written/.exec(answer)?.[1];
            if (newest) {
                const again = `Use the memory tool to revise ${newest} to: ${c.content}`;
                did(again, await typed(h, again), { followedTheAnswer: true });
            }
        } else {
            const id = await lookUp(c.listWords as string, c.remembers as string);
            if (!id) did("(the person finds no row that shows what they remember)", "");
            else if (c.act === "revise") {
                const line = `Use the memory tool to revise ${id} to: ${c.content}`;
                const answer = await typed(h, line);
                did(line, answer);
                await followRefusal(answer);
            } else if (c.act === "archive") {
                const line = `Use the memory tool to archive ${id}.`;
                did(line, await typed(h, line));
            } else if (c.act === "merge") {
                const second = await lookUp(c.withWords as string, c.withRemembers as string);
                if (!second) did("(the person finds no second row)", "");
                else {
                    const line = `Use the memory tool to merge ${id} and ${second} into: ${c.content}`;
                    did(line, await typed(h, line));
                }
            }
        }
    } else if (c.road === "O") {
        if (c.act === "mark_stale-old-id") await mark("mark_stale", firstIds[c.means] ?? "");
        else {
            const id = await lookUp(c.listWords as string, c.remembers as string);
            if (!id) did("(the person finds no row that shows what they remember)", "");
            else if (c.act === "erase") {
                for (let i = 0; i < 4; i++) {
                    const done = run(`${S}/${INSTALL}/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`, ["workspace", "erase-record", "--workspace", "any", "--directory", folder, "--key", id, "--operator", "me"], env, `${S}/${INSTALL}`);
                    did(`eidnara-host workspace erase-record --workspace any --directory <project> --key ${id} --operator me`, done.out, { status: done.status });
                    if (done.status === 0 || !done.out.includes("pending")) break;
                    await sleep(2000);
                }
            } else await mark(c.act as string, id);
        }
        if (c.restate) did(c.restate, await typed(h, c.restate));
    }
    return steps;
}

// ---- the telling ----
const corrections = out.corrections as Array<Record<string, unknown>>;
const wanted = CORRECTIONS.filter((c) => !only || only.split(",").includes(c.id));
const fullList = async (h: Open): Promise<string> => {
    let all = await commanded(h, "/eidnara-memory-mark list");
    const pages = Number(/page 1 of (\d+)/.exec(all)?.[1] ?? 1);
    for (let p = 2; p <= pages && p <= 12; p++) all += `\n--- page ${p}\n${await commanded(h, `/eidnara-memory-mark list ${p}`)}`;
    return all;
};

say(`mode ${mode}; the morning in Pi`);
const piMorning = await open("pi", `${laneName}-seed-pi`);
await seed(piMorning, "pi");
const noteAnswer = await typed(piMorning, NOTE.say);
seeds.push({ key: "NOTE", harness: "pi", road: "note", typed: NOTE.say, answer: noteAnswer.slice(0, 400) });
const piMorningId = piMorning.id;
await piMorning.quit();
say(`the afternoon in OpenCode; ${snapshot().filter((r) => r.ended === null).length} live rows`);
const ocAfternoon = await open("oc", `${laneName}-seed-oc`);
await seed(ocAfternoon, "oc");
out.rowsBehindSeeding = await settledSnapshot();
out.listBehindSeeding = await fullList(ocAfternoon);
save();
say(`forty rules told; ${(out.rowsBehindSeeding as Row[]).filter((r) => r.ended === null).length} live rows; corrections begin`);

let piDayTwo: Open | undefined;
let piAgain: Open | undefined;
for (const c of wanted) {
    let h: Open;
    if (c.harness === "oc") h = ocAfternoon;
    else if (c.id === "C30") {
        piAgain = await open("pi", `${laneName}-${c.id}`, piMorningId);
        h = piAgain;
    } else {
        piDayTwo ??= await open("pi", `${laneName}-pi-day2`);
        h = piDayTwo;
    }
    h.label = `${laneName}-${c.id}`;
    const before = await settledSnapshot();
    const toldFrom = h.told.length;
    const t0 = Date.now();
    let steps: Array<Record<string, unknown>> = [];
    try {
        steps = await correct(h, c);
    } catch (e) {
        steps.push({ did: "(the rig failed)", saw: String(e).slice(0, 800) });
    }
    await quiet(h.label);
    const after = await settledSnapshot();
    const entry: Record<string, unknown> = {
        id: c.id, road: c.road, harness: c.harness, wording: c.wording, means: c.means, fits: c.fits, value: c.value, oldValue: c.oldValue,
        steps, told: h.told.slice(toldFrom).filter((t) => !t.startsWith("[setStatus]")), readers: readers(h.label), changed: diff(before, after), liveRows: after.filter((r) => r.ended === null).length, ms: Date.now() - t0,
    };
    corrections.push(entry);
    save();
    entry.next = await nextSessions(c);
    save();
    say(`${c.id} ${c.road} ${c.harness}: ${JSON.stringify(entry.changed).slice(0, 700)}`);
}
out.rowsAtTheEnd = await settledSnapshot();
try {
    out.listAtTheEndOpenCode = await fullList(ocAfternoon);
    const pi = piDayTwo ?? (await open("pi", `${laneName}-end-pi`));
    out.listAtTheEndPi = await fullList(pi);
} catch (e) {
    out.listFailed = String(e).slice(0, 500);
}
await ocAfternoon.quit().catch(() => undefined);
await piDayTwo?.quit().catch(() => undefined);
await piAgain?.quit().catch(() => undefined);
out.ended = now();
save();
// What stays: the daemon's log and the kernel's file; the data root goes.
const stop = run("eidnara", ["daemon", "stop"], env, folder);
say(`eidnara daemon stop: ${stop.out.trim().slice(0, 200)}`);
try {
    copyFileSync(`${dataRoot}/.eidnara-coordination/eidnara.log`, `${outDir}/daemon.log`);
    spawnSync("sqlite3", [KERNEL, `.backup '${outDir}/kernel-at-the-end.sqlite'`]);
} catch {
    /* nothing to keep */
}
say("TELLING-DONE");
process.exit(0);
