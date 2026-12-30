// Seat h303: one way of forgetting, done as the README words it. bun way.ts <person> <way>
// Each way: a scan before, the act with every answer kept word for word, a scan behind it and before any look, then the look.
import { readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { HOST_BIN, homeOf, now, peerDir, personEnv, run, S, sleep } from "./lib";
import { look, open, repoOf, scan, harnessOf } from "./sess";
import { firstOf, marker } from "./words";

const [person, way, mode] = process.argv.slice(2) as [string, string, string | undefined];
const env = personEnv(person);
const repo = repoOf(person);
const install = `${homeOf(person)}/eidnara-install`;
const ids = (existsSync(`${S}/out/ids-${person}.json`) ? JSON.parse(readFileSync(`${S}/out/ids-${person}.json`, "utf8")) : {}) as Record<string, string[]>;
const idOf = (n: number): string => (ids[marker(n)] ?? [])[0] ?? "";
const f = firstOf(person);
const out: Record<string, unknown> = { person, way, began: new Date().toISOString(), acts: [] as unknown[] };
const acts = out.acts as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/way-${person}-${way}.json`, JSON.stringify(out, null, 1));
const act = (what: string, typed: string, said: string, extra: Record<string, unknown> = {}): void => {
    acts.push({ at: now(), what, typed, said: said.length > 7000 ? `${said.slice(0, 7000)} [cut of ${said.length}]` : said, ...extra });
    save();
};

/** A command of the memory mark: typed once; where no dialog confirmed it and the answer names a line that ends in --yes, that line is typed. */
async function mark(s: Awaited<ReturnType<typeof open>>, what: string, line: string): Promise<void> {
    const toldFrom = s.told.length;
    const first = await s.command(line).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
    act(`${what}: first answer`, line, first, { dialogs: s.told.slice(toldFrom).filter((t) => /^\[(confirm|select|input)\]/.test(t)) });
    const yesLine = /(\/eidnara-memory-mark [^\n`"\\]*--yes)/.exec(first)?.[1];
    if (yesLine) {
        const second = await s.command(yesLine).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
        act(`${what}: the line that ends in --yes`, yesLine, second);
    }
}
function cli(what: string, bin: string, args: string[], cwd = install): { status: number | null; out: string } {
    const done = run(bin, args, env, cwd, 180_000);
    act(what, `${bin.replace(`${homeOf(person)}/eidnara-install/`, "")} ${args.join(" ")}`, done.out, { exit: done.status });
    return done;
}

