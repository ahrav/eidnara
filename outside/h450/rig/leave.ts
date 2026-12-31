// Seat h450: "typed, and the editor closed": a rule typed in an editor's session that ends at once behind the agent's
// answer, by each way an editor's agent process ends, and whether a later session is given the rule.
//   bun leave.ts <lane> <port> <cell>     cell = acp-leave[-r<n>] | serve-leave[-r<n>]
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
const WORDS = ["ostrava", "zq17", "kestrelbox", "quillcheck", "brindlemoor", "orlaith", "moonrake", "wolfsbane"];
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const out: Record<string, unknown> = { cell, door, build: "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; block?: string; has: string } }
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
const exited = (child: { exitCode: number | null; signalCode: NodeJS.Signals | null; once(e: "exit", f: () => void): unknown }): Promise<void> => new Promise((r) => (child.exitCode !== null || child.signalCode !== null ? r() : child.once("exit", () => r())));

// The ways an editor's agent process ends: the editor closes its input (a closed window, a closed project), it is ended
// by the editor (SIGTERM), it is killed (SIGKILL, as by the system or a crashed editor).
const WAYS: Array<{ way: string; rule: string; word: string }> = [
    { way: "input-closed", rule: "We always deploy from the branch named ostrava.", word: "ostrava" },
    { way: "sigterm", rule: "Always name temporary files with the prefix zq17.", word: "zq17" },
    { way: "sigkill", rule: "Always vendor the kestrelbox library.", word: "kestrelbox" },
    { way: "input-closed-mid-turn", rule: "Always run the linter named quillcheck before a commit.", word: "quillcheck" },
];
setCell(lane, `${cell}-setup`);
writeFileSync(`${S}/out/${cell}/1-setup.txt`, run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out);
// The first start of the data root, so that every way begins with a daemon that serves.
{
    const label = `${cell}-p0`;
    setCell(lane, label);
    if (door === "acp") {
        const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
        await acp.turn("Hello.");
        await settle(label, 6_000, 30_000);
        await acp.quit();
    } else {
        const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
        await oc.prompt("Hello.");
        await settle(label, 6_000, 30_000);
        await oc.quit();
    }
}
for (const { way, rule, word } of WAYS) {
    const label = `${cell}-${way}`;
    setCell(lane, label);
    let left = "";
    let msToEnd = 0;
    let answered = "";
    if (door === "acp") {
        const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
        left = acp.id;
        await acp.turn("Hello.");
        await sleep(2000);
        const began = Date.now();
        if (way === "input-closed-mid-turn") {
            // The prompt goes out and the editor closes its input 150 ms later, while the agent's turn runs.
            void acp.turn(rule).then((t) => {
                answered = t.text || JSON.stringify(t.error ?? "");
            });
            await sleep(150);
            acp.child.stdin?.end();
        } else {
            answered = (await acp.turn(rule)).text;
            if (way === "input-closed") acp.child.stdin?.end();
            else acp.child.kill(way === "sigterm" ? "SIGTERM" : "SIGKILL");
        }
        await Promise.race([exited(acp.child), sleep(20_000)]);
        msToEnd = Date.now() - began;
        if (acp.child.exitCode === null && acp.child.signalCode === null) acp.child.kill("SIGKILL");
    } else {
        if (way === "input-closed-mid-turn") continue;
        const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
        left = oc.id;
        await oc.prompt("Hello.");
        await sleep(2000);
        const began = Date.now();
        answered = await oc.prompt(rule);
        // The control's ways: a server that is ended as a terminal ends it (dispose, then SIGTERM), ended by SIGTERM alone, killed.
        if (way === "input-closed") await oc.quit();
        else oc.child.kill(way === "sigterm" ? "SIGTERM" : "SIGKILL");
        await Promise.race([exited(oc.child), sleep(20_000)]);
        msToEnd = Date.now() - began;
    }
    await settle(label, 8_000, 40_000);
    const mine = records(label);
    const capture = mine.filter((r) => r.caller === "memory_capture");
    const row: Record<string, unknown> = { way, door, at: now(), typed: rule, answered: answered.slice(0, 80), msFromTheTypedRuleToTheEnd: msToEnd, conversationRequestsWithTheRule: mine.filter((r) => r.caller === "conversation" && (r.probe?.has ?? "").includes(word)).length, extractionRequests: capture.length, extractionRequestsWithTheRule: capture.filter((r) => JSON.stringify(r.body ?? "").includes(word)).length, extractionAnsweredTheRule: capture.filter((r) => (r.reply?.text ?? "").includes(word)).length };
    // A later session: is it given the rule?
    const later = `${cell}-${way}-later`;
    setCell(lane, later);
    const firstBlock = async (): Promise<string> => {
        const from = records(later).length;
        if (door === "acp") {
            const acp = await AcpSession.open(repo, env, `${root}/${later}.jsonl`);
            await acp.turn("Good morning.");
            await sleep(1000);
            await acp.quit();
        } else {
            const oc = await OcSession.open(repo, env, `${root}/${later}.jsonl`);
            await oc.prompt("Good morning.");
            await sleep(1000);
            await oc.quit();
        }
        const talk = records(later).slice(from).filter((r) => r.caller === "conversation");
        return `${talk[0]?.probe?.blockBytes ?? "?"} bytes [${flags(talk[0]?.probe?.block ?? "")}]`;
    };
    row.laterSessionsBlock = await firstBlock();
    row.laterSessionHasTheRule = String(row.laterSessionsBlock).includes(word);
    if (!row.laterSessionHasTheRule) {
        // The session that was left is opened again (an editor: session/load), one short message, and a later session once more.
        const again = `${cell}-${way}-again`;
        setCell(lane, again);
        if (door === "acp") {
            const acp = await AcpSession.open(repo, env, `${root}/${again}.jsonl`, left);
            await acp.turn("go on");
            await settle(again, 8_000, 40_000);
            await acp.quit();
        } else {
            const oc = await OcSession.open(repo, env, `${root}/${again}.jsonl`, left);
            await oc.prompt("go on");
            await settle(again, 8_000, 40_000);
            await oc.quit();
        }
        row.openedAgain = { extractionRequestsWithTheRule: records(again).filter((r) => r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes(word)).length };
        setCell(lane, later);
        row.laterSessionsBlockBehindOpeningAgain = await firstBlock();
    }
    rows.push(row);
    save();
}
out.projects = eidnara(["projects"], env, repo).out.split("\n").filter(Boolean).join(" / ").slice(0, 600);
const stopped = eidnara(["daemon", "stop"], env, repo).out;
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`LEAVE-DONE ${cell} ${now()}`);
process.exit(0);
