// Seat h312: the look of a new session. bun look.ts <person> <label> [areas-per-search]
// A new session's first request (the block), one search by the agent's tool for each matter of each cell, every page of the list,
// the status. The answers are kept whole enough to be read again.
import { mkdirSync, writeFileSync } from "node:fs";
import { homeOf, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
import { type Cell, cellsOf, type Kind, marksIn, question, tagOf } from "./words";

const person = process.argv[2] as string;
const label = process.argv[3] as string;
const only = process.argv.slice(4).map(Number);
const env = personEnv(person);
const repo = `${homeOf(person)}/work/shop`;
const isPi = tagOf(person) === "p";
const cell = `look-${label}`;
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
mkdirSync(`${S}/out/looks`, { recursive: true });
setCell(person, cell);
const rec = `${S}/out/rec/${person}/${cell}.jsonl`;
const s = isPi ? await PiSession.open(repo, env, rec) : await OcSession.open(repo, env, rec);
const command = async (line: string): Promise<string> => {
    if (isPi) return (await (s as PiSession).command(line)).join("\n");
    const [name, ...rest] = line.replace(/^\//, "").split(" ");
    return (s as OcSession).command(name as string, rest.join(" "));
};
const out: Record<string, unknown> = { person, label, at: new Date().toISOString(), toldAtOpen: [...s.told] };
const save = (): void => writeFileSync(`${S}/out/looks/${person}-${label}.json`, JSON.stringify(out, null, 1));
const lastToolResult = (r: PeerRecord): string => {
    const cut = (r.cut as { lastToolResult?: string } | undefined)?.lastToolResult;
    if (typeof cut === "string" && cut.length > 0) return cut;
    const last = r.body?.messages?.at(-1);
    return (last?.content ?? []).filter((b) => (b as { toolResult?: unknown }).toolResult).map((b) => JSON.stringify((b as { toolResult?: unknown }).toolResult)).join("\n");
};

out.hello = await s.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
await sleep(800);
const first = peerRecords(person, cell).find((r) => r.caller === "conversation");
const places = (first as { places?: Record<string, string[]> } | undefined)?.places ?? {};
out.block = Object.entries(places).filter(([, p]) => p.includes("block")).map(([m]) => m).sort();
out.firstRequestElsewhere = Object.fromEntries(Object.entries(places).filter(([, p]) => p.some((x) => x !== "block")));
const whole = JSON.stringify(first?.body ?? first?.cut ?? {});
out.blockText = (/<project-memory>[\s\S]*?<\/project-memory>/.exec(whole)?.[0] ?? "").slice(0, 20000);
save();

const search: Record<string, { asked: string; found: string[]; head: string }> = {};
out.search = search;
const cells: Cell[] = cellsOf(person).filter((c) => only.length === 0 || only.includes(c.n));
for (const c of cells) {
    for (const k of ["p", "d", "c"] as Kind[]) {
        const from = peerRecords(person, cell).length;
        const asked = question(k, c);
        try {
            await s.prompt(`CALL eidnara_search {"query":"${asked}"}`);
        } catch (error) {
            search[`${c.label}/${k}`] = { asked, found: [], head: `NO ANSWER: ${String(error).slice(0, 200)}` };
            continue;
        }
        await sleep(200);
        const after = peerRecords(person, cell).slice(from).filter((r) => r.caller === "conversation");
        const result = after.map(lastToolResult).filter(Boolean).at(-1) ?? "";
        search[`${c.label}/${k}`] = { asked, found: marksIn(result), head: result.slice(0, 1200) };
    }
    save();
}
const pages: string[] = [];
out.listPages = pages;
for (let page = 1; page <= 40; page++) {
    const said = await command(page === 1 ? "/eidnara-memory-mark list" : `/eidnara-memory-mark list ${page}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
    pages.push(said.slice(0, 12000));
    save();
    const of = /page \d+ of (\d+)/i.exec(said);
    if (!of || page >= Number(of[1])) break;
}
out.status = (await command("/eidnara-status").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 8000);
out.told = s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 800));
await s.quit();
save();
console.log(`LOOK-DONE ${person} ${label}: block ${(out.block as string[]).length} words, ${Object.keys(search).length} searches, ${pages.length} list pages`);
process.exit(0);
