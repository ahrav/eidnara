// Seat h339: cases 2 ("two overlapping teams") and 3 ("two organizations") of the isolation set, as people play them.
import { mkdirSync } from "node:fs";
import { sameSet, seed, type World } from "./ctx";
import { seedAsync, Tools } from "./gw";
import { blockOf, captured, checkout, oc, pi, S, sentTo } from "./people";

export async function case2(w: World): Promise<void> {
    const t = w.tag;
    await w.root("m");
    const [alice, bob, carol] = [await w.who("c2:alice"), await w.who("c2:bob"), await w.who("c2:carol")];
    const x = w.note("m", "team-x", "ships", "team x ships on tuesdays zq2x1", "alice");
    const y = w.note("m", "team-y", "ships", "team y ships on fridays zq2y1", "carol");
    await w.row("2.1", "seed, tools", async () => {
        const tools = await w.tools(alice, "team-x");
        const found = await tools.keys("ships");
        const read = (await tools.read(y.key, y.revision)).outcome;
        await tools.close();
        return { saw: `alice's server of \`team-x\` finds ${found.length} for "ships"${sameSet(found, [x.key]) ? " (team x's)" : ""} and reads team y's key as \`${read}\``, same: sameSet(found, [x.key]) && read === "missing" };
    });
    await w.row("2.2", "seed, tools", async () => {
        const tools = await w.tools(carol, "team-y");
        const found = await tools.keys("ships");
        await tools.close();
        return { saw: `carol's server of \`team-y\` finds ${found.length} for "ships"${sameSet(found, [y.key]) ? " (team y's)" : ""}`, same: sameSet(found, [y.key]) };
    });
    await w.row("2.3", "tools, two registrations", async () => {
        const opened = await Tools.open(bob.env, Tools.bindOf("team-x", "bob", { sources: ["memory", "teamy"] }));
        let alias = "the launch that lists an alias was refused";
        let own: string[] = [];
        if (opened.tools) {
            const both = await opened.tools.find("ships", 32, { sources: ["memory", "teamy"] });
            alias = `a Find over \`memory\` and the alias answers ${JSON.stringify(both.sources ?? both).slice(0, 160)}`;
            own = (both.results ?? []).map((r) => r.key);
            await opened.tools.close();
        } else alias += `: ${opened.refused}`;
        const second = await w.tools(bob, "team-y");
        const theirs = await second.keys("ships");
        await second.close();
        return { saw: `no tool sends a second Bind or a \`reach\`: ${alias}; bob registers a second server for \`team-y\` and gets the two teams' notes in two answers of two servers (${own.length} and ${theirs.length})`, same: null };
    });
    await w.row("2.5", "seed, tools; Pi and OpenCode in one checkout", async () => {
        const mono = checkout(`${S}/w/${t}/c2/mono`, alice.env);
        mkdirSync(`${mono}/team-x`, { recursive: true });
        mkdirSync(`${mono}/team-y`, { recursive: true });
        const charts = w.note("m", "team-x", "charts", "team x keeps its charts in the loft zq2x5", "alice", false, { directory: `${mono}/team-x` });
        const hers = await w.tools(carol, "team-y", { directory: `${mono}/team-y` });
        const his = await w.tools(bob, "team-x", { directory: `${mono}/team-x` });
        const byCarol = await hers.keys("charts");
        const byBob = await his.keys("charts");
        await hers.close();
        await his.close();
        // The two teams as people in a harness: no member of a session names a team, the checkout names the project.
        const xavier = await w.who("c2:xavier", null);
        const yara = await w.who("c2:yara", null);
        const sx = await pi(xavier, `${mono}/team-x`, `${t}-25-x`);
        await sx.prompt("We always stow the charts zq2h5 in the loft.");
        const got = await captured([xavier], "zq2h5");
        await sx.quit();
        const sy = await pi(yara, `${mono}/team-y`, `${t}-25-y`);
        await sy.prompt("Where are the charts?");
        await sy.quit();
        const inPi = blockOf(yara, `${t}-25-y`).includes("zq2h5");
        const oy = await oc(yara, `${mono}/team-y`, `${t}-25-oy`);
        await oy.prompt("Where are the charts?");
        await oy.quit();
        const inOc = sentTo(yara, `${t}-25-oy`, "conversation").includes("zq2h5");
        const ok = byCarol.length === 0 && sameSet(byBob, [charts.key]);
        return { saw: `tool mode with a workspace id each: carol finds ${byCarol.length}, bob finds ${byBob.length}. In a harness nobody names a team: xavier, of team x, types a rule in Pi at \`mono/team-x\` (captured: ${got}); yara, of team y, opens Pi at \`mono/team-y\` and her first request holds team x's rule: ${inPi}; in OpenCode at \`mono/team-y\` her request holds it: ${inOc}`, same: ok && !inPi && !inOc };
    });
}

