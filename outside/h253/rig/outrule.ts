// Seat h253: a rule typed while Eidnara is out of the harness, and the same with "enabled": false. bun outrule.ts <person>
// 1 a new session with Eidnara on; 2 the plugin out, the session opened again, a rule typed (zarquon77); 3 Eidnara put back by
// the README's steps, the session opened again; 4 a new session. Then the control with "enabled": false in the user file (zarquon78).
import { readFileSync, statSync, writeFileSync } from "node:fs";
import { mkdirSync } from "node:fs";
import { homeOf, now, OcSession, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";
const person = process.argv[2] as string;
const pi = person.startsWith("p");
const env = personEnv(person);
const home = homeOf(person);
const repo = `${home}/work/shop`;
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
const steps: Array<Record<string, unknown>> = [];
const note = (step: string, more: Record<string, unknown> = {}): void => { steps.push({ step, at: now(), ...more }); writeFileSync(`${S}/out/outrule-${person}.json`, JSON.stringify({ person, steps }, null, 1)); };
const rule = (n: number): string => `In this project we always run the leak scan with the zarquon${n} profile before a merge.`;
const sh = (step: string, line: string): void => { const d = run("bash", ["-c", line], env, home, 200_000); note(step, { typed: line, exit: d.status, said: d.out.slice(-500) }); };
const mtime = (): string => statSync(userFile).mtime.toISOString();
async function one(label: string, ref: string | undefined, lines: string[], word?: string): Promise<string> {
    setCell(person, label);
    const s = pi ? await PiSession.open(repo, env, `${rec}/${label}.jsonl`, ref ? `--session ${ref}` : "") : await OcSession.open(repo, env, `${rec}/${label}.jsonl`, ref);
    const id = s instanceof PiSession ? (((await s.rpc("get_state")) as { data?: { sessionFile?: string } }).data?.sessionFile ?? "") : s.id;
    for (const l of lines) await s.prompt(l);
    const caps = () => peerRecords(person, label).filter((r) => r.caller === "memory_capture");
    if (word) await waitFor(() => caps().some((r) => JSON.stringify(r.body ?? {}).includes(word)), 30_000, 500);
    await sleep(3000);
    let list = "";
    if (word) list = s instanceof PiSession ? (await s.command(`/eidnara-memory-mark list ${word}`)).join("\n") : await s.command("eidnara-memory-mark", `list ${word}`);
    await s.quit();
    const conv = peerRecords(person, label).filter((r) => r.caller === "conversation");
    note(label, { session: id, typed: lines, told: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 500)), captureRequests: caps().length, capturesThatHoldTheWord: word ? caps().filter((r) => JSON.stringify(r.body ?? {}).includes(word)).length : undefined, extractorSaid: word ? caps().map((r) => (r.reply?.text ?? "").slice(0, 400)) : undefined, firstRequestBlockHoldsTheWord: word ? /<project-memory>[\s\S]*<\/project-memory>/.exec((conv[0]?.body?.messages ?? []).flatMap((m) => (m.content ?? []).map((c) => String(c.text ?? ""))).join("\n"))?.[0]?.includes(word) ?? false : undefined, list: list.slice(0, 700) });
    return id;
}
const id = await one("or-1-on", undefined, ["Hello, a new piece of work."]);
note("user file", { mtime: mtime() });
if (pi) sh("pi remove", `pi remove "$HOME/eidnara-install/node_modules/@eidnara/pi"; pi list`);
else {
    for (const name of ["opencode.json", "tui.jsonc"]) { const f = `${home}/.config/opencode/${name}`; const j = JSON.parse(readFileSync(f, "utf8")) as { plugin?: string[] }; j.plugin = (j.plugin ?? []).filter((x) => !x.includes("@eidnara/opencode")); if (j.plugin.length === 0) delete j.plugin; writeFileSync(f, JSON.stringify(j, null, 2)); }
    note("the entries that name @eidnara/opencode deleted");
}
await one("or-2-out", id, [rule(77)]);
if (pi) { sh("put back: pi install, doctor --force", `cd "$HOME/eidnara-install" && pi install "$PWD/node_modules/@eidnara/pi" && eidnara doctor --harness pi --force | tail -n 3`); }
note("user file ahead of setup", { mtime: mtime() });
sh("put back: setup", `cd "$HOME/eidnara-install" && /usr/bin/bun ${S}/rig/auto.ts 150000 -- eidnara setup --harness ${pi ? "pi" : "opencode"} | grep -E "Config written|holds your answers|exit"`);
note("user file behind setup", { mtime: mtime() });
await one("or-3-back", id, ["One more step."], "zarquon77");
await one("or-4-new", undefined, ["Good morning."], "zarquon77");
// the control: the README's switch
const original = readFileSync(userFile, "utf8");
const off = JSON.parse(original) as Record<string, unknown>;
writeFileSync(userFile, JSON.stringify({ ...off, enabled: false }, null, 2));
note("enabled: false written");
const id2 = await one("or-5-off", undefined, ["Hello, another piece of work.", rule(78)]);
writeFileSync(userFile, JSON.stringify({ ...off, enabled: true }, null, 2));
note("enabled: true written");
await one("or-6-on", id2, ["One more step there."], "zarquon78");
await one("or-7-new", undefined, ["Good evening."], "zarquon78");
console.log(`OUTRULE-DONE ${person} ${now()}`);
process.exit(0);
