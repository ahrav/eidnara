// Seat h317's console: holds the people's harness sessions open and types what a file of commands says, one line a
// command, so that four sessions stay open across the seat's steps. bun console.ts
//   open <who>-<pi|oc>            a new session in that person's checkout for that harness
//   resume <who>-<pi|oc>          the same session again in a new process (Pi: --continue; OpenCode: its id on a new server)
//   say <session> <line>          one typed message and the agent's whole turn
//   sayw <session> <line>         the same, and a wait for the reading of the message for memory
//   saybg <session> <line>        the same typed message, not waited for (a turn in flight)
//   cmd <session> </command ...>  one of the product's commands
//   sh <who> <shell line>         a shell line as that person
//   close <session>, wait, quit
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { type Lane, now, OcSession, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const R = "/home/tsw/research/outside/h317";
const CTL = `${S}/ctl`;
mkdirSync(CTL, { recursive: true });
mkdirSync(`${R}/rec`, { recursive: true });
const CMDS = `${CTL}/cmds.txt`;
const DONE = `${CTL}/done.txt`;
if (!existsSync(CMDS)) writeFileSync(CMDS, "");
writeFileSync(DONE, "");
const LOG = `${R}/out/console.log`;
const say = (...parts: unknown[]): void => {
    const line = `${now()} ${parts.map((p) => (typeof p === "string" ? p : JSON.stringify(p))).join(" ")}`;
    appendFileSync(LOG, `${line}\n`);
    console.log(line);
};

const lanes: Record<string, Lane> = { ben: { name: "ben", port: 18317 }, cyd: { name: "cyd", port: 18318 }, dan: { name: "cyd", port: 18318 }, eve: { name: "cyd", port: 18318 }, fay: { name: "ben", port: 18317 }, gus: { name: "cyd", port: 18318 }, hal: { name: "ben", port: 18317 }, ivy: { name: "cyd", port: 18318 } };
const envOf = (who: string): Record<string, string> => personEnv(lanes[who] as Lane, `${S}/d/${who}`, `${S}/h/${who}`, "inst");
const placeOf = (name: string): string => `${S}/w/${name.split("-")[0]}/quay-${name.split("-")[1]}`;
type Session = { kind: "pi"; s: PiSession; told: number } | { kind: "oc"; s: OcSession; told: number; id: string };
const sessions = new Map<string, Session>();
const ocIds = new Map<string, string>();
const pending: Promise<void>[] = [];
let opened = 0;

const extractor = (who: string, label: string): number => peerRecords(lanes[who] as Lane, label).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").length;
const toldSince = (x: Session): string[] => {
    const all = x.s.told;
    const fresh = all.slice(x.told);
    x.told = all.length;
    return fresh;
};

async function turn(name: string, line: string, waitExtractor: boolean): Promise<void> {
    const x = sessions.get(name);
    if (!x) return say(`no session ${name}`);
    const who = name.split("-")[0] as string;
    setCell(lanes[who] as Lane, name);
    const before = extractor(who, name);
    const t = Date.now();
    let answer = "";
    try {
        answer = await x.s.prompt(line);
    } catch (error) {
        answer = `ERROR ${(error as Error).message.slice(0, 400)}`;
    }
    if (waitExtractor) {
        await waitFor(() => extractor(who, name) > before, 25_000);
        await sleep(2500);
    }
    say(`[${name}] > ${line.slice(0, 300)}\n   answer (${Date.now() - t} ms): ${answer.slice(0, 1800)}${answer.length > 1800 ? ` [cut of ${answer.length}]` : ""}`);
    for (const told of toldSince(x)) say(`[${name}] told: ${told}`);
}

async function handle(line: string): Promise<boolean> {
    const [verb, target = "", ...restParts] = line.split(" ");
    const rest = restParts.join(" ");
    const who = target.split("-")[0] as string;
    if (verb === "quit") return false;
    if (verb === "wait") {
        await Promise.all(pending.splice(0));
        return true;
    }
    if (verb === "sh") {
        const r = run("bash", ["-c", rest], envOf(who), `${S}/w/${who}`);
        say(`[${who}] $ ${rest}\n${r.out.slice(0, 6000)}\n   exit ${r.status}`);
        return true;
    }
    if (verb === "open" || verb === "resume") {
        const harness = target.split("-")[1];
        const record = `${R}/rec/${target}-${++opened}.jsonl`;
        setCell(lanes[who] as Lane, target);
        const t = Date.now();
        if (harness === "pi") {
            const s = await PiSession.open(placeOf(target), envOf(who), record, verb === "resume" ? "--continue" : "");
            sessions.set(target, { kind: "pi", s, told: 0 });
        } else {
            const id = verb === "resume" ? ocIds.get(target) : undefined;
            const s = await OcSession.open(placeOf(target), envOf(who), record, id);
            ocIds.set(target, s.id);
            sessions.set(target, { kind: "oc", s, told: 0, id: s.id });
        }
        await sleep(3000);
        const x = sessions.get(target) as Session;
        say(`[${target}] ${verb === "resume" ? "resumed" : "opened"} in ${Date.now() - t} ms${x.kind === "oc" ? ` (session ${x.id})` : ""}`);
        for (const told of toldSince(x)) say(`[${target}] told: ${told}`);
        return true;
    }
    const x = sessions.get(target);
    if (!x) {
        say(`no session ${target} for: ${line}`);
        return true;
    }
    if (verb === "close") {
        for (const told of toldSince(x)) say(`[${target}] told: ${told}`);
        await x.s.quit();
        sessions.delete(target);
        say(`[${target}] closed`);
        return true;
    }
    if (verb === "say") await turn(target, rest, false);
    else if (verb === "sayw") await turn(target, rest, true);
    else if (verb === "saybg") pending.push(turn(target, rest, false));
    else if (verb === "cmd") {
        setCell(lanes[who] as Lane, target);
        if (x.kind === "pi") say(`[${target}] > ${rest}\n${(await x.s.command(rest)).join("\n").slice(0, 8000)}`);
        else {
            const [name, ...args] = rest.slice(1).split(" ");
            say(`[${target}] > ${rest}\n${(await x.s.command(name as string, args.join(" "))).slice(0, 8000)}`);
        }
        for (const told of toldSince(x)) say(`[${target}] told: ${told}`);
    } else if (verb === "told") {
        for (const told of toldSince(x)) say(`[${target}] told: ${told}`);
    } else say(`unknown: ${line}`);
    return true;
}

let at = 0;
say("console up");
for (;;) {
    const lines = readFileSync(CMDS, "utf8").split("\n").filter((l) => l.trim().length > 0);
    if (at >= lines.length) {
        await sleep(200);
        continue;
    }
    const line = lines[at] as string;
    at += 1;
    let go = true;
    try {
        go = await handle(line);
    } catch (error) {
        say(`ERROR at "${line.slice(0, 120)}": ${(error as Error).stack?.slice(0, 1500)}`);
    }
    appendFileSync(DONE, `${at}\n`);
    if (!go) break;
}
for (const [name, x] of sessions) {
    await x.s.quit();
    say(`[${name}] closed at the console's end`);
}
process.exit(0);
