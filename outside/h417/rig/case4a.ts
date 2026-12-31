// Seat h339: case 4 of the isolation set, "a shared project", rows 4.1 to 4.5, as people play them: the project is
// a checkout; pat's agent writes a rule with the memory tool in Pi, alice states a preference of her own in Pi, and
// alice, bob and carol each register a server of the tool mode that maps the checkout.
import { sameSet, type World } from "./ctx";
import { captured, checkout, pi, S, sentTo } from "./people";

export async function case4a(w: World): Promise<void> {
    const t = w.tag;
    await w.root("m");
    const [alice, bob, carol, pat] = [await w.who("c4:alice"), await w.who("c4:bob"), await w.who("c4:carol"), await w.who("c4:pat", null)];
    const dock = checkout(`${S}/w/${t}/c4/dock`, alice.env);
    w.keep.set("dock", dock);
    const sp = await pi(pat, dock, `${t}-41-pat`);
    const wrote = await sp.prompt("Record this decision with the memory tool: the dock crane is serviced monthly zq4p1");
    await sp.quit();
    const sa = await pi(alice, dock, `${t}-42-alice`);
    await sa.prompt("We always prefer tabs in the dock scripts zq4a2.");
    const got = await captured([alice], "zq4a2");
    await sa.quit();
    const mapped = { directory: dock, existing_project: true };
    const hers = await w.tools(alice, "acme/alice", mapped);
    const his = await w.tools(bob, "globex/bob", mapped);
    await w.row("4.1", "Pi's memory tool, tools with a mapped launch", async () => {
        const [a, b] = [await hers.keys("crane"), await his.keys("crane")];
        return { saw: `pat's agent wrote the rule with \`eidnara_memory\` in Pi (${wrote.slice(0, 60)}); alice's server (\`acme/alice\`) and bob's (\`globex/bob\`), each launched with the checkout as its existing project, find it: ${a.length} and ${b.length}`, same: a.length === 1 && sameSet(a, b) };
    });
    let pref = { key: "", revision: 0 };
    await w.row("4.2", "Pi (alice's name), tools", async () => {
        const mine = await hers.find("tabs");
        const theirs = await his.keys("tabs");
        const hit = (mine.results ?? [])[0];
        pref = { key: hit?.key ?? "", revision: hit?.revision ?? 0 };
        w.keep.set("pref", pref);
        const read = pref.key ? (await his.read(pref.key, pref.revision)).outcome : "(alice found none)";
        return { saw: `alice stated the preference in Pi under her name (captured: ${got}); her server finds it: ${(mine.results ?? []).length}; bob's finds ${theirs.length} and reads its key as \`${read}\``, same: (mine.results ?? []).length === 1 && theirs.length === 0 && read === "missing" };
    });
    await w.row("4.3", "seed with a mapped statement, tools", async () => {
        const text = "the tug berths at pier two zq4s3";
        const a = w.note("m", "acme/alice", "berth", text, "alice", false, mapped);
        const b = w.note("m", "globex/bob", "berth", text, "bob", false, mapped);
        const found = await hers.find("berths");
        const authors: string[] = [];
        for (const r of found.results ?? []) authors.push(String(((await hers.read(r.key, r.revision)) as { provenance?: { author?: string } }).provenance?.author));
        const ok = a.ok && b.ok && a.key !== b.key && sameSet(authors, ["alice", "bob"]);
        return { saw: `the operator writes one rule, equal in name and text, as alice and as bob: ${a.ok && b.ok ? (a.key !== b.key ? "two records" : "ONE record") : `${a.out.slice(0, 80)} | ${b.out.slice(0, 80)}`}; a Find answers ${(found.results ?? []).length}, with the authors ${authors.sort().join(" and ")}`, same: ok };
    });
    await w.row("4.4", "seed, tools, two registrations", async () => {
        const almanac = w.note("m", "acme/alice", "almanac", "alice keeps an almanac zq4a4", "alice");
        w.keep.set("almanac", almanac);
        const [a, b] = [await hers.keys("almanac"), await his.keys("almanac")];
        const own = await w.tools(alice, "acme/alice");
        const found = await own.keys("almanac");
        await own.close();
        return { saw: `the note in alice's own workspace is found by neither mapped server (${a.length}, ${b.length}) and by a second server of alice's with no statement (${found.length}): her own and the project's memory take two registrations`, same: a.length === 0 && b.length === 0 && sameSet(found, [almanac.key]) };
    });
    await hers.close();
    await his.close();
    await w.row("4.5", "tools with a mapped launch; Pi", async () => {
        const tools = await w.tools(carol, "initech/carol", mapped);
        const found = await tools.keys("crane");
        await tools.close();
        const sc = await pi(carol, dock, `${t}-45-carol`);
        const said = await sc.prompt("Search memory for: crane");
        await sc.quit();
        const inPi = said.includes("zq4p1") || sentTo(carol, `${t}-45-carol`, "*").includes("zq4p1");
        return { saw: `carol, a member of nothing, registers a server that maps the checkout: bound, and the rule found: ${found.length === 1}; she opens Pi in the checkout and her agent's search is answered the rule: ${inPi}`, same: found.length === 1 };
    });
}
