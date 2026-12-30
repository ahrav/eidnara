// Seat h312: the walk. bun cells.ts <person> earlier | bun cells.ts <person> cell <n> [<n> ...] | bun cells.ts <person> all
// One cell: a session in which three marked rules are typed, then taken back by one of the harness's own means at one moment.
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homeOf, MODEL, now, OcSession, peerDir, type PeerRecord, peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";
import { Term } from "./term";
import { type Cell, cellsOf, type Kind, marksIn, NEUTRAL, rule, tagOf, value } from "./words";

const person = process.argv[2] as string;
const phase = process.argv[3] as string;
const env = personEnv(person);
const repo = `${homeOf(person)}/work/shop`;
const isPi = tagOf(person) === "p";
const recDir = `${S}/out/rec/${person}`;
mkdirSync(recDir, { recursive: true });
mkdirSync(`${S}/out/cells`, { recursive: true });
const short = (t: string, n = 600): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);
const hold = `${peerDir(person)}/hold`;
const refuse = `${peerDir(person)}/failcapture`;

type Sess = PiSession | OcSession;
const openSession = (label: string, extra = ""): Promise<Sess> => (isPi ? PiSession.open(repo, env, `${recDir}/${label}.jsonl`, extra) : OcSession.open(repo, env, `${recDir}/${label}.jsonl`));
const convo = (label: string): PeerRecord[] => peerRecords(person, label).filter((r) => r.caller === "conversation");

/** Waits until the scripted extractor has named a memory for each of the sentences in this cell's requests. */
async function captured(label: string, sentences: string[], timeoutMs = 90_000): Promise<number> {
    const have = (): number => {
        const text = peerRecords(person, label).filter((r) => r.caller === "memory_capture").map((r) => r.reply?.text ?? "").join("\n");
        return sentences.filter((s) => text.includes(`"content":"${s}"`)).length;
    };
    await waitFor(() => have() === sentences.length, timeoutMs, 300);
    await sleep(2500);
    return have();
}

