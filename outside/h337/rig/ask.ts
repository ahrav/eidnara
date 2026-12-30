// ask.ts <lane> <port> <name> <command>...: a Pi session in the lane's project runs each command of the product's; the answers go to out/<lane>/<name>.txt.
import { writeFileSync } from "node:fs";
import { type Lane, personEnv, PiSession, S, setCell } from "./lib";
const [laneName, port, name, ...commands] = process.argv.slice(2) as string[];
const lane: Lane = { name: laneName as string, port: Number(port) };
const env = personEnv(lane, `${S}/d/${laneName}`, `${S}/hl-${laneName}`, "i");
setCell(lane, `${laneName}-${name}`);
const pi = await PiSession.open(`${S}/w/${laneName}/shop`, env, `${S}/out/${laneName}/session-${name}.jsonl`);
const outText: string[] = [];
for (const line of commands) {
    const answer = line.startsWith("/") ? (await pi.command(line, 2500)).join("\n") : await pi.prompt(line);
    outText.push(`$ ${line}\n${answer}\n`);
}
await pi.quit();
writeFileSync(`${S}/out/${laneName}/${name}.txt`, outText.join("\n"));
console.log(outText.join("\n"));
process.exit(0);
