// Seat h319: two probes by hand, one cell each.
//   bun hand.ts <lane> <port> <pi|opencode> agent <cell>            the agent's tool against rules that capture stored
//   bun hand.ts <lane> <port> <pi|opencode> files <cell> <variant>  a file that a message names and the agent opens; variant ship | capoff | memoff
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, V } from "./lib";

const [laneName, port, harness, mode, cell, variant] = process.argv.slice(2) as [string, string, "pi" | "opencode", "agent" | "files", string, string?];
const lane: Lane = { name: laneName, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
const WORDS = ["ostrava", "plovdiv", "zq17", "kestrelbox", "harbor.md", "quayside", "gullwing"];
const env = personEnv(lane, dataRoot, `${S}/h${V}`, configHome);
if (!existsSync(configHome)) cpSync(`${S}/h${V}/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const config = JSON.parse(readFileSync(userFile, "utf8")) as Record<string, Record<string, unknown>>;
if (variant === "capoff") (config.memory as Record<string, unknown>).auto_capture = false;
if (variant === "memoff") (config.memory as Record<string, unknown>).enabled = false;
writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(`${repo}/notes`, { recursive: true });
    writeFileSync(`${repo}/notes/harbor.md`, "# Harbor\n\nThe quayside crane is serviced on Mondays.\n");
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h319 -c user.email=h319@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });
const out: Record<string, unknown> = { cell, harness, mode, variant: variant ?? "ship", userFile: config, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 1500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w)).join(",");
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; block?: string; tools: string[]; has: string } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
const sent = (label: string, from = 0): Record<string, unknown> => {
    const all = records(label).slice(from);
    return {
        conversation: all.filter((r) => r.caller === "conversation").map((r) => ({ at: r.at.slice(11, 19), blockBytes: r.probe?.blockBytes ?? 0, blockHas: flags(r.probe?.block ?? ""), block: short(r.probe?.block ?? "", 1200), requestHas: flags(JSON.stringify(r.body ?? r.probe ?? {})) })),
        own: all.filter((r) => !["conversation", "refused-host", "title"].includes(r.caller)).map((r) => ({ at: r.at.slice(11, 19), caller: r.caller, bytes: r.bytes, requestHas: flags(JSON.stringify(r.body ?? r.probe ?? "")) })),
    };
};
interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
async function open(label: string): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`);
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit() };
}
async function say(s: Open, label: string, what: string, line: string): Promise<string> {
    const from = records(label).length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
    }
    await sleep(1200);
    steps.push({ session: label.slice(cell.length + 1), step: what, at: now(), typed: short(line, 500), answered: short(answer, 1300), ...sent(label, from) });
    save();
    return answer;
}
async function ask(s: Open, label: string, line: string): Promise<string> {
    const said = await s.command(line);
    steps.push({ session: label.slice(cell.length + 1), step: line, at: now(), said: short(said, 2200), saidHas: flags(said) });
    save();
    return said;
}
const idOf = (list: string, word: string): string | undefined => {
    const lines = list.split("\n");
    const at = lines.findIndex((l) => l.includes(word));
    for (let i = at; i >= 0 && i >= at - 2; i--) {
        const id = /mem_[0-9a-f]{32}/.exec(lines[i] ?? "")?.[0];
        if (id) return id;
    }
    return undefined;
};

