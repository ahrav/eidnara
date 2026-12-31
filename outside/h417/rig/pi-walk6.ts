// Seat h417: behind pi-walk2.ts (tag w2). acme's operator deletes the project's memory under acme's root; what globex's
// next session is given.  bun pi-walk6.ts w2
import { mkdirSync, writeFileSync } from "node:fs";
import { type Lane, PiSession, personEnv, run, S, setCell } from "./lib";
import { blockOf } from "./people";
const tag = process.argv[2] ?? "w2";
const lane: Lane = { name: "0", port: 18417 };
const home = `${S}/h-${tag}`;
const [PA, PB] = [`${S}/pa-${tag}`, `${S}/pb-${tag}`];
const place = `${S}/w/${tag}/app`;
const envA = personEnv(lane, PA, home);
const envB = personEnv(lane, PB, home);
const hostBin = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const out: string[] = [];
const say = (line: string): void => {
    console.log(line);
    out.push(line);
};
const host = (env: Record<string, string>, ...args: string[]): string => run(hostBin, args, env, S).out.trim().split("\n").map((l) => l.slice(0, 330)).join("\n  ");
say(`$ XDG_DATA_HOME=${PA} eidnara-host workspace delete-memory --workspace x --directory ${place} --operator acme-op\n  ${host(envA, "workspace", "delete-memory", "--workspace", "x", "--directory", place, "--operator", "acme-op")}`);
say(`$ XDG_DATA_HOME=${PA} eidnara-host workspace show --workspace x --directory ${place}\n  ${host(envA, "workspace", "show", "--workspace", "x", "--directory", place)}`);
say(`$ XDG_DATA_HOME=${PB} eidnara-host workspace show --workspace x --directory ${place}\n  ${host(envB, "workspace", "show", "--workspace", "x", "--directory", place)}`);
setCell(lane, `${tag}-b9`);
mkdirSync(`${S}/rec`, { recursive: true });
const b = await PiSession.open(place, envB, `${S}/rec/${tag}-b9.jsonl`);
await b.prompt("What is next?");
const block = blockOf({ lane } as never, `${tag}-b9`);
say(`# globex: XDG_DATA_HOME=${PB} pi   (a new session, behind acme's delete)`);
say(`  <project-memory> of its first request: ${block.length} bytes; acme's rule zq417a2: ${block.includes("zq417a2")}`);
await b.quit();
setCell(lane, `${tag}-a9`);
const a = await PiSession.open(place, envA, `${S}/rec/${tag}-a9.jsonl`);
await a.prompt("What is next?");
const blockA = blockOf({ lane } as never, `${tag}-a9`);
say(`# acme: XDG_DATA_HOME=${PA} pi   (a new session, behind its own delete)`);
say(`  <project-memory> of its first request: ${blockA.length} bytes; its rule zq417a2: ${blockA.includes("zq417a2")}`);
await a.quit();
writeFileSync(`${S}/runs/pi-${tag}-behind-delete.txt`, `${out.join("\n")}\n`);
process.exit(0);