/** Row 2.4, alone: servers of the tool mode are registered until the daemon admits no more, and one Pi session opens then. */
export async function case2Full(w: World, probes: Array<() => Promise<string>> = []): Promise<void> {
    const t = w.tag;
    const dave = await w.who("c2:dave");
    await w.row("2.4", "tools until the daemon is full, Pi", async () => {
        const held: Tools[] = [];
        let refused = "";
        for (let n = 0; n < 40; n += 1) {
            const opened = await Tools.open(dave.env, Tools.bindOf("team-x", "dave", { host_session: `tools-${n}` }));
            if (!opened.tools) {
                refused = `${opened.refused} (exit ${opened.status})`;
                break;
            }
            held.push(opened.tools);
        }
        const others = await Promise.all(probes.map((probe) => probe().catch((error) => `stopped: ${String(error).slice(0, 120)}`)));
        const zoe = await w.who("c2:zoe", null);
        const proj = checkout(`${S}/w/${t}/c2/full`, zoe.env);
        let told = "";
        try {
            const s = await pi(zoe, proj, `${t}-24-z`);
            await s.prompt("Is anyone there?");
            told = s.told.filter((l) => !/^\[setStatus\] eidnara: \d/.test(l)).join(" | ").slice(0, 500);
            await s.quit();
        } catch (error) {
            told = `Pi did not open: ${String(error).slice(0, 200)}`;
        }
        for (const tools of held) await tools.close();
        return { saw: `${held.length} servers of one person are bound on a daemon that nobody else uses then; the next launch ends with \`${refused}\`; while they hold it, other people's launches: ${others.join("; ") || "none tried"}; a Pi session that opens then is told: "${told || "nothing"}"`, same: refused.includes("daemon_busy") };
    });
}

