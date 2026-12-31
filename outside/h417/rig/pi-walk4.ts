// Seat h417: one login whose user file names a daemon with `host.connection_file` (acme's, set while the login had one
// organization), then a second organization added by the README's organization paragraph: its own `XDG_DATA_HOME` on
// every launch line.  bun pi-walk4.ts <tag>
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { type Lane, PiSession, personEnv, run, S, setCell, sleep } from "./lib";
import { blockOf, captured, checkout } from "./people";

const tag = process.argv[2] ?? "w4";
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
const show = (who: typeof acme): string => run(hostBin, ["workspace", "show", "--workspace", "x", "--directory", place], who.env, S).out.trim().split("\n").join(" | ");
const eidnara = (who: typeof acme, ...args: string[]): string => run("eidnara", args, who.env, S).out.trim();
async function open(who: typeof acme, label: string, extra = ""): Promise<PiSession> {
    setCell(lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    return PiSession.open(place, who.env, `${S}/rec/${label}.jsonl`, extra);
}
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
const file = JSON.parse(readFileSync(userFile, "utf8"));
file.host = { connection_file: `${PA}/eidnara/run/connection.json` };
writeFileSync(userFile, `${JSON.stringify(file, null, 2)}\n`);
say(`# the login's user file: "host": {"connection_file": "${PA}/eidnara/run/connection.json"}`);
say(`$ XDG_DATA_HOME=${PA} eidnara daemon start\n${eidnara(acme, "daemon", "start").split("\n")[0]}`);

say(`# 1. acme: XDG_DATA_HOME=${PA} pi, types its rule`);
const a1 = await open(acme, `${tag}-a1`);
await a1.prompt("We always sign the falcon release with the red key zq417a4. What is next?");
say(`  captured: ${await captured([acme], "zq417a4", 90_000)}; acme's root: ${show(acme)}`);
await a1.quit();

say(`# 2. globex: XDG_DATA_HOME=${PB} pi   (a new session, the same folder)`);
const b1 = await open(globex, `${tag}-b1`);
await b1.prompt("What is next?");
const block = blockOf(globex as never, `${tag}-b1`);
say(`  <project-memory> of its first request: ${block.length} bytes; acme's rule zq417a4: ${block.includes("zq417a4")}`);
say(`  told by the product: ${JSON.stringify(b1.told).slice(0, 900)}`);
const status = await b1.command("/eidnara-status", 6_000);
writeFileSync(`${S}/runs/pi-${tag}-status-b.txt`, status.join("\n"));
const lines = status.join("\n").split("\n");
say(`  /eidnara-status: ${lines.length} lines; hold ${PB}: ${lines.filter((l) => l.includes(PB)).length}; hold ${PA}: ${lines.filter((l) => l.includes(PA)).length}`);
for (const l of lines.filter((l) => l.includes(PA) || /connection|daemon/i.test(l))) say(`    | ${l.slice(0, 300)}`);
await b1.prompt("We always tag the heron release on mondays zq417b4. What is next?");
say(`  typed globex's rule; captured: ${await captured([globex], "zq417b4", 90_000)}`);
await sleep(3_000);
await b1.quit();
say(`  acme's root:   ${show(acme)}`);
say(`  globex's root: ${show(globex)}`);
say(`$ XDG_DATA_HOME=${PB} eidnara daemon status\n${eidnara(globex, "daemon", "status")}`);
say(`$ XDG_DATA_HOME=${PB} eidnara doctor --harness pi   (lines that hold a root's path, a connection file or the word daemon)`);
for (const l of eidnara(globex, "doctor", "--harness", "pi").split("\n").filter((l) => l.includes(PA) || l.includes(PB) || /connection|daemon/i.test(l))) say(`    | ${l.slice(0, 300)}`);
writeFileSync(`${S}/runs/pi-${tag}.txt`, `${out.join("\n")}\n`);
process.exit(0);
