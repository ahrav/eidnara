// Seat h450: each of the product's commands as an editor sends it (a typed line that opens with a slash, through
// `opencode acp`), beside the same line through `opencode serve`: what the client is handed, and whether the command acted.
//   bun cmd.ts <lane> <port> <cell>
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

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
const out: Record<string, unknown> = { cell, build: process.env.H450_INSTALL === "i2" ? "0c8b9e4804b9 with the prototype commit" : "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const settle = async (label: string, quietMs = 12_000, maxMs = 60_000): Promise<void> => {
    const began = Date.now();
    let seen = peerRecords(lane, label).length;
    let last = Date.now();
    while (Date.now() - began < maxMs && Date.now() - last < quietMs) {
        await sleep(1000);
        const n = peerRecords(lane, label).length;
        if (n !== seen) {
            seen = n;
            last = Date.now();
        }
    }
};

setCell(lane, `${cell}-setup`);
const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000);
writeFileSync(`${outDir}/1-setup.txt`, setup.out);

// The day before, in the editor: two rules typed, so that the list has rows.
{
    const label = `${cell}-p0`;
    setCell(lane, label);
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    await acp.turn("Hello.");
    await acp.turn("We always deploy from the branch named ostrava.");
    await acp.turn("Always name temporary files with the prefix zq17.");
    await settle(label);
    await acp.quit();
}
/** The list of memories through the control door, and the ids it names. */
async function listByServe(label: string): Promise<{ said: string; ids: string[] }> {
    setCell(lane, label);
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    const said = await oc.command("eidnara-memory-mark", "list");
    await oc.quit();
    return { said, ids: [...new Set([...said.matchAll(/mem_[0-9a-f]{32}/g)].map((m) => m[0]))] };
}
const before = await listByServe(`${cell}-list1`);
out.listBefore = before.said.slice(0, 5000);
out.idsBefore = before.ids;
save();
const id = before.ids[0] ?? "mem_00000000000000000000000000000000";
const id2 = before.ids[1] ?? id;

const LINES: Array<{ line: string; what: string }> = [
    { line: "/eidnara-status", what: "the status" },
    { line: "/eidnara-memory-mark list", what: "the list of memories" },
    { line: `/eidnara-memory-mark provenance ${id}`, what: "where one memory came from" },
    { line: `/eidnara-memory-mark mark_stale ${id}`, what: "a mark without --yes (the answer asks for the confirmation)" },
    { line: `/eidnara-memory-mark mark_stale ${id} --yes`, what: "a mark with --yes (the README's line for a client without a dialog)" },
    { line: "/eidnara-flush", what: "the flush" },
    { line: "/eidnara-wrapup", what: "the wrap-up" },
    { line: "/eidnara-recomp", what: "the command that is off for now and says so" },
    { line: "/eidnara-memory-mark nosuchact", what: "a wrong act (the answer names the acts)" },
    { line: "/eidnara-aug Which branch do we deploy from?", what: "the augmented prompt (context_researcher is disabled by setup's default)" },
];
// Through the editor's door.
{
    const label = `${cell}-acp`;
    setCell(lane, label);
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    await acp.turn("Hello.");
    out.commandsListedToTheEditor = acp.commands;
    for (const { line, what } of LINES) {
        const from = peerRecords(lane, label).length;
        const toldFrom = acp.told.length;
        const errFrom = acp.stderr.length;
        const turn = await acp.turn(line, 120_000);
        await sleep(800);
        rows.push({ door: "acp", line, what, at: now(), handedText: turn.text, handedTextBytes: Buffer.byteLength(turn.text), result: turn.result, error: turn.error, updateKinds: turn.kinds, toldUnasked: acp.told.slice(toldFrom), modelCalls: peerRecords(lane, label).slice(from).map((r) => r.caller), stderr: acp.stderr.slice(errFrom).slice(0, 1500) });
        save();
    }
    // Lines that open with a slash and are no command of the product: OpenCode's own /compact, an unknown name, and a typed rule that opens with a path.
    for (const { line, what } of [
        { line: "/tmp files are never committed, always remove them behind a run.", what: "a typed rule that opens with a path" },
        { line: "/nosuchcommand hello", what: "a name that no command has" },
    ]) {
        const from = peerRecords(lane, label).length;
        const turn = await acp.turn(line, 120_000);
        await sleep(800);
        rows.push({ door: "acp", line, what, at: now(), handedText: turn.text, handedTextBytes: Buffer.byteLength(turn.text), result: turn.result, error: turn.error, updateKinds: turn.kinds, modelCalls: peerRecords(lane, label).slice(from).map((r) => r.caller) });
        save();
    }
    await settle(label, 8_000, 30_000);
    out.acpSession = acp.id;
    await acp.quit();
}
const after = await listByServe(`${cell}-list2`);
out.listAfterTheEditorsMark = after.said.slice(0, 5000);
save();
// The same lines through the control door (the second id for the mark, so that the first stays the editor's).
{
    const label = `${cell}-serve`;
    setCell(lane, label);
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    await oc.prompt("Hello.");
    for (const { line, what } of LINES) {
        const text = line.replaceAll(id, id2);
        const [name, ...rest] = text.replace(/^\//, "").split(" ");
        const from = peerRecords(lane, label).length;
        const said = await oc.command(name as string, rest.join(" "));
        await sleep(500);
        rows.push({ door: "serve", line: text, what, at: now(), handedText: said.slice(0, 6000), handedTextBytes: Buffer.byteLength(said), modelCalls: peerRecords(lane, label).slice(from).map((r) => r.caller) });
        save();
    }
    await oc.quit();
}
// Where an answer that reached no client stands: the plugin's log and the daemon's.
const logs = run("bash", ["-c", `find "$1" "$2" -maxdepth 4 -name '*.log' -size -20M 2>/dev/null`, "bash", env.TMPDIR as string, dataRoot], env, repo).out.split("\n").filter(Boolean);
out.logs = logs.map((f) => {
    const text = readFileSync(f, "utf8");
    return { file: f.replace(S, ""), bytes: text.length, statusLines: text.split("\n").filter((l) => /Eidnara Status|eidnara-status|memory-mark|mark_stale|command/i.test(l)).slice(0, 25).map((l) => l.slice(0, 400)) };
});
writeFileSync(`${outDir}/doctor.txt`, eidnara(["doctor", "--harness", "opencode"], env, repo).out);
const stopped = eidnara(["daemon", "stop"], env, repo).out;
out.stopped = stopped.split("\n").filter(Boolean).slice(0, 3).join(" / ");
await sleep(1500);
const keep = `${S}/keep/${cell}`;
mkdirSync(keep, { recursive: true });
for (const f of logs) run("cp", [f, `${keep}/${f.replaceAll("/", "_").slice(-80)}`], env, repo);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`CMD-DONE ${cell} ${now()} ${readdirSync(outDir).length} files`);
process.exit(0);
