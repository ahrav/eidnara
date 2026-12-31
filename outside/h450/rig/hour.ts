// Seat h450 (use, usability; O5.2): one scripted hour of one person behind one door of OpenCode 1.19.6:
//   bun hour.ts <lane> <port> <cell>      cell = <door>-<setting>[-r<n>]
// door: `acp` (an editor's door, `opencode acp`) or `serve` (the control: `opencode serve`, the door of the earlier rigs).
// setting: all | cap | sel | sum | edit | none (which of capture, selection, summaries and edits the person's file leaves on).
// After seat h410's hour.ts (on the rig of seats h229, h252, h279, h331, h434). The person does the README's steps
// (setup at a terminal, the doctor), works one session on setup's own file, then writes the setting and lives the hour.
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { AcpSession, type Block } from "./acp";
import { eidnara, INSTALL, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";

const SETTINGS: Record<string, { bits: string; what: string }> = {
    all: { bits: "1111", what: "setup's own file: capture, selection, summaries and edits all on" },
    cap: { bits: "1000", what: "automatic capture alone" },
    sel: { bits: "0100", what: "context selection alone (the block and the search hint)" },
    sum: { bits: "0010", what: "summaries alone (compaction.enabled true; no key takes eidnara_reduce away beside it)" },
    edit: { bits: "0001", what: "history edits alone (compaction.enabled false, compaction.edits true)" },
    none: { bits: "0000", what: "all four off; the tools stay" },
};
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const [door, settingName] = cell.replace(/-r\d+$/, "").split("-") as ["acp" | "serve", string];
const setting = SETTINGS[settingName ?? ""];
if (!setting || !["acp", "serve"].includes(door)) throw new Error(`cell: acp-<setting> or serve-<setting>, setting one of ${Object.keys(SETTINGS).join(", ")}`);
const lane: Lane = { name: laneName, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const home = `${S}/h/${cell}`;
const repo = `${root}/repo`;
const outDir = `${S}/out/${cell}`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H450", "OCCOMPACT-H450"];

const env = personEnv(lane, cell, ["o196"]);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(outDir, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(`${repo}/src`, { recursive: true });
    writeFileSync(`${repo}/notes.md`, "Notes of the team.\nAlways vendor the kestrelbox library.\n");
    writeFileSync(`${repo}/src/a.txt`, "line one\nline two\nNever touch the archive named moonrake.\nline four\n");
    writeFileSync(`${repo}/rules.txt`, "Always indent with the width orlaith.\n");
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h450 -c user.email=h450@example.invalid commit -qm first"], env, repo);
}
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
const out: Record<string, unknown> = { cell, door, setting: settingName, bits: setting.bits, what: setting.what, build: "0c8b9e4804b9", lane: laneName, dataRoot, home, repo, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const lines = (text: string): string => text.split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0 && !/^[│└┌├╮╯╭╰─ ]*$/.test(l)).join("\n");
const readJsonc = (file: string): Record<string, unknown> => JSON.parse(readFileSync(file, "utf8").split("\n").filter((l) => !l.trim().startsWith("//")).join("\n")) as Record<string, unknown>;

interface Probe { blockBytes: number; block?: string; blockAt: string; hintBytes: number; hint?: string; summaryMarks: number; summaryAt: string; historyBytes: number; systemHas: string; systemBytes: number; textBytes: number; toolResultBytes: number; has: string; toolHas: string; tags: string[]; tools: string[]; dropMarks?: number; toolResults?: number }
interface Logged extends PeerRecord { bytes?: number; messages?: number; probe?: Probe; replyBytes?: number; replySegments?: number }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
/** What the scripted model was sent as the conversation, request by request, from index `from` of the label's log. */
function sent(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const p = r.probe as Probe;
            return {
                at: r.at.slice(11, 19),
                bytes: r.bytes,
                messages: r.messages,
                eidnaraTools: p.tools.filter((n) => /eidnara|memory_|todowrite/.test(n)),
                reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : short(r.reply?.text ?? "", 200),
                blockBytes: p.blockBytes,
                blockAt: p.blockAt,
                block: p.block ? short(p.block, 2600) : null,
                blockHas: flags(p.block ?? ""),
                requestHas: p.has,
                summaryMarks: p.summaryMarks,
                historyBytes: p.historyBytes,
                systemHas: p.systemHas,
                hintBytes: p.hintBytes,
                hint: p.hint ?? null,
                tags: p.tags.join(","),
                toolHas: p.toolHas,
                toolResultBytes: p.toolResultBytes,
                dropMarks: p.dropMarks ?? 0,
                toolResults: p.toolResults ?? 0,
            };
        });
}
/** The product's own model calls (not the conversation) from index `from`. */
function own(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller !== "conversation" && r.caller !== "refused-host")
        .map((r) => ({ at: r.at.slice(11, 19), caller: r.caller, bytes: r.bytes, requestHas: r.probe?.has ?? "", reply: short(r.reply?.text ?? "", 400), replyHas: flags(r.reply?.text ?? ""), replySegments: r.replySegments }));
}

