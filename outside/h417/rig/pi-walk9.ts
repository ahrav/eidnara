// Seat h417: two bounds of the crossing of pi-walk2.ts. One login, a data root each, one folder.
//   bun pi-walk9.ts <tag> old    acme's session is made 72 hours old (every timestamp of its file) before globex goes on
//   bun pi-walk9.ts <tag> fork   globex forks acme's session (`pi --fork <file>`) in the place of going on with it
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type Lane, PiSession, personEnv, peerRecords, run, S, setCell, sleep } from "./lib";
import { blockOf, captured, checkout, sentTo } from "./people";

const tag = process.argv[2] ?? "w9";
const mode = process.argv[3] ?? "old";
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
const sessionFiles = (): string[] => {
    const files: string[] = [];
    const walk = (dir: string): void => {
        for (const name of readdirSync(dir)) {
            const path = join(dir, name);
            if (statSync(path).isDirectory()) walk(path);
            else if (name.endsWith(".jsonl")) files.push(path);
        }
    };
    walk(`${home}/.pi/agent/sessions`);
    return files;
};
async function open(env: Record<string, string>, label: string, extra = ""): Promise<PiSession> {
    setCell(lane, label);
    mkdirSync(`${S}/rec`, { recursive: true });
    return PiSession.open(place, env, `${S}/rec/${label}.jsonl`, extra);
}
const mark = `zq417${mode === "old" ? "d" : "e"}9`;
say(`# 1. acme: XDG_DATA_HOME=${PA} pi, types its rule`);
const a1 = await open(envA, `${tag}-a1`);
await a1.prompt(`We always sign the falcon release with the red key ${mark}. What is next?`);
say(`  captured: ${await captured([{ lane } as never], mark, 90_000)}; acme's root: ${show(envA)}`);
await a1.quit();
const file = sessionFiles()[0] as string;
let extra = "--continue";
if (mode === "old") {
    const HOURS_72 = 72 * 60 * 60 * 1000;
    const older = (value: unknown): unknown => {
        if (Array.isArray(value)) return value.map(older);
        if (value && typeof value === "object") {
            const entries = Object.entries(value as Record<string, unknown>).map(([key, v]) => {
                if (key === "timestamp" && typeof v === "number") return [key, v - HOURS_72];
                if (key === "timestamp" && typeof v === "string" && !Number.isNaN(Date.parse(v))) return [key, new Date(Date.parse(v) - HOURS_72).toISOString()];
                return [key, older(v)];
            });
            return Object.fromEntries(entries);
        }
        return value;
    };
    const lines = readFileSync(file, "utf8").split("\n").filter(Boolean);
    writeFileSync(file, `${lines.map((l) => JSON.stringify(older(JSON.parse(l)))).join("\n")}\n`);
    const then = new Date(Date.now() - HOURS_72);
    utimesSync(file, then, then);
    say(`# acme's session file made 72 hours old: ${lines.length} lines, every timestamp member and the file's times`);
} else {
    extra = `--fork ${file}`;
}
say(`# 2. globex: XDG_DATA_HOME=${PB} pi ${mode === "old" ? "--continue" : "--fork <acme's session file>"}   (the same folder)`);
const b1 = await open(envB, `${tag}-b1`, extra);
await b1.prompt("What is next?");
say(`  the request to globex's model holds acme's sentence (${mark}): ${sentTo({ lane } as never, `${tag}-b1`).includes(mark)}`);
await sleep(40_000);
const all = peerRecords(lane, `${tag}-b1`).filter((r) => r.caller === "memory_capture");
say(`  globex's daemon: ${all.length} capture request(s), ${all.filter((r) => JSON.stringify(r.body).includes(mark)).length} hold ${mark}, ${all.filter((r) => r.reply?.text?.includes(mark)).length} answer(s) keep it`);
say(`  told by the product: ${JSON.stringify(b1.told).slice(0, 500)}`);
await b1.quit();
say(`  globex's root: ${show(envB)}`);
say(`# 3. globex: XDG_DATA_HOME=${PB} pi   (a new session)`);
const b2 = await open(envB, `${tag}-b2`);
await b2.prompt("What is next?");
const block = blockOf({ lane } as never, `${tag}-b2`);
say(`  <project-memory> of its first request: ${block.length} bytes; acme's rule ${mark}: ${block.includes(mark)}`);
await b2.quit();
writeFileSync(`${S}/runs/pi-${tag}.txt`, `${out.join("\n")}\n`);
process.exit(0);
