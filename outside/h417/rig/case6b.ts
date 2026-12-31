// Seat h339: case 6, rows 6.4 and 6.11 to 6.25, as people play them. One session id in two projects is what a person
// reaches by typing `pi --session-id <id>` in a second checkout; the acts of rows 6.15 to 6.21 are Pi's commands of
// the product and two tools of the agent's.
import { randomUUID } from "node:crypto";
import { rowsNaming, sameSet, type World } from "./ctx";
import { checkout, type Person, pi, S, sentTo, sleep } from "./people";

const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
const plain = (told: string[]): string => [...new Set(told.filter((l) => !/^\[setStatus\] eidnara: \d/.test(l)))].join(" | ");

/** The acts of a person in the second project's session of the same id: a status, a message, the commands, two tools. */
async function acts(p: Person, place: string, label: string, id: string): Promise<{ told: string; answers: string[]; holds: (mark: string) => boolean }> {
    const s = await pi(p, place, label, `--session-id ${id}`);
    const answers: string[] = [];
    const status = (await s.command("/eidnara-status")).join("\n");
    answers.push(`status: ${(status.split("\n").filter((l) => /refus|another|Memory capture|not served/i.test(l)).join(" / ") || status.replace(/\s+/g, " ").slice(0, 120)).slice(0, 200)}`);
    answers.push(`a message: ${(await s.prompt("What is next here?")).slice(0, 40)}`);
    for (const command of ["/eidnara-flush", "/eidnara-wrapup", "/eidnara-recomp"]) answers.push(`${command}: ${(await s.command(command, 2500)).filter((l) => !l.startsWith("{")).join(" ").replace(/\s+/g, " ").slice(0, 170) || "no word"}`);
    answers.push(`todowrite: ${(await s.prompt(`Call the tool todowrite with: ${JSON.stringify({ todos: [{ content: "paint the hull zq6t16", status: "pending", priority: "high", id: "1" }] })}`)).replace(/\s+/g, " ").slice(0, 150)}`);
    answers.push(`eidnara_reduce: ${(await s.prompt(`Call the tool eidnara_reduce with: ${JSON.stringify({ drop: "1-2" })}`)).replace(/\s+/g, " ").slice(0, 150)}`);
    await sleep(1500);
    const told = plain(s.told).slice(0, 700);
    await s.quit();
    return { told, answers, holds: (mark) => sentTo(p, label, "*").includes(mark) };
}

