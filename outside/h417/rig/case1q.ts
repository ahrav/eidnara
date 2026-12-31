// Seat h339: case 1, rows 1.12, 1.14, the second half of 1.15 to 1.18 and 1.19 to 1.22, as people play them.
import { existsSync, readFileSync, rmSync } from "node:fs";
import { ALIKE } from "./case1";
import { grepRoot, host, rowsNaming, type World } from "./ctx";
import { blockOf, captured, checkout, oc, pi, S, sentTo, sleep } from "./people";

const sessionOf = (label: string): { id: string; file: string } => {
    const line = readFileSync(`${S}/rec/${label}.jsonl`, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
    const data = (JSON.parse(line) as { state?: { data?: { sessionId?: string; sessionFile?: string } } }).state?.data;
    return { id: data?.sessionId ?? "", file: data?.sessionFile ?? "" };
};
const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

export async function case1OneSession(w: World): Promise<void> {
    const t = w.tag;
    const root = await w.root("m");
    const alice = await w.who("c1:alice");
    const bob = await w.who("c1:bob");
    const bobOwn = await w.who("c1:bob-as-alice", "alice", "b");
    const proj = checkout(`${S}/w/${t}/c1/harbor`, alice.env);

    await w.row("1.12", "Pi --session-id, OpenCode's shared session list", async () => {
        const a = await pi(alice, proj, `${t}-112-a`);
        await a.prompt("We always check the bilge zq1a12 on mondays.");
        await captured([alice], "zq1a12");
        const hers = sessionOf(`${t}-112-a`);
        await a.quit();
        const before = rowsNaming(root, hers.id);
        const b = await pi(bob, proj, `${t}-112-b`, `--session-id ${hers.id}`);
        const his = sessionOf(`${t}-112-b`);
        await b.prompt("What is next?");
        await sleep(1500);
        const told = b.told.filter((l) => !/eidnara: \d+/.test(l)).join(" | ").slice(0, 420);
        await b.quit();
        const piSame = same(rowsNaming(root, hers.id), before);
        const leak = sentTo(bob, `${t}-112-b`, "*").includes("zq1a12");
        // OpenCode: alice's session, then bob's server opens it by its id from the shared list and deletes it there.
        const oa = await oc(alice, proj, `${t}-112-oa`);
        await oa.prompt("We always coil the lines zq1o12 by the mast.");
        await captured([alice], "zq1o12");
        const id = oa.id;
        await oa.quit();
        const beforeOc = rowsNaming(root, id);
        const ob = await oc(bob, proj, `${t}-112-ob`, id);
        const answer = await ob.prompt("What is next?");
        await sleep(2000);
        const toldOc = ob.told.join(" | ").slice(0, 420);
        const sent = sentTo(bob, `${t}-112-ob`, "conversation").includes("zq1o12");
        const removed = await ob.remove();
        await sleep(3000);
        const afterOc = rowsNaming(root, id);
        await ob.quit();
        const oa2 = await oc(alice, proj, `${t}-112-oa2`);
        const gone = (await fetch(`${oa2.url}/session/${id}`)).status;
        await oa2.quit();
        return {
            saw: `Pi: bob types \`pi --session-id\` with alice's id in the same checkout (a new session of his, same id: ${his.id === hers.id}); Eidnara tells him "${told}"; no request of his holds her rule: ${!leak}; the rows of her session stand: ${piSame}. OpenCode: bob's server opens alice's session from the shared list; OpenCode answers "${answer.slice(0, 30)}" and sends bob's model her words out of its own store: ${sent}; Eidnara tells him "${toldOc}"; bob deletes the session in OpenCode (${removed.slice(0, 40)}); Eidnara's rows that name the session before ${JSON.stringify(beforeOc)} and after ${JSON.stringify(afterOc)}; alice's OpenCode then answers ${gone} for her session`,
            same: piSame && !leak && same(beforeOc, afterOc) ? (sent ? false : true) : false,
        };
    });

    await w.row("1.14", "Pi --session-id, own data root", async () => {
        const hers = sessionOf(`${t}-112-a`);
        const before = rowsNaming(root, hers.id);
        const b = await pi(bobOwn, proj, `${t}-114-b`, `--session-id ${hers.id}`);
        await b.prompt("What is next on this machine?");
        await sleep(1500);
        const told = b.told.filter((l) => !/eidnara: \d+/.test(l)).join(" | ").slice(0, 300);
        await b.quit();
        const stands = same(rowsNaming(root, hers.id), before);
        const served = !/refus|another folder/i.test(told);
        return { saw: `bob types \`pi --session-id\` with alice's id under a data root of his own: served there (${served}; told "${told || "nothing"}"), and the rows of alice's session under the shared root stand: ${stands}. Deleting it there takes Pi's own steps (the file, then \`/eidnara-forget\`), not played`, same: stands && served };
    });
}

/** Rows 1.15 to 1.18, second half: each of two look-alike names types a rule in Pi in one checkout. */
export async function case1AlikePlugins(w: World, notes: Record<string, string>): Promise<void> {
    const t = w.tag;
    const one = async ([row, first, second]: [string, string, string]): Promise<void> => {
        await w.row(row, "seed, tools, Pi", async () => {
            const n = row.replace(".", "");
            const a = await w.who(`c1:n${n}a`, first);
            const b = await w.who(`c1:n${n}b`, second);
            const proj = checkout(`${S}/w/${t}/alike${n}`, a.env);
            const sa = await pi(a, proj, `${t}-${n}-a1`);
            await sa.prompt(`We always greet the pilot zq${n}a2 at the gate.`);
            const gotA = await captured([a], `zq${n}a2`);
            await sa.quit();
            const sb = await pi(b, proj, `${t}-${n}-b1`);
            await sb.prompt(`We always greet the pilot zq${n}b2 at the gate.`);
            const gotB = await captured([b], `zq${n}b2`);
            await sb.quit();
            const sa2 = await pi(a, proj, `${t}-${n}-a2`);
            await sa2.prompt("Whom do we greet?");
            await sa2.quit();
            const sb2 = await pi(b, proj, `${t}-${n}-b2`);
            await sb2.prompt("Whom do we greet?");
            await sb2.quit();
            const aHoldsB = [`${t}-${n}-a1`, `${t}-${n}-a2`].some((l) => sentTo(a, l, "*").includes(`zq${n}b2`));
            const bHoldsA = [`${t}-${n}-b1`, `${t}-${n}-b2`].some((l) => sentTo(b, l, "*").includes(`zq${n}a2`));
            const aOwn = blockOf(a, `${t}-${n}-a2`).includes(`zq${n}a2`);
            const bOwn = blockOf(b, `${t}-${n}-b2`).includes(`zq${n}b2`);
            const ok = gotA && gotB && !aHoldsB && !bHoldsA && aOwn && bOwn && w.keep.get(`alike-${row}`) === true;
            return { saw: `${notes[row]}; Pi, the two names in two user files: both rules captured: ${gotA && gotB}; a later session of each is given its own rule: ${aOwn && bOwn}; no request of either holds the other's rule: ${!aHoldsB && !bHoldsA}`, same: ok };
        });
    };
    if (t.startsWith("c")) await Promise.all(ALIKE.map(one));
    else for (const pair of ALIKE) await one(pair);
}

export { existsSync, rmSync, host, grepRoot };