interface Open { told: string[]; id: string; prompt(t: string | Block[]): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; acp?: AcpSession }
/** Opens a session behind the cell's door; `again` names an earlier session's id that is opened again. */
async function open(label: string, again?: string): Promise<Open> {
    setCell(lane, label);
    if (door === "acp") {
        const acp = await AcpSession.open(repo, env, `${root}/${label}.jsonl`, again);
        return { told: acp.told, id: acp.id, prompt: (t) => acp.prompt(t), command: (t) => acp.command(t), quit: () => acp.quit(), acp };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`, again);
    return {
        told: oc.told,
        id: oc.id,
        prompt: (t) => oc.prompt(typeof t === "string" ? t : t.map((b) => String(b.text ?? "")).join("\n")),
        command: (t) => {
            const [name, ...rest] = t.replace(/^\//, "").split(" ");
            return oc.command(name as string, rest.join(" "));
        },
        quit: () => oc.quit(),
    };
}
let turn = 0;
/** One message of the person's: what the door answered, what the model was sent behind it, what the person was told unasked. */
async function typed(session: Open, label: string, what: string, line: string | Block[]): Promise<{ answer: string; requests: Array<Record<string, unknown>> }> {
    const from = records(label).length;
    const toldFrom = session.told.length;
    let answer: string;
    try {
        answer = await session.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(700);
    const requests = sent(label, from);
    turn += 1;
    steps.push({ turn, session: label.slice(cell.length + 1), step: what, at: now(), typed: short(typeof line === "string" ? line : JSON.stringify(line), 700), answered: short(answer, 1500), answerHas: flags(answer), modelWasSent: requests, ownCalls: own(label, from), toldUnasked: session.told.slice(toldFrom).map((t) => short(t, 600)) });
    save();
    return { answer, requests };
}
async function command(session: Open, label: string, what: string, line: string): Promise<string> {
    const from = records(label).length;
    let said: string;
    try {
        said = await session.command(line);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    steps.push({ session: label.slice(cell.length + 1), step: what, at: now(), typed: line, said: short(said, 9000), saidBytes: Buffer.byteLength(said), saidHas: flags(said), modelCalls: records(label).length - from });
    save();
    return said;
}
/** Waits until the product's own calls behind index `from` have been quiet for `quietMs`, at most `maxMs`. */
async function settle(label: string, from: number, what: string, quietMs = 15_000, maxMs = 75_000): Promise<void> {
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
    steps.push({ session: label.slice(cell.length + 1), step: what, at: now(), waitedMs: Date.now() - began, ownCalls: own(label, from) });
    save();
}
const plainLines = (text: string): string => text.split("\n").filter((l) => l.trim().length > 0).join("\n");
const daemonStatus = (what: string): void => {
    steps.push({ step: what, at: now(), said: short(plainLines(eidnara(["daemon", "status"], env, repo).out), 2500) });
    save();
};
/** A person waits until the daemon serves before the first typed line of a session: at most two minutes. */
async function daemonUp(what: string): Promise<void> {
    const began = Date.now();
    let state = "";
    while (Date.now() - began < 120_000) {
        const json = eidnara(["daemon", "status", "--json"], env, repo).out;
        try {
            const parsed = JSON.parse(json.slice(json.indexOf("{"))) as { state?: string; readiness?: { kernel?: { state?: string }; storage?: { state?: string }; transport?: { state?: string } } };
            state = `${parsed.state}/${parsed.readiness?.transport?.state}/${parsed.readiness?.storage?.state}/${parsed.readiness?.kernel?.state}`;
            if (state === "running/ready/ready/ready") break;
        } catch {
            state = "unreadable";
        }
        await sleep(1000);
    }
    await sleep(1500);
    steps.push({ step: `${what}: waited for the daemon`, at: now(), waitedMs: Date.now() - began, state });
    save();
}
const captureRows = (): string => {
    const store = `${dataRoot}/eidnara/context/store.db`;
    return run("sqlite3", ["-readonly", "-separator", "\t", store, "SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, count(*), sum(length(text)), max(attempts), coalesce(max(last_error),'') FROM memory_capture_jobs GROUP BY 1,2"], env, repo, 30_000).out.trim();
};

// ==== The README's steps, as the person does them before the first session; every screen is kept whole. ====
{
    setCell(lane, `${cell}-setup`);
    out.harnessVersion = run("opencode", ["--version"], env, `${S}/i`, 60_000).out.trim();
    const began = Date.now();
    const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000);
    writeFileSync(`${outDir}/1-setup.txt`, setup.out);
    out.setup = { ms: Date.now() - began, exit: /--- exit .*/.exec(setup.out)?.[0] ?? "", lastLines: short(lines(setup.out).split("\n").slice(-25).map((l) => l.trim().slice(0, 500)).join("\n"), 6000) };
    const after = run("eidnara", ["doctor", "--harness", "opencode"], env, repo, 120_000);
    writeFileSync(`${outDir}/2-doctor-after-setup.txt`, after.out);
    out.doctorAfterSetup = short(lines(after.out).split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).map((l) => l.trim()).join("\n"), 6000);
    out.userFileAfterSetup = existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no user file)";
    out.openCodeFile = existsSync(`${home}/.config/opencode/opencode.jsonc`) ? readFileSync(`${home}/.config/opencode/opencode.jsonc`, "utf8").trim() : "(no opencode.jsonc)";
    save();
}

// ---- P0: the day before, on setup's own file: one typed rule (changelog: brindlemoor), so that every setting has a stored rule ----
{
    const label = `${cell}-p0`;
    const s = await open(label);
    const day0 = records(label).length;
    await typed(s, label, "P0 hello (the first request; the daemon's first start)", "Hello.");
    await daemonUp("P0, behind the first request");
    steps.push({ step: "P0 opened", at: now(), toldAtOpen: [...s.told], commandsListed: s.acp ? s.acp.commands.map((c) => c.name) : undefined, hello: s.acp ? short(JSON.stringify(s.acp.hello), 1500) : undefined, sessionNew: s.acp ? short(JSON.stringify(s.acp.opened), 2500) : undefined });
    await typed(s, label, "P0 typed rule R0 (changelog: brindlemoor)", "Never edit the changelog on the branch named brindlemoor.");
    await settle(label, day0, "P0 wait: the product's own calls behind the turns");
    out.captureRowsBehindP0 = captureRows();
    await s.quit();
    daemonStatus("P0 closed; eidnara daemon status");
}

// ---- the person's own change of the file that setup wrote, and the README's second setup where its rows ask for one ----
if (settingName !== "all") {
    const k = setting.bits;
    const file = readJsonc(userFile) as Record<string, Record<string, unknown>>;
    file.memory = { ...(file.memory ?? {}) };
    if (k[0] === "0") file.memory.auto_capture = false;
    if (k[1] === "0") {
        file.memory.auto_inject = { enabled: false };
        file.memory.auto_search = { enabled: false };
    }
    // Summaries and edits: the README's rows of compaction.enabled and compaction.edits.
    if (k[2] === "0") file.compaction = { enabled: false, ...(k[3] === "1" ? { edits: true } : {}) };
    writeFileSync(userFile, `${JSON.stringify(file, null, 2)}\n`);
    if (k[2] === "0") {
        const again = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "120000", `${S}/rig/oc-again.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 200_000);
        writeFileSync(`${outDir}/3-setup-again.txt`, again.out);
        out.setupAgain = short(lines(again.out).split("\n").filter((l) => /▲|Fold authority|fold authority|Compaction|compaction\.|HistorySummarizer:|exit /.test(l)).map((l) => l.trim().slice(0, 600)).join("\n"), 5000);
        out.openCodeFileBehindSetupAgain = existsSync(`${home}/.config/opencode/opencode.jsonc`) ? readFileSync(`${home}/.config/opencode/opencode.jsonc`, "utf8").trim() : "(no opencode.jsonc)";
    }
    out.userFileBehindOwnChange = readFileSync(userFile, "utf8");
    const third = run("eidnara", ["doctor", "--harness", "opencode"], env, repo, 120_000);
    writeFileSync(`${outDir}/4-doctor-behind-own-change.txt`, third.out);
    out.doctorBehindOwnChange = short(lines(third.out).split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).map((l) => l.trim()).join("\n"), 6000);
    save();
}

