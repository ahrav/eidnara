// Seat h417 (use, usability; O2.7): the walk of pi-walk2.ts in OpenCode 1.19.6: one login, a data root each on every
// launch line, one project path.  bun oc-walk.ts <tag>
import { cpSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { type Lane, OcSession, personEnv, run, S, setCell, sleep } from "./lib";
import { blockOf, captured, checkout, sentTo } from "./people";

const tag = process.argv[2] ?? "w7";
const lane: Lane = { name: "0", port: 18417 };
const home = `${S}/h-${tag}`;
const [PA, PB] = [`${S}/pa-${tag}`, `${S}/pb-${tag}`];
for (const dir of [PA, PB]) mkdirSync(dir, { recursive: true, mode: 0o700 });
if (!existsSync(home)) cpSync(`${S}/hb`, home, { recursive: true });
const envA = personEnv(lane, PA, home);
const envB = personEnv(lane, PB, home);
const out: string[] = [];
const say = (line: string): void => {
    console.log(line);
    out.push(line);
};
const place = checkout(`${S}/w/${tag}/app`, envA);
const hostBin = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const show = (env: Record<string, string>): string => run(hostBin, ["workspace", "show", "--workspace", "x", "--directory", place], env, S).out.trim().split("\n")[0] as string;
const list = (env: Record<string, string>): string => run("opencode", ["session", "list"], env, place, 60_000).out.trim();
async function open(env: Record<string, string>, label: string, session?: string): Promise<OcSession> {
    setCell(lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    return OcSession.open(place, env, `${S}/rec/${label}.jsonl`, session);
}

say(`# 1. acme: XDG_DATA_HOME=${PA} opencode   (in ${place}), types its rule`);
const a1 = await open(envA, `${tag}-a1`);
await a1.prompt("We always sign the falcon release with the red key zq417a7. What is next?");
say(`  captured: ${await captured([{ lane } as never], "zq417a7", 120_000)}; acme's session: ${a1.id}`);
await sleep(2_000);
await a1.quit();
say(`  acme's root: ${show(envA)}`);
say(`$ XDG_DATA_HOME=${PA} opencode session list\n${list(envA).split("\n").map((l) => `  ${l.slice(0, 160)}`).join("\n")}`);
say(`$ XDG_DATA_HOME=${PB} opencode session list\n${list(envB).split("\n").map((l) => `  ${l.slice(0, 160)}`).join("\n")}`);

say(`# 2. globex: XDG_DATA_HOME=${PB} opencode, asked to go on with acme's session ${a1.id}`);
const b1 = await open(envB, `${tag}-b1`, a1.id);
const answer = await b1.prompt("What is next?");
say(`  the answer to the typed line: ${JSON.stringify(answer).slice(0, 300)}`);
say(`  the request to globex's model holds acme's sentence (zq417a7): ${sentTo({ lane } as never, `${tag}-b1`).includes("zq417a7")}`);
await b1.quit();

say(`# 3. globex: XDG_DATA_HOME=${PB} opencode   (a new session, the same folder)`);
const b2 = await open(envB, `${tag}-b2`);
await b2.prompt("What is next?");
const block = blockOf({ lane } as never, `${tag}-b2`);
say(`  <project-memory> of its first request: ${block.length} bytes; acme's rule zq417a7: ${block.includes("zq417a7")}; the whole request holds it: ${sentTo({ lane } as never, `${tag}-b2`).includes("zq417a7")}`);
const status = await b2.command("eidnara-status", "");
writeFileSync(`${S}/runs/oc-${tag}-status-b.txt`, status);
const lines = status.split("\\n");
say(`  /eidnara-status: ${lines.length} lines; hold ${PB}: ${lines.filter((l) => l.includes(PB)).length}; hold ${PA}: ${lines.filter((l) => l.includes(PA)).length}`);
await b2.quit();
say(`  globex's root: ${show(envB)}`);
writeFileSync(`${S}/runs/oc-${tag}.txt`, `${out.join("\n")}\n`);
process.exit(0);
