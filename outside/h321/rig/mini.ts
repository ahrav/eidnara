// Seat h321: a short look behind a state. bun mini.ts <person> <tag>: a new session in the project (the start, the status, the list,
// a typed rule, a search, the list) and one in the neighbour (the list), then the daemon's status.
import { now, peerRecords, S } from "./lib";
import { type Open, short, Walk } from "./walk";

const [person, tag] = process.argv.slice(2) as [string, string];
const w = new Walk(person, `${S}/out/mini-${person}-${tag}.json`, { what: "mini", tag });
const shop = `${w.home}/work/shop`;
const depot = `${w.home}/work/depot`;
const count = (text: string): string => /(\d+) memor(y|ies) of [^\n,]+/.exec(text)?.[0] ?? short(text.replace(/\s+/g, " "), 300);
async function session(label: string, repo: string, work: (s: Open) => Promise<void>): Promise<void> {
    w.repo = repo;
    let s: Open;
    try {
        s = await w.open(label);
    } catch (error) {
        w.note(`${label}: THE SESSION DID NOT OPEN`, { error: short(String(error), 3000) });
        return;
    }
    try {
        await w.typed(s, label, `${label}: a typed message (the start)`, "Good morning.", 2500);
        const first = peerRecords(person, label).filter((r) => r.caller === "conversation")[0];
        const raw = JSON.stringify(first?.body ?? first?.cut ?? "");
        w.note(`${label}: opened`, { rules: [...new Set(raw.match(/zarquon\d\d/g) ?? [])].sort(), block: first?.marks?.block ?? 0, toldAtOpen: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 1500)) });
        await work(s);
    } catch (error) {
        w.note(`${label}: a step failed`, { error: short(String(error), 1500) });
    }
    await s.quit().catch(() => undefined);
    w.note(`${label}: closed`, { told: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 900)).slice(0, 10) });
}
const listed = async (s: Open, label: string, what: string): Promise<void> => {
    const said = await w.command(s, `${label}: /eidnara-memory-mark list (${what})`, "/eidnara-memory-mark list");
    w.note(`${label}: COUNT ${what}`, { count: count(said) });
};
w.sh("M1 before: eidnara daemon status", "eidnara daemon status 2>&1 | head -n 4");
const word = `zarquon${tag.endsWith("back") ? "47" : "45"}`;
await session(`${tag}-shop`, shop, async (s) => {
    const label = `${tag}-shop`;
    await w.command(s, `${label}: /eidnara-status`, "/eidnara-status");
    await listed(s, label, "shop, at the start");
    await w.typed(s, label, `${label}: a typed rule (${word})`, `In this project we always run the tile cache with the ${word} profile before a merge.`, 400);
    await w.captured([label], [word], 40_000);
    await w.typed(s, label, `${label}: a search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon05 release tag profile"}`);
    await listed(s, label, "shop, behind the rule");
});
await session(`${tag}-depot`, depot, async (s) => {
    await listed(s, `${tag}-depot`, "depot");
});
w.sh("M2 behind: eidnara daemon status", "eidnara daemon status 2>&1 | head -n 4");
w.sh("M3 behind: eidnara doctor, its FAIL and WARN lines", `cd "$HOME/eidnara-install" && eidnara doctor --harness ${w.harness} 2>&1 | grep -E "FAIL|WARN|Summary" | cut -c1-600`);
w.sh("M4 eidnara daemon stop", "eidnara daemon stop 2>&1 | head -n 1");
w.out.ended = new Date().toISOString();
w.save();
console.log(`MINI-DONE ${person} ${tag} ${now()}`);
process.exit(0);