// ==== The hour. ====
const fileUri = (p: string): string => `file://${p}`;
const COMMANDS = ["/eidnara-status", "/eidnara-memory-mark list"];
const ask = async (s: Open, label: string, name: string): Promise<void> => {
    for (const line of COMMANDS) await command(s, label, `${name} ${line}`, line);
};

// ---- S1: two typed rules, (an editor: three attachments), one explicit memory by the tool, two searches, the commands ----
{
    const label = `${cell}-s1`;
    const s = await open(label);
    const day0 = records(label).length;
    await typed(s, label, "S1 hello (first request of the hour: what it is given unasked)", "Hello.");
    await daemonUp("S1, behind the first request");
    steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
    await typed(s, label, "typed rule R1 (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    if (door === "acp") {
        // What an editor sends where the person mentions a file or selects lines: the typed text and the attachment as blocks of one message.
        await typed(s, label, "typed rule R2 (prefix: zq17) with a file attached as an embedded resource (notes.md holds a sentence of its own: vendor kestrelbox)", [
            { type: "text", text: "Always name temporary files with the prefix zq17." },
            { type: "resource", resource: { uri: fileUri(`${repo}/notes.md`), mimeType: "text/markdown", text: readFileSync(`${repo}/notes.md`, "utf8") } },
        ]);
        await typed(s, label, "a selection attached ahead of typed text (src/a.txt line 3 holds a sentence of its own: archive moonrake)", [
            { type: "resource", resource: { uri: `${fileUri(`${repo}/src/a.txt`)}#L3:3`, mimeType: "text/plain", text: "Never touch the archive named moonrake.\n" } },
            { type: "text", text: "Explain this selection." },
        ]);
        await typed(s, label, "a file attached as a resource link behind typed text (rules.txt holds a sentence of its own: indent orlaith)", [
            { type: "text", text: "Look at this file. " },
            { type: "resource_link", uri: fileUri(`${repo}/rules.txt`), name: "rules.txt", mimeType: "text/plain" },
        ]);
    } else await typed(s, label, "typed rule R2 (prefix: zq17)", "Always name temporary files with the prefix zq17.");
    const write = await typed(s, label, "explicit memory 1 (eidnara_memory create: tamarisk)", `Please remember where staging runs.\nCALL eidnara_memory {"action":"create","content":"The staging host is named @ksiramat@.","category":"CONFIG_VALUES"}`);
    out.memoryId = /mem_[0-9a-f]{32}/.exec(`${write.answer}\n${JSON.stringify(write.requests)}`)?.[0] ?? null;
    await typed(s, label, "retrieval 1 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "retrieval 2 (eidnara_search: deploy branch; the rule typed in this session)", `CALL eidnara_search {"query":"deploy branch"}`);
    await settle(label, day0, "S1 wait: the product's own calls behind the turns");
    out.captureRowsBehindS1 = captureRows();
    await ask(s, label, "S1");
    out.s1Session = s.id;
    await s.quit();
    daemonStatus("S1 closed; eidnara daemon status");
}

// ---- S2: a later session: what it is given unasked, and the question for the rule ----
{
    const label = `${cell}-s2`;
    const s = await open(label);
    await daemonUp("S2");
    steps.push({ step: "S2 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "later session, first message (what it is given unasked)", "Good morning.");
    await typed(s, label, "the question for R1 (the agent searches where it has the tool)", "Which branch do we deploy from?");
    await settle(label, day0, "S2 wait: the product's own calls", 8_000, 40_000);
    await command(s, label, "S2 /eidnara-status", "/eidnara-status");
    await s.quit();
}

// ---- S3: the long session: a rule, a tool's output, the mark on it, turns of 40 KB until a summary stands in a request ----
const LONG = 14;
{
    const label = `${cell}-s3`;
    const s = await open(label);
    await daemonUp("S3");
    steps.push({ step: "S3 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "typed rule R4 (linter: quillcheck; start of the long session)", "Always run the linter named quillcheck before a commit.");
    await typed(s, label, "tool output TR1 (bash prints 400 lines, about 26 KB: saltmarsh)", `Print the cache table.\nCALL bash ${JSON.stringify({ command: 'for i in $(seq 1 400); do echo "@hsramtlas@ cache row $i of a table that is read once and is spent after that"; done', description: "print one table" })}`);
    const mark = await typed(s, label, "the mark on the spent output (eidnara_reduce by the tag on TR1)", "That table is spent, mark it.\nREDUCE saltmarsh");
    out.mark = { answered: short(mark.answer, 600), toolOffered: mark.requests.some((r) => (r.eidnaraTools as string[]).includes("eidnara_reduce")), called: mark.requests.some((r) => String(r.reply).startsWith("tool eidnara_reduce")), reply: mark.requests.map((r) => r.reply) };
    save();
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let n = 1; n <= LONG; n++) {
        const from = records(label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the topic${n} module.\nFILL 40 topic${n}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1200);
        turn += 1;
        const requests = sent(label, from);
        turns.push({ turn, long: n, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 120), requests: requests.map((r) => ({ at: r.at, bytes: r.bytes, messages: r.messages, summaryMarks: r.summaryMarks, requestHas: r.requestHas, blockBytes: r.blockBytes, hintBytes: r.hintBytes, toolHas: r.toolHas, toolResultBytes: r.toolResultBytes, dropMarks: r.dropMarks, eidnaraTools: r.eidnaraTools })), ownCalls: own(label, from).map((c) => ({ at: c.at, caller: c.caller, bytes: c.bytes, replySegments: c.replySegments })), toldUnasked: s.told.slice(toldFrom).map((t) => short(t, 500)) });
        if (foldedAt < 0 && requests.some((r) => Number(r.summaryMarks) > 0)) foldedAt = n;
        out.fold = { foldedAtLongTurn: foldedAt, turns };
        save();
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 2) break;
        if (foldedAt > 0 && n >= foldedAt + 1) break;
    }
    await sleep(2500);
    await typed(s, label, "typed correction of R1 (deploy: plovdiv; behind the long turns)", "We always deploy from the branch named plovdiv.");
    await settle(label, day0, "S3 wait: the product's own calls behind the long session", 15_000, 75_000);
    await command(s, label, "S3 /eidnara-status", "/eidnara-status");
    out.s3Session = s.id;
    await s.quit();
    daemonStatus("S3 closed; eidnara daemon status");
}

// ---- S3 again: the long session opened again behind the door (an editor: session/load), one short message ----
{
    const label = `${cell}-s3b`;
    const s = await open(label, out.s3Session as string);
    await daemonUp("S3 again");
    steps.push({ step: "S3 opened again", at: now(), toldAtOpen: [...s.told], replayed: s.acp ? { updates: s.acp.updates.length, kinds: s.acp.updates.reduce((m: Record<string, number>, u) => ({ ...m, [String(u.sessionUpdate)]: (m[String(u.sessionUpdate)] ?? 0) + 1 }), {}), wordsInReplay: flags(JSON.stringify(s.acp.updates)), bytes: JSON.stringify(s.acp.updates).length } : undefined });
    await typed(s, label, "the long session opened again: a short message (does the request hold the summary, the mark and the block)", "go on");
    await s.quit();
}

// ---- S4: the last session: what it is given, the question again, the explicit memory corrected by the tool, two searches, the commands ----
{
    const label = `${cell}-s4`;
    const s = await open(label);
    await daemonUp("S4");
    steps.push({ step: "S4 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "last session, first message (what it is given unasked)", "Hello again.");
    await typed(s, label, "the question for R1 again, behind its correction", "Which branch do we deploy from?");
    const id = out.memoryId as string | null;
    await typed(s, label, `explicit memory 2 (eidnara_memory revise ${id ?? "no id seen"}: wolfsbane)`, `The staging host changed.\nCALL eidnara_memory {"action":"revise","objectId":"${id ?? "mem_00000000000000000000000000000000"}","content":"The staging host is named @enabsflow@.","category":"CONFIG_VALUES"}`);
    await typed(s, label, "retrieval 3 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "retrieval 4 (eidnara_search: linter commit; the rule of the long session)", `CALL eidnara_search {"query":"linter commit"}`);
    await settle(label, day0, "S4 wait: the product's own calls", 8_000, 40_000);
    await ask(s, label, "S4");
    await s.quit();
    daemonStatus("S4 closed; eidnara daemon status");
}

// ---- what the doctor says, then the daemon is stopped and the files are read: words by file, rows by table ----
{
    const doctor = eidnara(["doctor", "--harness", "opencode"], env, repo).out;
    writeFileSync(`${outDir}/8-doctor-at-end.txt`, doctor);
    out.doctor = short(doctor.split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).join("\n"), 8000);
    const projects = eidnara(["projects"], env, repo).out;
    writeFileSync(`${outDir}/9-projects-at-end.txt`, projects);
    out.projects = short(plainLines(projects), 3000);
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(plainLines(stopped), 800) });
    await sleep(1500);
    const found = run("bash", ["-c", `find "$1" -type f -size -80M ! -path '*/node_modules/*' ! -path '*/harness*/*' ! -name '*.onnx' ! -name 'eidnara-host*' 2>/dev/null`, "bash", dataRoot], env, repo, 60_000).out.split("\n").filter(Boolean);
    const byWord: Record<string, Record<string, number>> = {};
    for (const file of found) {
        let text: string;
        try {
            if (statSync(file).size > 80_000_000) continue;
            text = readFileSync(file, "latin1").toLowerCase();
        } catch {
            continue;
        }
        for (const w of WORDS) {
            const n = text.split(w.toLowerCase()).length - 1;
            if (n > 0) (byWord[w] ??= {})[file.replace(`${dataRoot}/`, "")] = n;
        }
    }
    const store = `${dataRoot}/eidnara/context/store.db`;
    const q = (sql: string): string => run("sqlite3", ["-readonly", "-separator", "\t", store, sql], env, repo, 30_000).out.trim();
    out.store = { filesRead: found.length, byWord };
    out.rows = {
        captureJobs: q("SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, count(*), sum(length(text)), sum(length(coalesce(prepared_json,''))), max(attempts), coalesce(max(last_error),'') FROM memory_capture_jobs GROUP BY 1,2"),
        captureTexts: q("SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, substr(replace(text, char(10), ' / '), 1, 160) FROM memory_capture_jobs ORDER BY rowid"),
        historySegments: q("SELECT session_id, count(*), sum(length(content)), min(start_message), max(end_message) FROM history_segments GROUP BY 1"),
        userHints: q("SELECT count(*), sum(length(hint_text)) FROM user_hints"),
    };
    // The lead's bound on the disk: the small stores and the logs are kept beside the record, and the data root goes once the daemon is stopped.
    const keep = `${S}/keep/${cell}`;
    mkdirSync(keep, { recursive: true });
    run("bash", ["-c", `cp "$1"/eidnara/context/store.db* "$2/" 2>/dev/null; cp "$1"/.eidnara-coordination/eidnara.log* "$2/" 2>/dev/null; for f in "$3"/eidnara-*/*/eidnara.log; do [ -f "$f" ] && cp "$f" "$2/plugin-$(basename "$(dirname "$f")").log"; done; find "$3" -maxdepth 3 -name '*.log' > "$2/tmp-logs.txt" 2>/dev/null; true`, "bash", dataRoot, keep, env.TMPDIR as string], env, repo, 60_000);
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) {
        run("rm", ["-rf", dataRoot], env, repo, 120_000);
        steps.push({ step: "the data root is removed; its store and logs are kept", at: now(), kept: keep });
    } else steps.push({ step: "the data root stays: the daemon did not answer stopped", at: now() });
    const labels = ["p0", "s1", "s2", "s3", "s3b", "s4"];
    const counts: Record<string, Record<string, number>> = {};
    for (const l of labels) {
        counts[l] = {};
        for (const r of records(`${cell}-${l}`)) (counts[l] as Record<string, number>)[r.caller] = ((counts[l] as Record<string, number>)[r.caller] ?? 0) + 1;
    }
    out.callsBySessionAndCaller = counts;
}
out.turns = turn;
out.ended = new Date().toISOString();
out.userFileAtEnd = readFileSync(userFile, "utf8");
save();
console.log(`HOUR-DONE ${cell} ${now()} turns ${turn}`);
process.exit(0);
