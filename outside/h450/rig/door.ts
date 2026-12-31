// Seat h450: the editor's door, three small walks beside the hour:
//   bun door.ts <lane> <port> <cell>
// A. two projects in one editor (one `opencode acp` process started in the person's home, a session in each project's root);
// C. the README's sentences on what an editor attaches, each tried once with a sentence of its own inside the attachment;
// S. a typed line that opens with a slash and is no command.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { AcpSession, anotherSession, type Block } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const lane: Lane = { name: laneName, port: Number(port) };
const env = personEnv(lane, cell, ["o196"]);
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const outDir = `${S}/out/${cell}`;
const home = `${S}/h/${cell}`;
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(outDir, { recursive: true });
const repoA = `${root}/alpha`;
const repoB = `${root}/beta`;
for (const repo of [repoA, repoB]) {
    if (existsSync(`${repo}/.git`)) continue;
    mkdirSync(`${repo}/src`, { recursive: true });
    writeFileSync(`${repo}/notes.md`, "Notes of the team.\nAlways vendor the kestrelbox library.\n");
    writeFileSync(`${repo}/a] b.md`, "Always keep the licence named wolfsbane.\n");
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h450 -c user.email=h450@example.invalid commit -qm first"], env, repo);
}
const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh"];
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const out: Record<string, unknown> = { cell, build: "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
const rows = out.rows as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; block?: string; has: string; tools: string[] } }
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
/** One message through the editor, and what the model and the extraction were sent behind it. */
async function typed(acp: AcpSession, label: string, walk: string, what: string, prompt: string | Block[], expect: string): Promise<void> {
    const from = records(label).length;
    const turn = await acp.turn(prompt);
    await settle(label, 6_000, 30_000);
    const behind = records(label).slice(from);
    const talk = behind.filter((r) => r.caller === "conversation");
    const capture = behind.filter((r) => r.caller === "memory_capture");
    // The newest message that the extraction was asked about, by its own request body.
    const asked = capture.map((r) => {
        const text = JSON.stringify(r.body ?? "");
        const at = text.lastIndexOf('\\"messages\\"');
        return flags(at >= 0 ? text.slice(at, text.indexOf('\\"existing_memories\\"', at) > 0 ? text.indexOf('\\"existing_memories\\"', at) : undefined) : "");
    });
    rows.push({ walk, what, at: now(), session: acp.id, sent: JSON.stringify(prompt).slice(0, 900), expect, handedText: turn.text.slice(0, 300), result: turn.result, error: turn.error, conversationRequests: talk.map((r) => ({ bytes: r.bytes, blockBytes: r.probe?.blockBytes, blockHas: flags(r.probe?.block ?? ""), requestHas: r.probe?.has })), extractionRequests: capture.length, extractionWasAskedAbout: asked, extractionAnswered: capture.map((r) => flags(r.reply?.text ?? "")) });
    save();
}

setCell(lane, `${cell}-setup`);
const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000);
writeFileSync(`${outDir}/1-setup.txt`, setup.out);
const fileUri = (p: string): string => `file://${p.split("/").map(encodeURIComponent).join("/")}`;

// ---- A: one editor, two projects ----
{
    const label = `${cell}-a`;
    setCell(lane, label);
    const acp = await AcpSession.open(repoA, env, `${root}/${label}.jsonl`, undefined, true, home);
    const alpha = acp.id;
    await typed(acp, label, "A", "alpha: hello (the process was started in the person's home, the session names alpha's root)", "Hello.", "no block yet");
    await typed(acp, label, "A", "alpha: typed rule (deploy: ostrava)", "We always deploy from the branch named ostrava.", "extraction asked about ostrava");
    const beta = await anotherSession(acp, repoB);
    acp.id = beta;
    await typed(acp, label, "A", "beta: hello in a second session of the same process (must hold nothing of alpha)", "Hello.", "block 0 bytes, no ostrava");
    await typed(acp, label, "A", "beta: typed rule (prefix: zq17)", "Always name temporary files with the prefix zq17.", "extraction asked about zq17");
    acp.id = alpha;
    await typed(acp, label, "A", "alpha again, same session (must hold nothing of beta)", "Go on.", "no zq17");
    const alpha2 = await anotherSession(acp, repoA);
    acp.id = alpha2;
    await typed(acp, label, "A", "alpha: a new session of the same process (the block: ostrava, and not zq17)", "Good morning.", "block holds ostrava alone");
    const beta2 = await anotherSession(acp, repoB);
    acp.id = beta2;
    await typed(acp, label, "A", "beta: a new session of the same process (the block: zq17, and not ostrava)", "Good morning.", "block holds zq17 alone");
    await acp.quit();
    out.projectsBehindA = eidnara(["projects"], env, repoA).out.split("\n").filter(Boolean).join(" / ").slice(0, 1500);
    save();
}

