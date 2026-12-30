// Seat h312: commands and typed lines in one new session. bun cmd.ts <person> <label> <line> [<line> ...]
// A line that begins with "/" is one of the product's commands; "SLEEP n" waits n seconds; any other line is typed as a message.
import { mkdirSync, writeFileSync } from "node:fs";
import { homeOf, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
const [person, label, ...lines] = process.argv.slice(2) as [string, string, ...string[]];
const isPi = person.startsWith("p");
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
mkdirSync(`${S}/out/cmds`, { recursive: true });
setCell(person, `cmd-${label}`);
const rec = `${S}/out/rec/${person}/cmd-${label}.jsonl`;
const s = isPi ? await PiSession.open(`${homeOf(person)}/work/shop`, personEnv(person), rec) : await OcSession.open(`${homeOf(person)}/work/shop`, personEnv(person), rec);
const out: Array<Record<string, unknown>> = [];
for (const line of lines) {
    const from = s.told.length;
    let said = "";
    try {
        if (/^SLEEP \d+$/.test(line)) await sleep(Number(line.slice(6)) * 1000);
        else if (line.startsWith("/")) {
            if (isPi) said = (await (s as PiSession).command(line)).join("\n");
            else {
                const [name, ...rest] = line.slice(1).split(" ");
                said = await (s as OcSession).command(name as string, rest.join(" "));
            }
        } else said = await s.prompt(line);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 300)}`;
    }
    await sleep(1200);
    out.push({ at: new Date().toISOString(), typed: line, said, toldBeside: s.told.slice(from).filter((t) => !/^\[setStatus\]/.test(t)) });
    writeFileSync(`${S}/out/cmds/${person}-${label}.json`, JSON.stringify(out, null, 1));
    console.log(`> ${line}\n${said.slice(0, 2500)}\n`);
}
await sleep(2500);
const reads = peerRecords(person, `cmd-${label}`).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").map((r) => `${r.caller}: ${(r.reply?.text ?? "").slice(0, 400)}`);
console.log(`readings: ${JSON.stringify(reads).slice(0, 3000)}`);
await s.quit();
process.exit(0);