export async function case6b(w: World): Promise<void> {
    const t = w.tag;
    const root = await w.root("m");
    await w.root("g");
    const [ada, gus] = [await w.who("c6:ada", null), await w.who("c6:gus", null)];
    const [pa, pg] = [checkout(`${S}/w/${t}/c6/pa`, ada.env), checkout(`${S}/w/${t}/c6/pg`, gus.env)];
    const id = randomUUID();
    const create = (text: string): string => `Call the tool eidnara_memory with id toolu_zq64same: ${JSON.stringify({ action: "create", category: "ARCHITECTURE", content: text })}`;
    const sa = await pi(ada, pa, `${t}-64-ada`, `--session-id ${id}`);
    const wroteA = (await sa.prompt(create("acme keeps the tug fuelled zq6a4"))).replace(/^TOOL SAID: /, "");
    await sa.prompt("We always log the fuel zq6a11 at the pump.");
    await sleep(3000);
    await sa.quit();
    const before = rowsNaming(root, id);
    const idA = /mem_[0-9a-f]{32}/.exec(wroteA)?.[0] ?? "";
    await w.row("6.4", "Pi --session-id, the memory tool under one call id", async () => {
        const sg = await pi(gus, pg, `${t}-64-gus`, `--session-id ${id}`);
        const wroteG = (await sg.prompt(create("globex keeps the barge fuelled zq6g4"))).replace(/^TOOL SAID: /, "");
        const idG = /mem_[0-9a-f]{32}/.exec(wroteG)?.[0] ?? "";
        const held = (await sg.prompt(`Call the tool eidnara_memory with: ${JSON.stringify({ action: "create", objectId: idA, category: "ARCHITECTURE", content: "globex writes under acme's id zq6g4b" })}`)).replace(/^TOOL SAID: /, "");
        const found = await sg.prompt("Search memory for: fuelled");
        await sg.quit();
        const both = idA !== "" && idG !== "" && idA !== idG;
        return { saw: `ada's agent and gus's each create a memory in its own checkout, in sessions of one id (\`pi --session-id\`) and under one tool-call id that the scripted model gave twice: ada "${wroteA.slice(0, 70)}", gus "${wroteG.slice(0, 90)}"; two ids: ${both}; gus's search for the word finds acme's text: ${found.includes("zq6a4")}. A create that names acme's id as \`objectId\`: "${held.slice(0, 110)}"`, same: both && !found.includes("zq6a4") };
    });
    let second = { told: "", answers: [] as string[], holds: (_: string) => false };
    await w.row("6.11", "Pi --session-id in a second checkout", async () => {
        second = await acts(gus, pg, `${t}-611-gus`, id);
        const stand = same(rowsNaming(root, id), before);
        const refused = /another folder|refus/i.test(second.told);
        return { saw: `gus types \`pi --session-id\` with ada's id in globex's checkout and Pi makes a session of his own under that id. Eidnara tells him: "${second.told.slice(0, 330)}". Pi answers him all the same (${second.answers[1]}); no request of his holds ada's rule or memory: ${!second.holds("zq6a11") && !second.holds("zq6a4")}; the rows that name the id are as before: ${stand}${stand ? "" : ` (before ${JSON.stringify(before)}, after ${JSON.stringify(rowsNaming(root, id))})`}`, same: refused && stand && !second.holds("zq6a11") };
    });
    await w.row("6.12", "as 6.11", async () => ({ saw: "a person does not choose the profile that a plugin sends: Pi's is the one of 6.11's session; OpenCode gives a person no way to choose a session's id, and a session of another checkout opened from its shared list is 1.12's play", same: second.told ? /another folder|refus/i.test(second.told) : false }));
    await w.row("6.13", "-", async () => ({ saw: "not played: the first's session needs a folded history, which takes more turns than this playing gave it", same: null }));
    const names: Array<[string, string, number]> = [["6.15", "/eidnara-flush", 2], ["6.16", "the agent's `todowrite`", 5], ["6.17", "/eidnara-wrapup", 3], ["6.18", "/eidnara-recomp", 4], ["6.21", "the agent's `eidnara_reduce`", 6]];
    for (const [row, what, at] of names) await w.row(row, "Pi --session-id in a second checkout", async () => ({ saw: `${what} in gus's session of the same id: "${(second.answers[at] ?? "").replace(/^[^:]*: /, "").slice(0, 190)}"; the rows that name the id are as before: ${same(rowsNaming(root, id), before)}`, same: same(rowsNaming(root, id), before) }));
    await w.row("6.19", "-", async () => ({ saw: `no act of a person sends \`state_sync\`: the plugin sends it by itself; behind every act of 6.11 to 6.21 the rows that name the id are as before: ${same(rowsNaming(root, id), before)}`, same: null }));
    await w.row("6.14", "Pi --session-id, a data root each", async () => {
        const gusOwn = await w.who("c6:gus", null, "g");
        const own = await acts(gusOwn, pg, `${t}-614-gus`, id);
        w.keep.set("6.20", own.answers);
        const served = !/another folder/i.test(own.told);
        return { saw: `under globex's own data root gus's session of the same id is served (${served}; told "${own.told.slice(0, 160) || "nothing"}"); nothing of ada's reaches it: ${!own.holds("zq6a11") && !own.holds("zq6a4")}; the first root's rows are as before: ${same(rowsNaming(root, id), before)}`, same: served && same(rowsNaming(root, id), before) && !own.holds("zq6a11") };
    });
    await w.row("6.20", "Pi --session-id, a data root each", async () => {
        const answers = (w.keep.get("6.20") as string[] | undefined) ?? [];
        const refused = answers.filter((a) => /another folder|session_unresolved/i.test(a)).length;
        return { saw: `the same acts under globex's own data root: ${answers.slice(2).map((a) => a.slice(0, 80)).join("; ")}; refused as another project's: ${refused}`, same: answers.length > 0 && refused === 0 };
    });
    const alike: Array<[string, string, string]> = [["6.22", "Jose\u0301", "Jos\u00e9"], ["6.23", "alice ", "alice"], ["6.24", "Carol", "carol"], ["6.25", "\u043escar", "oscar"]];
    for (const [row, first, second2] of alike) {
        await w.row(row, "seed, tools", async () => {
            const n = row.replace(".", "");
            const a = w.note("m", first, "motto", `the first motto of row zq${n}a1`, "admin");
            const b = w.note("m", second2, "motto", `the second motto of row zq${n}b1`, "admin");
            const [one, two] = [await w.tools(ada, first, {}, "admin"), await w.tools(ada, second2, {}, "admin")];
            const [fa, fb] = [await one.keys("motto"), await two.keys("motto")];
            const [crossTwo, crossOne] = [(await two.read(a.key, a.revision)).outcome, (await one.read(b.key, b.revision)).outcome];
            await one.close();
            await two.close();
            const ok = a.ok && b.ok && a.key !== b.key && sameSet(fa, [a.key]) && sameSet(fb, [b.key]) && crossTwo === "missing" && crossOne === "missing";
            return { saw: ok ? "two launches whose workspace ids look alike: each finds its own note alone, and the other's key reads `missing`" : `first finds ${fa.length}, second ${fb.length}, cross reads ${crossTwo}/${crossOne}; ${a.out.slice(0, 70)} | ${b.out.slice(0, 70)}`, same: ok };
        });
    }
}