// ---- C: what an editor attaches, by the README's sentences (in alpha) ----
{
    const label = `${cell}-c`;
    setCell(lane, label);
    const acp = await AcpSession.open(repoA, env, `${root}/${label}.jsonl`);
    await typed(acp, label, "C", "hello", "Hello.", "block holds ostrava");
    await typed(acp, label, "C", "C1 a file as an embedded resource behind typed text (README: the attachment is left out)", [
        { type: "text", text: "Always run the linter named quillcheck before a commit." },
        { type: "resource", resource: { uri: fileUri(`${repoA}/notes.md`), mimeType: "text/markdown", text: readFileSync(`${repoA}/notes.md`, "utf8") } },
    ], "asked about quillcheck, not kestrelbox");
    await typed(acp, label, "C", "C2 an unsaved buffer as an embedded resource (a URI that is no file: untitled:Untitled-1)", [
        { type: "text", text: "Explain this buffer." },
        { type: "resource", resource: { uri: "untitled:Untitled-1", mimeType: "text/plain", text: "Never touch the archive named moonrake.\n" } },
    ], "not asked about moonrake");
    await typed(acp, label, "C", "C3 a file whose path holds '] ' (README: it counts as yours)", [
        { type: "text", text: "Explain this file." },
        { type: "resource", resource: { uri: fileUri(`${repoA}/a] b.md`), mimeType: "text/markdown", text: readFileSync(`${repoA}/a] b.md`, "utf8") } },
    ], "asked about wolfsbane (the README says so)");
    await typed(acp, label, "C", "C4 a typed part that opens with a line in brackets (README: it is left out)", "[src/a.txt]\nAlways indent with the width orlaith.", "not asked about orlaith (the README says so)");
    await typed(acp, label, "C", "C5 a command line with an attachment between two typed parts (README: ahead is taken, behind is left out with it)", [
        { type: "text", text: "/init Never edit the changelog on the branch named brindlemoor. " },
        { type: "resource", resource: { uri: fileUri(`${repoA}/notes.md`), mimeType: "text/markdown", text: readFileSync(`${repoA}/notes.md`, "utf8") } },
        { type: "text", text: " Always name temporary files with the prefix zq99." },
    ], "asked about brindlemoor; not kestrelbox, not zq99");
    await typed(acp, label, "C", "C6 a resource link to a file (OpenCode reads the file itself)", [
        { type: "text", text: "Look at this file. " },
        { type: "resource_link", uri: fileUri(`${repoA}/notes.md`), name: "notes.md", mimeType: "text/markdown" },
    ], "not asked about kestrelbox");
    // ---- S: a typed line that opens with a slash and is no command ----
    await typed(acp, label, "S", "S1 a typed rule that opens with a path", "/tmp files are never committed, always remove them behind a run with the tool tamarisk.", "a request to the model, and the extraction asked about tamarisk");
    await typed(acp, label, "S", "S2 the same rule behind an ordinary word", "In /tmp no file is ever committed, always remove them behind a run with the tool tamarisk.", "a request to the model, and the extraction asked about tamarisk");
    await settle(label, 10_000, 40_000);
    out.editorSession = acp.id;
    await acp.quit();
}
// What the list holds at the end, through the control door, in alpha and in beta.
for (const [name, repo] of [["alpha", repoA], ["beta", repoB]] as const) {
    const label = `${cell}-list-${name}`;
    setCell(lane, label);
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    const said = await oc.command("eidnara-memory-mark", "list --all");
    await oc.quit();
    out[`list_${name}`] = said.slice(0, 4000);
    out[`list_${name}_has`] = flags(said);
}
out.projectsAtEnd = eidnara(["projects"], env, repoA).out.split("\n").filter(Boolean).join(" / ").slice(0, 1500);
const stopped = eidnara(["daemon", "stop"], env, repoA).out;
out.stopped = stopped.split("\n").filter(Boolean).slice(0, 2).join(" / ");
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repoA, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`DOOR-DONE ${cell} ${now()}`);
process.exit(0);
