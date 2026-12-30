// Seat h303: the waits that the README names, behind a clock moved for one person's processes alone (rig/clockshim.c).
// bun clock.ts <person> <phase>
//   start   : stop the daemon, then open a session under the moved clock (the harness starts the daemon under it); the status's start date shows the clock.
//   reopen  : (the person whose waiting messages were dropped) the session of the dropped messages opened again and typed in, under the moved clock.
//   work    : one session held open under the moved clock for <minutes>, a typed message every four minutes; the status at each.
//   end     : the status, the list and a scan.
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { OcSession, PiSession, homeOf, now, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";
import { open, repoOf, scan } from "./sess";

const [person, phase, arg] = process.argv.slice(2) as [string, string, string | undefined];
const OFFSET = 32 * 24 * 3600;
const shim = { LD_PRELOAD: `${S}/rig/clockshim.so`, H303_CLOCK_OFFSET_SECONDS: String(OFFSET) };
const env = { ...personEnv(person), ...shim };
const repo = repoOf(person);
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const file = `${S}/out/clock-${person}.jsonl`;
const act = (what: string, typed: string, said: string): void => {
    appendFileSync(file, `${JSON.stringify({ at: new Date().toISOString(), phase, what, typed, said: said.slice(0, 5000) })}\n`);
    console.log(`--- [${now()}] ${what} | ${typed}\n${said.slice(0, 1100)}`);
};
const memoryPart = (status: string): string => {
    const at = status.indexOf("**Memory:**");
    const started = /Model calls of Eidnara's daemon since it started, [^\n\\]*/.exec(status)?.[0] ?? "";
    return `${at >= 0 ? status.slice(at, at + 700) : status.slice(0, 500)} || ${started}`;
};
const talk = JSON.parse(readFileSync(`${S}/out/talk-${person}.json`, "utf8")) as { sessions: Record<string, { id: string; ref: string }> };

if (phase === "start") {
    const stop = run("eidnara", ["daemon", "stop"], personEnv(person), repo);
    act("the daemon stopped, on the host's clock", "eidnara daemon stop", stop.out.split("\n")[0] ?? "");
    const s = await open(person, "clock-start", shim);
    act("a session under the moved clock: status", "/eidnara-status", memoryPart(await s.command("/eidnara-status")));
    act("what it told at its start", "", s.told.filter((t) => !/^\[setStatus\]/.test(t)).join("\n").slice(0, 1500));
    await s.quit();
    act("daemon status, under the moved clock", "eidnara daemon status", run("eidnara", ["daemon", "status"], env, repo).out.slice(0, 900));
} else if (phase === "reopen") {
    const label = "clock-reopen";
    setCell(person, label);
    const s5 = talk.sessions.s5 as { id: string; ref: string };
    let prompt: (t: string) => Promise<string>;
    let command: (t: string) => Promise<string>;
    let quit: () => Promise<void>;
    if (person.startsWith("p")) {
        const pi = await PiSession.open(repo, env, `${rec}/${label}.jsonl`, `--session ${s5.ref}`);
        prompt = (t) => pi.prompt(t);
        command = async (t) => (await pi.command(t)).join("\n");
        quit = () => pi.quit();
    } else {
        const oc = await OcSession.open(repo, env, `${rec}/${label}.jsonl`, s5.id);
        prompt = (t) => oc.prompt(t);
        command = (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); };
        quit = () => oc.quit();
    }
    for (const line of ["Hello again.", "And once more."]) {
        act("typed in the session of the dropped messages", line, (await prompt(line).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
        await sleep(12_000);
    }
    const captures = peerRecords(person, label).filter((r) => r.caller === "memory_capture");
    const sent = captures.map((r) => JSON.stringify(r.body ?? r.cut ?? {})).join("\n");
    act("what the reading for memory was sent in this cell", `${captures.length} calls`, `made-up words in the calls: ${[...new Set(sent.match(/qvx\d\dzed/g) ?? [])].sort().join(",") || "-"}; named by the scripted extractor: ${[...new Set(captures.map((r) => r.reply?.text ?? "").join("\n").match(/qvx\d\dzed/g) ?? [])].sort().join(",") || "-"}`);
    act("status", "/eidnara-status", memoryPart(await command("/eidnara-status")));
    act("list", "/eidnara-memory-mark list", (await command("/eidnara-memory-mark list")).slice(0, 900));
    await quit();
} else if (phase === "work") {
    const minutes = Number(arg ?? "66");
    const s = await open(person, "clock-work", shim);
    const end = Date.now() + minutes * 60_000;
    for (let turn = 1; Date.now() < end; turn++) {
        const answer = await s.prompt(`Tell me about the hour${turn} module.`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
        act(`work turn ${turn}`, `Tell me about the hour${turn} module.`, `${answer.slice(0, 80)} || ${memoryPart(await s.command("/eidnara-status").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`))} || told: ${s.told.filter((t) => !/^\[setStatus\]/.test(t)).slice(-2).join(" | ").slice(0, 600)}`);
        await sleep(4 * 60_000);
    }
    await s.quit();
    writeFileSync(`${S}/out/clock-${person}-work.done`, new Date().toISOString());
} else if (phase === "end") {
    const s = await open(person, "clock-end", shim);
    act("status", "/eidnara-status", memoryPart(await s.command("/eidnara-status")));
    act("list", "/eidnara-memory-mark list", (await s.command("/eidnara-memory-mark list")).slice(0, 1200));
    await s.quit();
    act("scan", "", scan(person, "clock-end"));
} else throw new Error(`no such phase: ${phase}`);
process.exit(0);
