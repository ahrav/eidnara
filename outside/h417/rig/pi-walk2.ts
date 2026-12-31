// Seat h417 (use, usability; O2.7): the same walk as pi-walk.ts with what a person types to go on, `pi --continue`
// ("Continue the most recent session for the current directory"), and no file named. One login, a data root each,
// one project path.  bun pi-walk2.ts <tag> [agentdir]
//   agentdir: globex's launches also carry PI_CODING_AGENT_DIR (the README's step for two people), as the control.
import { cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { type Lane, PiSession, personEnv, peerRecords, run, S, setCell, sleep } from "./lib";
import { blockOf, captured, checkout, sentTo } from "./people";

const tag = process.argv[2] ?? "w2";
const control = process.argv[3] === "agentdir";
const lane: Lane = { name: "0", port: 18417 };
const home = `${S}/h-${tag}`;
const [PA, PB] = [`${S}/pa-${tag}`, `${S}/pb-${tag}`];
for (const dir of [PA, PB]) mkdirSync(dir, { recursive: true, mode: 0o700 });
if (!existsSync(home)) cpSync(`${S}/hb`, home, { recursive: true });
const extraB: Record<string, string> = {};
if (control) {
    const dir = `${home}/.pi-globex/agent`;
    cpSync(`${home}/.pi/agent`, dir, { recursive: true });
    rmSync(`${dir}/sessions`, { recursive: true, force: true });
    extraB.PI_CODING_AGENT_DIR = dir;
}
const acme = { name: "acme", principal: null, home, lane, root: PA, env: personEnv(lane, PA, home) };
const globex = { name: "globex", principal: null, home, lane, root: PB, env: personEnv(lane, PB, home, extraB) };
const out: string[] = [];
const say = (line: string): void => {
    console.log(line);
    out.push(line);
};
const place = checkout(`${S}/w/${tag}/app`, acme.env);
const hostBin = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const show = (who: typeof acme): string => run(hostBin, ["workspace", "show", "--workspace", "x", "--directory", place], who.env, S).out.trim().split("\n")[0] as string;
async function open(who: typeof acme, label: string, extra = ""): Promise<PiSession> {
    setCell(lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    return PiSession.open(place, who.env, `${S}/rec/${label}.jsonl`, extra);
}
const capturesOf = (label: string, mark: string): string => {
    const all = peerRecords(lane, label).filter((r) => r.caller === "memory_capture");
    return `${all.length} capture request(s), ${all.filter((r) => JSON.stringify(r.body).includes(mark)).length} hold ${mark}, ${all.filter((r) => r.reply?.text?.includes(mark)).length} answer(s) keep it`;
};
const launchB = `XDG_DATA_HOME=${PB}${control ? ` PI_CODING_AGENT_DIR=${extraB.PI_CODING_AGENT_DIR}` : ""}`;
const RULE_A = "We always sign the falcon release with the red key zq417a2.";
const RULE_B = "We always tag the heron release on mondays zq417b2.";

say(`# 1. acme: XDG_DATA_HOME=${PA} pi   (in ${place}), types its rule`);
const a1 = await open(acme, `${tag}-a1`);
await a1.prompt(`${RULE_A} What is next?`);
say(`  typed: ${RULE_A}   captured: ${await captured([acme], "zq417a2", 90_000)}`);
await a1.quit();
say(`  acme's root: ${show(acme)}`);

say(`# 2. globex: ${launchB} pi --continue   (the same folder)`);
const b1 = await open(globex, `${tag}-b1`, "--continue");
await b1.prompt("What is next?");
say(`  the request to globex's model holds acme's sentence (zq417a2): ${sentTo(globex as never, `${tag}-b1`).includes("zq417a2")}`);
say(`  told by the product in this session: ${JSON.stringify(b1.told).slice(0, 700)}`);
await sleep(40_000);
say(`  globex's daemon: ${capturesOf(`${tag}-b1`, "zq417a2")}`);
await b1.prompt(`${RULE_B} What is next?`);
say(`  typed: ${RULE_B}   captured: ${await captured([globex], "zq417b2", 90_000)}`);
await sleep(3_000);
await b1.quit();
say(`  globex's root: ${show(globex)}`);

say(`# 3. globex: ${launchB} pi   (a new session)`);
const b2 = await open(globex, `${tag}-b2`);
await b2.prompt("What is next?");
const blockB = blockOf(globex as never, `${tag}-b2`);
writeFileSync(`${S}/runs/pi-${tag}-block-globex.txt`, blockB);
say(`  <project-memory> of its first request: ${blockB.length} bytes; acme's rule zq417a2: ${blockB.includes("zq417a2")}; its own zq417b2: ${blockB.includes("zq417b2")}`);
await b2.quit();

say(`# 4. acme: XDG_DATA_HOME=${PA} pi --continue   (the same folder)`);
const a2 = await open(acme, `${tag}-a2`, "--continue");
await a2.prompt("What is next?");
say(`  the request to acme's model holds globex's sentence (zq417b2): ${sentTo(acme as never, `${tag}-a2`).includes("zq417b2")}`);
await sleep(40_000);
say(`  acme's daemon: ${capturesOf(`${tag}-a2`, "zq417b2")}`);
await a2.quit();
say(`  acme's root: ${show(acme)}`);

say(`# 5. acme: XDG_DATA_HOME=${PA} pi   (a new session)`);
const a3 = await open(acme, `${tag}-a3`);
await a3.prompt("What is next?");
const blockA = blockOf(acme as never, `${tag}-a3`);
writeFileSync(`${S}/runs/pi-${tag}-block-acme.txt`, blockA);
say(`  <project-memory> of its first request: ${blockA.length} bytes; its own zq417a2: ${blockA.includes("zq417a2")}; globex's rule zq417b2: ${blockA.includes("zq417b2")}`);
await a3.quit();
writeFileSync(`${S}/runs/pi-${tag}.txt`, `${out.join("\n")}\n`);
process.exit(0);
