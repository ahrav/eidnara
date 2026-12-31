// Seat h450: the README's two sentences on attachments that the first walks left open:
//   "a part you type in an editor that opens with a line it knows is left out" (typed, an absolute path or a URI in brackets);
//   "what it knows as attached stays out also where you open the session in a terminal" (here: `opencode serve` opens the
//   editor's session again, since no terminal is driven; the editor's process ended before capture had read the message).
//   bun stay.ts <lane> <port> <cell>
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { AcpSession, type Block } from "./acp";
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
    writeFileSync(`${repo}/notes.md`, "Notes of the team.\nAlways vendor the kestrelbox library.\n");
    writeFileSync(`${repo}/more.md`, "More notes.\nNever touch the archive named moonrake.\n");
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h450 -c user.email=h450@example.invalid commit -qm first"], env, repo);
}
const WORDS = ["ostrava", "zq17", "kestrelbox", "quillcheck", "brindlemoor", "orlaith", "moonrake", "wolfsbane", "tamarisk"];
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const out: Record<string, unknown> = { cell, build: "0c8b9e4804b9", began: new Date().toISOString(), rows: [] as unknown[] };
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
/** What the extraction was asked about in its newest messages, by request, and what it answered. */
const asked = (label: string, from: number): { requests: number; about: string[]; answered: string[] } => {
    const capture = records(label).slice(from).filter((r) => r.caller === "memory_capture");
    return {
        requests: capture.length,
        about: capture.map((r) => {
            const text = JSON.stringify(r.body ?? "");
            const at = text.lastIndexOf('\\"messages\\"');
            const end = text.indexOf('\\"existing_memories\\"', at);
            return flags(at >= 0 ? text.slice(at, end > 0 ? end : undefined) : "");
        }),
        answered: capture.map((r) => flags(r.reply?.text ?? "")),
    };
};
const exited = (child: { exitCode: number | null; signalCode: NodeJS.Signals | null; once(e: "exit", f: () => void): unknown }): Promise<void> => new Promise((r) => (child.exitCode !== null || child.signalCode !== null ? r() : child.once("exit", () => r())));
const fileUri = (p: string): string => `file://${p}`;
const laterBlock = async (label: string): Promise<string> => {
    setCell(lane, label);
    const from = records(label).length;
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    await acp.turn("Good morning.");
    await sleep(1000);
    await acp.quit();
    const talk = records(label).slice(from).filter((r) => r.caller === "conversation");
    return `${talk[0]?.probe?.blockBytes ?? "?"} bytes [${flags(talk[0]?.probe?.block ?? "")}]`;
};

setCell(lane, `${cell}-setup`);
writeFileSync(`${S}/out/${cell}/1-setup.txt`, run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out);

// ---- T: typed parts that open with a line in brackets, in one editor's session ----
{
    const label = `${cell}-typed`;
    setCell(lane, label);
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    await acp.turn("Hello.");
    await settle(label, 6_000, 30_000);
    for (const [what, text, expect] of [
        ["T1 typed: an absolute path alone in brackets on the first line (README: left out)", `[${repo}/notes.md]\nAlways indent with the width orlaith.`, "not asked about orlaith"],
        ["T2 typed: a URI alone in brackets on the first line (README: left out)", "[https://example.invalid/guide]\nAlways keep the licence named wolfsbane.", "not asked about wolfsbane"],
        ["T3 typed: the same rule with a word ahead of the bracket (the control)", `See [${repo}/notes.md]\nAlways run the linter named quillcheck before a commit.`, "asked about quillcheck"],
    ] as const) {
        const from = records(label).length;
        const turn = await acp.turn(text);
        await settle(label, 6_000, 30_000);
        rows.push({ walk: "typed", what, at: now(), typed: text, expect, handed: turn.text.slice(0, 60), ...asked(label, from) });
        save();
    }
    await acp.quit();
    rows.push({ walk: "typed", what: "a later session's block", block: await laterBlock(`${cell}-typed-later`) });
    save();
}

// ---- A: an attachment in a message that capture had not read when the editor's process ended; the session opened again elsewhere ----
for (const [way, rule, word, file, fileWord] of [
    ["input-closed-mid-turn", "We always deploy from the branch named ostrava.", "ostrava", "notes.md", "kestrelbox"],
    ["sigkill-mid-turn", "Always name temporary files with the prefix zq17.", "zq17", "more.md", "moonrake"],
] as const) {
    const label = `${cell}-${way}`;
    setCell(lane, label);
    const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`);
    const left = acp.id;
    await acp.turn("Hello.");
    await sleep(2000);
    const from = records(label).length;
    const blocks: Block[] = [
        { type: "text", text: rule },
        { type: "resource", resource: { uri: fileUri(`${repo}/${file}`), mimeType: "text/markdown", text: readFileSync(`${repo}/${file}`, "utf8") } },
    ];
    void acp.turn(blocks).catch(() => undefined);
    await sleep(150);
    if (way === "input-closed-mid-turn") acp.child.stdin?.end();
    else acp.child.kill("SIGKILL");
    await Promise.race([exited(acp.child), sleep(20_000)]);
    if (acp.child.exitCode === null && acp.child.signalCode === null) acp.child.kill("SIGKILL");
    await settle(label, 8_000, 40_000);
    const before = asked(label, from);
    const blockBefore = await laterBlock(`${cell}-${way}-later`);
    // The session is opened again behind the other door, which is no editor: one short message.
    const again = `${cell}-${way}-again`;
    setCell(lane, again);
    const oc = await OcSession.open(repo, env, `${root}/${again}.jsonl`, left);
    const answer = await oc.prompt("go on");
    await settle(again, 8_000, 40_000);
    await oc.quit();
    const behind = asked(again, 0);
    const againTalk = records(again).filter((r) => r.caller === "conversation");
    const blockAfter = await laterBlock(`${cell}-${way}-later`);
    rows.push({ walk: "attached", way, at: now(), typed: rule, attached: `${file} (its sentence: ${fileWord})`, session: left, beforeTheOpeningAgain: before, laterBlockBefore: blockBefore, ruleInBlockBefore: blockBefore.includes(word), openedAgainThroughServe: { answered: answer.slice(0, 60), conversationRequestHas: againTalk.map((r) => r.probe?.has ?? ""), ...behind }, laterBlockAfter: blockAfter, ruleInBlockAfter: blockAfter.includes(word), attachedSentenceAskedOfExtraction: [...before.about, ...behind.about].some((a) => a.includes(fileWord)), attachedSentenceInBlock: blockAfter.includes(fileWord) });
    save();
}
{
    const label = `${cell}-list`;
    setCell(lane, label);
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    const said = await oc.command("eidnara-memory-mark", "list --all");
    await oc.quit();
    out.listAtEnd = said.slice(0, 3000);
    out.listAtEndHas = flags(said);
}
const stopped = eidnara(["daemon", "stop"], env, repo).out;
await sleep(1500);
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`STAY-DONE ${cell} ${now()}`);
process.exit(0);