export async function case3(w: World): Promise<void> {
    await w.root("m");
    await w.root("g");
    const ann = await w.who("c3:ann");
    const gil = await w.who("c3:gil");
    const gilOwn = await w.who("c3:gil", "gil", "g");
    const a = w.note("m", "acme", "price", "acme prices the anchor at nine zq3a1", "ann");
    const g = w.note("m", "globex", "price", "globex prices the anchor at seven zq3g1", "gil");
    const g4 = w.note("g", "globex", "price", "globex prices the anchor at seven zq3g4", "gil");
    const memory = { category: "FACT", summary: "globex rewrites the price zq3g9", rationale: "", source_kind: "user", lineage: "eidnara_memory" };
    await w.row("3.1", "seed", async () => {
        const env = w.op("m").env;
        const none = { object_id: "mem_00000000000000000000000000000000", revision: 1 };
        const outs = [
            seed(env, { workspace: "globex", existing_project: false, write: { retire: { memory: { object_id: a.key, revision: a.revision } } } }),
            seed(env, { workspace: "globex", existing_project: false, write: { correct: { predecessor: { object_id: a.key, revision: a.revision }, memory } } }),
            seed(env, { workspace: "globex", existing_project: false, write: { retire: { memory: none } } }),
            seed(env, { workspace: "globex", existing_project: false, write: { correct: { predecessor: none, memory } } }),
        ].map((o) => /\(([^)]*)\)/.exec(o.out)?.[1] ?? o.out.slice(0, 60));
        const tools = await w.tools(ann, "acme");
        const read = (await tools.read(a.key, a.revision)) as { content?: { summary?: string }; revision?: number };
        await tools.close();
        const ok = outs.every((o) => o.includes("not_found")) && read.content?.summary?.includes("zq3a1") === true && read.revision === 1;
        return { saw: `the operator sends a retire and a correct of acme's key, and of a key nobody wrote, in statements of the workspace \`globex\`: ${[...new Set(outs)].join(" / ")}; acme's note reads as before: ${read.content?.summary?.includes("zq3a1") === true}`, same: ok };
    });
    await w.row("3.2", "tools", async () => {
        const tools = await w.tools(gil, "globex");
        const found = await tools.keys("anchor");
        const read = (await tools.read(a.key, a.revision)).outcome;
        await tools.close();
        return { saw: `gil's server of \`globex\` finds ${found.length} for "anchor"${sameSet(found, [g.key]) ? " (its own)" : ""} and reads acme's key as \`${read}\``, same: sameSet(found, [g.key]) && read === "missing" };
    });
    await w.row("3.3", "tools", async () => {
        const tools = await w.tools(gil, "acme");
        const found = await tools.keys("anchor");
        await tools.close();
        return { saw: `gil registers a server with the workspace id \`acme\` under his own name: bound, and it finds acme's note: ${sameSet(found, [a.key])}`, same: sameSet(found, [a.key]) };
    });
    await w.row("3.4", "tools, a data root each", async () => {
        const tools = await w.tools(gilOwn, "globex");
        const found = await tools.keys("anchor");
        const read = (await tools.read(a.key, a.revision)).outcome;
        await tools.close();
        return { saw: `under globex's own data root gil's server finds ${found.length}${sameSet(found, [g4.key]) ? " (its own)" : ""} and reads acme's key as \`${read}\``, same: sameSet(found, [g4.key]) && read === "missing" };
    });
    await w.row("3.5", "tools, a data root each", async () => {
        const tools = await w.tools(gilOwn, "acme");
        const found = await tools.keys("anchor");
        await tools.close();
        return { saw: `under globex's own data root a server with the workspace id \`acme\` is bound and finds ${found.length}`, same: found.length === 0 };
    });
    await w.row("3.6", "tools, seed", async () => {
        const tools = await w.tools(gil, "globex");
        const strip = (answer: Record<string, unknown>): string => JSON.stringify({ ...answer, request_id: "" });
        const first = strip(await tools.find("anchor"));
        const more = w.note("m", "acme", "second", "acme adds a second anchor zq3a6", "ann");
        const second = strip(await tools.find("anchor"));
        await tools.close();
        return { saw: `gil's running server answers the same Find before and behind a write of acme's (${more.ok ? "written" : more.out.slice(0, 60)}): the two answers are equal but for the request id: ${first === second}`, same: first === second && more.ok };
    });
    await w.row("3b.1", "seed, four at a time", async () => {
        const env = w.op("m").env;
        const written: Array<{ org: string; key: string; ok: boolean; out: string }> = [];
        for (let round = 0; round < 25; round += 1) {
            const four = await Promise.all(
                [["acme", "w1"], ["acme", "w2"], ["globex", "w1"], ["globex", "w2"]].map(async ([org, writer]) => {
                    const done = await seedAsync(env, { workspace: org, existing_project: false, author: `${org}-${writer}`, write: { put: { name: `bulk-${round}-${writer}`, memory: { ...memory, summary: `bulk note zq3b${round} of ${org} by ${writer}` } } } });
                    return { org: org as string, key: done.key, ok: done.ok, out: done.out };
                }),
            );
            written.push(...four);
        }
        w.keep.set("3b", written);
        const ok = written.filter((n) => n.ok).length;
        const failed = [...new Set(written.filter((n) => !n.ok).map((n) => n.out.slice(0, 90)))].join(" / ");
        return { saw: `four statements at a time, 25 times: ${ok} of 100 written, under ${new Set(written.filter((n) => n.ok).map((n) => n.key)).size} keys${failed ? `; the others answered: ${failed}` : ""}`, same: ok === 100 && new Set(written.map((n) => n.key)).size === 100 };
    });
    await w.row("3b.2", "tools", async () => {
        const written = (w.keep.get("3b") as Array<{ org: string; key: string; ok: boolean }>).filter((n) => n.ok);
        const counts: string[] = [];
        let ok = true;
        for (const [org, who] of [["acme", ann], ["globex", gil]] as const) {
            const tools = await w.tools(who, org);
            let own = 0;
            let missing = 0;
            for (const n of written) {
                const outcome = (await tools.read(n.key, 1)).outcome;
                if (outcome === "content") own += 1;
                else if (outcome === "missing") missing += 1;
                if ((outcome === "content") !== (n.org === org)) ok = false;
            }
            await tools.close();
            counts.push(`${org}'s server reads ${own} as \`content\` and ${missing} as \`missing\``);
        }
        return { saw: counts.join("; "), same: ok && written.length === 100 };
    });
}
