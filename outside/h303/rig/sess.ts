// Seat h303: one session of either harness behind one interface, and the look that a careful person takes through the product.
import { mkdirSync, readFileSync, existsSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, peerRecords, personEnv, PiSession, run, S, setCell, sleep, type PeerRecord } from "./lib";
import { firstOf, marker, THINGS } from "./words";

export interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; ref: string; id: string; pi?: PiSession; oc?: OcSession }
export const harnessOf = (person: string): string => (person.startsWith("p") ? "pi" : "opencode");
export const repoOf = (person: string): string => `${homeOf(person)}/work/shop`;
export async function open(person: string, label: string, extraEnv: Record<string, string> = {}): Promise<Open> {
    const env = { ...personEnv(person), ...extraEnv };
    const rec = `${S}/out/rec/${person}`;
    mkdirSync(rec, { recursive: true });
    setCell(person, label);
    if (harnessOf(person) === "pi") {
        const pi = await PiSession.open(repoOf(person), env, `${rec}/${label}.jsonl`);
        const state = (await pi.rpc("get_state")) as { data?: { sessionFile?: string; sessionId?: string } };
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), ref: state.data?.sessionFile ?? "", id: state.data?.sessionId ?? "", pi };
    }
    const oc = await OcSession.open(repoOf(person), env, `${rec}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), ref: oc.id, id: oc.id, oc };
}

const MARK = /qvx\d\dzed/g;
const marksIn = (text: string): string[] => [...new Set(text.match(MARK) ?? [])].sort();
const bodyText = (r: PeerRecord): string => JSON.stringify(r.body ?? r.cut ?? {});
function lastToolResult(r: PeerRecord): string {
    const cut = (r.cut as { lastToolResult?: string } | undefined)?.lastToolResult;
    if (typeof cut === "string" && cut.length > 0) return cut;
    const last = r.body?.messages?.at(-1);
    return (last?.content ?? []).filter((b) => (b as { toolResult?: unknown }).toolResult).map((b) => JSON.stringify((b as { toolResult?: unknown }).toolResult)).join("\n");
}

export interface Look { person: string; label: string; at: string; session: string; toldAtOpen: string[]; helloAnswer: string; block: string[]; blockText: string; firstRequestMarks: string[]; search: Record<string, { found: boolean; others: string[]; head: string }>; list: Record<string, string>; listPages: string[]; status: string; told: string[] }
/** A new session: its first request (the block), one search a sentence by the sentence's ordinary thing, the whole list, the status. */
export async function look(person: string, label: string, numbers?: number[], extraEnv: Record<string, string> = {}): Promise<Look> {
    const cell = `look-${label}`;
    const s = await open(person, cell, extraEnv);
    const out: Look = { person, label, at: new Date().toISOString(), session: s.ref, toldAtOpen: [...s.told], helloAnswer: "", block: [], blockText: "", firstRequestMarks: [], search: {}, list: {}, listPages: [], status: "", told: [] };
    const save = (): void => writeFileSync(`${S}/out/look-${person}-${label}.json`, JSON.stringify(out, null, 1));
    try {
        out.helloAnswer = (await s.prompt("Hello.")).slice(0, 200);
    } catch (error) {
        out.helloAnswer = `NO ANSWER: ${String(error).slice(0, 300)}`;
    }
    await sleep(600);
    const first = peerRecords(person, cell).find((r) => r.caller === "conversation");
    if (first) {
        const text = bodyText(first);
        out.firstRequestMarks = marksIn(text);
        const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0] ?? "";
        out.blockText = block.slice(0, 6000);
        out.block = marksIn(block);
    }
    save();
    const all = numbers ?? Array.from({ length: 20 }, (_, i) => firstOf(person) + i);
    for (const n of all) {
        const from = peerRecords(person, cell).length;
        try {
            await s.prompt(`CALL eidnara_search {"query":"${THINGS[n - 1]} profile before a merge"}`);
        } catch (error) {
            out.search[marker(n)] = { found: false, others: [], head: `NO ANSWER: ${String(error).slice(0, 200)}` };
            continue;
        }
        await sleep(250);
        const after = peerRecords(person, cell).slice(from).filter((r) => r.caller === "conversation");
        const result = after.map(lastToolResult).filter(Boolean).at(-1) ?? "";
        const found = marksIn(result);
        out.search[marker(n)] = { found: found.includes(marker(n)), others: found.filter((m) => m !== marker(n)), head: result.slice(0, 300) };
        save();
    }
    for (let page = 1; page <= 12; page++) {
        const said = await s.command(page === 1 ? "/eidnara-memory-mark list" : `/eidnara-memory-mark list ${page}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
        out.listPages.push(said.slice(0, 5000));
        for (const m of said.matchAll(/(mem_[0-9a-f]{32})[^\n]*\\?n?\s*[^\n]*?(qvx\d\dzed)/g)) out.list[m[2] as string] = m[1] as string;
        const pages = /page \d+ of (\d+)/.exec(said);
        if (!pages || page >= Number(pages[1])) break;
    }
    out.status = (await s.command("/eidnara-status").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 6000);
    out.told = s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 600));
    await s.quit();
    save();
    // The ids the list has shown so far, kept for the scan: marker -> every id seen for it.
    const idsFile = `${S}/out/ids-${person}.json`;
    const ids: Record<string, string[]> = existsSync(idsFile) ? (JSON.parse(readFileSync(idsFile, "utf8")) as Record<string, string[]>) : {};
    for (const [m, id] of Object.entries(out.list)) if (!(ids[m] ?? []).includes(id)) ids[m] = [...(ids[m] ?? []), id];
    writeFileSync(idsFile, JSON.stringify(ids, null, 1));
    return out;
}
export function scan(person: string, label: string): string {
    return run("/usr/bin/bun", [`${S}/rig/scan.ts`, person, label], { PATH: "/usr/bin:/bin", HOME: homeOf(person) }, `${S}/rig`).out;
}
export const stamp = now;

if (import.meta.main) {
    const [person, label] = process.argv.slice(2) as [string, string];
    const l = await look(person, label);
    console.log(`LOOK ${person} ${label}: block ${l.block.join(",") || "-"} | search found ${Object.entries(l.search).filter(([, v]) => v.found).map(([k]) => k).join(",") || "-"} | list ${Object.keys(l.list).sort().join(",") || "-"}`);
    process.exit(0);
}
