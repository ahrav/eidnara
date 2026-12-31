// Seat h450: the first request of a session whose daemon is not up (the person stopped it, as the README's update and
// copy steps have her do, or the machine was started anew), behind each door: what the request holds of the project's
// memory, and what the person is told.
//   bun cold.ts <lane> <port> <cell>     cell = acp-cold[-r<n>] | serve-cold[-r<n>]
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const door = cell.startsWith("acp") ? "acp" : "serve";
const lane: Lane = { name: laneName, port: Number(port) };
const env = personEnv(lane, cell, ["o196"]);
const root = `${S}/w/${cell}`;
const repo = `${root}/repo`;
const dataRoot = `${S}/d/${cell}`;
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(`${S}/out/${cell}`, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h450 -c user.email=h450@example.invalid commit -qm first"], env, repo);
}
const out: Record<string, unknown> = { cell, door, build: "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; block?: string; has: string } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
const settle = async (label: string, quietMs = 10_000, maxMs = 60_000): Promise<void> => {
    const began = Date.now();
    let seen = records(label).length;
    let last = Date.now();
    while (Date.now() - began < maxMs && Date.now() - last < quietMs) {
        await sleep(1000);
        const n = records(label).length;
        if (n !== seen) {
            seen = n;
            last = Date.now();
        }
    }
};
interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
async function open(label: string): Promise<Open> {
    setCell(lane, label);
    if (door === "acp") {
        const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
        return { told: acp.told, prompt: (t) => acp.prompt(t), command: (t) => acp.command(t), quit: () => acp.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => oc.command(t.replace(/^\//, "").split(" ")[0] as string, t.split(" ").slice(1).join(" ")), quit: () => oc.quit() };
}
async function typed(s: Open, label: string, what: string, line: string): Promise<void> {
    const from = records(label).length;
    const toldFrom = s.told.length;
    const answer = await s.prompt(line);
    await sleep(1500);
    const talk = records(label).slice(from).filter((r) => r.caller === "conversation");
    rows.push({ session: label.slice(cell.length + 1), what, at: now(), typed: line, answered: answer.slice(0, 200), requests: talk.map((r) => ({ bytes: r.bytes, blockBytes: r.probe?.blockBytes, has: r.probe?.has })), toldUnasked: s.told.slice(toldFrom) });
    save();
}
const status = (): string => eidnara(["daemon", "status"], env, repo).out.split("\n").filter(Boolean)[0] ?? "";

setCell(lane, `${cell}-setup`);
writeFileSync(`${S}/out/${cell}/1-setup.txt`, run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out);
// The day before: a rule typed and stored.
{
    const label = `${cell}-p0`;
    const s = await open(label);
    await typed(s, label, "P0 hello", "Hello.");
    await typed(s, label, "P0 typed rule (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await settle(label);
    await s.quit();
}
// A session with the daemon up: the control of what a first request holds.
{
    const label = `${cell}-warm`;
    const s = await open(label);
    await typed(s, label, "warm: first message of a new session, the daemon up", "Good morning.");
    await s.quit();
}
for (const round of [1, 2, 3]) {
    const stopped = eidnara(["daemon", "stop"], env, repo).out.split("\n").filter(Boolean)[0] ?? "";
    await sleep(1500);
    rows.push({ what: `round ${round}: eidnara daemon stop`, at: now(), said: stopped, statusBehind: status() });
    const label = `${cell}-cold${round}`;
    const s = await open(label);
    const toldAtOpen = [...s.told];
    await typed(s, label, `cold ${round}: first message of a new session, typed at once, the daemon stopped before`, "Good morning.");
    await typed(s, label, `cold ${round}: second message, typed behind the first answer`, "Which rules do we have?");
    await sleep(6000);
    await typed(s, label, `cold ${round}: third message, six seconds later`, "Go on.");
    const said = await s.command("/eidnara-status");
    rows.push({ session: `cold${round}`, what: `cold ${round}: /eidnara-status`, at: now(), toldAtOpen, saidBytes: Buffer.byteLength(said), said: said.slice(0, 400), memoryLines: said.split("\n").filter((l) => /memory|daemon is not|not up|without/i.test(l)).slice(0, 8).map((l) => l.slice(0, 300)), toldInTheSession: [...s.told], daemon: status() });
    save();
    await s.quit();
}
const stopped = eidnara(["daemon", "stop"], env, repo).out;
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`COLD-DONE ${cell} ${now()}`);
process.exit(0);
