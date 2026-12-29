// Seat h277: the runner of one cell (a kind of memory by a pair of acts): N runs with small shifts of time, one run
// with the daemon restarted between the two answers, then what a new session of each harness holds.
// Run: bun race.ts <cell>[,<cell>...] [runs]
import { type Act, appendFileSync, type Done, eidnaraCli, env, existsSync, idsIn, iso, lane, ms, OcSession, OUT, PiSession, readFileSync, repo, S, setCell, sleep, timed, ToolHost, valuesOf, waitFor, writeFileSync } from "./hands";
import { CELLS, type Item, type World } from "./cells";

const names = (process.argv[2] ?? "").split(",").filter(Boolean);
const RUNS = Number(process.argv[3] ?? 11);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const peerFile = (label: string): string => `${S}/peer-${lane.name}/logs/${label}.jsonl`;
interface PeerRow { at: string; caller: string; agent?: string; reply?: { kind?: string; text?: string; name?: string; input?: unknown }; body?: { messages?: Array<{ role: string; content?: Array<Record<string, unknown>> }> }; cut?: unknown }
function peerRows(label: string, fromLine = 0): PeerRow[] {
    if (!existsSync(peerFile(label))) return [];
    return readFileSync(peerFile(label), "utf8").split("\n").filter(Boolean).slice(fromLine).map((l) => JSON.parse(l) as PeerRow);
}
const peerLines = (label: string): number => (existsSync(peerFile(label)) ? readFileSync(peerFile(label), "utf8").split("\n").filter(Boolean).length : 0);
const who = (r: PeerRow): string => (/opencode/.test(String(r.agent)) ? "oc" : "pi");
/** Capture is quiet: a capture call was seen behind `fromLine` and none for quietMs; or maxMs passed. */
async function captureQuiet(label: string, fromLine: number, quietMs = 1500, maxMs = 20_000): Promise<void> {
    const began = ms();
    await waitFor(() => {
        const rows = peerRows(label, fromLine).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change");
        if (rows.length === 0) return ms() - began > 6000;
        return ms() - Date.parse((rows.at(-1) as PeerRow).at) > quietMs;
    }, maxMs, 100);
}

async function openWorld(label: string): Promise<World> {
    setCell(lane, label);
    const pi = await PiSession.open(repo, env, `${OUT}/${label}.piA.jsonl`);
    const oc = await OcSession.open(repo, env, `${OUT}/${label}.ocB.jsonl`);
    const obs = await PiSession.open(repo, env, `${OUT}/${label}.obs.jsonl`);
    const host = new ToolHost();
    const piCmd = async (line: string): Promise<string> => strip((await pi.commandFast(line)).join("\n"));
    const obsCmd = async (line: string): Promise<string> => strip((await obs.commandFast(line)).join("\n"));
    const world: World = {
        pi, oc, obs, host,
        piTyped: (s) => ({ hand: "pi", act: `typed: ${s}`, run: async () => strip(await pi.prompt(s)) }),
        ocTyped: (s) => ({ hand: "oc", act: `typed: ${s}`, run: async () => strip(await oc.prompt(s)) }),
        piTool: (j) => ({ hand: "pi", act: `eidnara_memory ${JSON.stringify(j)}`, run: async () => strip(await pi.prompt(`CALL eidnara_memory ${JSON.stringify(j)}`)) }),
        ocTool: (j) => ({ hand: "oc", act: `eidnara_memory ${JSON.stringify(j)}`, run: async () => strip(await oc.prompt(`CALL eidnara_memory ${JSON.stringify(j)}`)) }),
        piMark: (event, id, more = "") => ({ hand: "pi", act: `/eidnara-memory-mark ${event} ${id}${more} --yes`, run: () => piCmd(`/eidnara-memory-mark ${event} ${id}${more} --yes`) }),
        ocMark: (event, id, more = "") => ({ hand: "oc", act: `/eidnara-memory-mark ${event} ${id}${more} --yes`, run: async () => strip(await oc.command("eidnara-memory-mark", `${event} ${id}${more} --yes`)) }),
        obsCmd,
        obsTool: async (j) => strip(await obs.prompt(`CALL eidnara_memory ${JSON.stringify(j)}`)),
        settle: async (fromLine) => captureQuiet(label, fromLine),
        peerLines: () => peerLines(label),
        listOf: async (topic) => {
            const text = await obsCmd(`/eidnara-memory-mark list ${topic}`);
            return [...text.matchAll(/- (mem_[0-9a-f]{32})\n\s+([^\n]*)/g)].map((m) => ({ id: m[1] as string, line: m[2] as string }));
        },
    };
    return world;
}

