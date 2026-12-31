// Seat h417: the variable written on a Pi launch line with a value that names no data root (empty, as an unset shell
// variable leaves it; a relative path).  bun pi-walk5.ts <tag>
import { cpSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { type Lane, PiSession, personEnv, run, S, setCell, sleep } from "./lib";
import { captured, checkout } from "./people";

const tag = process.argv[2] ?? "w5";
const lane: Lane = { name: "0", port: 18417 };
const home = `${S}/h-${tag}`;
if (!existsSync(home)) cpSync(`${S}/hb`, home, { recursive: true });
const out: string[] = [];
const say = (line: string): void => {
    console.log(line);
    out.push(line);
};
const envOf = (value: string | undefined): Record<string, string> => {
    const env = personEnv(lane, "unused", home);
    if (value === undefined) delete env.XDG_DATA_HOME;
    else env.XDG_DATA_HOME = value;
    return env;
};
const place = checkout(`${S}/w/${tag}/app`, envOf(undefined));
const hostBin = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const show = (env: Record<string, string>): string => run(hostBin, ["workspace", "show", "--workspace", "x", "--directory", place], env, S).out.trim().split("\n").join(" | ");
let n = 0;
for (const [name, value] of [["empty", ""], ["relative", "globex-data"]] as const) {
    n += 1;
    const env = envOf(value);
    say(`# ${n}. XDG_DATA_HOME=${JSON.stringify(value)} pi   (${name})`);
    setCell(lane, `${tag}-${name}`);
    mkdirSync(`${S}/rec`, { recursive: true });
    const session = await PiSession.open(place, env, `${S}/rec/${tag}-${name}.jsonl`);
    await session.prompt(`We always ship the ${name} build on fridays zq417c${n}. What is next?`);
    say(`  captured: ${await captured([{ lane } as never], `zq417c${n}`, 90_000)}`);
    say(`  told by the product: ${JSON.stringify(session.told).slice(0, 700)}`);
    await sleep(2_000);
    await session.quit();
    say(`  $ eidnara-host workspace show --directory <folder>   (no variable: the default root): ${show(envOf(undefined))}`);
    say(`  $ XDG_DATA_HOME=${JSON.stringify(value)} eidnara-host workspace show …: ${show(env)}`);
    say(`  $ XDG_DATA_HOME=${JSON.stringify(value)} eidnara daemon status | head -3: ${run("eidnara", ["daemon", "status"], env, S).out.trim().split("\n").slice(0, 3).join(" | ")}`);
}
say(`  $ ls ${place}/globex-data ${S}/globex-data: ${run("bash", ["-c", `ls -d ${place}/globex-data ${S}/globex-data 2>&1`], envOf(undefined), S).out.trim().split("\n").join(" | ")}`);
writeFileSync(`${S}/runs/pi-${tag}.txt`, `${out.join("\n")}\n`);
process.exit(0);
