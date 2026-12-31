// Seat h450: `/eidnara-aug <prompt>` with the researcher on (setup's question answered yes), the one command of the
// product's whose success sends a prompt of the person's: through the editor and through `opencode serve`.
//   bun aug.ts <lane> <port> <cell>
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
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
const out: Record<string, unknown> = { cell, build: "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
interface Logged extends PeerRecord { bytes?: number; probe?: { has: string } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
setCell(lane, `${cell}-setup`);
const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-aug.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out;
writeFileSync(`${S}/out/${cell}/1-setup.txt`, setup);
out.setupSaid = setup.split("\n").filter((l) => /ContextResearcher|context_researcher|exit /.test(l)).map((l) => l.trim().slice(0, 200)).slice(-6);
out.userFile = readFileSync(`${env.HOME}/.config/eidnara/eidnara.jsonc`, "utf8");
save();
const LINE = "/eidnara-aug Which branch do we deploy from?";
{
    const label = `${cell}-acp`;
    setCell(lane, label);
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    await acp.turn("Hello.");
    await acp.turn("We always deploy from the branch named ostrava.");
    await sleep(12_000);
    const from = records(label).length;
    const updatesFrom = acp.updates.length;
    const turn = await acp.turn(LINE, 120_000);
    const atAnswer = acp.updates.length;
    await sleep(15_000);
    const late = acp.updates.slice(atAnswer);
    rows.push({ door: "acp", at: now(), typed: LINE, handedText: turn.text.slice(0, 600), handedTextBytes: Buffer.byteLength(turn.text), result: turn.result, error: turn.error, updateKinds: turn.kinds, updatesBehindTheAnswer: late.length, lateKinds: late.reduce((m: Record<string, number>, u) => ({ ...m, [String(u.sessionUpdate)]: (m[String(u.sessionUpdate)] ?? 0) + 1 }), {}), lateText: late.filter((u) => u.sessionUpdate === "agent_message_chunk").map((u) => String((u.content as { text?: string } | undefined)?.text ?? "")).join("").slice(0, 600), updatesInAll: acp.updates.length - updatesFrom, modelCalls: records(label).slice(from).map((r) => `${r.caller}[${r.probe?.has ?? ""}]`) });
    save();
    const next = await acp.turn("Go on.");
    rows.push({ door: "acp", at: now(), typed: "Go on. (the next message)", handedText: next.text.slice(0, 200), result: next.result, error: next.error });
    save();
    await acp.quit();
}
{
    const label = `${cell}-serve`;
    setCell(lane, label);
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    await oc.prompt("Hello.");
    await sleep(3000);
    const from = records(label).length;
    const said = await oc.command("eidnara-aug", "Which branch do we deploy from?");
    await sleep(15_000);
    rows.push({ door: "serve", at: now(), typed: LINE, handedText: said.slice(0, 600), handedTextBytes: Buffer.byteLength(said), modelCalls: records(label).slice(from).map((r) => `${r.caller}[${r.probe?.has ?? ""}]`) });
    save();
    await oc.quit();
}
const stopped = eidnara(["daemon", "stop"], env, repo).out;
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`AUG-DONE ${cell} ${now()}`);
process.exit(0);
