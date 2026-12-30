// The person's keyboard for one session: bun say.ts <lane> <port> <cell> <install> <pi|opencode> <folder> <line>...
// Opens the harness in the folder, types each line (a line that begins with "/" is a command), waits for the
// extractor behind a typed sentence, prints each answer, and closes the harness.
import { mkdirSync } from "node:fs";
import { type Lane, now, OcSession, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";
const [laneName, port, cell, install, harness, folder, ...lines] = process.argv.slice(2) as string[];
const lane: Lane = { name: laneName as string, port: Number(port) };
const env = personEnv(lane, `${S}/d/${cell}`, `${S}/hl-${cell}`, install as string);
mkdirSync(`${S}/d/${cell}`, { recursive: true, mode: 0o700 });
mkdirSync(`${S}/w/${cell}`, { recursive: true });
const label = `${cell}-${Date.now()}`;
setCell(lane, label);
const record = `${S}/w/${cell}/${label}.jsonl`;
const t = Date.now();
const extractor = (): number => peerRecords(lane, label).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").length;
if (harness === "pi") {
    const pi = await PiSession.open(folder as string, env, record);
    console.log(now(), `Pi open in ${Date.now() - t} ms; told:`, pi.told);
    for (const line of lines) {
        if (line.startsWith("!sh ")) { const r = run("bash", ["-c", line.slice(4)], env, folder as string); console.log(now(), `$ ${line.slice(4)}\n`, r.out); }
        else if (line.startsWith("!rpc ")) { const [type, ...rest] = line.slice(5).split(" "); console.log(now(), `rpc ${type}`, JSON.stringify(await pi.rpc(type as string, rest.length ? JSON.parse(rest.join(" ")) : {})).slice(0, 300)); await sleep(1500); }
        else if (line.startsWith("/")) console.log(now(), `> ${line}\n`, (await pi.command(line)).join("\n"));
        else {
            const before = extractor();
            console.log(now(), `> ${line}\n`, await pi.prompt(line));
            if (!line.startsWith("CALL ")) { await waitFor(() => extractor() > before, 20_000); await sleep(2000); }
        }
    }
    console.log(now(), "told:", pi.told.slice(-6));
    await pi.quit();
} else {
    const oc = await OcSession.open(folder as string, env, record);
    console.log(now(), `OpenCode open in ${Date.now() - t} ms`);
    for (const line of lines) {
        if (line.startsWith("/")) { const [name, ...rest] = line.slice(1).split(" "); console.log(now(), `> ${line}\n`, await oc.command(name as string, rest.join(" "))); }
        else {
            const before = extractor();
            console.log(now(), `> ${line}\n`, await oc.prompt(line));
            if (!line.startsWith("CALL ")) { await waitFor(() => extractor() > before, 20_000); await sleep(2000); }
        }
    }
    console.log(now(), "told:", oc.told.slice(-6));
    await oc.quit();
}
for (const r of peerRecords(lane, label)) if (r.caller !== "conversation" && r.caller !== "title") console.log(r.at.slice(11, 19), r.caller, JSON.stringify(r.reply ?? r.host ?? "").slice(0, 700));
process.exit(0);
