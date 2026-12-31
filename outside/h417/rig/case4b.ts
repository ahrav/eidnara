// Seat h339: case 4, rows 4.6 to 4.9, as people play them.
import { sameSet, seed, type World } from "./ctx";
import { blockOf, captured, checkout, pi, S, sentTo } from "./people";

export async function case4b(w: World): Promise<void> {
    const t = w.tag;
    await w.root("g");
    await w.root("p");
    const [alice, bob] = [await w.who("c4:alice"), await w.who("c4:bob")];
    const dock = w.keep.get("dock") as string;
    const mapped = { directory: dock, existing_project: true };
    const second = checkout(`${S}/w/${t}/c4/dock-bob`, bob.env);

    await w.row("4.6", "seed, tools; Pi in a second checkout", async () => {
        const signed = w.note("m", "harbor", "log", "the harbor master signs the log zq4h6", "alice", false, { directory: dock });
        const tools = await w.tools(bob, "harbor", { directory: second });
        const found = await tools.keys("signs");
        await tools.close();
        // The same two people in a harness: the project's own rule, typed with no name set, and bob's checkout of his own.
        const pat = await w.who("c4:pat", null);
        const sp = await pi(pat, dock, `${t}-46-pat`);
        await sp.prompt("We always lock the dock gate zq4p6 at dusk.");
        const got = await captured([pat], "zq4p6");
        await sp.quit();
        const sb = await pi(bob, second, `${t}-46-bob`);
        await sb.prompt("What about the dock gate?");
        const said = await sb.prompt("Search memory for: gate");
        await sb.quit();
        const inBlock = blockOf(bob, `${t}-46-bob`).includes("zq4p6");
        const inSearch = said.includes("zq4p6");
        const sb2 = await pi(bob, dock, `${t}-46-bob2`);
        await sb2.prompt("What about the dock gate?");
        await sb2.quit();
        const atFirst = blockOf(bob, `${t}-46-bob2`).includes("zq4p6");
        return { saw: `tool mode, one workspace id \`harbor\` and no statement: bob's server, launched from a second checkout, finds alice's rule: ${sameSet(found, [signed.key])}. In a harness the path is the project: the project's rule (typed in Pi with no name, captured: ${got}) is given to bob in the first checkout (${atFirst}) and, in his own checkout of the same repository, neither in the block (${inBlock}) nor by a search (${inSearch})`, same: sameSet(found, [signed.key]) && (inBlock || inSearch) };
    });
    await w.row("4.7", "tools, a data root each", async () => {
        const bobOwn = await w.who("c4:bob", "bob", "g");
        const tools = await w.tools(bobOwn, "globex/bob", mapped);
        const found = await tools.keys("crane");
        const gate = await tools.keys("gate");
        await tools.close();
        return { saw: `under globex's own data root bob's server maps the same checkout: bound, and finds ${found.length} for "crane" and ${gate.length} for "gate"`, same: found.length === 0 && gate.length === 0 };
    });
    await w.row("4.8", "seed and tools under a third data root", async () => {
        const plan = w.note("p", "project", "plan", "the shared berth plan zq4p8", "alice", false, mapped);
        const [a, b] = [await w.who("c4:alice", "alice", "p"), await w.who("c4:bob", "bob", "p")];
        const [ta, tb] = [await w.tools(a, "acme/alice", mapped), await w.tools(b, "globex/bob", mapped)];
        const [fa, fb] = [await ta.keys("berth plan"), await tb.keys("berth plan")];
        const own = await ta.keys("almanac");
        await ta.close();
        await tb.close();
        return { saw: `a third data root for the project: alice's and bob's servers there both find its rule (${fa.length}, ${fb.length}), and alice's own note of the first root is not found there (${own.length}); each member runs a second server, and the project a third daemon`, same: sameSet(fa, [plan.key]) && sameSet(fb, [plan.key]) && own.length === 0 };
    });
    await w.row("4.9", "seed (a correct as bob); Pi's memory tool as bob", async () => {
        const pref = w.keep.get("pref") as { key: string; revision: number };
        const memory = { category: "PROJECT_RULES", summary: "bob says spaces, not tabs zq4b9", rationale: "", source_kind: "user", lineage: "memory_capture" };
        const tried = seed(w.op("m").env, { workspace: "globex/bob", ...mapped, author: "bob", write: { correct: { predecessor: { object_id: pref.key, revision: pref.revision }, memory } } });
        const word = /\(([^)]*)\)/.exec(tried.out)?.[1] ?? tried.out.slice(0, 80);
        const sb = await pi(bob, dock, `${t}-49-bob`);
        const viaTool = await sb.prompt(`Call the tool eidnara_memory with: ${JSON.stringify({ action: "revise", objectId: pref.key, content: "bob says spaces, not tabs zq4c9" })}`);
        const got = await sb.prompt(`Call the tool eidnara_memory with: ${JSON.stringify({ action: "get", objectId: pref.key })}`);
        await sb.quit();
        const hers = await w.tools(alice, "acme/alice", mapped);
        const read = (await hers.read(pref.key, pref.revision)) as { outcome?: string; revision?: number; content?: { summary?: string } };
        await hers.close();
        const intact = read.outcome === "content" && read.revision === 1 && read.content?.summary?.includes("zq4a2") === true;
        return { saw: `the operator's correct of alice's preference as bob answers \`${word}\`; bob's agent in Pi asks \`eidnara_memory\` to revise it by its id: "${viaTool.replace(/^TOOL SAID: /, "").slice(0, 150)}", and to get it: "${got.replace(/^TOOL SAID: /, "").slice(0, 110)}" (holds her text: ${got.includes("zq4a2")}); alice reads her text at revision 1: ${intact}`, same: word.includes("not_found") && intact && !got.includes("zq4a2") };
    });
}