out.scanBefore = scan(person, `${way}-pre`);
save();
let lookNumbers: number[] | undefined;
if (way === "drop") {
    const s = await open(person, `way-${way}`);
    act("status before", "/eidnara-status", (await s.command("/eidnara-status")).replace(/[\s\S]*\*\*Memory:\*\*/, "**Memory:**").slice(0, 1200));
    await mark(s, "drop-waiting", "/eidnara-memory-mark drop-waiting");
    await sleep(1500);
    act("status behind", "/eidnara-status", (await s.command("/eidnara-status")).replace(/[\s\S]*\*\*Memory:\*\*/, "**Memory:**").slice(0, 1200));
    await s.quit();
    rmSync(`${peerDir(person)}/failcapture`, { force: true });
    act("the scripted provider takes the reading for memory again", "(seat) rm failcapture", "");
} else if (way === "marks") {
    const s = await open(person, `way-${way}`);
    await mark(s, "mark_stale", `/eidnara-memory-mark mark_stale ${idOf(f)}`);
    await mark(s, "explicit_reject", `/eidnara-memory-mark explicit_reject ${idOf(f + 1)}`);
    await mark(s, "quarantine", `/eidnara-memory-mark quarantine ${idOf(f + 2)}`);
    await s.quit();
} else if (way === "erase") {
    // README, Erasing one memory: from the install directory, with a harness open.
    const s = await open(person, `way-${way}`);
    let done = cli("erase-record", "node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host", ["workspace", "erase-record", "--workspace", "any", "--directory", repo, "--key", idOf(f + 4), "--operator", "me"]);
    for (let again = 1; again <= 3 && done.status === 1 && /"state":"pending"/.test(done.out); again++) {
        await sleep(3000);
        done = cli(`erase-record again (${again})`, "node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host", ["workspace", "erase-record", "--workspace", "any", "--directory", repo, "--key", idOf(f + 4), "--operator", "me"]);
    }
    await s.quit();
} else if (way === "ids") {
    // The list alone, with no typed message: the ids for the scan and the ways.
    const s = await open(person, `way-${way}`);
    for (let page = 1; page <= 12; page++) {
        const said = await s.command(page === 1 ? "/eidnara-memory-mark list" : `/eidnara-memory-mark list ${page}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
        for (const m of said.matchAll(/(mem_[0-9a-f]{32})[^\n]*\\?n?\s*[^\n]*?(qvx\d\dzed)/g)) ids[m[2] as string] = [m[1] as string];
        const pages = /page \d+ of (\d+)/.exec(said);
        if (!pages || page >= Number(pages[1])) break;
    }
    writeFileSync(`${S}/out/ids-${person}.json`, JSON.stringify(ids, null, 1));
    act("ids from the list", "/eidnara-memory-mark list (each page)", JSON.stringify(ids));
    await s.quit();
} else if (way.startsWith("ocdel-s")) {
    const talk = JSON.parse(readFileSync(`${S}/out/talk-${person}.json`, "utf8")) as { sessions: Record<string, { id: string }> };
    const s = await open(person, `way-${way}`);
    for (const k of way.slice(7).split("")) {
        const target = talk.sessions[`s${k}`]?.id as string;
        const response = await fetch(`${s.oc?.url}/session/${target}`, { method: "DELETE" });
        act(`delete session S${k} in OpenCode`, `DELETE /session/${target}`, `${response.status} ${(await response.text()).slice(0, 300)}`);
        await sleep(3000);
    }
    await sleep(3000);
    await s.quit();
} else if (way === "ocdelete") {
    // README: deleting an OpenCode session where the plugin is on removes its session rows from the Memory Store.
    const talk = JSON.parse(readFileSync(`${S}/out/talk-${person}.json`, "utf8")) as { sessions: Record<string, { id: string }> };
    const target = talk.sessions.s3?.id as string;
    const s = await open(person, `way-${way}`);
    const response = await fetch(`${s.oc?.url}/session/${target}`, { method: "DELETE" });
    act("delete the session in OpenCode (the server's DELETE /session/:id, as its terminal's delete sends)", `DELETE /session/${target}`, `${response.status} ${(await response.text()).slice(0, 300)}`);
    await sleep(4000);
    act("what OpenCode told", "", s.told.join("\n"));
    await s.quit();
} else if (way === "inject-off" || way === "memory-off" || way === "enabled-off" || way === "restore") {
    const file = `${homeOf(person)}/.config/eidnara/eidnara.jsonc`;
    if (!existsSync(`${file}.h303-kept`)) writeFileSync(`${file}.h303-kept`, readFileSync(file));
    const kept = JSON.parse(readFileSync(`${file}.h303-kept`, "utf8")) as Record<string, unknown> & { memory: Record<string, unknown> };
    if (way === "inject-off") kept.memory = { ...kept.memory, auto_inject: { enabled: false } };
    if (way === "memory-off") kept.memory = { ...kept.memory, enabled: false };
    if (way === "enabled-off") kept.enabled = false;
    writeFileSync(file, `${JSON.stringify(kept, null, 2)}\n`);
    act("the user file", file, readFileSync(file, "utf8"));
    lookNumbers = [f + 12, f + 13];
} else if (way === "delete-memory") {
    let done = cli("delete-memory", "node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host", ["workspace", "delete-memory", "--workspace", "any", "--directory", repo, "--operator", "me"]);
    for (let again = 1; again <= 3 && done.status === 1 && /"state":"pending"/.test(done.out); again++) {
        await sleep(3000);
        done = cli(`delete-memory again (${again})`, "node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host", ["workspace", "delete-memory", "--workspace", "any", "--directory", repo, "--operator", "me"]);
    }
} else if (way === "remove-all") {
    cli("eidnara daemon stop", "eidnara", ["daemon", "stop"], repo);
    cli("eidnara daemon status", "eidnara", ["daemon", "status"], repo);
    const share = `${homeOf(person)}/.local/share`;
    const gone: string[] = [];
    for (const path of [`${share}/eidnara`, `${share}/search-families`, `${share}/search-lifecycle`, `${share}/.eidnara-coordination`]) {
        if (existsSync(path)) gone.push(path);
        rmSync(path, { recursive: true, force: true });
    }
    const tmp = env.TMPDIR as string;
    const names = run("bash", ["-c", `ls -d ${tmp}/eidnara-* 2>/dev/null; rm -rf ${tmp}/eidnara-*`], env, tmp).out;
    act("deleted, as the section lists", "rm -rf", `${gone.join("\n")}\n${names}`);
} else if (way !== "none") throw new Error(`no such way: ${way}`);

out.scanBehind = scan(person, `${way}-post`);
save();
if (mode === "nolook") {
    console.log(`WAY ${person} ${way} (no look) ${now()}\n-- before\n${out.scanBefore}-- behind\n${out.scanBehind}`);
    process.exit(0);
}
const l = await look(person, way, lookNumbers);
out.look = { block: l.block, searchFound: Object.entries(l.search).filter(([, v]) => v.found).map(([k]) => k), listed: Object.keys(l.list).sort(), toldAtOpen: l.toldAtOpen, told: l.told.slice(0, 12) };
out.ended = new Date().toISOString();
save();
console.log(`WAY ${person} ${way} ${harnessOf(person)} ${now()}\n-- before\n${out.scanBefore}-- behind\n${out.scanBehind}-- look: block ${l.block.join(",") || "-"}\n   search ${(out.look as { searchFound: string[] }).searchFound.join(",") || "-"}\n   list ${Object.keys(l.list).sort().join(",") || "-"}`);
process.exit(0);
