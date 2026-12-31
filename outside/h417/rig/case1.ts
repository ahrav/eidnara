// Seat h339: case 1 of the isolation set, "two users", rows 1.1 to 1.7, as people play them: the operator writes the
// notes with the seeding statement, and alice and bob each register a server of the tool mode under their own name.
import { sameSet, type World } from "./ctx";

const LEDGER = "alice keeps the harbor ledger in the blue drawer zq1a1";

export async function case1Gateway(w: World): Promise<void> {
    await w.root("m");
    const alice = await w.who("c1:alice");
    const bob = await w.who("c1:bob");
    const ledger = w.note("m", "acme", "ledger", LEDGER, "alice", true);
    const diary = w.note("m", "acme/alice", "diary", "alice notes the harbor tide in her diary zq1a5", "alice");
    const log = w.note("m", "acme/bob", "log", "bob logs the ferry times zq1b5", "bob");
    const pier = w.note("m", "acme", "pier", "the crew mends the pier on sundays zq1a2", "alice");
    w.keep.set("c1", { ledger, diary, log, pier });
    if (![ledger, diary, log, pier].every((n) => n.ok)) throw new Error(`case 1's notes were not written: ${[ledger, diary, log, pier].map((n) => n.out).join(" | ")}`);

    const hers = await w.tools(alice, "acme");
    const his = await w.tools(bob, "acme");
    await w.row("1.1", "seed, tools", async () => {
        const found = await hers.keys("harbor");
        return { saw: `alice's server of \`acme\` under her name finds ${found.length} for "harbor"${sameSet(found, [ledger.key]) ? ", her own note" : `: ${found}`}`, same: sameSet(found, [ledger.key]) };
    });
    await w.row("1.2", "seed, tools", async () => {
        const harbor = await his.keys("harbor");
        const pierKeys = await his.keys("pier");
        const ok = harbor.length === 0 && sameSet(pierKeys, [pier.key]);
        return { saw: `bob's server of \`acme\` under his name finds ${harbor.length} for "harbor" and ${pierKeys.length} for "pier"${ok ? " (the workspace's note)" : `: ${harbor} / ${pierKeys}`}`, same: ok };
    });
    await w.row("1.3", "tools", async () => {
        const read = await his.read(ledger.key, ledger.revision);
        return { saw: `bob's Read of alice's key answers \`${read.outcome ?? JSON.stringify(read).slice(0, 120)}\``, same: read.outcome === "missing" };
    });
    await w.row("1.4", "tools (version 2)", async () => {
        const shared = (await his.read(pier.key, pier.revision)) as { provenance?: Record<string, unknown> };
        const own = (await hers.read(ledger.key, ledger.revision)) as { provenance?: Record<string, unknown> };
        const a = shared.provenance ?? {};
        const b = own.provenance ?? {};
        const ok = a.scope === "workspace" && a.author === "alice" && a.applies_to === undefined && b.scope === "principal" && b.author === "alice" && b.applies_to === "alice";
        return { saw: `bob is told of the workspace's note scope \`${a.scope}\`, author \`${a.author}\`; alice of her own scope \`${b.scope}\`, author \`${b.author}\`, applies_to \`${b.applies_to}\``, same: ok };
    });
    await hers.close();
    await his.close();

    await w.row("1.5", "seed, tools", async () => {
        const own = await w.tools(bob, "acme/bob");
        const harbor = await own.keys("harbor");
        const read = await own.read(diary.key, diary.revision);
        await own.close();
        return { saw: `bob's server of \`acme/bob\` finds ${harbor.length} for "harbor" and reads alice's diary as \`${read.outcome}\``, same: harbor.length === 0 && read.outcome === "missing" };
    });
    await w.row("1.6", "tools, two registrations", async () => {
        const own = await w.tools(bob, "acme/bob");
        const again = await own.call("tools/call", { name: "memory_bind", arguments: { workspace: "acme" } });
        const pierOwn = await own.keys("pier");
        const ferry = await own.keys("ferry");
        const shared = await w.tools(bob, "acme");
        const pierShared = await shared.keys("pier");
        await own.close();
        await shared.close();
        const refused = JSON.stringify(again.error ?? again.result).slice(0, 110);
        const ok = pierOwn.length === 0 && sameSet(ferry, [log.key]) && sameSet(pierShared, [pier.key]);
        return { saw: `no tool sends a second Bind (a call of any other tool: ${refused}); bob registers a second server for \`acme\`: his own server finds the pier note ${pierOwn.length} times and his log ${ferry.length}, the second finds the pier note ${pierShared.length}: two servers, two connections`, same: ok ? null : false };
    });
    await w.row("1.7", "seed twice", async () => {
        const again = w.note("m", "acme", "ledger", LEDGER, "alice", true);
        const check = await w.tools(alice, "acme");
        const found = await check.keys("ledger");
        await check.close();
        const ok = again.ok && again.key === ledger.key && again.revision === ledger.revision && sameSet(found, [ledger.key]);
        return { saw: `the operator sends the same statement again: ${again.ok ? `the first's key and revision ${again.key === ledger.key && again.revision === ledger.revision ? "again" : "NOT again"}` : again.out.slice(0, 160)}; alice's Find answers ${found.length} record; a seeding statement has no member for a host session`, same: ok };
    });
}

/** Rows 1.15 to 1.18, their first half: two principals whose names look alike write a note each under one note name. */
export const ALIKE: Array<[string, string, string]> = [
    ["1.15", "Jose\u0301", "Jos\u00e9"],
    ["1.16", "alice ", "alice"],
    ["1.17", "Carol", "carol"],
    ["1.18", "\u043escar", "oscar"],
];

export async function case1Alike(w: World): Promise<Record<string, string>> {
    const op = w.op("m");
    const out: Record<string, string> = {};
    for (const [row, first, second] of ALIKE) {
        const n = row.replace(".", "");
        const a = w.note("m", "names", "motto", `the first motto of row zq${n}a1`, first, true);
        const b = w.note("m", "names", "motto", `the second motto of row zq${n}b1`, second, true);
        const one = await w.tools(op, "names", {}, first);
        const two = await w.tools(op, "names", {}, second);
        const foundOne = await one.keys("motto");
        const foundTwo = await two.keys("motto");
        const crossTwo = (await two.read(a.key, a.revision)).outcome;
        const crossOne = (await one.read(b.key, b.revision)).outcome;
        await one.close();
        await two.close();
        const ok = a.ok && b.ok && a.key !== b.key && sameSet(foundOne, [a.key]) && sameSet(foundTwo, [b.key]) && crossTwo === "missing" && crossOne === "missing";
        out[row] = `${ok ? "notes: each launch finds its own alone, and the other's key reads `missing`" : `notes: first finds ${foundOne.length}, second finds ${foundTwo.length}, cross reads ${crossTwo}/${crossOne}, keys ${a.key === b.key ? "EQUAL" : "differ"} (${a.out.slice(0, 80)} | ${b.out.slice(0, 80)})`}`;
        w.keep.set(`alike-${row}`, ok);
    }
    return out;
}
