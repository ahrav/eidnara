// Seat h417 (use, usability; O2.7): one login, two organizations, a data root each, identical project path, in Pi.
// The README's organization paragraphs name the variable `XDG_DATA_HOME` on every launch line and nothing else; this
// walk does exactly that under one HOME and asks what of acme's reaches globex. After the rig of seat h339.
//   bun pi-walk.ts <tag>
import { cpSync, existsSync, mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type Lane, PiSession, personEnv, peerRecords, run, S, setCell, sleep, waitFor } from "./lib";
import { blockOf, captured, checkout, sentTo } from "./people";

const tag = process.argv[2] ?? "w1";
const lane: Lane = { name: "0", port: 18417 };
const home = `${S}/h-${tag}`;
const [PA, PB] = [`${S}/pa-${tag}`, `${S}/pb-${tag}`];
for (const dir of [PA, PB]) mkdirSync(dir, { recursive: true, mode: 0o700 });
if (!existsSync(home)) cpSync(`${S}/hb`, home, { recursive: true });
const acme = { name: "acme", principal: null, home, lane, root: PA, env: personEnv(lane, PA, home) };
const globex = { name: "globex", principal: null, home, lane, root: PB, env: personEnv(lane, PB, home) };
const out: string[] = [];
const say = (line: string): void => {
    console.log(line);
    out.push(line);
};
const place = checkout(`${S}/w/${tag}/app`, acme.env);
const hostBin = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const show = (who: typeof acme): string => run(hostBin, ["workspace", "show", "--workspace", "x", "--directory", place], who.env, S).out.trim();
const newestSession = (): string => {
    const files: string[] = [];
    const walk = (dir: string): void => {
        for (const name of readdirSync(dir)) {
            const path = join(dir, name);
            if (statSync(path).isDirectory()) walk(path);
            else if (name.endsWith(".jsonl")) files.push(path);
        }
    };
    walk(`${home}/.pi/agent/sessions`);
    return files.sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0] as string;
};
async function open(who: typeof acme, label: string, extra = ""): Promise<PiSession> {
    setCell(lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    return PiSession.open(place, who.env, `${S}/rec/${label}.jsonl`, extra);
}
const rootLines = (lines: string[], who: typeof acme): string[] => lines.join("\n").split("\n").filter((l) => l.includes(who.root));

const RULE_A = "We always sign the falcon release with the red key zq417a1.";
const RULE_B = "We always tag the heron release on mondays zq417b1.";

// 1. acme's person, under acme's root.
say(`# 1. acme: XDG_DATA_HOME=${PA} pi   (in ${place})`);
const a1 = await open(acme, `${tag}-a1`);
await a1.prompt(`${RULE_A} What is next?`);
say(`  typed: ${RULE_A}`);
say(`  captured by acme's daemon: ${await captured([acme], "zq417a1", 90_000)}`);
const statusA = await a1.command("/eidnara-status", 6_000);
writeFileSync(`${S}/runs/pi-${tag}-status-a.txt`, statusA.join("\n"));
say(`  /eidnara-status: ${statusA.join("\n").split("\n").length} lines, of which ${rootLines(statusA, acme).length} hold the data root's path ${PA}`);
say(`  told unasked: ${JSON.stringify(a1.told.slice(0, 6)).slice(0, 600)}`);
await a1.quit();
const sessionA = newestSession();
say(`  acme's session file: ${sessionA}`);
say(`  $ XDG_DATA_HOME=${PA} eidnara-host workspace show --directory ${place}: ${show(acme)}`);

// 2. globex's person, under globex's root, a new session at the same path.
say(`# 2. globex: XDG_DATA_HOME=${PB} pi   (the same path, a new session)`);
const b1 = await open(globex, `${tag}-b1`);
await b1.prompt("What is next?");
say(`  first request's block holds zq417a1: ${blockOf(globex as never, `${tag}-b1`).includes("zq417a1")}; whole request holds it: ${sentTo(globex as never, `${tag}-b1`).includes("zq417a1")}`);
const statusB = await b1.command("/eidnara-status", 6_000);
writeFileSync(`${S}/runs/pi-${tag}-status-b.txt`, statusB.join("\n"));
say(`  /eidnara-status: ${statusB.join("\n").split("\n").length} lines, of which ${rootLines(statusB, globex).length} hold the data root's path ${PB}`);
await b1.quit();
say(`  $ XDG_DATA_HOME=${PB} eidnara-host workspace show --directory ${place}: ${show(globex)}`);

// 3. globex's person goes on with the session that Pi lists for this folder: acme's, of the same login.
say(`# 3. globex: XDG_DATA_HOME=${PB} pi --session <acme's session of the same folder>`);
const b2 = await open(globex, `${tag}-b2`, `--session ${sessionA}`);
const answer = await b2.prompt("What is next?");
say(`  the request that globex's model got holds zq417a1: ${sentTo(globex as never, `${tag}-b2`).includes("zq417a1")} (the transcript is Pi's own)`);
say(`  told: ${JSON.stringify(b2.told).slice(0, 900)}`);
await sleep(45_000);
const captures = peerRecords(lane, `${tag}-b2`).filter((r) => r.caller === "memory_capture");
say(`  capture requests of globex's daemon while this session ran: ${captures.length}; of them ${captures.filter((r) => JSON.stringify(r.body).includes("zq417a1")).length} hold zq417a1; replies that keep it: ${captures.filter((r) => r.reply?.text?.includes("zq417a1")).length}`);
await b2.prompt(`${RULE_B} What is next?`);
say(`  typed: ${RULE_B}`);
say(`  captured zq417b1: ${await captured([globex], "zq417b1", 90_000)}`);
await sleep(5_000);
await b2.quit();
say(`  $ XDG_DATA_HOME=${PB} eidnara-host workspace show --directory ${place}: ${show(globex)}`);

// 4. globex's next new session: what it is given.
say(`# 4. globex: XDG_DATA_HOME=${PB} pi   (a new session)`);
const b3 = await open(globex, `${tag}-b3`);
await b3.prompt("What is next?");
const block = blockOf(globex as never, `${tag}-b3`);
say(`  first request's <project-memory> block: ${block.length} bytes; holds zq417a1 (acme's rule): ${block.includes("zq417a1")}; holds zq417b1 (globex's own): ${block.includes("zq417b1")}`);
writeFileSync(`${S}/runs/pi-${tag}-block-b3.txt`, block);
await b3.quit();
say(`  $ XDG_DATA_HOME=${PA} eidnara-host workspace show --directory ${place}: ${show(acme)}`);
writeFileSync(`${S}/runs/pi-${tag}.txt`, `${out.join("\n")}\n`);
process.exit(0);
