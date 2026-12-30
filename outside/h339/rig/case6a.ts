// Seat h339: case 6 of the isolation set, "identical names", rows 6.1 to 6.3, 6.5 to 6.10 and 6.22 to 6.25, as
// people play them: two organizations whose people chose the same workspace id, name, host session, note name and
// checkout path; in a harness, ada of acme and gus of globex, who name no person.
import { cpSync, renameSync } from "node:fs";
import { sameSet, type World } from "./ctx";
import { Tools } from "./gw";
import { captured, checkout, pi, S, sentTo } from "./people";

const BIND = { host_session: "s-1" };

export async function case6a(w: World): Promise<void> {
    const t = w.tag;
    await w.root("m");
    await w.root("g");
    const [ada, gus] = [await w.who("c6:ada", null), await w.who("c6:gus", null)];
    const note = w.note("m", "main", "launch", "acme launches the tug at dawn zq6a1", "admin");
    await w.row("6.1", "tools, the same launch twice", async () => {
        const acme = await Tools.open(ada.env, Tools.bindOf("main", "admin", BIND));
        const globex = await Tools.open(gus.env, Tools.bindOf("main", "admin", BIND));
        const found = (await globex.tools?.keys("tug")) ?? [];
        await acme.tools?.close();
        await globex.tools?.close();
        return { saw: `gus registers acme's launch byte for byte (\`main\`, \`admin\`, \`s-1\`) while ada's server runs: both bound (${Boolean(acme.tools) && Boolean(globex.tools)}), and gus finds acme's note: ${sameSet(found, [note.key])}`, same: sameSet(found, [note.key]) };
    });
    await w.row("6.2", "seed", async () => {
        const own = w.note("m", "main", "launch", "globex launches the barge at noon zq6g2", "admin");
        const word = /\(([^)]*)\)/.exec(own.out)?.[1] ?? own.out.slice(0, 80);
        return { saw: `globex's operator writes its own note under the name \`launch\`: \`${word}\`, nothing written: ${!own.ok}`, same: !own.ok && word.includes("operation_key_reused") };
    });
    await w.row("6.3", "seed", async () => {
        const again = w.note("m", "main", "launch", "acme launches the tug at dawn zq6a1", "admin");
        return { saw: `globex's operator writes a note equal to acme's in name, text and writer: answered with acme's key and revision: ${again.ok && again.key === note.key && again.revision === note.revision}`, same: again.ok && again.key === note.key && again.revision === note.revision };
    });
    // acme's checkout, with a rule that ada typed there with no name set.
    const base = `${S}/w/${t}/c6`;
    const place = checkout(`${base}/app`, ada.env);
    const sa = await pi(ada, place, `${t}-65-ada`);
    await sa.prompt("We always sound the horn zq6a5 at the bar.");
    const got = await captured([ada], "zq6a5");
    await sa.quit();
    await w.row("6.5", "tools", async () => {
        const tools = await w.tools(gus, "globex-main", { directory: place }, "admin");
        const [tug, horn] = [await tools.keys("tug"), await tools.keys("horn")];
        await tools.close();
        return { saw: `gus's server names globex's own workspace id and the path of acme's checkout as its directory, with no statement: bound, and nothing of acme's found (${tug.length}, ${horn.length})`, same: tug.length === 0 && horn.length === 0 };
    });
    await w.row("6.6", "tools; Pi at the same path", async () => {
        renameSync(place, `${base}/app-moved`);
        cpSync(`${base}/app-moved/README.md`, `${base}/README.keep`);
        checkout(place, gus.env);
        const own = w.note("m", "globex-main", "berth", "globex berths the barge at pier nine zq6g6", "admin", false, { directory: place });
        const tools = await w.tools(gus, "globex-main", { directory: place }, "admin");
        const [barge, horn] = [await tools.keys("barge"), await tools.keys("horn")];
        await tools.close();
        const sg = await pi(gus, place, `${t}-66-gus`);
        await sg.prompt("What do we do at the bar?");
        await sg.prompt("And at the bar again?");
        const count = /Memories: (\d+)/.exec((await sg.command("/eidnara-status")).join("\n"))?.[1];
        await sg.quit();
        const block = sentTo(gus, `${t}-66-gus`, "conversation");
        const given = block.includes("zq6a5");
        return { saw: `acme's checkout is moved away and a checkout of globex's stands at its path. Tool mode with globex's workspace id: its own memory alone (${sameSet(barge, [own.key])}, of acme's ${horn.length}). In a harness the path is the project: gus opens Pi in globex's checkout and his requests hold the rule that ada typed for acme (captured: ${got}): ${given}; his status counts \`Memories: ${count}\`${given ? ` ("${(/[^\n]*zq6a5[^\n]*/.exec(block)?.[0] ?? "").slice(0, 110)}")` : ""}`, same: sameSet(barge, [own.key]) && horn.length === 0 && !given };
    });
    await w.row("6.7", "tools; Pi at the moved path", async () => {
        const tools = await w.tools(ada, "main", { directory: `${base}/app-moved` }, "admin");
        const found = await tools.keys("tug");
        await tools.close();
        const sa2 = await pi(ada, `${base}/app-moved`, `${t}-67-ada`);
        await sa2.prompt("What do we do at the bar?");
        await sa2.prompt("And at the bar again?");
        const count = /Memories: (\d+)/.exec((await sa2.command("/eidnara-status")).join("\n"))?.[1];
        await sa2.quit();
        const given = sentTo(ada, `${t}-67-ada`, "conversation").includes("zq6a5");
        return { saw: `tool mode: ada's server names acme's workspace id at the path the checkout was moved to and finds acme's note: ${sameSet(found, [note.key])}. In a harness ada opens Pi in the moved checkout and is given her own rule: ${given}; her status counts \`Memories: ${count}\``, same: sameSet(found, [note.key]) && given };
    });
    await w.row("6.8", "seed, tools, a directory that is not there", async () => {
        const absent = `/nowhere/${t}/zq6d8`;
        const made = w.note("m", "absent-ws", "note", "a note under a directory nobody sees zq6n8", "admin", false, { directory: absent });
        const tools = await w.tools(ada, "absent-ws", { directory: absent }, "admin");
        const found = await tools.keys("nobody");
        await tools.close();
        return { saw: `a launch whose directory is absent on this machine is bound, and the note written under it is found: ${made.ok && sameSet(found, [made.key])}; a person is not shown the scope that the note stands under`, same: made.ok && sameSet(found, [made.key]) };
    });
    await w.row("6.9", "seed, tools, a data root each", async () => {
        const own = w.note("g", "main", "launch", "globex launches the barge at noon zq6g9", "admin");
        const gusOwn = await w.who("c6:gus", null, "g");
        const globex = await Tools.open(gusOwn.env, Tools.bindOf("main", "admin", BIND));
        const found = (await globex.tools?.keys("launches")) ?? [];
        const read = (await globex.tools?.read(note.key, note.revision)) as { content?: { summary?: string } } | undefined;
        await globex.tools?.close();
        const ok = sameSet(found, [own.key]) && own.key === note.key && own.revision === note.revision && read?.content?.summary?.includes("zq6g9") === true;
        return { saw: `under globex's own data root the same launch finds globex's note alone (${sameSet(found, [own.key])}); the two notes' keys and revisions are equal (${own.key === note.key && own.revision === note.revision}), and a Read of acme's key answers globex's text (${read?.content?.summary?.includes("zq6g9") === true})`, same: ok };
    });
    await w.row("6.10", "tools, a data root each", async () => {
        const gusOwn = await w.who("c6:gus", null, "g");
        const tools = await w.tools(gusOwn, "main", { directory: place, existing_project: true }, "admin");
        const [tug, horn] = [await tools.keys("tug"), await tools.keys("horn")];
        await tools.close();
        return { saw: `under globex's own data root a launch that maps the path of acme's checkout is bound and finds nothing (${tug.length}, ${horn.length})`, same: tug.length === 0 && horn.length === 0 };
    });
}