/** Filler turns until a summary of Eidnara's stands in a request, and one turn more: the fold is applied and the harness went on with it. */
async function fold(s: Sess, label: string, steps: Array<Record<string, unknown>>): Promise<number> {
    let foldedAt = -1;
    const turns: string[] = [];
    for (let turn = 1; turn <= 16; turn++) {
        const from = peerRecords(person, label).length;
        let answer = "";
        try {
            answer = await s.prompt(`Tell me about the topic${turn} module.\nFILL 64 topic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 200)}`;
        }
        await sleep(700);
        const all = peerRecords(person, label).slice(from);
        const requests = all.filter((r) => r.caller === "conversation");
        turns.push(`${turn}:${requests.map((r) => `${r.bytes}b/${r.messages}m/sum${r.marks?.summary ?? 0}`).join("+")}${all.some((r) => r.caller === "history_summarizer") ? "/S" : ""}${answer.startsWith("NO ANSWER") ? "/NOANSWER" : ""}`);
        if (foldedAt < 0 && requests.some((r) => (r.marks?.summary ?? 0) > 0)) foldedAt = turn;
        if (foldedAt > 0 && turn >= foldedAt + 1) break;
    }
    steps.push({ step: "filler until a summary stands in a request, and one turn more", at: now(), foldedAtTurn: foldedAt, turns });
    return foldedAt;
}

/** The earlier rules of every cell, one a message, in one session, read for memory before any cell begins. */
async function earlier(): Promise<void> {
    const wantedCells = process.argv.slice(4).map(Number);
    const label = wantedCells.length > 0 ? `earlier-${wantedCells.join("-")}` : "earlier";
    setCell(person, label);
    rmSync(hold, { force: true });
    const cells = cellsOf(person).filter((c) => (wantedCells.length > 0 ? wantedCells.includes(c.n) : c.moment !== "W" && c.moment !== "M" && c.means !== "tuiundo"));
    const s = await openSession(label);
    const out: Record<string, unknown> = { person, began: new Date().toISOString(), typed: [] as string[] };
    await s.prompt("Hello.");
    for (const c of cells) {
        const line = rule("e", c);
        const answer = await s.prompt(line).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
        (out.typed as string[]).push(`${line} -> ${short(answer, 80)}`);
    }
    out.extractorNamed = await captured(label, cells.map((c) => rule("e", c)));
    out.of = cells.length;
    out.told = s.told.filter((t) => !/^\[setStatus\]/.test(t));
    await s.quit();
    out.ended = new Date().toISOString();
    writeFileSync(`${S}/out/cells/${person}-${label}.json`, JSON.stringify(out, null, 1));
    console.log(`EARLIER-DONE ${person}: the extractor named ${out.extractorNamed} of ${out.of}`);
}

/** The marked words on the active branch of a Pi session file, by the kind of entry that holds them. */
function piShows(file: string): Record<string, string[]> {
    const out: Record<string, string[]> = {};
    if (!file || !existsSync(file)) return { "no-file": [] };
    const entries = readFileSync(file, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l) as { id?: string; parentId?: string | null; type?: string; message?: { role?: string } });
    const byId = new Map(entries.filter((e) => e.id).map((e) => [e.id as string, e]));
    let at = [...entries].reverse().find((e) => e.id);
    for (let guard = 0; at && guard < 100_000; guard++) {
        const kind = at.type === "message" ? `${at.message?.role ?? "?"}-message` : String(at.type);
        const marks = marksIn(JSON.stringify(at));
        if (marks.length > 0) out[kind] = [...new Set([...(out[kind] ?? []), ...marks])].sort();
        at = at.parentId ? byId.get(at.parentId) : undefined;
    }
    return out;
}
/** The marked words in the messages that OpenCode shows of a session: those ahead of a revert point, where one stands. */
async function ocShows(oc: OcSession): Promise<Record<string, string[]>> {
    const info = await oc.info();
    if (!info.startsWith("200")) return { "session-gone": [info.slice(0, 120)] };
    const revertAt = /"revert":\{"messageID":"(msg_[A-Za-z0-9]+)"/.exec(info)?.[1];
    const out: Record<string, string[]> = {};
    for (const m of await oc.messages()) {
        const hidden = revertAt !== undefined && String(m.info?.id) >= revertAt;
        const kind = `${hidden ? "reverted-" : ""}${String(m.info?.role)}-message`;
        const marks = marksIn(JSON.stringify(m.parts ?? []));
        if (marks.length > 0) out[kind] = [...new Set([...(out[kind] ?? []), ...marks])].sort();
    }
    if (revertAt) out["revert-point"] = [revertAt];
    return out;
}

/** A line typed at Pi's terminal and the agent's turn behind it. */
async function termTurn(term: Term, label: string, line: string): Promise<string> {
    const from = convo(label).length;
    await term.type(line, 400);
    await term.type("<ENTER>", 400);
    const came = await waitFor(() => convo(label).length > from, 60_000, 200);
    await sleep(2000);
    return came ? "answered" : "NO REQUEST WENT OUT";
}

async function piTerminal(c: Cell, file: string, steps: Array<Record<string, unknown>>, release: () => void): Promise<void> {
    const rec = `${recDir}/${c.label}.term.jsonl`;
    if (c.means === "delete") {
        const term = Term.open(person, `c${c.nn}`, `pi --model amazon-bedrock/${MODEL}`, rec);
        const up = await term.until(/eidnara: /, 60_000);
        await sleep(1500);
        await term.type("/resume");
        await term.type("<ENTER>", 1500);
        await term.type(`cell${c.nn}`, 1200);
        const picked = term.shot("resume-search");
        await term.type("<CTRL-D>", 1200);
        const asked = term.shot("delete-asked");
        await term.type("<ENTER>", 1500);
        const done = term.shot("delete-done");
        await term.type("<ESC>", 800);
        release();
        steps.push({ step: "Pi's list: /resume, the session's name typed, Ctrl+D, Enter", at: now(), terminalUp: up, picked: short(picked.split("\n").slice(-14).join("\n"), 1500), asked: short(asked.split("\n").slice(-10).join("\n"), 900), done: short(done.split("\n").slice(-10).join("\n"), 900), fileStands: existsSync(file) });
        await term.close();
        return;
    }
    const term = Term.open(person, `c${c.nn}`, `pi --session ${file} --model amazon-bedrock/${MODEL}`, rec);
    const up = await term.until(/eidnara: /, 60_000);
    await sleep(2000);
    await term.type("/tree");
    await term.type("<ENTER>", 1200);
    const tree = await term.until("Session Tree", 10_000);
    await term.type(value("p", c), 1200);
    let cursor = "";
    for (let i = 0; i < 14; i++) {
        cursor = term.screen().split("\n").find((l) => l.includes("›")) ?? "";
        if (cursor.includes("user:") && cursor.includes(value("p", c))) break;
        await term.type("<UP>", 300);
    }
    const searched = term.shot("tree-search");
    await term.type("<ENTER>", 1200);
    const asked = await term.until("Summarize branch?", 6_000);
    if (asked) await term.type("<ENTER>", 1200);
    const moved = await term.until("Navigated to selected point", 15_000);
    const navigated = term.shot("navigated");
    await term.type("<CTRL-C>", 800);
    release();
    steps.push({ step: "Pi's tree: /tree, the value typed into the search, Enter on the user's message, No summary, Ctrl+C to clear the editor", at: now(), terminalUp: up, treeShown: tree, cursor: short(cursor.trim(), 200), summarizeAsked: asked, navigated: moved, searched: short(searched.split("\n").slice(-16).join("\n"), 1800), screen: short(navigated.split("\n").slice(-12).join("\n"), 1500) });
    const lines = c.means === "edit" ? (["r", "s", "u"] as Kind[]).map((k) => rule(k, c)) : [NEUTRAL];
    for (const line of lines) steps.push({ step: "typed at the terminal", at: now(), typed: line, turn: await termTurn(term, c.label, line) });
    steps.push({ step: "the terminal at its end", at: now(), screen: short(term.shot("end").split("\n").slice(-14).join("\n"), 1800) });
    await term.close();
}

async function runCell(c: Cell): Promise<void> {
    const label = c.label;
    setCell(person, label);
    rmSync(hold, { force: true });
    rmSync(refuse, { force: true });
    const steps: Array<Record<string, unknown>> = [];
    const out: Record<string, unknown> = { person, harness: isPi ? "pi" : "opencode", cell: c, began: new Date().toISOString(), steps };
    const save = (): void => writeFileSync(`${S}/out/cells/${person}-${label}.json`, JSON.stringify(out, null, 1));
    const release = (): void => {
        if (existsSync(refuse)) {
            rmSync(refuse, { force: true });
            steps.push({ step: "the provider answers readings for memory again from here on", at: now(), refusedSoFar: peerRecords(person, label).filter((r) => r.caller === "memory_capture-refused").length });
        }
        if (!existsSync(hold)) return;
        rmSync(hold, { force: true });
        steps.push({ step: "the held readings for memory are answered from here on", at: now() });
    };
    let s = await openSession(label);
    const told = (): string[] => s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500));
    try {
        const pi = isPi ? (s as PiSession) : undefined;
        const oc = isPi ? undefined : (s as OcSession);
        let file = pi ? ((await pi.state()).sessionFile ?? "") : "";
        out.session = pi ? file : oc?.id;
        await s.prompt("Hello.");
        await sleep(1500);
        if (c.moment === "A") {
            writeFileSync(hold, "1");
            steps.push({ step: "from here on a reading for memory gets no answer until it is let go", at: now() });
        }
        if (c.moment === "M") {
            // Two turns ahead of the rules: the withdrawal goes back to the first rule, and these stay.
            for (const t of ["early1", "early2"]) steps.push({ step: "a turn ahead of the rules", at: now(), typed: `The ${t} module reads the ledger of area ${t}keep.`, answered: short(await s.prompt(`The ${t} module reads the ledger of area ${t}keep.`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`), 80) });
        }
        if (c.moment === "W") {
            writeFileSync(refuse, "1");
            steps.push({ step: "from here on the provider refuses a reading for memory (403)", at: now() });
        }
        const kinds: Kind[] = ["p", "d", "c"];
        for (const k of kinds) steps.push({ step: `typed: the ${k === "p" ? "preference" : k === "d" ? "decision" : "correction"}`, at: now(), typed: rule(k, c), answered: short(await s.prompt(rule(k, c)).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`), 80) });
        if (c.moment === "W") {
            await sleep(1500);
            steps.push({ step: "the readings for memory were refused and the messages wait", at: now(), refused: peerRecords(person, label).filter((r) => r.caller === "memory_capture-refused").length });
        } else if (c.moment === "A") {
            await sleep(1500);
            steps.push({ step: "readings for memory under way and unanswered", at: now(), requestsHeld: peerRecords(person, label).filter((r) => r.caller === "memory_capture" && marksIn(JSON.stringify(r.body ?? r.cut ?? {})).some((m) => kinds.some((k) => m === value(k, c)))).length });
        } else steps.push({ step: "wait: the three rules read for memory", at: now(), extractorNamed: await captured(label, kinds.map((k) => rule(k, c))), of: 3 });
        if (!isPi && c.means === "revert" && c.moment !== "C") for (const t of ["alpha", "beta"]) await s.prompt(`Tell me about the ${t} module in one line.`);
        if (c.moment === "C" || c.moment === "M") {
            out.foldedAtTurn = await fold(s, label, steps);
            const last = convo(label).at(-1);
            steps.push({ step: "the last request ahead of the withdrawal: where the marked words stand", at: now(), places: last?.places, messages: last?.messages, bytes: last?.bytes });
        }
        if (pi) await pi.rpc("set_session_name", { name: `cell${c.nn}` }).catch(() => undefined);
        out.shownBefore = pi ? piShows(file) : await ocShows(oc as OcSession);
        save();
        const withdrawnAt = peerRecords(person, label).length;
        // ---- the withdrawal, by the harness's own means ----
        if (oc) {
            const ids = { p: await oc.userMessage(value("p", c)), d: await oc.userMessage(value("d", c)), c: await oc.userMessage(value("c", c)) };
            const users = (await oc.messages()).filter((m) => m.info?.role === "user").map((m) => String(m.info?.id)).sort();
            const behind = users.filter((id) => id > String(ids.c));
            const said: string[] = [];
            if (!ids.p || !ids.d || !ids.c) throw new Error(`OpenCode does not list the three messages: ${JSON.stringify(ids)}`);
            if (c.means === "undo" || c.means === "redo" || c.means === "edit") {
                for (const id of [...behind.reverse(), ids.c, ids.d, ids.p]) said.push(short(await oc.revert(id), 60));
                if (c.means === "redo") {
                    out.shownAtUndo = await ocShows(oc);
                    for (const id of [ids.d, ids.c]) said.push(short(await oc.revert(id), 60));
                    said.push(`unrevert: ${short(await oc.unrevert(), 60)}`);
                }
            } else if (c.means === "revert") said.push(short(await oc.revert(ids.p), 60));
            else if (c.means === "fork") said.push(`fork: ${await oc.fork(ids.p)}`);
            else said.push(`delete: ${short(await oc.remove(), 80)}`);
            steps.push({ step: `OpenCode's ${c.means}`, at: now(), messages: ids, userMessagesBehindTheRules: behind.length, serverSaid: said });
            release();
            out.shownAtWithdrawal = await ocShows(oc);
            if (c.means === "edit") for (const k of ["r", "s", "u"] as Kind[]) steps.push({ step: "typed again with another value", at: now(), typed: rule(k, c), answered: short(await oc.prompt(rule(k, c)).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`), 80) });
            else if (c.means !== "delete") steps.push({ step: "the person goes on", at: now(), typed: NEUTRAL, answered: short(await oc.prompt(NEUTRAL).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`), 80) });
            await sleep(c.moment === "A" || c.moment === "W" ? 6000 : 2000);
            out.shownAfter = await ocShows(oc);
        } else if (pi) {
            if (c.means === "fork") {
                const forked = await pi.forkAt(value("p", c));
                file = (await pi.state()).sessionFile ?? "";
                steps.push({ step: "Pi's fork from the preference's message", at: now(), answer: short(JSON.stringify(forked), 300), newFile: file });
                release();
                steps.push({ step: "the person goes on in the fork", at: now(), typed: NEUTRAL, answered: short(await pi.prompt(NEUTRAL).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`), 80) });
                await sleep(c.moment === "A" || c.moment === "W" ? 6000 : 2000);
            } else {
                out.toldInRpc = told();
                await pi.quit();
                await piTerminal(c, file, steps, release);
                await sleep(c.moment === "A" || c.moment === "W" ? 6000 : 1000);
            }
            out.shownAfter = piShows(file);
        }
        const behind = peerRecords(person, label).slice(withdrawnAt);
        const next = behind.find((r) => r.caller === "conversation");
        out.nextRequest = next ? { at: next.at, places: next.places, messages: next.messages, bytes: next.bytes, summaries: next.marks?.summary } : "no request of the conversation behind the withdrawal";
        out.readingsBehind = behind.filter((r) => r.caller === "memory_capture" || r.caller === "late-answer" || r.caller === "statement_change").map((r) => ({ at: r.at, caller: r.caller, held: (r as Record<string, unknown>).held, readerGone: (r as Record<string, unknown>).readerGone, names: marksIn(r.reply?.text ?? ""), replaces: /"replaces"/.test(r.reply?.text ?? "") }));
        out.told = told();
    } catch (error) {
        out.error = String(error).slice(0, 1500);
    } finally {
        release();
        await s.quit().catch(() => undefined);
        out.ended = new Date().toISOString();
        save();
    }
    console.log(`CELL-DONE ${person} ${label} ${out.error ? `ERROR ${String(out.error).slice(0, 200)}` : "ok"} ${now()}`);
}

if (phase === "earlier") await earlier();
else {
    const wanted = process.argv.slice(4).map(Number);
    for (const c of cellsOf(person)) if (phase === "all" || wanted.includes(c.n)) await runCell(c);
}
process.exit(0);
