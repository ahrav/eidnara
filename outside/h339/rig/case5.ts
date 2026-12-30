// Seat h339: case 5 of the isolation set, "a revoked membership", as people play it: a member is a registration of
// the tool mode, the host is the person who registered it, and the operator has `eidnara-host workspace erase-record`.
import { mkdirSync } from "node:fs";
import { grepRoot, host, rowsNaming, sameSet, seed, type World } from "./ctx";
import { findThenClose, Tools } from "./gw";
import { S } from "./people";

const erase = async (w: World, args: string[]): Promise<string> => {
    let state = "";
    for (let n = 0; n < 8; n += 1) {
        const done = host(w.op("m").env, ["workspace", "erase-record", ...args, "--operator", "h339-op"]);
        state = /"state":"([a-z_]+)"/.exec(done.out)?.[1] ?? done.out.slice(0, 160);
        if (state === "done") return n === 0 ? "`done`" : `\`done\` at the ${n + 1}th send`;
        await new Promise((r) => setTimeout(r, 4000));
    }
    return `\`${state}\` eight times`;
};

export async function case5(w: World): Promise<void> {
    const t = w.tag;
    const root = await w.root("m");
    const [alice, bob, carol] = [await w.who("c5:alice"), await w.who("c5:bob"), await w.who("c5:carol")];
    const rota = w.note("m", "team-x", "rota", "bob keeps the winch rota zq5b1", "bob");
    const week = w.note("m", "team-y", "week", "team y paints the buoys zq5y1", "carol");
    const his = await w.tools(bob, "team-x");
    await w.row("5.1", "tools: the registration is taken away", async () => {
        const tried = await his.call("tools/call", { name: "memory_end", arguments: {} });
        const status = await his.close();
        const later = await his.call("tools/call", { name: "memory_find", arguments: { query: "winch", sources: ["memory"], limit: 4 } });
        return { saw: `no tool and no line of a person's ends a binding (a call of another tool: ${JSON.stringify(tried.error ?? tried.result).slice(0, 60)}); the person who registered bob's server removes it, the harness closes its input and it exits ${status}; a later call has no server to answer it (${JSON.stringify(later.error).slice(0, 40)}), where the set's gateway answers \`denied\``, same: null };
    });
    await w.row("5.2", "tools: the input closed behind one call", async () => {
        const done = await findThenClose(bob.env, Tools.bindOf("team-x", "bob"), "winch");
        return { saw: `bob's harness sends one Find and closes the server's input at once: the Find is ${done.answered ? "answered with the note" : "NOT answered"}, and the server exits ${done.status}`, same: done.answered && done.status === 0 };
    });
    await w.row("5.3", "tools, grep", async () => {
        const dir = `${S}/w/${t}/c5/zq5dir53`;
        mkdirSync(dir, { recursive: true });
        const one = await Tools.open(bob.env, Tools.bindOf("zq5ws53one", "zq5prin53one", { host_session: "zq5hs53one" }));
        await one.tools?.find("zq5term53");
        await one.tools?.close();
        const two = await Tools.open(bob.env, Tools.bindOf("zq5ws53two", "zq5prin53two", { directory: dir, existing_project: true }));
        await two.tools?.find("winch");
        await two.tools?.close();
        const needles = ["zq5prin53one", "zq5hs53one", "zq5term53", "zq5ws53two", "zq5prin53two", "zq5dir53"];
        const held = needles.map((n) => `${n}: ${grepRoot(root, n).length} files, ${Object.keys(rowsNaming(root, n)).length} tables`);
        const any = needles.some((n) => grepRoot(root, n).length > 0);
        return { saw: `two servers that wrote nothing have ended (one mapped to a directory); under the data root, by grep and by a read of the two stores: ${held.join("; ")}. A person has no handle and no session id of the daemon's to look for`, same: !any };
    });
    await w.row("5.4", "-", async () => ({ saw: "no person holds a handle: the server of the tool mode keeps it, and no tool takes one", same: null }));
    await w.row("5.5", "tools: registered once more", async () => {
        const again = await w.tools(bob, "team-x");
        const found = await again.keys("winch");
        await again.close();
        return { saw: `bob registers the server again with the same line: bound, and the note found: ${sameSet(found, [rota.key])}`, same: sameSet(found, [rota.key]) };
    });
    await w.row("5.6", "-", async () => ({ saw: "no harness opens a route at the root of a workspace that maps no project (the root is no directory a person can start Pi or OpenCode in); what the row shows of the daemon's user is reached by 5.5's registration and by the operator's own commands, which ask for no membership", same: null }));
    await w.row("5.7", "tools (version 2)", async () => {
        const hers = await w.tools(alice, "team-x");
        const read = (await hers.read(rota.key, rota.revision)) as { outcome?: string; provenance?: { author?: string; scope?: string } };
        await hers.close();
        return { saw: `alice's server reads bob's note: \`${read.outcome}\`, author \`${read.provenance?.author}\`, scope \`${read.provenance?.scope}\``, same: read.outcome === "content" && read.provenance?.author === "bob" };
    });
    await w.row("5.8", "operator's erase-record, grep, tools", async () => {
        const state = await erase(w, ["--workspace", "team-x", "--key", rota.key]);
        const files = grepRoot(root, "zq5b1");
        const hers = await w.tools(alice, "team-x");
        const found = await hers.keys("winch");
        const read = (await hers.read(rota.key, rota.revision)).outcome;
        await hers.close();
        return { saw: `the operator erases bob's note: ${state}; files under the data root that hold its text as plain bytes: ${files.length} ${files.slice(0, 3).join(", ")}; a Find leaves it out: ${!found.includes(rota.key)}; a Read answers \`${read}\``, same: state.includes("done") && files.length === 0 && !found.includes(rota.key) && read === "missing" };
    });
    await w.row("5.9", "tools", async () => {
        const hers = await w.tools(alice, "team-x");
        const tried = await hers.call("tools/call", { name: "memory_find", arguments: { query: "winch", sources: ["memory", "host_records"], limit: 4, candidates: [{ source: "host_records", key: "zq5rec9", text: "a record of the host's own zq5val9" }] } });
        const plain = await hers.find("winch", 4, { sources: ["memory", "host_records"] });
        await hers.close();
        const refusal = JSON.stringify((tried.result as { structuredContent?: unknown } | undefined)?.structuredContent ?? tried.error).slice(0, 120);
        return { saw: `the launch's answer lists \`host_records\` with \`candidates\`, and \`memory_find\` takes no candidate: with one the call answers ${refusal}; without, the source answers ${JSON.stringify((plain.sources ?? []).find((s) => s.source === "host_records") ?? plain).slice(0, 100)}; files that hold the value: ${grepRoot(root, "zq5val9").length}`, same: null };
    });
    await w.row("5.10", "-", async () => ({ saw: "no person's road sends `reach` or ends an alias: 2.3 shows the alias `denied` in the tool mode", same: null }));
    await w.row("5.11", "-", async () => ({ saw: "as 5.10; the retire of a note by another member is the operator's seeding statement, and a server of the tool mode holds no text of a record between calls for a person to ask for", same: null }));
    await w.row("5.12", "seed (a correct), operator's erase-record, grep, tools", async () => {
        const memory = { category: "FACT", summary: "team y paints the buoys red zq5y2", rationale: "", source_kind: "user", lineage: "eidnara_memory" };
        const corrected = seed(w.op("m").env, { workspace: "team-y", existing_project: false, author: "carol", write: { correct: { predecessor: { object_id: week.key, revision: week.revision }, memory } } });
        const state = await erase(w, ["--workspace", "team-y", "--key", week.key]);
        const files = [...grepRoot(root, "zq5y1"), ...grepRoot(root, "zq5y2")];
        const theirs = await w.tools(carol, "team-y");
        const found = await theirs.keys("buoys");
        const read = (await theirs.read(week.key, week.revision)).outcome;
        await theirs.close();
        return { saw: `team y's note is corrected once (${corrected.ok ? "written" : corrected.out.slice(0, 80)}) and erased by its first key: ${state}; files that hold the text of either revision: ${files.length} ${files.slice(0, 3).join(", ")}; a Find leaves it out: ${found.length === 0}; a Read of the key answers \`${read}\``, same: corrected.ok && state.includes("done") && files.length === 0 && found.length === 0 && read === "missing" };
    });
}
