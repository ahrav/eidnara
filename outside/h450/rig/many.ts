// Seat h450: the README's bound "The daemon serves sixteen terminals at once ... A seventeenth runs without Eidnara and
// says so", lived at the editor's door: seventeen editor processes (`opencode acp`) open at once on one data root, a new
// session and one message in each; what each first request holds and what each client is told. The control: `opencode serve`.
//   bun many.ts <lane> <port> <cell>     cell = acp-many[-r<n>] | serve-many[-r<n>]
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const door = cell.startsWith("acp") ? "acp" : "serve";
const COUNT = 18;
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
const out: Record<string, unknown> = { cell, door, build: process.env.H450_INSTALL === "i2" ? "0c8b9e4804b9 with the prototype commit" : "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; block?: string; has: string; tools: string[] } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
const settle = async (label: string, quietMs = 8_000, maxMs = 40_000): Promise<void> => {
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
    if (door === "acp") {
        const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
        return { told: acp.told, prompt: (t) => acp.prompt(t), command: (t) => acp.command(t), quit: () => acp.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => oc.command(t.replace(/^\//, "").split(" ")[0] as string, t.split(" ").slice(1).join(" ")), quit: () => oc.quit() };
}
setCell(lane, `${cell}-setup`);
writeFileSync(`${S}/out/${cell}/1-setup.txt`, run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out);
// The day before: a rule typed and stored.
{
    const label = `${cell}-p0`;
    setCell(lane, label);
    const s = await open(label);
    await s.prompt("Hello.");
    await s.prompt("We always deploy from the branch named ostrava.");
    await settle(label);
    await s.quit();
}
const label = `${cell}-many`;
setCell(lane, label);
const sessions: Open[] = [];
for (let n = 1; n <= COUNT; n++) {
    const from = records(label).length;
    let s: Open;
    try {
        s = await open(`${label}-${n}`);
    } catch (error) {
        rows.push({ n, at: now(), opened: false, error: String(error).slice(0, 400) });
        save();
        continue;
    }
    sessions.push(s);
    const answer = await s.prompt("Good morning.");
    await sleep(1500);
    const talk = records(label).slice(from).filter((r) => r.caller === "conversation");
    const first = talk[0];
    const again = await s.prompt(`CALL eidnara_search {"query":"deploy branch"}`);
    await sleep(800);
    const status = await s.command("/eidnara-status");
    rows.push({ n, at: now(), opened: true, answered: answer.slice(0, 60), firstRequestBytes: first?.bytes, blockBytes: first?.probe?.blockBytes, blockHasTheRule: (first?.probe?.block ?? "").includes("ostrava"), eidnaraTools: (first?.probe?.tools ?? []).filter((t) => /eidnara/.test(t)).join(" "), searchAnswered: again.slice(0, 160), told: [...s.told], statusBytes: Buffer.byteLength(status), statusHead: status.slice(0, 500), statusLinesOnTheBound: status.split("\n").filter((l) => /sixteen|seventeen|terminals|without Eidnara|capacity|connection|off\b/i.test(l)).slice(0, 6).map((l) => l.slice(0, 300)) });
    save();
}
out.daemonStatus = eidnara(["daemon", "status"], env, repo).out.split("\n").filter(Boolean).slice(0, 14).join(" / ");
save();
for (const s of sessions) await s.quit().catch(() => undefined);
const stopped = eidnara(["daemon", "stop"], env, repo).out;
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`MANY-DONE ${cell} ${now()}`);
process.exit(0);
