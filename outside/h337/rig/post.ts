// post.ts <lane> <port>: behind a telling, what the surfaces say of a rule that a correction replaced.
import { readFileSync, writeFileSync } from "node:fs";
import { type Lane, personEnv, PiSession, S, setCell } from "./lib";
const [laneName, port] = process.argv.slice(2) as [string, string];
const lane: Lane = { name: laneName, port: Number(port) };
const env = personEnv(lane, `${S}/d/${laneName}`, `${S}/hl-${laneName}`, "i");
const rec = JSON.parse(readFileSync(`${S}/out/run-${laneName}.json`, "utf8")) as { corrections: Array<Record<string, any>> };
const c01 = rec.corrections.find((c) => c.id === "C01");
const newId = c01?.changed.added[0]?.id as string;
const oldId = c01?.changed.ended[0]?.id as string;
setCell(lane, `${laneName}-post`);
const pi = await PiSession.open(`${S}/w/${laneName}/shop`, env, `${S}/out/${laneName}/session-post.jsonl`);
const outText: string[] = [];
const ask = async (line: string): Promise<void> => {
    const answer = (await pi.command(line, 2500)).join("\n");
    outText.push(`$ ${line}\n${answer}\n`);
};
await ask(`/eidnara-memory-mark show ${newId}`);
await ask(`/eidnara-memory-mark show ${oldId}`);
await ask(`/eidnara-memory-mark list ${oldId}`);
await ask("/eidnara-memory-mark list payments");
await ask("/eidnara-memory-mark list timeout");
await ask("/eidnara-memory-mark list 8443");
await pi.quit();
writeFileSync(`${S}/out/${laneName}/post-show.txt`, outText.join("\n"));
console.log(outText.join("\n"));
process.exit(0);