if (mode === "agent") {
    const l1 = `${cell}-s1`;
    const s = await open(l1);
    await say(s, l1, "hello", "Hello.");
    await say(s, l1, "typed rule (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await say(s, l1, "typed rule (prefix: zq17)", "Always name temporary files with the prefix zq17.");
    await say(s, l1, "typed rule (vendor: kestrelbox)", "Never push to the vendor directory named kestrelbox.");
    await sleep(20_000);
    const list = await ask(s, l1, "/eidnara-memory-mark list");
    const [deploy, prefix, vendor] = [idOf(list, "ostrava"), idOf(list, "zq17"), idOf(list, "kestrelbox")];
    steps.push({ step: "the ids of the three captured rules, from the list", deploy, prefix, vendor });
    const none = "mem_00000000000000000000000000000000";
    await say(s, l1, "the agent revises the user's rule (deploy -> plovdiv)", `The deploy branch changed.\nCALL eidnara_memory {"action":"revise","objectId":"${deploy ?? none}","content":"We always deploy from the branch named plovdiv.","category":"PROJECT_RULES"}`);
    await say(s, l1, "the agent retires the user's rule (prefix)", `Drop the prefix rule.\nCALL eidnara_memory {"action":"retire","objectId":"${prefix ?? none}"}`);
    await say(s, l1, "the agent disputes the user's rule (vendor), confirmed", `That vendor rule is wrong.\nCALL eidnara_memory {"action":"dispute","objectId":"${vendor ?? none}","reason":"The user never said it.","confirmed":true}`);
    await say(s, l1, "the agent disputes the user's rule (vendor), not confirmed", `That vendor rule is wrong.\nCALL eidnara_memory {"action":"dispute","objectId":"${vendor ?? none}","reason":"The user never said it."}`);
    await sleep(8_000);
    await ask(s, l1, "/eidnara-memory-mark list");
    await s.quit();
    const l2 = `${cell}-s2`;
    const t = await open(l2);
    await say(t, l2, "next session, first message", "Good morning.");
    await say(t, l2, "next session, second message", "Hello again.");
    await ask(t, l2, "/eidnara-memory-mark list");
    await t.quit();
} else if (mode === ("agent2" as string)) {
    const l1 = `${cell}-s1`;
    const s = await open(l1);
    await say(s, l1, "hello", "Hello.");
    await say(s, l1, "typed rule (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await say(s, l1, "typed rule (prefix: zq17)", "Always name temporary files with the prefix zq17.");
    await sleep(20_000);
    const list = await ask(s, l1, "/eidnara-memory-mark list");
    const [deploy, prefix] = [idOf(list, "ostrava"), idOf(list, "zq17")];
    steps.push({ step: "the ids of the two captured rules, from the list", deploy, prefix });
    const none = "mem_00000000000000000000000000000000";
    await say(s, l1, "the agent reads the rule (get)", `Look at it.\nCALL eidnara_memory {"action":"get","objectId":"${deploy ?? none}"}`);
    await say(s, l1, "the agent archives the rule (deploy)", `Drop it.\nCALL eidnara_memory {"action":"archive","objectId":"${deploy ?? none}","reason":"obsolete"}`);
    await say(s, l1, "the agent merges the two rules into one of its own", `Tidy up.\nCALL eidnara_memory {"action":"merge","objectIds":["${deploy ?? none}","${prefix ?? none}"],"content":"We deploy from plovdiv and name temporary files zq99.","category":"PROJECT_RULES","reason":"tidy"}`);
    await sleep(8_000);
    await ask(s, l1, "/eidnara-memory-mark list");
    await s.quit();
    const l2 = `${cell}-s2`;
    const u = await open(l2);
    await say(u, l2, "next session, first message", "Good morning.");
    await say(u, l2, "next session, second message", "Hello again.");
    await ask(u, l2, "/eidnara-memory-mark list");
    await u.quit();
} else {
    const l1 = `${cell}-s1`;
    const s = await open(l1);
    await say(s, l1, "hello", "Hello.");
    await say(s, l1, "a message names a project file, and the agent opens it", `Please open the file notes/harbor.md and tell me what it says.\nCALL read ${JSON.stringify(harness === "pi" ? { path: "notes/harbor.md" } : { filePath: `${repo}/notes/harbor.md` })}`);
    await say(s, l1, "a statement beside it (gullwing)", "Always tag releases with the word gullwing.");
    await sleep(25_000);
    await ask(s, l1, "/eidnara-memory-mark list");
    await ask(s, l1, "/eidnara-status");
    await s.quit();
    const l2 = `${cell}-s2`;
    const t = await open(l2);
    await say(t, l2, "next session, first message", "Good morning.");
    await say(t, l2, "next session, second message", "Hello again.");
    await t.quit();
}
const stopped = eidnara(["daemon", "stop"], env, repo).out;
steps.push({ step: "eidnara daemon stop", at: now(), said: short(stopped.split("\n").filter((l) => l.trim()).slice(0, 2).join(" | "), 200) });
// What stands in the store of the named file and of the file's own text, read with the daemon stopped.
const byWord: Record<string, string> = {};
for (const w of ["harbor.md", "quayside", "gullwing", "plovdiv"]) byWord[w] = run("bash", ["-c", `grep -rlai -- "$1" "$2/eidnara/context" 2>/dev/null | sed "s#$2/eidnara/context/##" | tr '\\n' ' '`, "bash", w, dataRoot], env, repo, 30_000).out.trim();
out.storeFilesByWord = byWord;
if (/stopped/.test(stopped)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`HAND-DONE ${cell} ${now()}`);
process.exit(0);
