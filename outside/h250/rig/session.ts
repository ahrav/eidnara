// Seat h250: one session of one harness, as the person types it. The person's environment is this process's own.
// bun session.ts <pi|oc> <label> <repo> <peerDir> <line> [<line>...]   (a line that begins with "/" is a command)
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { OcSession, PiSession, sleep } from "./lib";

const [harness, label, repo, peerDir, ...lines] = process.argv.slice(2) as [string, string, string, string, ...string[]];
const env = Object.fromEntries(Object.entries(process.env).filter(([, v]) => typeof v === "string")) as Record<string, string>;
const recordDir = `${process.env.C}/sessions`;
mkdirSync(recordDir, { recursive: true });
writeFileSync(`${peerDir}/cell`, label);
const record = `${recordDir}/${label}.jsonl`;
const say = (s: string): void => { console.log(s); appendFileSync(`${recordDir}/${label}.txt`, `${s}\n`); };
const t0 = Date.now();
const at = (): string => `${new Date().toISOString().slice(11, 19)} +${((Date.now() - t0) / 1000).toFixed(1)}s`;
const waitMs = Number(process.env.H250_WAIT_MS ?? 6000);

let told: string[] = [];
let prompt: (t: string) => Promise<string>;
let command: (t: string) => Promise<string>;
let quit: () => Promise<void>;
let stderrOf: () => string;
try {
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, record, process.env.H250_PI_EXTRA ?? "");
        told = pi.told; prompt = (t) => pi.prompt(t); command = async (t) => (await pi.command(t)).join("\n"); quit = () => pi.quit(); stderrOf = () => pi.stderr;
    } else {
        const oc = await OcSession.open(repo, env, record);
        told = oc.told; prompt = (t) => oc.prompt(t); command = (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }; quit = () => oc.quit(); stderrOf = () => oc.stderr;
    }
} catch (error) {
    say(`[${at()}] SESSION DID NOT OPEN: ${String(error).slice(0, 3000)}`);
    process.exit(3);
}
say(`[${at()}] opened ${harness} in ${repo}`);
for (const line of lines) {
    const from = told.length;
    let answer: string;
    try {
        answer = line.startsWith("/") ? await command(line) : await prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 1500)}`;
    }
    await sleep(line.startsWith("/") ? 500 : waitMs);
    say(`[${at()}] TYPED: ${line}`);
    say(`  ANSWER: ${answer.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").slice(0, 3500)}`);
    for (const t of told.slice(from)) say(`  TOLD: ${t.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").slice(0, 1200)}`);
}
await quit();
const err = stderrOf().replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").trim();
if (err) say(`  STDERR (last 1500): ${err.slice(-1500)}`);
// What the scripted model was sent under this label.
const logFile = `${peerDir}/logs/${label}.jsonl`;
if (existsSync(logFile)) {
    for (const l of readFileSync(logFile, "utf8").split("\n").filter(Boolean)) {
        const r = JSON.parse(l) as { at: string; caller: string; host?: string; agent?: string; body?: unknown; cut?: unknown; reply?: { kind: string; text?: string; name?: string } };
        const whole = JSON.stringify(r.body ?? r.cut ?? "");
        const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(whole)?.[0];
        say(`  MODEL ${r.at.slice(11, 19)} ${r.caller}${r.host ? ` ${r.host}` : ""} agent=${String(r.agent ?? "").slice(0, 40)} block=${block ? "yes" : "no"} blockHasRule=${block ? /release branch/i.test(block) : false} requestHasRule=${/release branch/i.test(whole)} reply=${r.reply?.kind === "tool" ? `tool:${r.reply.name}` : (r.reply?.text ?? "").slice(0, 160)}`);
    }
} else say("  MODEL: no request reached the scripted model under this label");
process.exit(0);