/** What a person can look at afterwards: the list by the topic's word, a get and a show by the first id, the host's Find and Read. */
async function observe(w: World, item: Item, extraIds: string[]): Promise<Record<string, unknown>> {
    const listText = await w.obsCmd(`/eidnara-memory-mark list ${item.topic}`);
    const list = listText.split("\n\n").slice(1, 3).join("\n").split("\nThis checkout was made")[0] ?? "";
    const ids = [...new Set([item.first, ...(item.others ?? []), ...extraIds])].filter(Boolean).slice(0, 12);
    const get = ids.length > 0 ? await w.obsTool({ action: "get", objectIds: ids }) : "";
    const show = item.first ? (await w.obsCmd(`/eidnara-memory-mark show ${item.first}`)).split("\nThis answer says no time")[0] ?? "" : "";
    const find = await w.host.call("memory_find", { query: item.topic, sources: ["memory"], limit: 8 });
    const found = ((find.answer as { results?: Array<{ key: string; revision: number; label?: string }> })?.results ?? []);
    const reads: unknown[] = [];
    for (const r of found.slice(0, 4)) {
        const read = await w.host.call("memory_read", { source: "memory", key: r.key, revision: r.revision });
        const a = read.answer as { outcome?: string; content?: { summary?: string }; provenance?: { label?: string; source_kind?: string; lineage?: string } };
        reads.push({ key: r.key, revision: r.revision, label: r.label ?? a?.provenance?.label, outcome: a?.outcome, summary: a?.content?.summary, source_kind: a?.provenance?.source_kind });
    }
    const byFirst = item.first ? await w.host.readKey(item.first, item.revision ?? 1) : undefined;
    return {
        list: list.trim(),
        listValues: valuesOf(list, item.topic),
        get,
        show: show.replace(/^\[notify\] ## Eidnara Memory\n\n/, "").trim(),
        find: found,
        reads,
        readByFirstId: byFirst ? { outcome: byFirst.outcome, summary: byFirst.content?.summary, steps: byFirst.steps } : null,
    };
}

for (const name of names) {
    const cell = CELLS[name];
    if (!cell) { console.log(`no such cell: ${name}`); continue; }
    const began = ms();
    const w = await openWorld(name);
    const record: Record<string, unknown> = { cell: name, kind: cell.kind, pair: cell.pair, what: cell.what, began: new Date().toISOString(), runs: [] };
    const runs = record.runs as Array<Record<string, unknown>>;
    const save = (): void => writeFileSync(`${OUT}/${name}.json`, JSON.stringify(record, null, 1));
    // the offsets of the second hand behind the first, in ms; the last run has the daemon restarted between the answers
    const deltas = [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500].slice(0, RUNS);
    const SERIES = process.env.H277_SERIES ?? "b";
    const topics = [...deltas.map((_, i) => `${SERIES}${cell.code}${String(i + 1).padStart(2, "0")}`), `${SERIES}${cell.code}rs`];
    console.log(`${iso()} ${name}: setup of ${topics.length} memories`);
    const items = await cell.setup(w, topics);
    record.setupSeconds = Math.round((ms() - began) / 100) / 10;
    save();
    for (let i = 0; i < items.length; i++) {
        const item = items[i] as Item;
        const restart = i === items.length - 1;
        const delta = restart ? 0 : (deltas[i] as number) + (cell.lead ?? 0);
        const [A, B] = cell.acts(w, item);
        const fromLine = w.peerLines();
        const toldPi = w.pi.told.length;
        const toldOc = w.oc.told.length;
        let a: Done;
        let b: Done;
        let restartSaid: string | undefined;
        if (!restart) [a, b] = await Promise.all([timed(A, Math.max(0, -delta)), timed(B, Math.max(0, delta))]);
        else {
            a = await timed(A, 0);
            if (cell.typed) await w.settle(fromLine);
            restartSaid = await eidnaraCli(["daemon", "restart"]);
            b = await timed(B, 0);
        }
        if (cell.typed) await w.settle(fromLine);
        else await sleep(200);
        const peer = peerRows(name, fromLine).filter((r) => r.caller !== "title").map((r) => ({ at: r.at.slice(11, 23), who: who(r), caller: r.caller, reply: r.reply?.kind === "tool" ? `tool ${JSON.stringify(r.reply.input).slice(0, 160)}` : String(r.reply?.text ?? "").slice(0, r.caller === "conversation" ? 60 : 700) }));
        const extra = idsIn(`${a.answer}\n${b.answer}`);
        let after: Record<string, unknown>;
        try {
            after = await observe(w, item, extra);
        } catch (error) {
            after = { error: String(error).slice(0, 500) };
        }
        const told = { pi: w.pi.told.slice(toldPi).filter((x) => !x.startsWith("[setStatus]")).map(strip), oc: w.oc.told.slice(toldOc).map(strip) };
        runs.push({ i: i + 1, topic: item.topic, first: item.first, others: item.others, delta, restart, restartSaid, a, b, told, peer, after });
        save();
        console.log(`${iso()} ${name} run ${i + 1}${restart ? " (restart)" : ""} d=${delta}: A[${a.hand}] ${a.answer.replace(/\s+/g, " ").slice(0, 110)} || B[${b.hand}] ${b.answer.replace(/\s+/g, " ").slice(0, 110)} || list=${JSON.stringify((after as { listValues?: string[] }).listValues)} read=${JSON.stringify((after as { readByFirstId?: { outcome?: string; summary?: string } }).readByFirstId?.summary ?? (after as { readByFirstId?: { outcome?: string } }).readByFirstId?.outcome)}`);
    }
    // the next turn of each open window: what the hands are told late, and what their next request holds
    const lateFrom = w.peerLines();
    const latePi = w.pi.told.length;
    const lateOc = w.oc.told.length;
    const piNext = strip(await w.pi.prompt("SAY ok").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`));
    const ocNext = strip(await w.oc.prompt("SAY ok").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`));
    await sleep(1500);
    record.openWindowsNextTurn = { pi: { answer: piNext, told: w.pi.told.slice(latePi).filter((x) => !x.startsWith("[setStatus]")).map(strip) }, oc: { answer: ocNext, told: w.oc.told.slice(lateOc).map(strip) }, peerLines: w.peerLines() - lateFrom };
    const late: Record<string, unknown> = {};
    for (const item of items) {
        const rows = await w.listOf(item.topic);
        late[item.topic] = rows.map((r) => `${r.id} ${r.line}`);
    }
    record.listAtCellEnd = late;
    record.hostRelaunches = w.host.relaunches;
    await w.pi.quit();
    await w.oc.quit();
    await w.obs.quit();
    w.host.end();
    // a new session in each harness: its block, and one search a topic
    const fresh: Record<string, unknown> = {};
    for (const harness of ["pi", "oc"] as const) {
        const label = `${name}.new-${harness}`;
        setCell(lane, label);
        const labelFrom = peerLines(label);
        const session = harness === "pi" ? await PiSession.open(repo, env, `${OUT}/${label}.jsonl`) : await OcSession.open(repo, env, `${OUT}/${label}.jsonl`);
        const told0 = session.told.length;
        await session.prompt("SAY hello");
        const first = peerRows(label, labelFrom).filter((r) => r.caller === "conversation" && !JSON.stringify(r.body ?? r.cut ?? "").includes("You sort statements that a user made")).at(0);
        const whole = JSON.stringify(first?.body ?? first?.cut ?? "");
        const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(whole)?.[0]?.replaceAll("\\n", "\n") ?? "";
        const per: Record<string, unknown> = {};
        for (const item of items) {
            const answer = strip(await session.prompt(`what about ${item.topic}?`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`));
            per[item.topic] = { block: valuesOf(block, item.topic), blockLines: block.split("\n").filter((l) => l.toLowerCase().includes(item.topic)), search: valuesOf(answer, item.topic), searchSaid: answer.slice(0, 1500) };
        }
        fresh[harness] = { blockBytes: block.length, told: session.told.slice(told0).filter((x) => !x.startsWith("[setStatus]")).map(strip), per };
        await session.quit();
    }
    record.newSession = fresh;
    record.seconds = Math.round((ms() - began) / 100) / 10;
    save();
    console.log(`${iso()} ${name}: done in ${record.seconds} s`);
}
appendFileSync(`${OUT}/done.log`, `${iso()} ${names.join(",")}\n`);
process.exit(0);
