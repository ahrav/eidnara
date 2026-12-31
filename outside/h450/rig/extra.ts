// Seat h450: three small walks at the editor's door, beside cmd.ts and door.ts:
//   bun extra.ts <lane> <port> <cell>
// 1. the shell lines that print what an editor is not handed (`opencode run --command ...`), as the person would type them;
// 2. a typed message that opens with a slash and names no command, three sentences, through the editor and through `opencode serve`;
// 3. OpenCode's own `/compact` typed in the editor (the README's advice for a conversation that is too long for the model).
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const lane: Lane = { name: laneName, port: Number(port) };
const env = personEnv(lane, cell, ["o196"]);
const root = `${S}/w/${cell}`;
const repo = `${root}/repo`;
const dataRoot = `${S}/d/${cell}`;
const outDir = `${S}/out/${cell}`;
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(outDir, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h450 -c user.email=h450@example.invalid commit -qm first"], env, repo);
}
const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "OCCOMPACT-H450", "SUMMARY-H450"];
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const out: Record<string, unknown> = { cell, build: "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; has: string } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
const settle = async (label: string, quietMs = 8_000, maxMs = 45_000): Promise<void> => {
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
const behind = (label: string, from: number): Record<string, unknown> => {
    const got = records(label).slice(from);
    const capture = got.filter((r) => r.caller === "memory_capture");
    const asked = capture.map((r) => {
        const text = JSON.stringify(r.body ?? "");
        const at = text.lastIndexOf('\\"messages\\"');
        const end = text.indexOf('\\"existing_memories\\"', at);
        return flags(at >= 0 ? text.slice(at, end > 0 ? end : undefined) : "");
    });
    return { conversationRequests: got.filter((r) => r.caller === "conversation").map((r) => `${r.bytes} b [${r.probe?.has ?? ""}]`), extractionRequests: capture.length, extractionWasAskedAbout: asked, otherCallers: got.filter((r) => !["conversation", "memory_capture", "refused-host", "title"].includes(r.caller)).map((r) => r.caller) };
};

setCell(lane, `${cell}-setup`);
writeFileSync(`${outDir}/1-setup.txt`, run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out);

const RULES = [
    "/tmp files are never committed, always remove them behind a run with the tool tamarisk.",
    "/etc/hosts is never edited by a script here, always ask the person named wolfsbane first.",
    "/src/generated is never edited by hand, always run the generator named orlaith.",
];
// ---- the editor ----
{
    const label = `${cell}-acp`;
    setCell(lane, label);
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    await acp.turn("Hello.");
    await acp.turn("We always deploy from the branch named ostrava.");
    await settle(label);
    for (const rule of RULES) {
        const from = records(label).length;
        const turn = await acp.turn(rule);
        await settle(label, 5_000, 20_000);
        rows.push({ walk: "slash", door: "acp", at: now(), typed: rule, handedText: turn.text, handedTextBytes: Buffer.byteLength(turn.text), result: turn.result, error: turn.error, updateKinds: turn.kinds, ...behind(label, from) });
        save();
    }
    // OpenCode's own /compact, typed in the editor, and one message behind it.
    {
        const from = records(label).length;
        const turn = await acp.turn("/compact");
        await settle(label, 5_000, 30_000);
        rows.push({ walk: "compact", door: "acp", at: now(), typed: "/compact", handedText: turn.text.slice(0, 300), handedTextBytes: Buffer.byteLength(turn.text), result: turn.result, error: turn.error, updateKinds: turn.kinds, ...behind(label, from) });
        const from2 = records(label).length;
        const next = await acp.turn("Which branch do we deploy from?");
        await settle(label, 5_000, 20_000);
        rows.push({ walk: "compact", door: "acp", at: now(), typed: "Which branch do we deploy from? (the message behind /compact)", handedText: next.text.slice(0, 300), result: next.result, error: next.error, ...behind(label, from2) });
        save();
    }
    out.editorSession = acp.id;
    await acp.quit();
}
// ---- the shell lines, as the person of the editor would type them in the project's directory ----
for (const args of [
    ["run", "--command", "eidnara-status"],
    ["run", "--command", "eidnara-memory-mark", "--", "list"],
    ["run", "--session", String(out.editorSession), "--command", "eidnara-status"],
]) {
    setCell(lane, `${cell}-shell`);
    const began = Date.now();
    const done = run("opencode", args, env, repo, 180_000);
    rows.push({ walk: "shell", at: now(), typed: `opencode ${args.join(" ")}`, exit: done.status, ms: Date.now() - began, printedBytes: Buffer.byteLength(done.out), printedHead: done.out.slice(0, 700), namesTheEditorsSession: done.out.includes(String(out.editorSession).slice(0, 12)), has: flags(done.out) });
    save();
}
// ---- the same three sentences through `opencode serve` ----
{
    const label = `${cell}-serve`;
    setCell(lane, label);
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    await oc.prompt("Hello.");
    for (const rule of RULES) {
        const from = records(label).length;
        const answer = await oc.prompt(rule);
        await settle(label, 5_000, 20_000);
        rows.push({ walk: "slash", door: "serve", at: now(), typed: rule, handedText: answer.slice(0, 200), handedTextBytes: Buffer.byteLength(answer), ...behind(label, from) });
        save();
    }
    const list = await oc.command("eidnara-memory-mark", "list --all");
    out.listAtEnd = list.slice(0, 3000);
    out.listAtEndHas = flags(list);
    await oc.quit();
}
const stopped = eidnara(["daemon", "stop"], env, repo).out;
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`EXTRA-DONE ${cell} ${now()}`);
process.exit(0);
